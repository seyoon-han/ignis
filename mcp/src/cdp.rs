//! The DevTools protocol over a pipe: start the browser, send commands, hand events on.
//! A pipe, not a port: no other program on the machine can reach the browser through it.

use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, PipeReader, PipeWriter, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{RecvTimeoutError, SyncSender, sync_channel};
use std::time::Duration;

pub type Res<T> = Result<T, String>;

/// The largest DevTools message that is read into memory; a parsed message takes several times its size.
pub const MAX_MESSAGE: usize = 32 << 20;

pub struct Cdp {
    out: Mutex<PipeWriter>,
    next: AtomicU64,
    waiting: Mutex<HashMap<u64, SyncSender<Res<Value>>>>,
    closed: AtomicBool,
    #[cfg(windows)]
    _job: std::os::windows::io::OwnedHandle,
}

impl Cdp {
    /// Starts the browser. The reader must be handed to `read` on its own thread.
    pub fn launch(browser: &Path, args: &[String]) -> Res<(Cdp, PipeReader, Child)> {
        if !browser.is_file() {
            return Err(format!("there is no browser at {}", browser.display()));
        }
        let fail = |e: std::io::Error| format!("the browser does not start: {e}");
        let (theirs_in, ours_out) = std::io::pipe().map_err(fail)?;
        let (ours_in, theirs_out) = std::io::pipe().map_err(fail)?;
        let mut cmd = Command::new(browser);
        cmd.arg("--remote-debugging-pipe").args(args);
        cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        hand_over(&mut cmd, &theirs_in, &theirs_out)?;
        #[cfg(windows)]
        tie_children();
        let child = cmd.spawn().map_err(fail)?;
        drop((theirs_in, theirs_out));
        let cdp = Cdp {
            out: Mutex::new(ours_out),
            next: AtomicU64::new(1),
            waiting: Mutex::default(),
            closed: AtomicBool::new(false),
            #[cfg(windows)]
            _job: job_with(std::os::windows::io::AsRawHandle::as_raw_handle(&child)).map_err(fail)?,
        };
        Ok((cdp, ours_in, child))
    }

    /// Reads until the browser closes the pipe. `on_event` gets (session, method, params) and must not wait for an answer.
    /// A web page chooses how large a message is (a console line of 100 MB, an accessibility tree of a million nodes) and which
    /// characters are in it. So a message over MAX_MESSAGE is never kept in memory (the call it answers gets a sentence instead),
    /// and a lone UTF-16 surrogate in a page's string, which Chrome writes as \udXXX and serde_json refuses, becomes U+FFFD.
    pub fn read(&self, from: PipeReader, mut on_event: impl FnMut(&str, &str, &mut Value)) {
        let mut from = BufReader::with_capacity(1 << 16, from);
        let mut buf = Vec::new();
        while let Ok(Some(size)) = next_message(&mut from, &mut buf, MAX_MESSAGE) {
            if size > MAX_MESSAGE {
                // Only the first bytes were kept: enough to tell whose answer it was.
                if let Some(id) = sniff_id(&buf) {
                    let why = format!("the browser's answer is {} MB, more than the {} MB this program reads: the page is too big for this call", size >> 20, MAX_MESSAGE >> 20);
                    if let Some(tx) = self.waiting.lock().unwrap().remove(&id) {
                        let _ = tx.try_send(Err(why));
                    }
                }
            } else if let Some(mut msg) = parse(&buf) {
                if let Some(id) = msg["id"].as_u64() {
                    let answer = match msg.get("error") {
                        Some(e) => Err(e["message"].as_str().unwrap_or("unknown DevTools error").to_string()),
                        None => Ok(msg["result"].take()),
                    };
                    if let Some(tx) = self.waiting.lock().unwrap().remove(&id) {
                        let _ = tx.try_send(answer);
                    }
                } else if let Some(method) = msg["method"].as_str().map(str::to_string) {
                    let session = msg["sessionId"].as_str().unwrap_or("").to_string();
                    on_event(&session, &method, &mut msg["params"]);
                }
            } else if let Some(id) = sniff_id(&buf) {
                // JSON that cannot be read (nested too deeply): the call must not wait for its ten seconds.
                if let Some(tx) = self.waiting.lock().unwrap().remove(&id) {
                    let _ = tx.try_send(Err("the browser's answer could not be read (the page's data is nested too deeply)".into()));
                }
            }
            buf.clear();
            buf.shrink_to(1 << 20); // one large answer must not stay in memory
        }
        self.closed.store(true, Ordering::SeqCst);
        self.waiting.lock().unwrap().clear();
    }

    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }

    fn write(&self, id: u64, session: &str, method: &str, params: Value) -> Res<()> {
        let mut msg = json!({"id": id, "method": method, "params": params});
        if !session.is_empty() {
            msg["sessionId"] = session.into();
        }
        let mut bytes = serde_json::to_vec(&msg).map_err(|e| e.to_string())?;
        bytes.push(0);
        self.out.lock().unwrap().write_all(&bytes).map_err(|_| "the browser is closed".to_string())
    }

    /// Sends without waiting; used from the event thread.
    pub fn send(&self, session: &str, method: &str, params: Value) {
        let _ = self.write(self.next.fetch_add(1, Ordering::Relaxed), session, method, params);
    }

    pub fn call(&self, session: &str, method: &str, params: Value) -> Res<Value> {
        self.call_for(session, method, params, Duration::from_secs(10))
    }

    pub fn call_for(&self, session: &str, method: &str, params: Value, limit: Duration) -> Res<Value> {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = sync_channel(1);
        self.waiting.lock().unwrap().insert(id, tx);
        // Checked after the insert: either the reader clears our entry, or we see that it is done.
        if self.is_closed() {
            self.waiting.lock().unwrap().remove(&id);
            return Err("the browser is closed".into());
        }
        self.write(id, session, method, params)?;
        match rx.recv_timeout(limit) {
            Ok(answer) => answer,
            Err(RecvTimeoutError::Timeout) => {
                self.waiting.lock().unwrap().remove(&id);
                Err(format!("no answer from the page in {} s ({method}); it may be busy", limit.as_secs()))
            }
            Err(RecvTimeoutError::Disconnected) => Err("the browser is closed".into()),
        }
    }
}

