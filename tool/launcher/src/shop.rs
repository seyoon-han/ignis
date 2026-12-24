//! The game's connection to its shop. A child of the launcher holds it ([`child`]): it runs as long as the game, and it
//! is outside of every page and outside of the browser. The browser talks to it over the pipe of [`link`].
//!
//! The shop's library is not our code. It gets a thread of its own, and nothing waits for it without a limit: if it is
//! late, hangs or never stops calling, the game goes on and its questions end as `offline`. If it crashes, the child
//! ends with it, the pipe closes, and the browser gives the same answer at once.

pub mod child;
mod epic;
pub mod library;
pub mod link;
mod steam;
pub mod words;

use child::{Child, DONE, HUNG, LOOK, Log};
use ignis_record::game::Epic as EpicIds;
use ignis_record::record::{Channel, Platform, Record, shop_library};
use library::Library;
use link::{Link, Pipe};
use std::ffi::{CStr, OsString};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use words::{Ask, Code, MAX_LINE, Problem, Say};

/// How long a question may take. The browser waits a little longer.
const ANSWER: Duration = Duration::from_secs(10);
/// How long the browser waits for the name and the language of the shop, and with it the game's first script.
const GREETING: Duration = Duration::from_secs(2);
/// How long the end of the game waits for the library.
const GOODBYE: Duration = Duration::from_secs(2);
const TICK: Duration = Duration::from_millis(50);
/// Questions without an answer at one time.
const OPEN: usize = 8;

/// Why there is no shop: a word for the game, and more for the log.
type Fault = (Problem, String);

/// One shop's library. One thread owns it, and nothing else calls into it.
trait Shop {
    fn language(&self) -> Option<&'static str>;
    /// Once, after the greeting.
    fn begin(&mut self, say: &mut dyn FnMut(Say));
    fn ticket(&mut self, id: u32, say: &mut dyn FnMut(Say));
    fn unlock(&mut self, id: u32, name: &str, say: &mut dyn FnMut(Say));
    fn room(&mut self, room: Option<&str>);
    fn tick(&mut self, say: &mut dyn FnMut(Say));
    fn end(&mut self);
}

enum Kind {
    Steam { app: u32, room: Option<String> },
    Epic { ids: EpicIds, start: epic::Start },
}

/// Which shop, and what the start brought from it: decided by the signed record and the few arguments that count.
impl Kind {
    /// `None` when the build has no library of a shop. The number says how many arguments were used.
    fn of(record: &Record, args: &[OsString]) -> Option<(Self, usize)> {
        record.shop.as_ref()?;
        match (record.channel, &record.game.steam, &record.game.epic) {
            (Channel::Steam, Some(s), _) => {
                let room = steam::room_of(args.iter().map(|a| a.to_str().unwrap_or("")));
                let used = if room.is_some() { 2 } else { 0 };
                Some((Kind::Steam { app: s.app_id, room }, used))
            }
            (Channel::Epic, _, Some(e)) => {
                let (start, used) = match &e.login {
                    Some(login) => epic::Start::of(args, login),
                    None => Default::default(),
                };
                Some((Kind::Epic { ids: e.clone(), start }, used))
            }
            _ => None,
        }
    }
}

/// What the launcher has to know of the shop.
#[derive(Debug)]
pub struct Wanted {
    app: Option<u32>,
    log: Log,
}

impl Wanted {
    /// The number says how many arguments are for the shop.
    pub fn of(record: &Record, args: &[OsString], log: Log) -> Option<(Self, usize)> {
        let (kind, used) = Kind::of(record, args)?;
        let app = if let Kind::Steam { app, .. } = kind { Some(app) } else { None };
        Some((Self { app, log }, used))
    }

    /// Starts the process that holds the library. Steam's library asks the environment which game this is. The signed
    /// record knows better than whoever started us, and with the number there a start outside of Steam finds a running
    /// Steam as well.
    ///
    /// # Safety
    /// No other thread may run yet.
    pub unsafe fn start(self, pipe: Pipe) -> Child {
        let app = self.app.into_iter().flat_map(|a| ["SteamAppId", "SteamGameId"].map(|name| (name, a.to_string())));
        // SAFETY: the promise above.
        unsafe { Child::start(pipe, app.collect(), self.log) }
    }
}

pub const REINSTALL: &str = "Please repair it or install it again.";

