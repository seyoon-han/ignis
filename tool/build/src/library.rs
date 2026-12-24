//! The shop's own library, as the studio gives it to the tool: is it the file that the launcher will load? A wrong one
//! would not stop the game. The players would only have no shop, and nobody would tell the studio.

use ignis_launcher::shop::needs;
use ignis_record::record::{Channel, Platform};

/// The error is the end of a sentence that begins with the name of the file.
pub fn check(file: &[u8], channel: Channel, platform: Platform) -> Result<(), String> {
    let (right, what, before) = match platform {
        Platform::Windows => (is_windows_x64(file), "a 64-bit library for Windows (x64)", ""),
        Platform::Macos => (is_macos_arm64(file), "a library for Macs with Apple's chips (arm64)", "_"),
    };
    if !right {
        return Err(format!("is not {what}"));
    }
    // The names of its functions lie in the file one after the other, each with a 0 before and after it.
    let has = |name: &std::ffi::CStr| {
        let name = [b"\0", before.as_bytes(), name.to_bytes_with_nul()].concat();
        file.windows(name.len()).any(|w| w == name)
    };
    match needs(channel).iter().find(|group| !group.iter().any(|name| has(name))) {
        Some(group) => {
            let names: Vec<_> = group.iter().map(|n| n.to_string_lossy()).collect();
            Err(format!("has no {}: please take the library of a newer SDK", names.join(" and no ")))
        }
        None => Ok(()),
    }
}

fn number<const N: usize>(file: &[u8], at: usize) -> Option<[u8; N]> {
    file.get(at..at.checked_add(N)?)?.try_into().ok()
}

fn is_windows_x64(file: &[u8]) -> bool {
    let header = || {
        let at = u32::from_le_bytes(number(file, 0x3c)?) as usize;
        let (mark, machine) = (number::<4>(file, at)?, u16::from_le_bytes(number(file, at + 4)?));
        let kind = u16::from_le_bytes(number(file, at + 22)?);
        // IMAGE_FILE_MACHINE_AMD64, IMAGE_FILE_DLL.
        Some(file.starts_with(b"MZ") && mark == *b"PE\0\0" && machine == 0x8664 && kind & 0x2000 != 0)
    };
    header().unwrap_or(false)
}

/// One system alone, or several in one file.
fn is_macos_arm64(file: &[u8]) -> bool {
    const ARM64: u32 = 0x0100_000c;
    const DYLIB: u32 = 6;
    let one = |at: usize| {
        let n = |i| number(file, at + i).map(u32::from_le_bytes);
        n(0) == Some(0xfeed_facf) && n(4) == Some(ARM64) && n(12) == Some(DYLIB)
    };
    let n = |at| number(file, at).map(u32::from_be_bytes);
    if n(0) != Some(0xcafe_babe) {
        return one(0);
    }
    (0..n(4).unwrap_or(0).min(16) as usize).any(|i| n(8 + 20 * i + 8).is_some_and(|at| one(at as usize)))
}