/// The browser reads commands from descriptor 3 and writes answers to 4.
#[cfg(unix)]
fn hand_over(cmd: &mut Command, input: &PipeReader, output: &PipeWriter) -> Res<()> {
    use std::os::{fd::AsRawFd, unix::process::CommandExt};
    let (r, w) = (input.as_raw_fd(), output.as_raw_fd());
    // SAFETY: only async-signal-safe calls between fork and exec. The pair is first moved above 10,
    // because one of the two may itself be descriptor 3 or 4.
    unsafe {
        cmd.pre_exec(move || {
            let (r2, w2) = (libc::fcntl(r, libc::F_DUPFD_CLOEXEC, 10), libc::fcntl(w, libc::F_DUPFD_CLOEXEC, 10));
            if r2 < 0 || w2 < 0 || libc::dup2(r2, 3) < 0 || libc::dup2(w2, 4) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    Ok(())
}

/// Puts this program itself in a job, once: every process it starts from then on is in it from its first moment and ends with this
/// program, however that ends. The browser's own job (`job_with`) alone is not enough: its first helper process can be there before
/// the browser is in that job. Where Windows refuses, the browser's own job is what is left.
#[cfg(windows)]
fn tie_children() {
    static JOB: std::sync::OnceLock<Option<std::os::windows::io::OwnedHandle>> = std::sync::OnceLock::new();
    JOB.get_or_init(|| job_with(-1isize as _).ok()); // -1 is this process
}

/// A new job with this process in it. Windows ends all processes of the job when its last handle closes: also when this program is killed.
#[cfg(windows)]
fn job_with(process: std::os::windows::io::RawHandle) -> std::io::Result<std::os::windows::io::OwnedHandle> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    type Handle = *mut std::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateJobObjectW(security: Handle, name: *const u16) -> Handle;
        fn SetInformationJobObject(job: Handle, class: i32, info: *const u64, size: u32) -> i32;
        fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
    }
    // JOBOBJECT_EXTENDED_LIMIT_INFORMATION, 144 bytes in 64-bit programs. LimitFlags is at byte 16;
    // 0x2000 is JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE.
    const { assert!(size_of::<usize>() == 8) };
    let mut limits = [0u64; 18];
    limits[2] = 0x2000;
    // SAFETY: the handles are open, and `limits` has the size that is given with it.
    unsafe {
        let job = CreateJobObjectW(std::ptr::null_mut(), std::ptr::null());
        if job.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        let job = OwnedHandle::from_raw_handle(job);
        let raw = job.as_raw_handle();
        if SetInformationJobObject(raw, 9, limits.as_ptr(), size_of_val(&limits) as u32) == 0 || AssignProcessToJobObject(raw, process as _) == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(job)
    }
}

/// On Windows the browser takes two inheritable handles by number.
#[cfg(windows)]
fn hand_over(cmd: &mut Command, input: &PipeReader, output: &PipeWriter) -> Res<()> {
    use std::os::windows::io::AsRawHandle;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetHandleInformation(handle: *mut std::ffi::c_void, mask: u32, flags: u32) -> i32;
    }
    let (r, w) = (input.as_raw_handle(), output.as_raw_handle());
    for h in [r, w] {
        // SAFETY: both handles are open and owned by the caller; 1 is HANDLE_FLAG_INHERIT.
        if unsafe { SetHandleInformation(h as _, 1, 1) } == 0 {
            return Err("the browser does not start: its pipe cannot be inherited".into());
        }
    }
    cmd.arg(format!("--remote-debugging-io-pipes={},{}", r as usize, w as usize));
    Ok(())
}

