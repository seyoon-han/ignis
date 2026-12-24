//! A shop's own library, loaded by its full path at run time. Nothing of the shop is part of this program.

use std::ffi::{CStr, c_char, c_void};
use std::fs::File;
use std::path::Path;

/// Stays loaded until the process ends: its threads may still run when we are done with it.
pub struct Library(*mut c_void);

impl Library {
    /// A function type `T` must be a plain C function pointer with the signature that the shop's headers give.
    pub fn get<T: Copy>(&self, name: &CStr) -> Option<T> {
        assert_eq!(size_of::<T>(), size_of::<*mut c_void>());
        let p = self.address(name);
        // SAFETY: not null, and as large as a function pointer.
        (!p.is_null()).then(|| unsafe { std::mem::transmute_copy(&p) })
    }
}

#[cfg(unix)]
impl Library {
    pub fn open(path: &Path) -> Result<Self, String> {
        use std::os::unix::ffi::OsStrExt;
        let path = std::ffi::CString::new(path.as_os_str().as_bytes()).map_err(|e| e.to_string())?;
        // SAFETY: a path that ends with 0. The code of the library runs here: it is on the signed list.
        let h = unsafe { libc::dlopen(path.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
        if h.is_null() {
            // SAFETY: after a failure `dlerror` gives a string that ends with 0.
            return Err(unsafe { CStr::from_ptr(libc::dlerror()) }.to_string_lossy().into_owned());
        }
        Ok(Self(h))
    }
    fn address(&self, name: &CStr) -> *mut c_void {
        // SAFETY: a library that is never unloaded.
        unsafe { libc::dlsym(self.0, name.as_ptr()) }
    }
}

#[cfg(windows)]
impl Library {
    pub fn open(path: &Path) -> Result<Self, String> {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::System::LibraryLoader::{
            LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
        };
        let path: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        // What it needs itself comes from its own checked folder or from Windows, never from a search path.
        let from = LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32;
        // SAFETY: a path that ends with 0. The code of the library runs here: it is on the signed list.
        let h = unsafe { LoadLibraryExW(path.as_ptr(), std::ptr::null_mut(), from) };
        if h.is_null() { Err(std::io::Error::last_os_error().to_string()) } else { Ok(Self(h)) }
    }
    fn address(&self, name: &CStr) -> *mut c_void {
        use windows_sys::Win32::System::LibraryLoader::GetProcAddress;
        // SAFETY: a library that is never unloaded.
        unsafe { GetProcAddress(self.0, name.as_ptr().cast()) }.map_or(std::ptr::null_mut(), |f| f as *mut c_void)
    }
}

/// Opens a file so that nobody can write, replace or move it while the result lives. Only Windows can do that; on
/// macOS the system checks the library's signature when it loads it.
pub fn hold(path: &Path) -> std::io::Result<File> {
    let mut o = File::options();
    o.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        o.share_mode(windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ);
    }
    o.open(path)
}

/// Text from a library: at most `max` bytes, and only what can stand in a line of ours.
///
/// # Safety
/// `p` is null or leads to a string that ends with 0, or to at least `max` readable bytes.
pub unsafe fn text(p: *const c_char, max: usize) -> Option<String> {
    if p.is_null() {
        return None;
    }
    let mut out = String::new();
    for i in 0..max {
        // SAFETY: the promise above; no byte before this one was 0.
        match unsafe { *p.add(i) } as u8 {
            0 => return Some(out),
            b if b.is_ascii_graphic() || b == b' ' => out.push(b as char),
            _ => return None,
        }
    }
    None
}

/// `functions! { Api { init = c"SteamAPI_InitFlat": fn(*mut c_char) -> i32; … } }`: a table of a library's functions.
/// There is no table if one of them is missing.
macro_rules! functions {
    ($name:ident { $($f:ident = $($symbol:literal)|+ : fn($($arg:ty),* $(,)?) $(-> $ret:ty)?;)* }) => {
        /// Of each group one is enough.
        pub const NEEDS: &[&[&std::ffi::CStr]] = &[$(&[$($symbol),+]),*];
        struct $name { $($f: unsafe extern "C" fn($($arg),*) $(-> $ret)?),* }
        impl $name {
            fn of(l: &$crate::shop::library::Library) -> Result<Self, String> {
                Ok(Self { $($f: None$(.or_else(|| l.get($symbol)))+.ok_or(concat!("has no ", stringify!($f)))?),* })
            }
        }
    };
}
pub(super) use functions;
