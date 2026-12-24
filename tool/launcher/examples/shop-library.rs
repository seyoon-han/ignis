//! Stands in for the libraries of both shops, for the tests. The environment variable IGNIS_STANDIN says how it
//! behaves: a good library, or one that is late, refuses, hangs, crashes, never stops calling or gives nonsense.
//! The functions have the names and signatures of `src/shop/steam.rs` and `epic.rs`; nothing here is a shop's code.
#![allow(non_snake_case, clippy::missing_safety_doc)]

use std::collections::VecDeque;
use std::ffi::{CStr, c_char, c_void};
use std::io::Write;
use std::ptr::{null, null_mut};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::Duration;

type Ptr = *mut c_void;

fn how(name: &str) -> bool {
    std::env::var("IGNIS_STANDIN").is_ok_and(|v| v.split(',').any(|w| w == name))
}

/// Into the file IGNIS_STANDIN_LOG: the process that holds a shop's library has no output.
fn log(s: &str) {
    if let Some(file) = std::env::var_os("IGNIS_STANDIN_LOG") {
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(file).unwrap();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
        writeln!(file, "{now} {s}").unwrap();
    }
}

/// What the tests ask about the process that holds the library: its number, and the handles that it was given.
fn about() {
    if how("pid") {
        log(&format!("pid {}", std::process::id()));
    }
    if how("handles") {
        log(&format!("handles {}", handles().join(", ")));
    }
    #[cfg(windows)]
    if how("planted") {
        // Somebody else's library in the folder where this process stands, and another one beside its program (from
        // the test). Asked for by their names alone.
        std::fs::copy(r"C:\Windows\System32\winmm.dll", "planted.dll").unwrap();
        for name in [c"planted.dll", c"beside.dll"] {
            // SAFETY: a name that ends with 0.
            let h = unsafe { windows_sys::Win32::System::LibraryLoader::LoadLibraryA(name.as_ptr().cast()) };
            log(&format!("{} {}", name.to_str().unwrap(), if h.is_null() { "not loaded" } else { "LOADED" }));
        }
    }
    #[cfg(windows)]
    if how("client") || how("client-by-name") {
        use windows_sys::Win32::System::LibraryLoader::{
            GetProcAddress, LOAD_WITH_ALTERED_SEARCH_PATH, LoadLibraryA, LoadLibraryExA, SetDllDirectoryA,
        };
        let folder = std::env::current_exe().unwrap().with_file_name(r"home\Steam");
        let text = |p: std::path::PathBuf| std::ffi::CString::new(p.to_str().unwrap()).unwrap();
        // SAFETY: our own library shop-client.rs, called as it is written there.
        unsafe {
            let h = if how("client") {
                LoadLibraryExA(text(folder.join("shop_client.dll")).as_ptr().cast(), null_mut(), LOAD_WITH_ALTERED_SEARCH_PATH)
            } else {
                SetDllDirectoryA(text(folder).as_ptr().cast());
                LoadLibraryA(c"shop_client.dll".as_ptr().cast())
            };
            if h.is_null() {
                log(&format!("client not loaded: {}", std::io::Error::last_os_error()));
            } else {
                let client: extern "C" fn() -> i32 = std::mem::transmute(GetProcAddress(h, c"client".as_ptr().cast()));
                log(&format!("client says {}", client()));
            }
        }
    }
    if how("program") {
        // It outlives the game, and inherits what can be inherited.
        let (name, args) = if cfg!(windows) { ("ping", ["-n", "9", "127.0.0.1"].as_slice()) } else { ("sleep", ["8"].as_slice()) };
        let mut c = std::process::Command::new(name);
        c.args(args).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        log(if c.spawn().is_ok() { "program started" } else { "NO PROGRAM" });
    }
    if how("files") {
        // A careless library: names without a folder.
        for name in ["library.log", "steam_appid.txt", "library.dmp"] {
            std::fs::write(name, "x").unwrap();
        }
    }
}

