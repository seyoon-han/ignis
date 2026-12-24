//! The process that holds the shop's library: this program once more. The launcher starts it once, right after the
//! browser, and gives it its end of the browser's pipe. If the library crashes, only this process ends: the launcher
//! goes on, and with it the entry in the shop. Nobody starts it a second time.
//!
//! It gets that one pipe and no other handle of the launcher, and hands it to nobody. It ends when the pipe closes, and
//! when the launcher is gone: on Windows by a job object, elsewhere by a look at its parent.

use super::link::{Link, Pipe};
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

/// Tells the child what it is. The value is the launcher's process id.
const CHILD: &str = "IGNIS_SHOP_OF";

/// How the child ends by itself. Every other code is the library's work.
pub const DONE: i32 = 42;
/// The library did not come back from its goodbye.
pub const HUNG: i32 = 43;

/// How often the launcher looks at the child, and the child at the launcher.
pub(super) const LOOK: Duration = Duration::from_millis(250);
/// How long the child may live after the browser. It needs 2 s itself if the library hangs.
const LAST: Duration = Duration::from_secs(3);

/// If this process is the child, its connection to the browser. Whoever sets the variable by hand gets an ordinary
/// start, unless standard input is a pipe: then a program of the same user talks to the shop's library here, which it
/// could load itself as well. The variable goes away here, so nothing that the library starts can take itself for the child.
///
/// # Safety
/// No other thread may run yet.
pub unsafe fn take() -> Option<Link> {
    let of = std::env::var_os(CHILD)?;
    // SAFETY: the promise above.
    unsafe { std::env::remove_var(CHILD) };
    let launcher = of.to_str()?.parse().ok()?;
    let link = imp::given()?.into();
    LAUNCHER.store(launcher, Ordering::Relaxed);
    Some(link)
}

/// Only in the child. The launcher says it itself: it can be gone before the child asks for its parent.
static LAUNCHER: AtomicU32 = AtomicU32::new(0);

/// Is the launcher that started this process still there?
pub(super) fn launcher_is_there() -> bool {
    imp::parent().is_none_or(|p| p == LAUNCHER.load(Ordering::Relaxed))
}

/// The child, as the launcher sees it.
pub struct Child {
    ending: Sender<()>,
    watch: JoinHandle<()>,
}

impl Child {
    /// # Safety
    /// No other thread may run yet.
    pub unsafe fn start(pipe: Pipe, vars: Vec<(&'static str, String)>, mut log: Log) -> Self {
        let vars = vars.into_iter().chain([(CHILD, std::process::id().to_string())]).collect();
        // SAFETY: the promise above.
        let it = unsafe { imp::spawn(pipe, vars) };
        let (ending, end) = channel();
        let watch = thread::spawn(move || {
            match it {
                Ok(it) => watch(it, &end, &mut log),
                Err(e) => log.write(&format!("why=its process does not start: {e}")),
            }
            let _ = end.recv();
            log.write_kept();
        });
        Self { ending, watch }
    }

    /// The game has ended. Comes back in [`LAST`] at most, and then there is no child any more.
    pub fn end(self) {
        drop(self.ending);
        let _ = self.watch.join();
    }
}

fn watch(mut it: imp::Running, end: &Receiver<()>, log: &mut Log) {
    let mut until = None;
    loop {
        // Before the end of the game it looks now and then, afterwards all the time.
        let ending = until.is_some();
        if ending {
            thread::sleep(Duration::from_millis(20));
        } else if end.recv_timeout(LOOK) != Err(RecvTimeoutError::Timeout) {
            until = Some(Instant::now() + LAST);
        }
        match it.ended() {
            Some(DONE) => return,
            Some(HUNG) => return log.write("why=the library hung at the end of the game"),
            Some(code) => return log.write(&said(code, ending)),
            None if until.is_some_and(|t| Instant::now() >= t) => {
                it.kill();
                return log.write("why=its process hung at the end of the game and was ended");
            }
            None => {}
        }
    }
}

/// `code`: Windows' own code, or 128 and the number of the signal.
fn said(code: i32, at_the_end: bool) -> String {
    let what = match code as u32 {
        0xC000_0005 => "access violation",
        0xC000_00FD => "stack overflow",
        0xC000_0374 => "damaged memory",
        0xC000_0409 => "it ended itself in an emergency",
        0x8000_0003 => "breakpoint",
        #[cfg(unix)]
        129..=192 => match code - 128 {
            libc::SIGSEGV | libc::SIGBUS => "access violation",
            libc::SIGABRT => "it ended itself in an emergency",
            libc::SIGKILL => "somebody ended it",
            _ => "crash",
        },
        _ => "the library ended the process",
    };
    let when = if at_the_end { "at the end of the game" } else { "the game went on without the shop" };
    format!("exit=0x{:08x} why={what}, {when}", code as u32)
}

/// The file in the folder of the game's saves where the runtime writes its own crashes, one line each (patch 0005).
/// What stands here is never a word of the start or of the shop's answers.
#[derive(Debug, Clone)]
pub struct Log {
    folder: Option<PathBuf>,
    about: String,
    kept: Vec<String>,
}

/// As large as the runtime lets it get. Then it begins anew, there and here.
const LARGEST: u64 = 64 << 10;

impl Log {
    pub fn new(folder: Option<PathBuf>, version: &str, library: &Path) -> Self {
        let library = library.file_name().unwrap_or_default().to_string_lossy();
        Self { folder, about: format!("version={version} process=shop library={library}"), kept: vec![] }
    }