/// What a player does when the files of the game are not the signed ones. The shop is known by its library, because the
/// record may be the damaged file. A shop brings back what is missing or changed, but it may leave a file that does not
/// belong to the game: the message names it.
pub fn repair(dir: &Path, platform: Platform) -> &'static str {
    let there = |c| shop_library(c, platform).is_some_and(|name| dir.join(name).is_file());
    if there(Channel::Steam) {
        "Please let Steam repair them: right click on the game, Properties, Installed Files, \"Verify integrity of game files\". \
         If this message comes back, delete the file that is named here."
    } else if there(Channel::Epic) {
        "Please let the Epic Games Launcher verify the game: you find it in the menu of the game in your library. \
         If this message comes back, delete the file that is named here."
    } else {
        REINSTALL
    }
}

/// What the child needs.
struct Plan {
    kind: Kind,
    library: PathBuf,
    /// Where the library may write.
    files: PathBuf,
    /// While this lives nobody can change the library (Windows).
    _held: File,
    game: String,
    version: String,
    achievements: Vec<String>,
}

impl Plan {
    /// The process that loads the library checks it. An error is no reason to stop the game: it goes on without a shop.
    fn of(record: &Record, dir: &Path, args: &[OsString], data: Option<&Path>) -> Result<Self, Fault> {
        let files = |e: String| (Problem::Files, e);
        let (Some(list), Some((kind, _))) = (&record.shop, Kind::of(record, args)) else {
            return Err(files("there is none in this build".into()));
        };
        let library = dir.join(&list.files[0].path);
        let held = library::hold(&library).map_err(|e| files(format!("{}: {e}", list.files[0].path)))?;
        list.verify(dir).map_err(|e| files(e.to_string()))?;
        let g = &record.game;
        let achievements = g.achievements.clone();
        let files = own_folder(data).map_err(|e| (Problem::Library, format!("no folder for its files: {e}")))?;
        Ok(Self { kind, library, files, _held: held, game: g.id.clone(), version: g.version.to_string(), achievements })
    }

    fn name(&self) -> &'static str {
        match self.kind {
            Kind::Steam { .. } => "steam",
            Kind::Epic { .. } => "epic",
        }
    }
}

/// A library may write: a log, a cache, its notes about a crash. A name without a folder means the folder in which the
/// process stands, and a shop starts us in the package. So the child stands in a folder of its own beside the saves.
fn own_folder(data: Option<&Path>) -> std::io::Result<PathBuf> {
    let dir = data.ok_or(std::io::ErrorKind::NotFound)?.join("Shop");
    let mut d = std::fs::DirBuilder::new();
    d.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut d, 0o700);
    d.create(&dir)?;
    std::env::set_current_dir(&dir)?;
    // Otherwise Windows looks there for libraries, too.
    #[cfg(windows)]
    // SAFETY: a plain call with an empty text.
    unsafe {
        windows_sys::Win32::System::LibraryLoader::SetDllDirectoryW(&0)
    };
    Ok(dir)
}

/// What the thread of the library reads. It looks here at every tick; nobody waits for it.
#[derive(Default)]
struct Desk {
    questions: Mutex<Vec<Ask>>,
    /// Only the last one counts, however many there were.
    room: Mutex<Option<Option<String>>>,
    end: AtomicBool,
}

