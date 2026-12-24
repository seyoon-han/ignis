//! Windows looks for a library that a program names in the program's own folder first, and whoever can write into the
//! game's folder could lay one there. With this mark in the program (LOAD_LIBRARY_SEARCH_SYSTEM32) it looks only in the
//! folder of Windows. For what is loaded later: `system::libraries_from_windows_only`.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    }
}
