//! Stands in for Steam's own client: a library in a folder far from the game that needs another one from there.
#![cfg(windows)]

#[link(name = "shop_helper", kind = "raw-dylib")]
unsafe extern "C" {
    fn helper() -> i32;
}

#[unsafe(no_mangle)]
extern "C" fn client() -> i32 {
    // SAFETY: a plain function of shop-helper.rs.
    unsafe { helper() }
}