enum In {
    /// From the library's thread.
    Ready { language: Option<&'static str>, closed: Option<(Code, Problem)> },
    Said(Say),
    /// From the browser.
    Asked(Ask),
    Gone,
}

/// The functions that a shop's library must have, for the tool that builds the game: of each group one is enough.
pub fn needs(channel: Channel) -> &'static [&'static [&'static CStr]] {
    match channel {
        Channel::Steam => steam::NEEDS,
        Channel::Epic => epic::NEEDS,
        Channel::Direct => &[],
    }
}

/// The whole life of the child: from its start until the browser has ended or the launcher is gone. Gives its exit code.
pub fn hold(link: Link, record: &Record, dir: &Path, args: &[OsString], log: Log) -> i32 {
    quiet_crashes();
    let plan = Plan::of(record, dir, args, log.folder());
    let (name, achievements) = plan.as_ref().map_or(("none", vec![]), |p| (p.name(), p.achievements.clone()));
    let desk = Arc::new(Desk::default());
    let (to_talk, from_all) = sync_channel(64);
    let (end, ended) = sync_channel(1);
    let reader = (link.clone(), to_talk.clone());
    thread::spawn(move || read(&reader.0, &reader.1));
    let alone = to_talk.clone();
    thread::spawn(move || {
        while child::launcher_is_there() {
            thread::sleep(LOOK);
        }
        let _ = alone.send(In::Gone);
    });
    let d = desk.clone();
    thread::spawn(move || {
        serve(plan, &d, &to_talk, log);
        let _ = end.send(());
    });
    beside_the_main_loop(move || {
        talk(name, &achievements, &link, &from_all, &desk);
        // The library may say goodbye. If it does not come back, the process ends without it.
        desk.end.store(true, Ordering::Relaxed);
        if ended.recv_timeout(GOODBYE) == Err(RecvTimeoutError::Timeout) { HUNG } else { DONE }
    })
}

/// Epic's library on macOS gets the answers of its servers through the run loop of the main thread: without one no
/// login ever ends (SDK 1.20.1, 24 December 2026). So this thread does nothing else, and the process ends from the
/// other one, also if the library stops the loop.
#[cfg(target_os = "macos")]
fn beside_the_main_loop(work: impl FnOnce() -> i32 + Send + 'static) -> i32 {
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFRunLoopDefaultMode: *const std::ffi::c_void;
        fn CFRunLoopRunInMode(mode: *const std::ffi::c_void, seconds: f64, after_one: u8) -> i32;
    }
    thread::spawn(move || crate::system::end(work()));
    loop {
        // SAFETY: a plain call, on the main thread. It comes back at once if there is nothing to wait for.
        unsafe { CFRunLoopRunInMode(kCFRunLoopDefaultMode, 3600.0, 0) };
        thread::sleep(TICK);
    }
}
#[cfg(not(target_os = "macos"))]
fn beside_the_main_loop(work: impl FnOnce() -> i32) -> i32 {
    work()
}

/// Cuts the browser's words into lines. Whoever sends anything else than our few kinds is not our browser.
fn read(link: &Link, to: &SyncSender<In>) {
    let (mut line, mut buf) = (vec![], [0; 4 << 10]);
    'all: while let Ok(n @ 1..) = link.read(&mut buf) {
        for b in &buf[..n] {
            if *b != b'\n' {
                line.push(*b);
                if line.len() >= MAX_LINE {
                    break 'all;
                }
                continue;
            }
            let Some(ask) = Ask::parse(&line) else { break 'all };
            if to.send(In::Asked(ask)).is_err() {
                return;
            }
            line.clear();
        }
    }
    let _ = to.send(In::Gone);
}

