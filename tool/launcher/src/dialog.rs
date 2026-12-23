//! One message box with one button. Everything else the player sees belongs to the runtime.

const TITLE: &str = "The game cannot start";

#[cfg(windows)]
pub fn show(text: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW};
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (text, title) = (wide(text), wide(TITLE));
    // SAFETY: both strings end with 0 and live until the call returns.
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_ICONERROR) };
}

#[cfg(target_os = "macos")]
pub fn show(text: &str) {
    use std::ffi::c_void;
    use std::ptr::null;
    type Ref = *const c_void;
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFStringCreateWithBytes(alloc: Ref, text: *const u8, len: isize, encoding: u32, bom: u8) -> Ref;
        fn CFUserNotificationDisplayAlert(
            timeout: f64,
            flags: usize,
            icon: Ref,
            sound: Ref,
            localization: Ref,
            title: Ref,
            text: Ref,
            button: Ref,
            button2: Ref,
            button3: Ref,
            answer: *mut usize,
        ) -> i32;
    }
    const UTF8: u32 = 0x0800_0100;
    let mut answer = 0;
    // SAFETY: the strings are valid UTF-8 of the stated length and `answer` is writable. Null means
    // "the default" everywhere else, and no time limit is set. The program ends after this, so
    // nothing is released.
    unsafe {
        let make = |s: &str| CFStringCreateWithBytes(null(), s.as_ptr(), s.len() as isize, UTF8, 0);
        let (title, text) = (make(TITLE), make(text));
        CFUserNotificationDisplayAlert(
            0.0,
            0,
            null(),
            null(),
            null(),
            title,
            text,
            null(),
            null(),
            null(),
            &mut answer,
        );
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn show(_: &str) {}
