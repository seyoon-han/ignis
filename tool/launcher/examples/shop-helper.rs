//! A library that says in which program it was loaded, in the file IGNIS_PLANTED. For tests with a library that lies
//! where none should be found, and as the helper of `shop-client.rs`.
#![cfg(windows)]

use std::ffi::c_void;
use std::io::Write;

#[unsafe(no_mangle)]
extern "C" fn helper() -> i32 {
    7
}

#[unsafe(no_mangle)]
extern "system" fn DllMain(me: *mut c_void, reason: u32, _: *mut c_void) -> i32 {
    if let (1, Some(file)) = (reason, std::env::var_os("IGNIS_PLANTED")) {
        let mut name = [0u16; 1024];
        // SAFETY: writes at most the stated number of characters.
        let n = unsafe { windows_sys::Win32::System::LibraryLoader::GetModuleFileNameW(me, name.as_mut_ptr(), 1024) };
        let name = String::from_utf16_lossy(&name[..n as usize]);
        if let Ok(mut file) = std::fs::File::options().create(true).append(true).open(file) {
            let _ = writeln!(file, "{name} in {} {}", std::env::current_exe().unwrap_or_default().display(), std::process::id());
        }
    }
    1
}
