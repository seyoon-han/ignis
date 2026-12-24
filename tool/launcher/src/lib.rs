//! Decides how the runtime is started. Nothing the launcher inherits is forwarded by default: the
//! command line is built from the signed record alone, and the environment from an allow list.
//!
//! It cannot stop anyone from starting the runtime program directly with other switches. The runtime
//! filters its own start again (browser patch 0005).

pub mod app_switches;
pub mod dialog;
pub mod rights;
pub mod shop;
pub mod system;

use app_switches::{
    DO_NOT_DE_ELEVATE, IGNIS_APP, IGNIS_APP_ID, IGNIS_FIXED_WINDOW, LANGUAGE_ENV, NUMBER_ENV, START_FULLSCREEN,
    WINDOW_SIZE, ZERO_ONE_ENV,
};
use ed25519_dalek::VerifyingKey;
use ignis_record::bundle::{PACKAGE_FILE, app_id};
use ignis_record::files::RUNTIME_LOG;
use ignis_record::game::WindowMode;
use ignis_record::record::{Channel, Platform, RECORD_FILE, Record};
use serde::Deserialize;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use system::Env;

/// Compiled into the launcher. The studio's code signature on the launcher protects it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Identity {
    pub id: String,
    /// Ed25519 public key as hex.
    pub publisher: String,
}

/// Where the parts of the build are, seen from the launcher program.
#[derive(Debug, Clone)]
pub struct Layout {
    pub game: PathBuf,
    pub runtime: PathBuf,
    /// The shop's own library, if the build has one.
    pub shop: PathBuf,
}

impl Layout {
    pub fn of(platform: Platform, launcher: &Path) -> Option<Self> {
        let dir = launcher.parent()?;
        Some(match platform {
            Platform::Windows => {
                Self { game: dir.join("game"), runtime: dir.join("runtime"), shop: dir.join("shop") }
            }
            Platform::Macos => {
                let contents = dir.parent()?;
                Self {
                    game: contents.join("Resources/game"),
                    runtime: contents.join("Frameworks"),
                    // One of the places where macOS expects signed code.
                    shop: contents.join("PlugIns/shop"),
                }
            }
        })
    }
}

pub struct Inherited {
    pub args: Vec<OsString>,
    pub env: Env,
    /// With an administrator's rights ([`system::is_elevated`]).
    pub elevated: bool,
}

/// Exactly what will be started.
#[derive(Debug)]
pub struct Plan {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    /// The whole environment of the runtime, not additions to ours.
    pub env: Env,
    pub cwd: PathBuf,
    pub shop: Option<shop::Wanted>,
    pub dropped_args: usize,
    pub dropped_env: usize,
}

#[derive(Debug)]
pub struct Refused(pub String);

impl<E: std::error::Error> From<E> for Refused {
    fn from(e: E) -> Self {
        Refused(e.to_string())
    }
}

fn refuse<T>(why: impl Into<String>) -> Result<T, Refused> {
    Err(Refused(why.into()))
}

/// The signed record of this game for this system, or nothing.
fn open(me: &Identity, platform: Platform, at: &Layout) -> Result<(Record, VerifyingKey), Refused> {
    let mut key = [0; 32];
    hex::decode_to_slice(&me.publisher, &mut key)?;
    let key = VerifyingKey::from_bytes(&key)?;
    if key.is_weak() {
        return refuse("this launcher was built without a publisher key");
    }

    let bytes = fs::read(at.game.join(RECORD_FILE)).map_err(|e| Refused(format!("{RECORD_FILE}: {e}")))?;
    let record = Record::open(&bytes, &key)?;
    if record.game.id != me.id {
        return refuse(format!("the build is for {:?}, this launcher is for {:?}", record.game.id, me.id));
    }
    if record.platform != platform {
        return refuse("the build is for another system");
    }
    Ok((record, key))
}

/// Where a line about the shop goes: into the folder of the game's saves, where the runtime writes its crashes. Its
/// place is decided in patch 0005 (`SealedProfileDirectory`).
fn shop_log(record: &Record, key: &VerifyingKey, platform: Platform, system: &Env) -> shop::child::Log {
    let id = app_id(key.as_bytes());
    let (base, games, id) = match platform {
        Platform::Windows => ("LOCALAPPDATA", "Ignis Games", &id[..16]),
        Platform::Macos => ("HOME", "Library/Application Support/Ignis Games", &id[..32]),
    };
    let base = system.iter().find(|(name, _)| name == base).map(|(_, dir)| Path::new(dir));
    let library = record.shop.as_ref().and_then(|l| l.files.first()).map_or("", |f| &f.path);
    shop::child::Log::new(base.map(|b| b.join(games).join(id)), &record.game.runtime, Path::new(library))
}

/// The work of the process that holds the shop ([`shop::child`]). Gives its exit code.
pub fn hold_shop(
    link: shop::link::Link,
    me: &Identity,
    platform: Platform,
    at: &Layout,
    system: &Env,
    inherited: &Inherited,
) -> Result<i32, Refused> {
    let (record, key) = open(me, platform, at)?;
    let log = shop_log(&record, &key, platform, system);
    Ok(shop::hold(link, &record, &at.shop, &inherited.args, log))
}

