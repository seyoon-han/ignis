//! `ignis.game.json`, written by the studio. Every value ends up in a file name, a script, a plist or
//! a security decision, so each one has a narrow set of allowed forms and everything else is refused.

use crate::{Error, Result};
use ignis_pack::manifest::check_path;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Game {
    pub format: u32,
    /// Reverse domain name. Bundle identifier on macOS, name of the data folder on both systems.
    pub id: String,
    /// What the player sees.
    pub name: String,
    /// Only ever goes up.
    pub version: u64,
    pub display_version: String,
    /// Square PNG next to `ignis.game.json`.
    pub icon: String,
    /// The first page, or a list: the first page, then the files the game needs at once after it.
    /// `ignis build` puts them together at the front of the package.
    #[serde(default = "index_html")]
    pub start: Start,
    /// Exact Chromium version of the runtime, never "latest".
    pub runtime: String,
    #[serde(default)]
    pub window: Window,
    /// The only servers the game may talk to, as origins. None without the field.
    #[serde(default)]
    pub servers: Vec<String>,
    #[serde(default)]
    pub graphics: Graphics,
    pub guard: Guard,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steam: Option<Steam>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub epic: Option<Epic>,
    /// What `shop.unlock()` may name. The same names stand in the settings of each shop.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub achievements: Vec<String>,
    /// Address of the `update.json` of the newest build, for a game that is installed in the browser: the
    /// browser asks there about once a day. Not used by a stand-alone program: its store updates it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Window {
    pub width: u32,
    pub height: u32,
    pub mode: WindowMode,
    pub resizable: bool,
}