#[cfg(unix)]
fn handles() -> Vec<String> {
    let all: Vec<i32> = std::fs::read_dir("/dev/fd").unwrap().map(|f| f.unwrap().file_name().to_str().unwrap().parse().unwrap()).collect();
    let kind = |fd| {
        let mut st = std::mem::MaybeUninit::<libc::stat>::zeroed();
        // SAFETY: a plain call that fills `st`.
        match unsafe { libc::fstat(fd, st.as_mut_ptr()) } {
            0 => match unsafe { st.assume_init() }.st_mode & libc::S_IFMT {
                libc::S_IFSOCK => "pipe",
                libc::S_IFCHR => "null",
                libc::S_IFDIR => "folder",
                libc::S_IFREG => "file",
                _ => "other",
            },
            _ => "closed",
        }
    };
    all.into_iter().map(|fd| format!("{fd} {}", kind(fd))).filter(|t| !t.ends_with("closed")).collect()
}

/// Windows gives a new process many handles of its own, so files are told by their names.
#[cfg(windows)]
fn handles() -> Vec<String> {
    use windows_sys::Win32::Storage::FileSystem::{FILE_TYPE_DISK, FILE_TYPE_PIPE, GetFileType, GetFinalPathNameByHandleW};
    use windows_sys::Win32::System::Threading::GetProcessId;
    let mut all = vec![];
    for h in (4..0x2000usize).step_by(4) {
        let h = h as *mut c_void;
        // SAFETY: plain calls; a number that is no handle gives an error.
        unsafe {
            match GetFileType(h) {
                FILE_TYPE_PIPE => all.push("pipe".to_string()),
                FILE_TYPE_DISK => {
                    let mut name = [0u16; 600];
                    let n = GetFinalPathNameByHandleW(h, name.as_mut_ptr(), 600, 0) as usize;
                    all.push(format!("file {}", String::from_utf16_lossy(&name[..n.min(600)]).rsplit('\\').next().unwrap()));
                }
                _ if GetProcessId(h) != 0 => all.push(format!("process {}", GetProcessId(h))),
                _ => {}
            }
        }
    }
    all
}

fn hang() -> ! {
    loop {
        std::thread::sleep(Duration::from_secs(1));
    }
}

fn crash() {
    log("crash");
    // SAFETY: none. That is the point.
    unsafe { std::ptr::write_volatile(8 as *mut u32, 1) };
}

unsafe fn str<'a>(p: *const c_char) -> &'a str {
    if p.is_null() { "null" } else { unsafe { CStr::from_ptr(p) }.to_str().unwrap() }
}

static CALLS: AtomicU32 = AtomicU32::new(0);

/// Every function runs on the thread that started the library.
fn same_thread() {
    static FIRST: Mutex<Option<std::thread::ThreadId>> = Mutex::new(None);
    let me = std::thread::current().id();
    if *FIRST.lock().unwrap().get_or_insert(me) != me {
        log("ANOTHER THREAD");
    }
}

// ---------- Steam ----------

static MESSAGES: Mutex<VecDeque<(i32, Vec<u8>)>> = Mutex::new(VecDeque::new());
static CURRENT: Mutex<Vec<u8>> = Mutex::new(vec![]);
const IT: Ptr = 0x10 as Ptr;

fn message(kind: i32, data: Vec<u8>) {
    MESSAGES.lock().unwrap().push_back((kind, data));
}

fn overlay(open: u8) {
    message(331, [&[open, 1, 0, 0][..], &480u32.to_ne_bytes(), &0u32.to_ne_bytes()].concat());
}