    pub fn write(&mut self, what: &str) {
        let what: String = what.chars().map(|c| if c.is_ascii_graphic() || c == ' ' { c } else { '?' }).take(240).collect();
        self.kept.push(format!("{} {} {what}\n", utc(SystemTime::now()), self.about));
        self.write_kept();
    }

    /// The folder of the game's saves. It may not be there yet.
    pub(super) fn folder(&self) -> Option<&Path> {
        self.folder.as_deref()
    }

    /// At the first start of a game the browser makes the folder, or the child for the library. The launcher never does.
    pub fn write_kept(&mut self) {
        let Some(folder) = self.folder.as_ref().filter(|f| f.is_dir() && !self.kept.is_empty()) else { return };
        let mut o = File::options();
        o.append(true).create(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
        let file = folder.join("ignis-crashes.txt");
        if std::fs::metadata(&file).is_ok_and(|m| m.len() >= LARGEST) {
            let _ = std::fs::remove_file(&file);
        }
        let Ok(mut file) = o.open(file) else { return };
        let _ = file.write_all(self.kept.concat().as_bytes());
        self.kept.clear();
    }
}

fn utc(t: SystemTime) -> String {
    let s = t.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    // Days to a date: years that begin in March, in groups of 400 years.
    let (z, s) = (s / 86400 + 719_468, s % 86400);
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let m = (5 * doy + 2) / 153;
    let (day, month) = (doy - (153 * m + 2) / 5 + 1, if m < 10 { m + 3 } else { m - 9 });
    let year = yoe + era * 400 + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z", s / 3600, s / 60 % 60, s % 60)
}

#[cfg(unix)]
mod imp {
    use super::*;
    use std::os::fd::{BorrowedFd, FromRawFd, IntoRawFd, OwnedFd};
    use std::os::unix::process::ExitStatusExt;
    use std::process::{Command, Stdio};

    pub fn parent() -> Option<u32> {
        Some(std::os::unix::process::parent_id())
    }

    pub fn given() -> Option<Pipe> {
        let mut st = std::mem::MaybeUninit::<libc::stat>::uninit();
        // SAFETY: a plain call that fills `st` when it gives 0.
        let socket = unsafe { libc::fstat(0, st.as_mut_ptr()) == 0 && st.assume_init().st_mode & libc::S_IFMT == libc::S_IFSOCK };
        // What a library starts inherits standard input. So the pipe gets a number that nobody inherits, and in its place
        // there is nothing to read. A panic here is a child that ends at once: the game goes on without its shop.
        socket.then(|| {
            // SAFETY: standard input is open, and nothing else in this program uses it.
            unsafe {
                let pipe = BorrowedFd::borrow_raw(0).try_clone_to_owned().expect("a free number");
                let nothing = File::options().read(true).write(true).open("/dev/null").expect("/dev/null").into_raw_fd();
                assert_eq!(libc::dup2(nothing, 0), 0);
                drop(OwnedFd::from_raw_fd(nothing));
                pipe
            }
        })
    }

    pub struct Running(std::process::Child);

    pub unsafe fn spawn(pipe: Pipe, vars: Vec<(&'static str, String)>) -> io::Result<Running> {
        // What the launcher itself was given, and did not ask for, ends with the launcher.
        for f in std::fs::read_dir("/dev/fd")?.flatten() {
            if let Some(fd @ 3..) = f.file_name().to_str().and_then(|n| n.parse().ok()) {
                // SAFETY: a plain call; a number that is closed by now does no harm.
                unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) };
            }
        }
        let mut c = Command::new(std::env::current_exe()?);
        c.args(std::env::args_os().skip(1)).envs(vars).stdin(pipe).stdout(Stdio::null()).stderr(Stdio::null());
        c.spawn().map(Running)
    }

