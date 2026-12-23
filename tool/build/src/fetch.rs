//! Scripts that an import map takes from another server (unpkg, jsdelivr, esm.sh). A sealed game loads none, so with `--fetch` they are
//! downloaded once into the game. What came is kept beside the game with its hash (`fetched.json`, `fetched/`), and every later build
//! uses exactly those bytes, without a network.

use crate::{At, Error, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const RECORD: &str = "fetched.json";
const CACHE: &str = "fetched";
/// A library of a game has far fewer files; more means that something leads in a circle.
const MOST: usize = 500;
const LARGEST: usize = 32 << 20;

#[derive(Serialize, Deserialize, Clone)]
struct Entry {
    sha256: String,
    /// The address after redirects: the script's own imports start from it.
    from: String,
}

pub struct Fetched {
    dir: PathBuf,
    record: BTreeMap<String, Entry>,
    /// `--fetch` was given: what is not recorded yet may be downloaded.
    allowed: bool,
    changed: bool,
    used: usize,
}

/// One script from another server.
pub struct Script {
    pub from: String,
    pub text: String,
}

fn hash(data: &[u8]) -> String {
    hex::encode(Sha256::digest(data))
}

/// The file of the game that holds the script from `url`.
pub fn file_of(url: &str) -> String {
    let path = url.split(['?', '#']).next().unwrap_or(url);
    let last = path.trim_end_matches('/').rsplit('/').next().unwrap_or_default();
    let stem = last.strip_suffix(".js").or_else(|| last.strip_suffix(".mjs")).unwrap_or(last);
    let stem: String = stem
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || "@._-".contains(c) { c } else { '_' })
        .take(40)
        .collect();
    format!("ignis-cdn/{stem}-{}.js", &hash(url.as_bytes())[..10])
}

impl Fetched {
    pub fn open(dir: &Path, allowed: bool) -> Result<Self> {
        let path = dir.join(RECORD);
        let record = match fs::read(&path) {
            Ok(data) => serde_json::from_slice(&data)
                .map_err(|e| Error::Option(format!("{}: {e} (delete it to fetch again)", path.display())))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
            Err(e) => return Err(e).at(&path),
        };
        Ok(Self { dir: dir.into(), record, allowed, changed: false, used: 0 })
    }

    pub fn allowed(&self) -> bool {
        self.allowed
    }

    /// How many scripts were taken, for the message.
    pub fn used(&self) -> usize {
        self.used
    }

    /// The script at `url`; `None` when it is not recorded and may not be downloaded. The error is a sentence about `url`.
    pub fn get(&mut self, url: &str) -> std::result::Result<Option<Script>, String> {
        if !url.starts_with("https://") {
            return Err(format!("{url}: only https addresses are fetched"));
        }
        let known = self.record.get(url).cloned();
        if let Some(entry) = &known
            && let Ok(data) = fs::read(self.dir.join(CACHE).join(&entry.sha256))
            && hash(&data) == entry.sha256
        {
            return self.script(data, entry.from.clone(), url);
        }
        if !self.allowed {
            return Ok(None);
        }
        if self.used >= MOST {
            return Err(format!("{url}: more than {MOST} scripts from other servers"));
        }
        let (data, from) = self.download(url)?;
        let sha256 = hash(&data);
        if let Some(entry) = &known
            && entry.sha256 != sha256
        {
            return Err(format!(
                "{url} is not what it was when {RECORD} was written: delete {} to take the new one",
                self.dir.join(RECORD).display()
            ));
        }
        let cache = self.dir.join(CACHE);
        fs::create_dir_all(&cache)
            .and_then(|()| fs::write(cache.join(&sha256), &data))
            .map_err(|e| format!("{}: {e}", cache.display()))?;
        self.record.insert(url.into(), Entry { sha256, from: from.clone() });
        self.changed = true;
        self.script(data, from, url)
    }

    fn script(
        &mut self,
        data: Vec<u8>,
        from: String,
        url: &str,
    ) -> std::result::Result<Option<Script>, String> {
        self.used += 1;
        let text = String::from_utf8(data).map_err(|_| format!("{url} is not a script"))?;
        Ok(Some(Script { from, text }))
    }

    /// With the curl of the system (Windows, macOS and Linux have one): https only, also after redirects.
    fn download(&self, url: &str) -> std::result::Result<(Vec<u8>, String), String> {
        fs::create_dir_all(&self.dir).map_err(|e| format!("{}: {e}", self.dir.display()))?;
        let to = self.dir.join(".fetching");
        println!("fetching {url}");
        let out = Command::new("curl")
            .args([
                "-fsSL",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "--max-time",
                "60",
                "--max-redirs",
                "5",
            ])
            .args(["--max-filesize", &LARGEST.to_string(), "--write-out", "%{url_effective}", "--output"])
            .arg(&to)
            .arg("--")
            .arg(url)
            .output()
            .map_err(|e| format!("{url}: curl did not start ({e})"))?;
        if !out.status.success() {
            let why = String::from_utf8_lossy(&out.stderr);
            return Err(format!("{url} could not be fetched: {}", why.trim()));
        }
        let data = fs::read(&to).map_err(|e| format!("{url}: {e}"))?;
        let _ = fs::remove_file(&to);
        Ok((data, String::from_utf8_lossy(&out.stdout).into_owned()))
    }

    pub fn save(&self) -> Result<()> {
        if self.changed {
            let path = self.dir.join(RECORD);
            let text =
                serde_json::to_string_pretty(&self.record).map_err(|e| Error::Option(e.to_string()))?;
            fs::write(&path, text + "\n").at(&path)?;
        }
        Ok(())
    }
}