fn join(line: &[u8]) {
    let mut data = vec![7; 8];
    data.extend(line);
    data.resize(264, if how("absurd") { b'z' } else { 0 });
    message(337, data);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_InitFlat(why: *mut [c_char; 1024]) -> i32 {
    same_thread();
    about();
    if how("late") {
        std::thread::sleep(Duration::from_secs(4));
    }
    if how("hang-at-start") {
        hang();
    }
    if how("crash-at-start") {
        crash();
    }
    if how("exit-at-start") {
        std::process::exit(3);
    }
    if how("refuse") {
        for (i, b) in c"no client".to_bytes_with_nul().iter().enumerate() {
            unsafe { (*why)[i] = *b as c_char };
        }
        return 2;
    }
    log(&format!("app {}", std::env::var("SteamAppId").unwrap_or_default()));
    0
}

#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_Shutdown() {
    same_thread();
    log("goodbye");
    if how("hang-at-end") {
        hang();
    }
    if how("crash-at-end") {
        crash();
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_GetHSteamPipe() -> i32 {
    5
}
#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_ManualDispatch_Init() {}
#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_ManualDispatch_RunFrame(pipe: i32) {
    same_thread();
    assert_eq!(pipe, 5);
}

#[repr(C)]
pub struct Message {
    user: i32,
    kind: i32,
    data: *const u8,
    size: i32,
}

#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_ManualDispatch_GetNextCallback(_: i32, m: *mut Message) -> u8 {
    if how("endless") {
        let n = CALLS.fetch_add(1, Relaxed);
        overlay((n % 2) as u8);
        join(format!("+ignis_room R{n}").as_bytes());
    }
    let Some((kind, data)) = MESSAGES.lock().unwrap().pop_front() else { return 0 };
    let mut current = CURRENT.lock().unwrap();
    *current = data;
    let size = if how("absurd") && kind == 331 { i32::MAX } else { current.len() as i32 };
    unsafe { *m = Message { user: 1, kind, data: current.as_ptr(), size } };
    // "true" of a C++ library need not be 1.
    if how("absurd") { 0xfe } else { 1 }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_ManualDispatch_FreeLastCallback(_: i32) {
    CURRENT.lock().unwrap().clear();
}
#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_SteamUser_v023() -> Ptr {
    IT
}
#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_SteamUserStats_v013() -> Ptr {
    IT
}
#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_SteamFriends_v017() -> Ptr {
    IT
}
#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_SteamApps_v008() -> Ptr {
    IT
}
#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_ISteamUser_BLoggedOn(_: Ptr) -> u8 {
    !how("offline") as u8
}

#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_ISteamUser_GetAuthTicketForWebApi(_: Ptr, purpose: *const c_char) -> u32 {
    same_thread();
    if how("hang") {
        hang();
    }
    if how("crash") {
        crash();
    }
    if how("silent") {
        return 9;
    }
    let handle = 100 + CALLS.fetch_add(1, Relaxed);
    let ticket = unsafe { str(purpose) }.as_bytes();
    let answer = |handle: u32, result: i32, size: i32, ticket: &[u8]| {
        let mut d = [handle.to_ne_bytes(), result.to_ne_bytes(), size.to_ne_bytes()].concat();
        d.extend(ticket);
        d.resize(12 + 2560, 0);
        d
    };
    if how("absurd") {
        let sizes = [i32::MAX, -1, 0, 2561];
        message(168, answer(handle, 1, sizes[handle as usize % 4], ticket));
        message(168, vec![1; 7]);
        message(168, vec![]);
    } else {
        // An answer to a question that nobody asked, then ours, then ours again.
        message(168, answer(1, 1, 3, b"xxx"));
        let result = if how("no-rights") { 15 } else { 1 };
        message(168, answer(handle, result, ticket.len() as i32, ticket));
        message(168, answer(handle, 1, 3, b"xxx"));
    }
    handle
}

#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_ISteamUser_CancelAuthTicket(_: Ptr, handle: u32) {
    log(&format!("cancel {handle}"));
}

#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_ISteamUserStats_SetAchievement(_: Ptr, name: *const c_char) -> u8 {
    let name = unsafe { str(name) };
    log(&format!("unlock {name}"));
    if name == "overlay" {
        overlay(1);
    }
    1
}
#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_ISteamUserStats_StoreStats(_: Ptr) -> u8 {
    log("store");
    1
}
#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_ISteamFriends_SetRichPresence(_: Ptr, k: *const c_char, v: *const c_char) -> u8 {
    let (k, v) = unsafe { (str(k), str(v)) };
    log(&format!("presence {k}={v}"));
    // A friend accepts at once. One other friend sends something else.
    if !v.is_empty() {
        join(b"+connect 203.0.113.5 --no-sandbox");
        join(v.as_bytes());
    }
    1
}
#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_ISteamApps_GetCurrentGameLanguage(_: Ptr) -> *const c_char {
    static LONG: [u8; 4096] = [b'k'; 4096];
    if how("absurd") { LONG.as_ptr().cast() } else { c"koreana".as_ptr() }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn SteamAPI_ISteamApps_GetLaunchCommandLine(_: Ptr, to: *mut c_char, size: i32) -> i32 {
    let line: Vec<u8> = match () {
        _ if how("absurd") => vec![b'x'; size as usize],
        _ if how("started-by-friend") => b"+ignis_room FROM-STEAM\0".to_vec(),
        _ => vec![0],
    };
    for (i, b) in line.iter().enumerate() {
        unsafe { *to.add(i) = *b as c_char };
    }
    line.len() as i32
}