/// Reads one message (up to the next NUL) into `buf` and returns its size; None at the end of the pipe. Of a message over `max`
/// only the first 512 bytes are kept: the rest is read and thrown away.
fn next_message(from: &mut impl BufRead, buf: &mut Vec<u8>, max: usize) -> std::io::Result<Option<usize>> {
    let mut size = 0usize;
    loop {
        let chunk = from.fill_buf()?;
        if chunk.is_empty() {
            return Ok(None);
        }
        let (take, done) = match chunk.iter().position(|&b| b == 0) {
            Some(i) => (i, true),
            None => (chunk.len(), false),
        };
        if size + take <= max {
            buf.extend_from_slice(&chunk[..take]);
        } else if size <= max {
            buf.truncate(512);
        }
        size += take;
        from.consume(take + usize::from(done));
        if done {
            return Ok(Some(size));
        }
    }
}

fn parse(buf: &[u8]) -> Option<Value> {
    serde_json::from_slice(buf).ok().or_else(|| serde_json::from_slice(&mend_surrogates(buf)).ok())
}

/// A lone surrogate (\ud800 not followed by \udc00..\udfff, or a \udc00 alone) is not text: U+FFFD stands for it.
fn mend_surrogates(b: &[u8]) -> Vec<u8> {
    let hex = |at: usize| b.get(at..at + 4).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u32::from_str_radix(h, 16).ok());
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'\\' {
            out.push(b[i]);
            i += 1;
        } else if b.get(i + 1) == Some(&b'u')
            && let Some(c) = hex(i + 2)
        {
            let pair = (0xd800..0xdc00).contains(&c) && b.get(i + 6) == Some(&b'\\') && b.get(i + 7) == Some(&b'u') && hex(i + 8).is_some_and(|d| (0xdc00..0xe000).contains(&d));
            if pair {
                out.extend_from_slice(&b[i..i + 12]);
                i += 12;
            } else if (0xd800..0xe000).contains(&c) {
                out.extend_from_slice(b"\\ufffd");
                i += 6;
            } else {
                out.extend_from_slice(&b[i..i + 6]);
                i += 6;
            }
        } else {
            out.extend_from_slice(&b[i..(i + 2).min(b.len())]); // an escaped character, such as \\ or \"
            i += 2;
        }
    }
    out
}

/// The number of an answer, from the start of its message: {"id":12,"result":...
fn sniff_id(head: &[u8]) -> Option<u64> {
    let rest = head.strip_prefix(br#"{"id":"#)?;
    let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    std::str::from_utf8(&rest[..digits]).ok()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn surrogates() {
        // Built with a runtime backslash: the escapes are what Chrome writes for a page's strings.
        let j = |t: &str| t.replace('~', "\\");
        let ok = j(r#"{"a":"x~ud83d~ude00y ~~ud800 ~u00e9"}"#);
        assert_eq!(mend_surrogates(ok.as_bytes()), ok.as_bytes().to_vec(), "pairs and escaped backslashes stay as they are");
        assert_eq!(parse(ok.as_bytes()).unwrap()["a"], format!("x{}y \\ud800 {}", '\u{1f600}', '\u{e9}'));
        assert_eq!(parse(j(r#"{"a":"p~ud800q"}"#).as_bytes()).unwrap()["a"], "p\u{fffd}q");
        assert_eq!(parse(j(r#"{"a":"p~udc00~ud800"}"#).as_bytes()).unwrap()["a"], "p\u{fffd}\u{fffd}");
        assert_eq!(parse(j(r#"{"a":"~ud800~u0041"}"#).as_bytes()).unwrap()["a"], "\u{fffd}A");
        assert!(parse(br#"{"a":"#).is_none());
    }
    #[test]
    fn answers_and_sizes() {
        assert_eq!(sniff_id(br#"{"id":1234,"result":{}}"#), Some(1234));
        assert_eq!(sniff_id(br#"{"method":"x"}"#), None);
        let mut data = b"abc\0".to_vec();
        data.extend(std::iter::repeat_n(b'x', 5000));
        data.push(0);
        data.extend_from_slice(b"{\"id\":7}\0");
        let mut r = std::io::BufReader::with_capacity(16, std::io::Cursor::new(data));
        let mut buf = vec![];
        assert_eq!(next_message(&mut r, &mut buf, 100).unwrap(), Some(3));
        assert_eq!(buf, b"abc");
        buf.clear();
        assert_eq!(next_message(&mut r, &mut buf, 100).unwrap(), Some(5000));
        assert!(buf.len() <= 512, "a message over the limit is not kept");
        buf.clear();
        assert_eq!(next_message(&mut r, &mut buf, 100).unwrap(), Some(8));
        assert_eq!(sniff_id(&buf), Some(7));
        assert_eq!(next_message(&mut r, &mut buf, 100).unwrap(), None);
    }
}