/// Check everything, then say how to start the runtime.
pub fn prepare(
    me: &Identity,
    platform: Platform,
    at: &Layout,
    system: &Env,
    inherited: &Inherited,
) -> Result<Plan, Refused> {
    let (record, key) = open(me, platform, at)?;
    let package = at.game.join(PACKAGE_FILE);
    record.package.verify(&package)?;
    // A second net. A line in the runtime's early log must not keep a player out of the game. Nobody reads that file, and it
    // goes away at every start, so it cannot grow.
    let log = (platform == Platform::Windows).then_some(RUNTIME_LOG);
    if record.runtime.verify_but(&at.runtime, log)? {
        let _ = std::fs::remove_file(at.runtime.join(RUNTIME_LOG));
    }

    let mut args = vec![
        // The runtime names its profile folder after the id and adds every other switch itself. The one
        // list for both sides is app-switches.json, beside Cargo.toml.
        switch(IGNIS_APP, Some(package.as_os_str())),
        switch(IGNIS_APP_ID, Some(app_id(key.as_bytes()).as_ref())),
    ];
    // The size also with full screen: the window has it when the player leaves full screen.
    let w = &record.game.window;
    args.push(switch(WINDOW_SIZE, Some(format!("{},{}", w.width, w.height).as_ref())));
    if w.mode == WindowMode::Fullscreen {
        args.push(switch(START_FULLSCREEN, None));
    }
    if !w.resizable {
        args.push(switch(IGNIS_FIXED_WINDOW, None));
    }
    // Otherwise Chromium starts itself again without these rights and ends: the shop sees the game end while it runs, and
    // nobody hands on the pipe to the shop. So the game keeps them, as any other game does.
    if inherited.elevated {
        args.push(switch(DO_NOT_DE_ELEVATE, None));
    }

    let log = shop_log(&record, &key, platform, system);
    let (shop, kept_args) =
        shop::Wanted::of(&record, &inherited.args, log).map_or((None, 0), |(s, used)| (Some(s), used));

    let steam_app = match record.channel {
        Channel::Steam => record.game.steam.as_ref().map(|s| s.app_id),
        Channel::Epic | Channel::Direct => None,
    };
    let mut env = system.clone();
    let mut kept_env = 0;
    for (name, value) in &inherited.env {
        if let Some(name) = allowed(name, value, steam_app) {
            env.push((name.into(), value.clone()));
            kept_env += 1;
        }
    }

    Ok(Plan {
        program: at.runtime.join(&record.program),
        args,
        env,
        cwd: at.runtime.clone(),
        shop,
        dropped_args: inherited.args.len() - kept_args,
        dropped_env: inherited.env.len() - kept_env,
    })
}

fn switch(name: &str, value: Option<&OsStr>) -> OsString {
    let mut s = OsString::from(format!("--{name}"));
    if let Some(v) = value {
        s.push("=");
        s.push(v);
    }
    s
}

/// Start the runtime and beside it the process that holds the shop, and give back the exit code of the runtime.
///
/// # Safety
/// No other thread may run yet: the shop's process gets values through our own environment.
pub unsafe fn run(plan: Plan) -> Result<i32, Refused> {
    if plan.dropped_args > 0 {
        eprintln!("ignored {} command line argument(s)", plan.dropped_args);
    }
    // Without them the runtime ends with NO_NETWORK_SANDBOX, so a failure here needs no message.
    if let Some(Err(e)) = plan.program.parent().map(rights::allow_sandboxes) {
        eprintln!("the rights of the runtime folder stay as they are: {e}");
    }
    let mut command = Command::new(&plan.program);
    command.args(&plan.args).env_clear().envs(plan.env).current_dir(&plan.cwd).stdin(std::process::Stdio::null());
    let mut shop = None;
    if let Some(s) = plan.shop {
        match shop::link::pair() {
            Ok((ours, theirs)) => {
                command.stdin(theirs);
                shop = Some((s, ours));
            }
            Err(e) => eprintln!("no shop: {e}"),
        }
    }
    let child = command.spawn();
    // It holds the browser's end of the pipe. As long as it is open here as well, the end of the browser is not seen.
    drop(command);
    let mut child = child.map_err(|e| Refused(format!("the runtime does not start: {e}")))?;
    // SAFETY: the promise of the caller.
    let holder = shop.map(|(s, pipe)| unsafe { s.start(pipe) });
    let status = child.wait()?;
    if let Some(h) = holder {
        h.end();
    }
    Ok(status.code().unwrap_or(1))
}

fn number(s: &OsStr) -> Option<u64> {
    let s = s.to_str()?;
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// The inherited variables that reach the runtime. Paths, proxies, key log files, debug settings and
/// library lists are not here on purpose. `system::detect` supplies the ones that a program needs.
fn allowed(name: &OsStr, value: &OsStr, steam_app: Option<u32>) -> Option<&'static str> {
    let same = |a: &str| match cfg!(windows) {
        true => name.eq_ignore_ascii_case(a),
        false => name == a,
    };
    let language = |v: &str| {
        (1..=32).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.@-:".contains(&b))
    };
    if let Some(n) = LANGUAGE_ENV.iter().copied().find(|n| same(n)) {
        return value.to_str().filter(|v| language(v)).map(|_| n);
    }
    let app = steam_app? as u64;
    // Steam sets these for the game it starts. Another game's id would send its achievements there.
    if let Some(n) = NUMBER_ENV.iter().copied().find(|n| same(n)) {
        return (number(value)? == app).then_some(n);
    }
    ZERO_ONE_ENV.iter().copied().find(|n| same(n)).filter(|_| value == "0" || value == "1")
}
