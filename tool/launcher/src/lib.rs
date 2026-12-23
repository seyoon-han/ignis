//! Decides how the runtime is started. Nothing the launcher inherits is forwarded by default: the
//! command line is built from the signed record alone, and the environment from an allow list.
//!
//! It cannot stop anyone from starting the runtime program directly with other switches. The runtime
//! filters its own start again (browser patch 0005).

pub mod app_switches;
pub mod dialog;
pub mod rights;
pub mod system;

use app_switches::{
    IGNIS_APP, IGNIS_APP_ID, LANGUAGE_ENV, NUMBER_ENV, START_FULLSCREEN, WINDOW_SIZE,
    ZERO_ONE_ENV,
};
use ed25519_dalek::VerifyingKey;
use ignis_record::bundle::{PACKAGE_FILE, app_id};
use ignis_record::game::WindowMode;
use ignis_record::record::{Channel, Platform, RECORD_FILE, Record};
use serde::Deserialize;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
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
}

impl Layout {
    pub fn of(platform: Platform, launcher: &Path) -> Option<Self> {
        let dir = launcher.parent()?;
        Some(match platform {
            Platform::Windows => Self { game: dir.join("game"), runtime: dir.join("runtime") },
            Platform::Macos => {
                let contents = dir.parent()?;
                Self { game: contents.join("Resources/game"), runtime: contents.join("Frameworks") }
            }
        })
    }
}

pub struct Inherited {
    pub args: Vec<OsString>,
    pub env: Env,
}

/// Exactly what will be started.
#[derive(Debug)]
pub struct Plan {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    /// The whole environment of the runtime, not additions to ours.
    pub env: Env,
    pub cwd: PathBuf,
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

/// Check everything, then say how to start the runtime.
pub fn prepare(
    me: &Identity,
    platform: Platform,
    at: &Layout,
    system: &Env,
    inherited: &Inherited,
) -> Result<Plan, Refused> {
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

    let package = at.game.join(PACKAGE_FILE);
    record.package.verify(&package)?;
    record.runtime.verify(&at.runtime)?;

    let mut args = vec![
        // The runtime names its profile folder after the id and adds every other switch itself. The one
        // list for both sides is app-switches.json, beside Cargo.toml.
        switch(IGNIS_APP, Some(package.as_os_str())),
        switch(IGNIS_APP_ID, Some(app_id(key.as_bytes()).as_ref())),
    ];
    let w = &record.game.window;
    args.push(match w.mode {
        WindowMode::Windowed => switch(WINDOW_SIZE, Some(format!("{},{}", w.width, w.height).as_ref())),
        WindowMode::Fullscreen => switch(START_FULLSCREEN, None),
    });

    let steam_app = match record.channel {
        Channel::Steam => record.game.steam.as_ref().map(|s| s.app_id),
        Channel::Direct => None,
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
        dropped_args: inherited.args.len(),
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
