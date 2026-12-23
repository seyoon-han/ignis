#![cfg_attr(windows, windows_subsystem = "windows")]
//! The program the player starts. It checks the build, starts the runtime and waits for it, so that
//! Steam sees the game as running for as long as it runs.

use ignis_launcher::{Identity, Inherited, Layout, Plan, Refused, dialog, prepare, rights, system};
use ignis_record::record::Platform;
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};

const PLATFORM: Platform = if cfg!(windows) { Platform::Windows } else { Platform::Macos };

/// Set only while the tests compile this program: nobody is there to close a message box.
const TEST_BUILD: bool = option_env!("IGNIS_LAUNCHER_TEST").is_some();

/// The runtime ends with this code, and without a word, if it cannot use its start: no package, no valid
/// id, or a path that two parsers could read in two ways (`kStartRefusedExitCode` in patch 0005).
const START_REFUSED: i32 = 171;

/// The runtime ends with this code if Windows does not let its network process run in the sandbox
/// (`kNoNetworkSandboxExitCode` in patch 0005). It never goes on without the sandbox.
const NO_NETWORK_SANDBOX: i32 = 172;

fn main() -> ExitCode {
    match plan().and_then(start) {
        Ok(START_REFUSED) => {
            tell("Please install it again, in a folder with a plain name.", "the runtime refused its start");
            ExitCode::from(START_REFUSED as u8)
        }
        Ok(NO_NETWORK_SANDBOX) => {
            tell(
                "Windows does not let it read its own files safely. Please repair it, install it again, \
                 or start it once as an administrator.",
                "the network process has no sandbox",
            );
            ExitCode::from(NO_NETWORK_SANDBOX as u8)
        }
        // Windows exit codes have 32 bits, `ExitCode` has 8. 0 or not 0 is what Steam looks at.
        Ok(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
        Err(Refused(why)) => {
            tell("Its files are damaged or were changed. Please repair it or install it again.", &why);
            ExitCode::from(78)
        }
    }
}

fn plan() -> Result<Plan, Refused> {
    let me: Identity = serde_json::from_str(include_str!("../identity.json"))?;
    let launcher = program()?;
    let at =
        Layout::of(PLATFORM, &launcher).ok_or(Refused("the launcher is in an unexpected place".into()))?;
    let inherited =
        Inherited { args: std::env::args_os().skip(1).collect(), env: std::env::vars_os().collect() };
    prepare(&me, PLATFORM, &at, &system::detect()?, &inherited)
}

/// macOS gives the path as it was typed, which can be a link somewhere else. Windows gives the real
/// one, and `canonicalize` would turn it into a `\\?\` path that Chromium does not expect.
fn program() -> std::io::Result<PathBuf> {
    let p = std::env::current_exe()?;
    if cfg!(windows) { Ok(p) } else { p.canonicalize() }
}

fn start(plan: Plan) -> Result<i32, Refused> {
    if plan.dropped_args > 0 {
        eprintln!("ignored {} command line argument(s)", plan.dropped_args);
    }
    // Without them the runtime ends with NO_NETWORK_SANDBOX, so a failure here needs no message.
    if let Some(Err(e)) = plan.program.parent().map(rights::allow_sandboxes) {
        eprintln!("the rights of the runtime folder stay as they are: {e}");
    }
    let status = Command::new(&plan.program)
        .args(&plan.args)
        .env_clear()
        .envs(plan.env)
        .current_dir(&plan.cwd)
        .stdin(Stdio::null())
        .status()
        .map_err(|e| Refused(format!("the runtime does not start: {e}")))?;
    Ok(status.code().unwrap_or(1))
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
