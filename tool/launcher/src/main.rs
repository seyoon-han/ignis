#![cfg_attr(windows, windows_subsystem = "windows")]
//! The program the player starts. It checks the build, starts the runtime and waits for it, so that
//! Steam sees the game as running for as long as it runs. For a game with a shop it runs a second time beside the first
//! one, as the process that holds the shop's library.

use ignis_launcher::{Identity, Inherited, Layout, Refused, dialog, hold_shop, prepare, run, shop, system};
use ignis_record::record::Platform;
use std::path::PathBuf;

const PLATFORM: Platform = if cfg!(windows) { Platform::Windows } else { Platform::Macos };

/// Set only while the tests compile this program: nobody is there to close a message box.
const TEST_BUILD: bool = option_env!("IGNIS_LAUNCHER_TEST").is_some();

/// The runtime ends with this code, and without a word, if it cannot use its start: no package, no valid
/// id, or a path that two parsers could read in two ways (`kStartRefusedExitCode` in patch 0005).
const START_REFUSED: i32 = 171;

/// The runtime ends with this code if Windows does not let its network process run in the sandbox
/// (`kNoNetworkSandboxExitCode` in patch 0005). It never goes on without the sandbox.
const NO_NETWORK_SANDBOX: i32 = 172;

fn main() {
    system::libraries_from_windows_only();
    // SAFETY: nothing here started a thread.
    if let Some(link) = unsafe { shop::child::take() } {
        let ended = parts().and_then(|(me, at, env, inherited)| hold_shop(link, &me, PLATFORM, &at, &env, &inherited));
        system::end(ended.unwrap_or(78));
    }
    let plan = parts().and_then(|(me, at, env, inherited)| prepare(&me, PLATFORM, &at, &env, &inherited));
    // SAFETY: nothing here started a thread.
    let ended = plan.and_then(|p| unsafe { run(p) });
    let code = match ended {
        Ok(START_REFUSED) => {
            tell("Please install it again, in a folder with a plain name.", "the runtime refused its start");
            START_REFUSED
        }
        Ok(NO_NETWORK_SANDBOX) => {
            tell(
                "Windows does not let it read its own files safely. Please repair it, install it again, \
                 or start it once as an administrator.",
                "the network process has no sandbox",
            );
            NO_NETWORK_SANDBOX
        }
        Ok(code) => code,
        Err(Refused(why)) => {
            let how = parts().map_or(shop::REINSTALL, |(_, at, ..)| shop::repair(&at.shop, PLATFORM));
            tell(&format!("Its files are damaged or were changed. {how}"), &why);
            78
        }
    };
    system::end(code)
}

fn parts() -> Result<(Identity, Layout, system::Env, Inherited), Refused> {
    let me = serde_json::from_str(include_str!("../identity.json"))?;
    let launcher = program()?;
    let at =
        Layout::of(PLATFORM, &launcher).ok_or(Refused("the launcher is in an unexpected place".into()))?;
    let inherited = Inherited {
        args: std::env::args_os().skip(1).collect(),
        env: std::env::vars_os().collect(),
        elevated: system::is_elevated(),
    };
    Ok((me, at, system::detect()?, inherited))
}

/// macOS gives the path as it was typed, which can be a link somewhere else. Windows gives the real
/// one, and `canonicalize` would turn it into a `\\?\` path that Chromium does not expect.
fn program() -> std::io::Result<PathBuf> {
    let p = std::env::current_exe()?;
    if cfg!(windows) { Ok(p) } else { p.canonicalize() }
}

fn tell(player: &str, why: &str) {
    eprintln!("REFUSED: {why}");
    let text = format!("{player}\n\n({why})");
    if TEST_BUILD {
        eprintln!("MESSAGE BOX: {text}");
    } else {
        dialog::show(&text);
    }
}