// ---------- Epic ----------

type Answer = unsafe extern "C" fn(*const c_void);
type Later = Box<dyn FnOnce() + Send>;
static LATER: Mutex<VecDeque<Later>> = Mutex::new(VecDeque::new());

struct Sendable<T>(T);
// SAFETY: test code, one thread.
unsafe impl<T> Send for Sendable<T> {}

/// Calls back at the next tick with this structure.
fn answer<T: 'static>(f: Answer, data: T) {
    let data = Sendable((f, data));
    LATER.lock().unwrap().push_back(Box::new(move || {
        let data = data;
        let Sendable((f, data)) = data;
        unsafe { f((&raw const data).cast()) }
    }));
}

#[repr(C)]
struct LoggedIn {
    result: i32,
    ours: Ptr,
    account: Ptr,
    rest: [Ptr; 4],
}
#[repr(C)]
struct Done {
    result: i32,
    ours: Ptr,
    user: Ptr,
    unknown: Ptr,
}
#[repr(C)]
struct Accepted {
    ours: Ptr,
    from: Ptr,
    to: Ptr,
    id: *const c_char,
    payload: *const c_char,
}

static ACCEPTED: Mutex<Option<Answer>> = Mutex::new(None);
static CONNECTS: AtomicU32 = AtomicU32::new(0);
static KNOWN: AtomicU32 = AtomicU32::new(0);