    impl Running {
        pub fn ended(&mut self) -> Option<i32> {
            let s = self.0.try_wait().ok()??;
            s.code().or(s.signal().map(|n| 128 + n))
        }
        pub fn kill(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::mem::{size_of, zeroed};
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::{HANDLE, HANDLE_FLAG_INHERIT, SetHandleInformation, WAIT_OBJECT_0};
    use windows_sys::Win32::Storage::FileSystem::{FILE_TYPE_PIPE, GetFileType};
    use windows_sys::Win32::System::Console::{GetStdHandle, STD_INPUT_HANDLE, SetStdHandle};
    use windows_sys::Win32::System::Environment::GetCommandLineW;
    use windows_sys::Win32::System::JobObjects::{
        CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation, SetInformationJobObject,
    };
    use windows_sys::Win32::System::Threading::{
        CreateProcessW, DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT, GetExitCodeProcess,
        InitializeProcThreadAttributeList, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, PROC_THREAD_ATTRIBUTE_JOB_LIST,
        PROCESS_INFORMATION, STARTF_USESTDHANDLES, STARTUPINFOEXW, TerminateProcess, UpdateProcThreadAttribute,
        WaitForSingleObject,
    };

    /// The job object ends the child with the launcher, so the child does not look.
    pub fn parent() -> Option<u32> {
        None
    }

    pub fn given() -> Option<Pipe> {
        // SAFETY: plain calls. The handle is ours, and nothing else in this program uses it.
        unsafe {
            let h = GetStdHandle(STD_INPUT_HANDLE);
            (!h.is_null() && GetFileType(h) == FILE_TYPE_PIPE).then(|| {
                // What a library starts must not inherit it, nor be told of it.
                SetHandleInformation(h, HANDLE_FLAG_INHERIT, 0);
                SetStdHandle(STD_INPUT_HANDLE, null_mut());
                OwnedHandle::from_raw_handle(h)
            })
        }
    }

    pub struct Running {
        process: OwnedHandle,
        /// Closed with the launcher, however that ends, and then Windows ends the child.
        _job: OwnedHandle,
    }

    fn done(ok: i32) -> io::Result<()> {
        if ok == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
    }

    pub unsafe fn spawn(pipe: Pipe, vars: Vec<(&'static str, String)>) -> io::Result<Running> {
        for (name, value) in vars {
            // SAFETY: the promise of the caller. The browser was started before and has none of these.
            unsafe { std::env::set_var(name, value) };
        }
        let program: Vec<u16> = std::env::current_exe()?.as_os_str().encode_wide().chain([0]).collect();
        // SAFETY: every pointer leads to something that lives until the end of this function.
        unsafe {
            let job = CreateJobObjectW(null(), null());
            done(i32::from(!job.is_null()))?;
            let job = OwnedHandle::from_raw_handle(job);
            // Only for the child: what a library starts (the shop's own program, for example) goes on.
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK;
            let size = size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32;
            done(SetInformationJobObject(job.as_raw_handle(), JobObjectExtendedLimitInformation, (&raw const limits).cast(), size))?;

            let (handles, jobs): ([HANDLE; 1], [HANDLE; 1]) = ([pipe.as_raw_handle()], [job.as_raw_handle()]);
            done(SetHandleInformation(handles[0], HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT))?;
            let mut size = 0;
            InitializeProcThreadAttributeList(null_mut(), 2, 0, &mut size);
            let mut list = vec![0usize; size.div_ceil(size_of::<usize>())];
            let list = list.as_mut_ptr().cast();
            done(InitializeProcThreadAttributeList(list, 2, 0, &mut size))?;
            let mut start: STARTUPINFOEXW = zeroed();
            start.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
            start.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
            start.StartupInfo.hStdInput = handles[0];
            start.lpAttributeList = list;
            let mut line: Vec<u16> = (0..).map(|i| *GetCommandLineW().add(i)).take_while(|c| *c != 0).chain([0]).collect();
            let mut new: PROCESS_INFORMATION = zeroed();
            let started = [(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &handles), (PROC_THREAD_ATTRIBUTE_JOB_LIST, &jobs)]
                .into_iter()
                .try_for_each(|(what, of)| {
                    let (of, size) = (of.as_ptr().cast(), size_of::<[HANDLE; 1]>());
                    done(UpdateProcThreadAttribute(list, 0, what as usize, of, size, null_mut(), null()))
                })
                .and_then(|()| {
                    let (none, how) = (null(), EXTENDED_STARTUPINFO_PRESENT);
                    let info = (&raw const start.StartupInfo).cast();
                    done(CreateProcessW(program.as_ptr(), line.as_mut_ptr(), none, none, 1, how, null(), null(), info, &mut new))
                });
            DeleteProcThreadAttributeList(list);
            started?;
            drop(OwnedHandle::from_raw_handle(new.hThread));
            Ok(Running { process: OwnedHandle::from_raw_handle(new.hProcess), _job: job })
        }
    }

    impl Running {
        pub fn ended(&mut self) -> Option<i32> {
            let (h, mut code) = (self.process.as_raw_handle(), 0);
            // SAFETY: plain calls with a handle that is open.
            unsafe { WaitForSingleObject(h, 0) == WAIT_OBJECT_0 && GetExitCodeProcess(h, &mut code) != 0 }.then_some(code as i32)
        }
        pub fn kill(&mut self) {
            // SAFETY: as above.
            unsafe { TerminateProcess(self.process.as_raw_handle(), HUNG as u32) };
        }
    }
}
