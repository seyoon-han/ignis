//! Facts about the machine and user, asked from the operating system. The environment could say the
//! same, but whoever starts the launcher chooses the environment.

use std::ffi::OsString;

/// Environment variables.
pub type Env = Vec<(OsString, OsString)>;

/// The variables that programs and system libraries expect.
#[cfg(unix)]
pub fn detect() -> std::io::Result<Env> {
    use std::ffi::{CStr, OsStr};
    use std::io::Error;
    use std::os::unix::ffi::OsStrExt;

    let mut buf = vec![0; 16 << 10];
    let mut entry = std::mem::MaybeUninit::<libc::passwd>::uninit();
    let mut found = std::ptr::null_mut();
    // SAFETY: all pointers are valid for the call and `buf` has the stated length.
    let rc = unsafe {
        libc::getpwuid_r(libc::getuid(), entry.as_mut_ptr(), buf.as_mut_ptr(), buf.len(), &mut found)
    };
    if rc != 0 || found.is_null() {
        return Err(Error::other("this user has no account entry"));
    }
    // SAFETY: `found` is not null, so the entry is filled in and its strings live in `buf`.
    let (home, user) = unsafe {
        let e = entry.assume_init();
        (CStr::from_ptr(e.pw_dir).to_bytes().to_vec(), CStr::from_ptr(e.pw_name).to_bytes().to_vec())
    };
    let home = OsStr::from_bytes(&home).to_owned();
    let user = OsStr::from_bytes(&user).to_owned();
    let mut env: Env = vec![
        ("HOME".into(), home),
        ("USER".into(), user.clone()),
        ("LOGNAME".into(), user),
        ("PATH".into(), "/usr/bin:/bin:/usr/sbin:/sbin".into()),
    ];
    if let Some(t) = user_temp_dir() {
        env.push(("TMPDIR".into(), t));
    }
    Ok(env)
}

#[cfg(target_os = "macos")]
fn user_temp_dir() -> Option<OsString> {
    use std::os::unix::ffi::OsStringExt;
    let mut buf = vec![0u8; 1024];
    // SAFETY: `buf` is writable for the stated length.
    let n = unsafe { libc::confstr(libc::_CS_DARWIN_USER_TEMP_DIR, buf.as_mut_ptr().cast(), buf.len()) };
    if n == 0 || n > buf.len() {
        return None;
    }
    buf.truncate(n - 1);
    Some(OsString::from_vec(buf))
}

#[cfg(all(unix, not(target_os = "macos")))]
fn user_temp_dir() -> Option<OsString> {
    None
}

#[cfg(windows)]
pub fn detect() -> std::io::Result<Env> {
    use std::io::Error;
    use std::os::windows::ffi::OsStringExt;
    use std::path::PathBuf;
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::System::SystemInformation::GetSystemWindowsDirectoryW;
    use windows_sys::Win32::UI::Shell::{
        FOLDERID_LocalAppData, FOLDERID_Profile, FOLDERID_ProgramData, FOLDERID_RoamingAppData,
        SHGetKnownFolderPath,
    };

    let folder = |id: &windows_sys::core::GUID| -> std::io::Result<PathBuf> {
        let mut text: *mut u16 = std::ptr::null_mut();
        // SAFETY: `id` and `text` are valid; a null token means the current user.
        let hr = unsafe { SHGetKnownFolderPath(id, 0, std::ptr::null_mut(), &mut text) };
        // SAFETY: on success `text` is a string that ends with 0. It must be freed in both cases.
        let path = unsafe {
            let len = if hr < 0 { 0 } else { (0..).take_while(|i| *text.add(*i) != 0).count() };
            let path = if len == 0 {
                OsString::new()
            } else {
                OsString::from_wide(std::slice::from_raw_parts(text, len))
            };
            CoTaskMemFree(text.cast());
            path
        };
        if path.is_empty() { Err(Error::other("a system folder is not known")) } else { Ok(path.into()) }
    };
    let mut buf = [0u16; 1024];
    // SAFETY: `buf` is writable for the stated number of characters.
    let n = unsafe { GetSystemWindowsDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 || n >= buf.len() {
        return Err(Error::last_os_error());
    }
    let windows = PathBuf::from(OsString::from_wide(&buf[..n]));
    let drive: OsString = windows.components().next().map(|c| c.as_os_str().to_owned()).unwrap_or_default();
    let local = folder(&FOLDERID_LocalAppData)?;
    let temp = local.join("Temp");
    let mut path = windows.join("System32").into_os_string();
    path.push(";");
    path.push(&windows);
    Ok(vec![
        ("SystemRoot".into(), windows.clone().into()),
        ("windir".into(), windows.into()),
        ("SystemDrive".into(), drive),
        ("PATH".into(), path),
        ("USERPROFILE".into(), folder(&FOLDERID_Profile)?.into()),
        ("APPDATA".into(), folder(&FOLDERID_RoamingAppData)?.into()),
        ("ProgramData".into(), folder(&FOLDERID_ProgramData)?.into()),
        ("LOCALAPPDATA".into(), local.into()),
        ("TEMP".into(), temp.clone().into()),
        ("TMP".into(), temp.into()),
    ])
}

/// End at once with this code. The way out of `main` would first run the ends of a shop's library, which can hang if
/// one of its threads does.
#[cfg(unix)]
pub fn end(code: i32) -> ! {
    // SAFETY: a plain call. Nothing of ours waits to be written.
    unsafe { libc::_exit(code) }
}

#[cfg(windows)]
pub fn end(code: i32) -> ! {
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};
    // SAFETY: a plain call. Nothing of ours waits to be written.
    unsafe { TerminateProcess(GetCurrentProcess(), code as u32) };
    std::process::abort()
}

/// Does this process have the rights of an administrator, given by the player or by the shop's program?
pub fn is_elevated() -> bool {
    #[cfg(not(windows))]
    return false;
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
        let (mut token, mut is, mut size) = (std::ptr::null_mut(), TOKEN_ELEVATION { TokenIsElevated: 0 }, 0);
        // SAFETY: plain calls; every result has a place of its size.
        unsafe {
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
                return false;
            }
            let room = size_of::<TOKEN_ELEVATION>() as u32;
            GetTokenInformation(token, TokenElevation, (&raw mut is).cast(), room, &mut size);
            CloseHandle(token);
        }
        is.TokenIsElevated != 0
    }
}

/// First of all in the program. Windows looks for a library that is asked for by its name alone in the program's own
/// folder before its own, and whoever can write into the game's folder could lay one there. After this call it looks only
/// in the folder of Windows, and in one that a library in this process names itself (SetDllDirectory, AddDllDirectory): a
/// shop's library may bring more from the shop's own folder. A full path stays a full path. For the libraries that this
/// program itself names: `build.rs`.
pub fn libraries_from_windows_only() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::LibraryLoader::{
            LOAD_LIBRARY_SEARCH_SYSTEM32, LOAD_LIBRARY_SEARCH_USER_DIRS, SetDefaultDllDirectories,
        };
        use windows_sys::Win32::System::Threading::{ProcessImageLoadPolicy, SetProcessMitigationPolicy};
        // PreferSystem32Images of PROCESS_MITIGATION_IMAGE_LOAD_POLICY.
        let prefer_system32 = 4u32;
        // SAFETY: plain calls. If one fails (an old Windows), the other one still helps.
        unsafe {
            SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32 | LOAD_LIBRARY_SEARCH_USER_DIRS);
            SetProcessMitigationPolicy(ProcessImageLoadPolicy, (&raw const prefer_system32).cast(), size_of::<u32>());
        }
    }
}