/// The thread of the library.
fn serve(plan: Result<Plan, Fault>, desk: &Desk, to: &SyncSender<In>, mut log: Log) {
    let none = |(why, e): Fault, mut log: Log| {
        log.write(&format!("why=no shop in this start: {e}"));
        let _ = to.send(In::Ready { language: None, closed: Some((Code::None, why)) });
        while !desk.end.load(Ordering::Relaxed) {
            thread::sleep(TICK);
        }
        log.write_kept();
    };
    let plan = match plan {
        Ok(p) => p,
        Err(e) => return none(e, log),
    };
    // One library at a time for the saves of a game. If there is one already, this start is only a message to the game
    // that runs: the browser wakes it up and ends, and so do we. Or that one is just ending: then it is our turn soon.
    let first_room = if let Kind::Steam { room, .. } = &plan.kind { room.clone() } else { None };
    let post = Post(plan.files.join("ignis-room"));
    let Some(_turn) = turn(&plan.files, || post.put(first_room.as_deref()), desk) else { return };
    post.take();
    let library = match Library::open(&plan.library) {
        Ok(l) => l,
        Err(e) => return none((Problem::Library, e), log),
    };
    let started: Result<Box<dyn Shop>, Fault> = match &plan.kind {
        Kind::Steam { .. } => steam::Steam::start(&library).map(|s| Box::new(s) as _),
        Kind::Epic { ids, start } => {
            epic::Epic::start(&library, &plan.game, &plan.version, &plan.files, ids, start).map(|s| Box::new(s) as _)
        }
    };
    let mut shop = match started {
        Ok(s) => s,
        Err((why, e)) => {
            log.write(&format!("why=the shop cannot be reached: {e}"));
            let language = match &plan.kind {
                Kind::Epic { start, .. } => start.language,
                Kind::Steam { .. } => None,
            };
            let _ = to.send(In::Ready { language, closed: Some((Code::Offline, why)) });
            // The player may open the shop's program now and accept an invitation there.
            let mut join = first_room;
            while !desk.end.load(Ordering::Relaxed) {
                if let Some(room) = post.take().or(join.take()) {
                    let _ = to.try_send(In::Said(Say::Join(room)));
                }
                thread::sleep(LOOK);
            }
            // At a game's first start the browser makes the folder for the line in the log, and that takes a moment.
            return log.write_kept();
        }
    };
    let _ = to.send(In::Ready { language: shop.language(), closed: None });

    // A library that never stops calling must not fill our memory: only the last room and the last state of a tick
    // go on, and what finds no place is lost.
    let mut join = first_room;
    let mut overlay = (false, false);
    let mut look = Instant::now();
    let say = |s: Say, join: &mut Option<String>, now: &mut bool| match s {
        Say::Join(room) => *join = Some(room),
        Say::Overlay(open) => *now = open,
        other => drop(to.try_send(In::Said(other))),
    };
    shop.begin(&mut |s| say(s, &mut join, &mut overlay.1));
    while !desk.end.load(Ordering::Relaxed) {
        let mut hear = |s| say(s, &mut join, &mut overlay.1);
        if let Some(room) = desk.room.lock().expect("no panic").take() {
            shop.room(room.as_deref());
        }
        let questions = std::mem::take(&mut *desk.questions.lock().expect("no panic"));
        for q in questions {
            match q {
                Ask::Ticket(id) => shop.ticket(id, &mut hear),
                Ask::Unlock(id, name) => shop.unlock(id, &name, &mut hear),
                Ask::Room(_) => {}
            }
        }
        shop.tick(&mut hear);
        if overlay.0 != overlay.1 {
            overlay.0 = overlay.1;
            let _ = to.try_send(In::Said(Say::Overlay(overlay.1)));
        }
        if look.elapsed() > LOOK {
            look = Instant::now();
            join = post.take().or(join);
        }
        if let Some(room) = join.take() {
            let _ = to.try_send(In::Said(Say::Join(room)));
        }
        thread::sleep(TICK);
    }
    shop.end();
}

/// Waits until no other process of this game holds a library, and calls `busy` once if one does. The turn lasts as long
/// as the result. `None`: the game has ended.
fn turn(files: &Path, busy: impl FnOnce(), desk: &Desk) -> Option<Option<File>> {
    let mut busy = Some(busy);
    let Ok(file) = File::options().create(true).truncate(false).write(true).open(files.join("ignis-lock")) else {
        return Some(None);
    };
    while let Err(std::fs::TryLockError::WouldBlock) = file.try_lock() {
        if let Some(busy) = busy.take() {
            busy();
        }
        if desk.end.load(Ordering::Relaxed) {
            return None;
        }
        thread::sleep(TICK);
    }
    Some(Some(file))
}

/// Where a second start of the game leaves the room of its invitation for the one that runs. Only the last one counts.
struct Post(PathBuf);

impl Post {
    fn put(&self, room: Option<&str>) {
        let Some(room) = room else { return };
        // Never half of it: the name comes when the text is there.
        let new = self.0.with_extension("new");
        let _ = std::fs::write(&new, room).and_then(|()| std::fs::rename(&new, &self.0));
    }
    fn take(&self) -> Option<String> {
        let mut text = String::new();
        File::open(&self.0).ok()?.take(65).read_to_string(&mut text).ok()?;
        std::fs::remove_file(&self.0).ok()?;
        words::is_room(&text).then_some(text)
    }
}

/// A crash of the shop's library ends this process. The game goes on, so no window of the system should say otherwise.
/// The launcher writes the line about it.
fn quiet_crashes() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Diagnostics::Debug::{
            SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SetErrorMode,
        };
        // SAFETY: a plain call.
        unsafe { SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX) };
    }
    #[cfg(unix)]
    {
        extern "C" fn end(signal: i32) {
            // SAFETY: allowed in a signal handler.
            unsafe { libc::_exit(128 + signal) }
        }
        for s in [libc::SIGSEGV, libc::SIGBUS, libc::SIGABRT, libc::SIGILL, libc::SIGFPE, libc::SIGTRAP] {
            // SAFETY: the handler does nothing but end the process.
            unsafe { libc::signal(s, end as extern "C" fn(i32) as libc::sighandler_t) };
        }
    }
}

