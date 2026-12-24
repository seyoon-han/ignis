//! The launcher as in `main.rs`, but with the game's identity from a file beside it and without a message box.

use ignis_launcher::{Inherited, Layout, hold_shop, prepare, run, shop, system};
use ignis_record::record::Platform;

fn main() {
    system::libraries_from_windows_only();
    // SAFETY: nothing here started a thread.
    let link = unsafe { shop::child::take() };
    let dir = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let me = serde_json::from_slice(&std::fs::read(dir.join("identity.json")).unwrap()).unwrap();
    let at = Layout { game: dir.join("game"), runtime: dir.join("runtime"), shop: dir.join("shop") };
    let platform = if cfg!(windows) { Platform::Windows } else { Platform::Macos };
    let inherited = Inherited {
        args: std::env::args_os().skip(1).collect(),
        env: std::env::vars_os().collect(),
        elevated: system::is_elevated(),
    };
    // The saves of the tests are not in the folder of whoever runs them.
    let mut env = system::detect().unwrap();
    for (_, value) in env.iter_mut().filter(|(name, _)| name == "HOME" || name == "LOCALAPPDATA") {
        *value = dir.join("home").into();
    }
    if let Some(link) = link {
        system::end(hold_shop(link, &me, platform, &at, &env, &inherited).unwrap_or(78));
    }
    let plan = prepare(&me, platform, &at, &env, &inherited);
    // SAFETY: nothing here started a thread.
    match plan.and_then(|p| unsafe { run(p) }) {
        Ok(code) => system::end(code),
        Err(e) => {
            eprintln!("REFUSED: {}", e.0);
            system::end(78)
        }
    }
}
