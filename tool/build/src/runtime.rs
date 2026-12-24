//! The runtime slot: `RUNTIMES/<version>/<platform>/runtime.json` and `files/` next to it.

use crate::{At, Error, Result};
use ignis_pack::manifest::check_path;
use ignis_record::files::{FileList, RUNTIME_LOG};
use ignis_record::record::Platform;
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Info {
    pub version: String,
    pub platform: Platform,
    /// Below `files/`.
    pub program: String,
    /// Day of the Chromium release, YYYY-MM-DD.
    pub released: String,
    /// Oldest system it runs on, for example "12.0".
    pub min_os: String,
    /// True for the test stand-in. Such a build is never reported as ready.
    #[serde(default)]
    pub placeholder: bool,
}

pub struct Runtime {
    pub info: Info,
    pub files: PathBuf,
    pub list: FileList,
}

pub fn load(runtimes: &Path, version: &str, platform: Platform) -> Result<Runtime> {
    let dir = runtimes.join(version).join(platform.name());
    let bad = |why: String| Error::Runtime(format!("{version} for {}: {why}", platform.name()));
    let file = dir.join("runtime.json");
    let json = match fs::read(&file) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(bad(format!(
                "not found, expected {}. A runtime is a folder with runtime.json and files/; for your own computer `ignis build <game folder>` makes one from the installed browser",
                file.display()
            )));
        }
        r => r.at(&file)?,
    };
    let info: Info = serde_json::from_slice(&json).map_err(|e| bad(format!("runtime.json: {e}")))?;
    if info.version != version || info.platform != platform {
        return Err(bad(format!("the folder holds {} for {}", info.version, info.platform.name())));
    }
    if days(&info.released).is_none() {
        return Err(bad("\"released\" must be a date like 2026-12-01".into()));
    }
    if info.min_os.is_empty() || !info.min_os.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return Err(bad("\"min_os\" must be a version".into()));
    }
    let files = dir.join("files");
    if !files.is_dir() {
        return Err(bad("the files folder is missing".into()));
    }
    let mut list = FileList::scan(&files)?;
    // Somebody has started the runtime from here. Its log is no part of a game.
    list.files.retain(|f| platform != Platform::Windows || f.path != RUNTIME_LOG);
    let program = list.files.iter().find(|f| f.path == info.program);
    let program = program.filter(|_| check_path(&info.program).is_ok());
    let Some(program) = program else {
        return Err(bad(format!("the program {:?} is missing", info.program)));
    };
    if platform == Platform::Macos && !program.executable {
        return Err(bad(format!("{:?} is not marked as a program", info.program)));
    }
    if platform == Platform::Windows && !list.links.is_empty() {
        return Err(bad(format!("{:?} is a link", list.links[0].path)));
    }
    Ok(Runtime { info, files, list })
}

/// Days since 1970-01-01, or `None` when it is not a date.
pub fn days(date: &str) -> Option<i64> {
    let ok = date.len() == 10
        && date
            .bytes()
            .enumerate()
            .all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() });
    if !ok {
        return None;
    }
    let n = |r: std::ops::Range<usize>| date[r].parse::<i64>().ok();
    let (y, m, d) = (n(0..4)?, n(5..7)?, n(8..10)?);
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let length = [31, 28 + leap as i64, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if y < 1970 || !(1..=12).contains(&m) || !(1..=length[m as usize - 1]).contains(&d) {
        return None;
    }
    // Leap days before 1 January of year y.
    let leaps = |y: i64| (y - 1) / 4 - (y - 1) / 100 + (y - 1) / 400;
    let before: i64 = length[..m as usize - 1].iter().sum();
    Some((y - 1970) * 365 + leaps(y) - leaps(1970) + before + d - 1)
}