struct Question {
    id: u32,
    ticket: bool,
    until: Instant,
}

impl Question {
    fn fail(&self, code: Code) -> Say {
        if self.ticket { Say::Ticket(self.id, Err(code)) } else { Say::Unlock(self.id, Err(code)) }
    }
}

/// Speaks with the browser. Every question gets one answer in [`ANSWER`], whatever the library does.
fn talk(name: &'static str, achievements: &[String], link: &Link, from: &Receiver<In>, desk: &Desk) {
    let greet_until = Instant::now() + GREETING;
    let mut greeted = false;
    let mut early = vec![];
    let mut open: Vec<Question> = vec![];
    // The answer to every question, when there is nobody to ask.
    let mut closed = None;
    // What the game knows, and what it should know.
    let (mut told, mut problem) = (None, None);
    loop {
        let next = open.iter().map(|q| q.until).chain((!greeted).then_some(greet_until)).min();
        let left = next.map_or(Duration::from_secs(3600), |t| t.saturating_duration_since(Instant::now()));
        let mut out = vec![];
        match from.recv_timeout(left) {
            Err(RecvTimeoutError::Disconnected) | Ok(In::Gone) => return,
            Err(RecvTimeoutError::Timeout) => {}
            Ok(In::Ready { language, closed: why }) => {
                closed = why.map(|w| w.0);
                problem = why.map(|w| w.1);
                if let Some(code) = closed {
                    out.extend(open.drain(..).map(|q| q.fail(code)));
                }
                if !greeted {
                    greeted = true;
                    out.append(&mut early);
                    told = problem;
                    out.insert(0, Say::Shop(if closed == Some(Code::None) { "none" } else { name }, language, problem));
                }
            }
            Ok(In::Said(say)) => {
                let answered = match say {
                    Say::Ticket(id, _) => open.iter().position(|q| q.ticket && q.id == id),
                    Say::Unlock(id, _) => open.iter().position(|q| !q.ticket && q.id == id),
                    _ => None,
                };
                match (&say, answered) {
                    (Say::Ticket(..) | Say::Unlock(..), Some(at)) => {
                        open.remove(at);
                        // The library itself may say that the shop does not answer: no network, no login yet.
                        let offline = matches!(&say, Say::Ticket(_, Err(Code::Offline)) | Say::Unlock(_, Err(Code::Offline)));
                        problem = offline.then_some(Problem::NoAnswer);
                        out.push(say);
                    }
                    // Too late, or never asked.
                    (Say::Ticket(..) | Say::Unlock(..), None) => {}
                    _ => out.push(say),
                }
            }
            Ok(In::Asked(Ask::Room(room))) => *desk.room.lock().expect("no panic") = Some(room),
            Ok(In::Asked(ask)) => {
                let (id, ticket) = match ask {
                    Ask::Ticket(id) => (id, true),
                    Ask::Unlock(id, _) => (id, false),
                    Ask::Room(_) => unreachable!("handled above"),
                };
                let q = Question { id, ticket, until: Instant::now() + ANSWER };
                let unknown = matches!(&ask, Ask::Unlock(_, name) if !achievements.contains(name));
                if let Some(code) = closed {
                    out.push(q.fail(code));
                } else if unknown {
                    out.push(q.fail(Code::Refused));
                } else if open.len() >= OPEN {
                    out.push(q.fail(Code::Busy));
                } else {
                    open.push(q);
                    desk.questions.lock().expect("no panic").push(ask);
                }
            }
        }
        let now = Instant::now();
        if !greeted && now >= greet_until {
            greeted = true;
            out.append(&mut early);
            (told, problem) = (Some(Problem::NoAnswer), Some(Problem::NoAnswer));
            out.insert(0, Say::Shop(name, None, problem));
        }
        open.retain(|q| {
            let late = now >= q.until;
            if late {
                out.push(q.fail(Code::Offline));
                problem = Some(Problem::NoAnswer);
            }
            !late
        });
        if !greeted {
            early.append(&mut out);
            continue;
        }
        // Before the answer: whoever has it may ask at once.
        if told != problem {
            told = problem;
            let greeting = matches!(out.first(), Some(Say::Shop(..))) as usize;
            out.insert(greeting, Say::Problem(problem));
        }
        for say in out {
            if link.write_all(say.line().as_bytes()).is_err() {
                return;
            }
        }
    }
}
