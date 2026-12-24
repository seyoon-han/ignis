//! The connection between browser and shop: one two-way pipe. The browser inherits one end as its standard input, the
//! launcher's child with the shop's library the other. Nobody else can open it, and it has no name on any command line.

use std::io;
use std::sync::Arc;

/// One end, before anybody uses it.
#[cfg(unix)]
pub type Pipe = std::os::fd::OwnedFd;
#[cfg(windows)]
pub type Pipe = std::os::windows::io::OwnedHandle;

/// Two ends. Neither is inherited unless somebody says so.
pub fn pair() -> io::Result<(Pipe, Pipe)> {
    imp::pair()
}

/// An end in use. Every copy may read or write at the same time as another one.
#[derive(Clone)]
pub struct Link(Arc<imp::End>);

impl Link {
    /// 0 when the other side has ended.
    pub fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf)
    }

    pub fn write_all(&self, mut data: &[u8]) -> io::Result<()> {
        while !data.is_empty() {
            match self.0.write(data)? {
                0 => return Err(io::ErrorKind::WriteZero.into()),
                n => data = &data[n..],
            }
        }
        Ok(())
    }
}

impl From<Pipe> for Link {
    fn from(p: Pipe) -> Self {
        Link(Arc::new(imp::End(p.into())))
    }
}

#[cfg(unix)]
mod imp {
    use std::io::{self, Read, Write};
    use std::os::unix::net::UnixStream;

    pub struct End(pub UnixStream);

    pub fn pair() -> io::Result<(super::Pipe, super::Pipe)> {
        let (ours, theirs) = UnixStream::pair()?;
        Ok((ours.into(), theirs.into()))
    }

    impl End {
        pub fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
            (&self.0).read(buf)
        }
        pub fn write(&self, data: &[u8]) -> io::Result<usize> {
            (&self.0).write(data)
        }
    }
}

/// Windows makes every use of an ordinary pipe end wait for the one before it: a thread that reads would stop the one
/// that writes. So both ends are opened for overlapped use.
#[cfg(windows)]
mod imp {
    use std::hash::{BuildHasher, Hasher, RandomState};
    use std::io::{self, Error};
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use std::ptr::null;
    use windows_sys::Win32::Foundation::{
        ERROR_BROKEN_PIPE, ERROR_IO_PENDING, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, OPEN_EXISTING, PIPE_ACCESS_DUPLEX, ReadFile,
        WriteFile,
    };
    use windows_sys::Win32::System::IO::{GetOverlappedResult, OVERLAPPED};
    use windows_sys::Win32::System::Pipes::{CreateNamedPipeW, PIPE_REJECT_REMOTE_CLIENTS};
    use windows_sys::Win32::System::Threading::CreateEventW;

    pub struct End(pub OwnedHandle);

    fn owned(h: HANDLE) -> io::Result<OwnedHandle> {
        if h == INVALID_HANDLE_VALUE || h.is_null() {
            return Err(Error::last_os_error());
        }
        // SAFETY: a handle that was just opened and that nobody else owns.
        Ok(unsafe { OwnedHandle::from_raw_handle(h) })
    }

    pub fn pair() -> io::Result<(OwnedHandle, OwnedHandle)> {
        let mut name = format!(r"\\.\pipe\{}", std::process::id());
        for _ in 0..2 {
            name += &format!(".{:016x}", RandomState::new().build_hasher().finish());
        }
        let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
        // One instance, and it must be the first of its name. Who came between the two calls would hold the only
        // other end, and `CreateFileW` would fail: then there is no shop, and nobody listens.
        // SAFETY: `name` ends with 0; no security attributes means not inherited.
        let ours = owned(unsafe {
            let mode = PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE | FILE_FLAG_OVERLAPPED;
            CreateNamedPipeW(name.as_ptr(), mode, PIPE_REJECT_REMOTE_CLIENTS, 1, 1 << 16, 1 << 16, 0, null())
        })?;
        // SAFETY: as above.
        let theirs = owned(unsafe {
            let access = GENERIC_READ | GENERIC_WRITE;
            CreateFileW(name.as_ptr(), access, 0, null(), OPEN_EXISTING, FILE_FLAG_OVERLAPPED, std::ptr::null_mut())
        })?;
        Ok((ours, theirs))
    }

    impl End {
        /// Starts one transfer and waits for its end, so the buffer and `o` live long enough.
        fn wait(&self, start: impl FnOnce(HANDLE, *mut OVERLAPPED) -> i32) -> io::Result<usize> {
            // SAFETY: plain calls; the event is closed when `event` is dropped, after the transfer.
            unsafe {
                let event = owned(CreateEventW(null(), 1, 0, null()))?;
                let mut o = OVERLAPPED { hEvent: event.as_raw_handle(), ..std::mem::zeroed() };
                let h = self.0.as_raw_handle();
                if start(h, &mut o) == 0 {
                    let e = Error::last_os_error();
                    if e.raw_os_error() != Some(ERROR_IO_PENDING as i32) {
                        return Err(e);
                    }
                }
                let mut n = 0;
                if GetOverlappedResult(h, &o, &mut n, 1) == 0 { Err(Error::last_os_error()) } else { Ok(n as usize) }
            }
        }
        pub fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
            // SAFETY: `wait` returns only after the transfer has ended.
            let r = self.wait(|h, o| unsafe { ReadFile(h, buf.as_mut_ptr(), buf.len() as u32, std::ptr::null_mut(), o) });
            match r {
                Err(e) if e.raw_os_error() == Some(ERROR_BROKEN_PIPE as i32) => Ok(0),
                r => r,
            }
        }
        pub fn write(&self, data: &[u8]) -> io::Result<usize> {
            // SAFETY: as above.
            self.wait(|h, o| unsafe { WriteFile(h, data.as_ptr(), data.len() as u32, std::ptr::null_mut(), o) })
        }
    }
}