impl Default for Window {
    fn default() -> Self {
        Self { width: 1280, height: 720, mode: WindowMode::Windowed, resizable: true }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WindowMode {
    Windowed,
    Fullscreen,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Graphics {
    /// What any web page gets.
    #[default]
    Standard,
    /// The game tier of browser patch 0001.
    Game,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Guard {
    /// Signed and checked, not encrypted.
    Signed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Steam {
    pub app_id: u32,
    pub depots: Depots,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Depots {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub windows: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub macos: Option<u32>,
}

/// The ids of the game in Epic's Developer Portal. Nothing here is a secret: the key of the upload tool never
/// stands in this file, and what `login` calls `client_secret` ships inside every game that signs in with Epic.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Epic {
    pub organization: String,
    pub product: String,
    pub artifacts: Artifacts,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login: Option<EpicLogin>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Artifacts {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub windows: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub macos: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EpicLogin {
    /// A client with the policy "GameClient", never "TrustedServer".
    pub client: String,
    pub client_secret: String,
    /// The Epic launcher names one of these at the start. Another one is not believed.
    pub sandboxes: Vec<Sandbox>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sandbox {
    pub sandbox: String,
    pub deployment: String,
}

/// `"start": "index.html"` or `"start": ["index.html", "game.wasm", "level1.pak"]`.
#[derive(Debug, Clone, PartialEq)]
pub struct Start {
    pub page: String,
    pub files: Vec<String>,
}

/// Keeps the signed record small.
const MAX_ACHIEVEMENTS: usize = 500;

/// More would not make a start faster.
const MAX_START_FILES: usize = 1000;

impl Serialize for Start {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        if self.files.is_empty() {
            s.serialize_str(&self.page)
        } else {
            let all: Vec<&String> = std::iter::once(&self.page).chain(&self.files).collect();
            all.serialize(s)
        }
    }
}

impl<'de> Deserialize<'de> for Start {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Form {
            Page(String),
            List(Vec<String>),
        }
        match Form::deserialize(d)? {
            Form::Page(page) => Ok(Start { page, files: vec![] }),
            Form::List(mut all) if !all.is_empty() => {
                let page = all.remove(0);
                Ok(Start { page, files: all })
            }
            Form::List(_) => Err(serde::de::Error::custom("start: the list is empty")),
        }
    }
}

fn index_html() -> Start {
    Start { page: "index.html".into(), files: vec![] }
}

fn bad<T>(field: &'static str, why: impl Into<String>) -> Result<T> {
    Err(Error::Manifest { field, why: why.into() })
}

impl Game {
    pub fn parse(json: &[u8]) -> Result<Self> {
        // Editors and Windows PowerShell put a byte order mark in front of UTF-8.
        let json = json.strip_prefix(b"\xef\xbb\xbf").unwrap_or(json);
        if json.starts_with(b"\xff\xfe") || json.starts_with(b"\xfe\xff") {
            return Err(Error::Manifest { field: "file", why: "is UTF-16: save it as UTF-8".into() });
        }
        let g: Game = serde_json::from_slice(json)
            .map_err(|e| Error::Manifest { field: "file", why: e.to_string() })?;
        g.validate()?;
        Ok(g)
    }

    /// File name of the program, without extension: the last part of the id, so always plain ASCII.
    pub fn program(&self) -> &str {
        self.id.rsplit('.').next().expect("rsplit gives at least one part")
    }

    pub fn validate(&self) -> Result<()> {
        if self.format != 1 {
            return bad("format", format!("{} is not 1", self.format));
        }
        check_id(&self.id)?;
        check_name(&self.name)?;
        // Chromium's JSON reader keeps whole numbers in 32 bits.
        if !(1..=i32::MAX as u64).contains(&self.version) {
            return bad("version", "must be from 1 to 2147483647");
        }
        if !dotted_numbers(&self.display_version, 1..=3) {
            return bad("display_version", "must look like 1, 1.2 or 1.2.3");
        }
        if check_path(&self.icon).is_err() || !self.icon.ends_with(".png") {
            return bad("icon", "must be a plain relative path to a .png file");
        }
        if check_path(&self.start.page).is_err() || !self.start.page.ends_with(".html") {
            return bad("start", "must be a plain relative path to a .html file in the web build");
        }
        if self.start.files.len() > MAX_START_FILES {
            return bad("start", format!("lists more than {MAX_START_FILES} files"));
        }
        let mut listed = BTreeSet::from([&self.start.page]);
        for f in &self.start.files {
            if check_path(f).is_err() {
                return bad(
                    "start",
                    format!("{f:?} is not a plain relative path to a file in the web build"),
                );
            }
            if !listed.insert(f) {
                return bad("start", format!("{f:?} is there twice"));
            }
        }
        if !dotted_numbers(&self.runtime, 4..=4) {
            return bad("runtime", "must be one exact version such as 159.0.8154.113");
        }
        let w = &self.window;
        if !(320..=16384).contains(&w.width) || !(240..=16384).contains(&w.height) {
            return bad("window", format!("{} x {} is not a usable size", w.width, w.height));
        }
        if self.servers.len() > 64 {
            return bad("servers", "more than 64");
        }
        let mut seen = BTreeSet::new();
        for s in &self.servers {
            check_origin(s).or_else(|why| bad("servers", format!("{s:?}: {why}")))?;
            if !seen.insert(s) {
                return bad("servers", format!("{s:?} is there twice"));
            }
        }
        if let Some(url) = &self.update {
            check_address(url).or_else(|why| bad("update", format!("{url:?}: {why}")))?;
        }
        if let Some(s) = &self.steam {
            let ids: Vec<u32> =
                [Some(s.app_id), s.depots.windows, s.depots.macos].into_iter().flatten().collect();
            if ids.contains(&0) || ids.iter().collect::<BTreeSet<_>>().len() != ids.len() {
                return bad("steam", "app and depot ids must be different and not 0");
            }
        }
        if let Some(e) = &self.epic {
            check_epic(e)?;
        }
        if self.achievements.len() > MAX_ACHIEVEMENTS {
            return bad("achievements", format!("more than {MAX_ACHIEVEMENTS}"));
        }
        let mut names = BTreeSet::new();
        for a in &self.achievements {
            if !(1..=64).contains(&a.len()) || !a.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                return bad("achievements", format!("{a:?}: 1 to 64 letters, digits and _"));
            }
            if !names.insert(a) {
                return bad("achievements", format!("{a:?} is there twice"));
            }
        }
        Ok(())
    }
}

/// The ids end up on the command line of Epic's upload tool.
fn check_epic(e: &Epic) -> Result<()> {
    let id = |s: &String| {
        (1..=64).contains(&s.len())
            && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            && s.as_bytes()[0].is_ascii_alphanumeric()
    };
    let artifacts: Vec<&String> = [&e.artifacts.windows, &e.artifacts.macos].into_iter().flatten().collect();
    if !id(&e.organization) || !id(&e.product) || !artifacts.iter().all(|a| id(a)) {
        return bad("epic", "an id has 1 to 64 letters, digits, - and _");
    }
    if artifacts.len() == 2 && artifacts[0] == artifacts[1] {
        return bad("epic.artifacts", "Windows and macOS need an artifact each");
    }
    let Some(l) = &e.login else { return Ok(()) };
    let secret = |s: &str| (1..=128).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=-_".contains(&b));
    if !id(&l.client) || !secret(&l.client_secret) {
        return bad("epic.login", "client and client_secret must be the ones of the Developer Portal");
    }
    let mut seen = BTreeSet::new();
    if !(1..=8).contains(&l.sandboxes.len()) || !l.sandboxes.iter().all(|s| id(&s.sandbox) && id(&s.deployment) && seen.insert(&s.sandbox)) {
        return bad("epic.login.sandboxes", "1 to 8 different sandboxes, each with its deployment");
    }
    Ok(())
}

fn check_id(id: &str) -> Result<()> {
    let part_ok = |p: &str| {
        !p.is_empty()
            && p.len() <= 40
            && p.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            && !p.starts_with('-')
            && !p.ends_with('-')
    };
    let parts: Vec<&str> = id.split('.').collect();
    // Each part is checked as a path too: "con.example" and a program called "nul" do not work.
    if !(2..=6).contains(&parts.len()) || !parts.iter().all(|p| part_ok(p) && check_path(p).is_ok()) {
        return bad("id", "must look like com.studio.game (small letters, digits, -)");
    }
    Ok(())
}

fn check_name(name: &str) -> Result<()> {
    // Characters that change how the text around them is shown, or are not shown at all.
    let hidden = |c: char| {
        matches!(c, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}')
    };
    let n = name.chars().count();
    if n == 0 || n > 60 || name.trim() != name || name.contains('/') {
        return bad("name", "must have 1 to 60 characters, no / and no space at the ends");
    }
    // The name is written into file properties on Windows, which cannot carry these.
    if let Some(c) = name.chars().find(|c| r#"\:*?"<>|"#.contains(*c)) {
        return bad("name", &format!("must not contain {c}; for quotation marks use “ ” or '"));
    }
    if name.chars().any(hidden) || check_path(name).is_err() {
        return bad("name", "contains a character or word that is not allowed");
    }
    Ok(())
}

fn dotted_numbers(s: &str, parts: std::ops::RangeInclusive<usize>) -> bool {
    let number = |p: &str| {
        (1..=5).contains(&p.len())
            && p.bytes().all(|b| b.is_ascii_digit())
            && (p == "0" || !p.starts_with('0'))
    };
    parts.contains(&s.split('.').count()) && s.split('.').all(number)
}

/// One file on a public server: `https://host/path`, without a query and in one spelling.
fn check_address(s: &str) -> std::result::Result<(), &'static str> {
    let slash = s.get(8..).and_then(|rest| rest.find('/')).ok_or("must look like https://example.com/my-game/update.json")?;
    let (origin, path) = s.split_at(8 + slash);
    if !origin.starts_with("https://") {
        return Err("must start with https://");
    }
    check_origin(origin)?;
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"-._~/".contains(&b);
    if s.len() > 500 || path.ends_with('/') || !path.bytes().all(plain) || path[1..].split('/').any(|p| matches!(p, "" | "." | "..")) {
        return Err("the path must name a file, with letters, digits and - . _ ~ only");
    }
    Ok(())
}

/// Exactly `https://host` or `wss://host`, with a port if it is not 443. One spelling per server, so
/// that the runtime can compare text.
pub fn check_origin(s: &str) -> std::result::Result<(), &'static str> {
    let rest = s
        .strip_prefix("https://")
        .or_else(|| s.strip_prefix("wss://"))
        .ok_or("must start with https:// or wss://")?;
    let (host, port) = match rest.split_once(':') {
        Some((h, p)) => (h, Some(p)),
        None => (rest, None),
    };
    if let Some(p) = port {
        let value = p.parse::<u16>().map_err(|_| "bad port")?;
        if value == 0 || value == 443 || value.to_string() != p {
            return Err("bad port (443 must be left out)");
        }
    }
    let label = |l: &str| {
        (1..=63).contains(&l.len())
            && l.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            && !l.starts_with('-')
            && !l.ends_with('-')
    };
    let labels: Vec<&str> = host.split('.').collect();
    if host.len() > 253 || !labels.iter().all(|l| label(l)) {
        return Err("only a full host name in small letters; no path, user, * or IPv6 address");
    }
    let last = labels[labels.len() - 1];
    if labels.len() < 2 || matches!(last, "local" | "localhost" | "internal" | "localdomain") {
        return Err("must be a public host name");
    }
    if !last.bytes().any(|b| b.is_ascii_lowercase()) {
        return Err("IP addresses are not allowed");
    }
    Ok(())
}