fn accept(payload: &'static CStr) {
    if let Some(f) = *ACCEPTED.lock().unwrap() {
        let id = c"invite-1".as_ptr();
        answer(f, Accepted { ours: null_mut(), from: 7 as Ptr, to: 8 as Ptr, id, payload: payload.as_ptr() });
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn EOS_Initialize(o: *const (i32, [Ptr; 3], *const c_char, *const c_char)) -> i32 {
    same_thread();
    about();
    // A tuple has no fixed layout, so read by hand: version, three functions, name, version.
    let p = o.cast::<*const c_char>();
    let (version, name, number) = unsafe { (*o.cast::<i32>(), str(*p.add(4)), str(*p.add(5))) };
    log(&format!("start {version} {name} {number}"));
    if how("crash-at-start") {
        crash();
    }
    0
}
#[unsafe(no_mangle)]
unsafe extern "C" fn EOS_Shutdown() -> i32 {
    log("goodbye");
    if how("hang-at-end") {
        hang();
    }
    0
}
#[unsafe(no_mangle)]
unsafe extern "C" fn EOS_Platform_Create(o: *const *const c_char) -> Ptr {
    // On 64-bit systems: 0 version, 1 reserved, 2 product, 3 sandbox, 4 client, 5 secret, 6 server, 7 key, 8 country,
    // 9 locale, 10 deployment, 11 flags.
    let at = |i: usize| unsafe { str(*o.add(i)) };
    let flags = unsafe { *o.add(11).cast::<u64>() };
    let version = unsafe { *o.cast::<i32>() };
    log(&format!("platform {version} {} {} {} {} {} {flags}", at(2), at(3), at(4), at(5), at(10)));
    if how("files") {
        // 12: its folder for files.
        std::fs::write(std::path::Path::new(&at(12)).join("cache"), "x").unwrap();
    }
    if how("refuse") { null_mut() } else { IT }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn EOS_Platform_Release(_: Ptr) {
    if how("offline") || how("silent") {
        // Epic's own library needs that long when there is no network (seen with SDK 1.20.1).
        std::thread::sleep(Duration::from_secs(5));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn EOS_Platform_Tick(_: Ptr) {
    same_thread();
    if how("hang") {
        hang();
    }
    if how("endless") {
        for _ in 0..20_000 {
            accept(c"ROOM");
        }
    }
    if !main_thread_runs() {
        return;
    }
    let now = std::mem::take(&mut *LATER.lock().unwrap());
    if how("other-thread") {
        let _ = std::thread::spawn(move || now.into_iter().for_each(|f| f())).join();
        return;
    }
    now.into_iter().for_each(|f| f());
}
/// Epic's own library on macOS gets the answers of its servers through the main thread of the program (seen with
/// SDK 1.20.1). If nothing runs there, no login ever ends.
#[cfg(target_os = "macos")]
fn main_thread_runs() -> bool {
    use std::sync::atomic::{AtomicBool, Ordering};
    static ASKED: AtomicBool = AtomicBool::new(false);
    static RAN: AtomicBool = AtomicBool::new(false);
    extern "C" fn ran(_: Ptr) {
        RAN.store(true, Ordering::Relaxed);
    }
    unsafe extern "C" {
        static _dispatch_main_q: c_void;
        fn dispatch_async_f(queue: *const c_void, context: Ptr, f: extern "C" fn(Ptr));
    }
    if !ASKED.swap(true, Ordering::Relaxed) {
        // SAFETY: the queue of the main thread lives as long as the program.
        unsafe { dispatch_async_f(&raw const _dispatch_main_q, null_mut(), ran) };
        // Where the main thread runs this is over at once, and the order of the answers is the same on every system.
        for _ in 0..200 {
            if RAN.load(Ordering::Relaxed) {
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    RAN.load(Ordering::Relaxed)
}
#[cfg(not(target_os = "macos"))]
fn main_thread_runs() -> bool {
    true
}

#[unsafe(no_mangle)]
unsafe extern "C" fn EOS_Platform_GetAuthInterface(_: Ptr) -> Ptr {
    IT
}
#[unsafe(no_mangle)]
unsafe extern "C" fn EOS_Platform_GetConnectInterface(_: Ptr) -> Ptr {
    IT
}
#[unsafe(no_mangle)]
unsafe extern "C" fn EOS_Platform_GetAchievementsInterface(_: Ptr) -> Ptr {
    IT
}
#[unsafe(no_mangle)]
unsafe extern "C" fn EOS_Platform_GetCustomInvitesInterface(_: Ptr) -> Ptr {
    IT
}

#[repr(C)]
struct Credentials {
    version: i32,
    id: *const c_char,
    token: *const c_char,
    kind: i32,
}
#[repr(C)]
struct Login {
    version: i32,
    credentials: *const Credentials,
    scopes: i32,
}

#[unsafe(no_mangle)]
unsafe extern "C" fn EOS_Auth_Login(_: Ptr, o: *const Login, ours: Ptr, f: Answer) {
    let (o, c) = unsafe { (&*o, &*(*o).credentials) };
    log(&format!("login {} {} {} {} {}", o.version, c.version, unsafe { str(c.token) }, c.kind, o.scopes));
    let done = |result, account: usize| LoggedIn { result, ours, account: account as Ptr, rest: [null_mut(); 4] };
    if how("late") {
        // The question of the browser is there before this.
        std::thread::sleep(Duration::from_secs(3));
    }
    match () {
        _ if how("silent") => {}
        _ if how("no-code") => answer(f, done(1040, 0)),
        _ if how("offline") => answer(f, done(1, 0)),
        _ if how("absurd") => {
            unsafe { f(null()) };
            answer(f, done(0, 0));
        }
        _ => {
            answer(f, done(19, 0));
            answer(f, done(0, 0x100));
            answer(f, done(0, 0x200));
            answer(f, done(5, 0));
        }
    }
}

#[repr(C)]
pub struct IdToken {
    version: i32,
    account: Ptr,
    token: *const c_char,
}

#[unsafe(no_mangle)]
unsafe extern "C" fn EOS_Auth_CopyIdToken(_: Ptr, o: *const (i32, Ptr), out: *mut *const IdToken) -> i32 {
    let account = unsafe { *o.cast::<Ptr>().add(1) };
    // The first one is for the second login. The browser's own question comes later.
    let n = CALLS.fetch_add(1, Relaxed);
    if n > 0 && how("crash") {
        crash();
    }
    if n > 0 && how("no-token") {
        return 18;
    }
    let token = match n {
        1.. if how("long-token") => "j".repeat(100_000),
        1.. if how("fits") => "j".repeat(8 * 1024 - "ticket 1 ok \n".len()),
        1.. if how("two-lines") => "a.b.c\nunlock 1 ok".into(),
        1.. if how("empty") => String::new(),
        _ => format!("jwt.{:x}.{n}", account as usize),
    };
    let token = std::ffi::CString::new(token).unwrap().into_raw();
    unsafe { *out = Box::into_raw(Box::new(IdToken { version: 1, account, token })) };
    0
}
#[unsafe(no_mangle)]
unsafe extern "C" fn EOS_Auth_IdToken_Release(t: *mut IdToken) {
    let t = unsafe { Box::from_raw(t) };
    drop(unsafe { std::ffi::CString::from_raw(t.token.cast_mut()) });
}

#[unsafe(no_mangle)]
unsafe extern "C" fn EOS_Connect_Login(_: Ptr, o: *const Login, ours: Ptr, f: Answer) {
    // Its credentials: version, token, kind.
    let (o, c) = unsafe { (&*o, (*o).credentials.cast::<*const c_char>()) };
    let (version, token, kind) = unsafe { (*c.cast::<i32>(), str(*c.add(1)), *c.add(2).cast::<i32>()) };
    log(&format!("connect {} {version} {token} {kind}", o.version));
    if how("connect-fails-once") && CONNECTS.fetch_add(1, Relaxed) == 0 {
        // 1: no connection.
        return answer(f, Done { result: 1, ours, user: null_mut(), unknown: null_mut() });
    }
    let known = KNOWN.load(Relaxed) == 1 || how("known");
    answer(f, Done { result: if known { 0 } else { 3 }, ours, user: if known { 0x300 as Ptr } else { null_mut() }, unknown: 0x400 as Ptr });
}
#[unsafe(no_mangle)]
unsafe extern "C" fn EOS_Connect_CreateUser(_: Ptr, o: *const Ptr, ours: Ptr, f: Answer) {
    log(&format!("new user {:x}", unsafe { *o.add(1) } as usize));
    KNOWN.store(1, Relaxed);
    answer(f, Done { result: 0, ours, user: 0x300 as Ptr, unknown: null_mut() });
}

#[repr(C)]
pub struct Unlock {
    version: i32,
    user: Ptr,
    names: *const *const c_char,
    count: u32,
}

#[unsafe(no_mangle)]
unsafe extern "C" fn EOS_Achievements_UnlockAchievements(_: Ptr, o: *const Unlock, ours: Ptr, f: Answer) {
    let o = unsafe { &*o };
    let name = unsafe { str(*o.names) };
    log(&format!("unlock {} {:x} {name} {}", o.version, o.user as usize, o.count));
    let result = if how("no-rights") { 5 } else { 0 };
    answer(f, Done { result, ours, user: o.user, unknown: null_mut() });
    answer(f, Done { result: 0, ours: 0xffff_ffff_ffff as Ptr, user: null_mut(), unknown: null_mut() });
}
#[unsafe(no_mangle)]
unsafe extern "C" fn EOS_CustomInvites_SetCustomInvite(_: Ptr, o: *const *const c_char) -> i32 {
    let (user, payload) = unsafe { (*o.add(1) as usize, str(*o.add(2))) };
    log(&format!("invite {user:x} {payload:?}"));
    match payload {
        "ECHO" => accept(c"ECHO"),
        "EVIL" => {
            accept(c"a room\njoin X");
            accept(c"01234567890123456789012345678901234567890123456789012345678901234");
        }
        _ => {}
    }
    0
}
#[unsafe(no_mangle)]
unsafe extern "C" fn EOS_CustomInvites_AddNotifyCustomInviteAccepted(_: Ptr, o: *const i32, _: Ptr, f: Answer) -> u64 {
    assert_eq!(unsafe { *o }, 1);
    *ACCEPTED.lock().unwrap() = Some(f);
    1
}

#[repr(C)]
pub struct FinishInvite {
    version: i32,
    from: Ptr,
    to: Ptr,
    id: *const c_char,
    result: i32,
}
#[unsafe(no_mangle)]
unsafe extern "C" fn EOS_CustomInvites_FinalizeInvite(_: Ptr, o: *const FinishInvite) -> i32 {
    let o = unsafe { &*o };
    if !how("endless") {
        log(&format!("finished {} {:x} {:x} {} {}", o.version, o.from as usize, o.to as usize, unsafe { str(o.id) }, o.result));
    }
    0
}
