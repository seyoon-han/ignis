//! `ignis check <folder>`: what would not work once the game is a sealed package. It reads the files, it
//! does not run them: an address that the code puts together at run time is not seen.

use crate::web::WebFile;
use crate::{explain, icon, secrets, web};
use ignis_record::game::Game;
use regex::Regex;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

pub struct Finding {
    /// False for a warning: the package works, or may work.
    pub error: bool,
    /// File and line.
    pub at: String,
    pub what: String,
}

/// Larger files are read whole for every request: a sealed game gets no parts of a file.
const BIG: u64 = 64 << 20;
/// Nothing in a page can hold more in one piece.
const TOO_BIG: u64 = 2 << 30;
/// The package's list of files holds at most 1 MB.
const MAX_FILES: usize = 8000;

#[derive(Default)]
struct Report(Vec<Finding>);

impl Report {
    fn add(&mut self, error: bool, at: impl Into<String>, what: impl Into<String>) {
        let f = Finding { error, at: at.into(), what: what.into() };
        if !self.0.iter().any(|g| g.at == f.at && g.what == f.what) {
            self.0.push(f);
        }
    }
}

pub fn check(dir: &Path) -> Vec<Finding> {
    check_web(dir, &dir.join("web"), "web/", true)
}

/// `check`, with the web files somewhere else (a fitted copy of an export) and shown as `shown` before their
/// names. Without `manifest`, a folder that has no `ignis.game.json` yet is not an error.
pub fn check_web(dir: &Path, root: &Path, shown: &str, manifest_wanted: bool) -> Vec<Finding> {
    let mut r = Report::default();
    let manifest = dir.join("ignis.game.json");
    let game = match fs::read(&manifest) {
        Err(e) if !manifest_wanted && e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            let why = format!("{e}: every game has one (`ignis new` writes it; PACKAGING.md lists the fields)");
            r.add(true, "ignis.game.json", why);
            None
        }
        Ok(data) => match Game::parse(&data) {
            Ok(g) => Some(g),
            Err(e) => {
                r.add(true, "ignis.game.json", explain(&e.to_string()));
                None
            }
        },
    };
    if let Some(g) = &game {
        match fs::read(dir.join(&g.icon)) {
            Err(e) => {
                let why = format!("{e}: put a square PNG of 256, 512 or 1024 pixels beside ignis.game.json");
                r.add(true, g.icon.clone(), why);
            }
            Ok(data) => {
                if let Err(e) = icon::convert(&data) {
                    r.add(true, g.icon.clone(), e.to_string());
                }
            }
        }
    }
    if !root.is_dir() {
        r.add(true, "web/", "no such folder: the game's files (index.html, scripts, pictures) go in web/");
        return r.0;
    }
    let files = match web::read(root) {
        Ok(b) => b.files,
        Err(e) => {
            r.add(true, shown, e.to_string());
            return r.0;
        }
    };
    if let Some(g) = &game {
        for name in std::iter::once(&g.start.page).chain(&g.start.files) {
            if !files.iter().any(|f| &f.name == name) {
                r.add(true, format!("{shown}{name}"), "named in \"start\" of ignis.game.json and not there");
            }
        }
    }
    sizes(&mut r, &files, shown);
    match secrets::scan(&files, &[], &[]) {
        Ok(scan) => {
            for f in scan.refused {
                let why = format!("looks like a secret ({}): everybody who has the game can read it", f.rule);
                r.add(true, format!("{shown}{} byte {}", f.file, f.offset), why);
            }
        }
        Err(e) => r.add(true, shown, e.to_string()),
    }
    scripts(&mut r, &files, game.as_ref().map_or(&[][..], |g| &g.servers), shown);
    r.0
}

fn sizes(r: &mut Report, files: &[WebFile], shown: &str) {
    if files.len() > MAX_FILES {
        r.add(true, shown, format!("{} files: a package holds about {MAX_FILES}; put some together", files.len()));
    }
    let tooling = files.iter().filter(|f| f.name.split('/').any(|p| p == "node_modules")).count();
    if tooling > 0 {
        let why = format!("{tooling} files of node_modules are in the game: copy only what the game loads");
        r.add(false, shown, why);
    }
    for f in files {
        let at = format!("{shown}{}", f.name);
        if f.name.ends_with(".secret") {
            r.add(true, at, "a signing key must never be inside the game: move it beside ignis.game.json");
        } else if f.size > TOO_BIG {
            r.add(true, at, format!("{} MB: too big to load in one piece; cut it into parts", f.size >> 20));
        } else if f.size > BIG {
            let why = format!("{} MB: a sealed game reads a file whole each time it is asked for", f.size >> 20);
            r.add(false, at, why);
        }
    }
}

/// Comments become spaces; lines stay where they are.
fn code(text: &str, html: bool) -> String {
    let b = text.as_bytes();
    let mut out = b.to_vec();
    let mut blank = |from: usize, to: usize| {
        out[from..to].iter_mut().filter(|c| **c != b'\n').for_each(|c| *c = b' ');
    };
    let (mut i, mut quote) = (0, None);
    let end_of = |from: usize, what: &str| text.get(from..).and_then(|t| t.find(what)).map_or(b.len(), |n| from + n);
    while i < b.len() {
        if html {
            if b[i..].starts_with(b"<!--") {
                let to = (end_of(i + 4, "-->") + 3).min(b.len());
                blank(i, to);
                i = to;
            } else {
                i += 1;
            }
            continue;
        }
        match quote {
            Some(_) if b[i] == b'\\' => i += 2,
            // Only a template string goes over a line end.
            Some(q) if b[i] == q || (b[i] == b'\n' && q != b'`') => (quote, i) = (None, i + 1),
            Some(_) => i += 1,
            None if b[i..].starts_with(b"//") => {
                let to = end_of(i, "\n");
                blank(i, to);
                i = to;
            }
            None if b[i..].starts_with(b"/*") => {
                let to = (end_of(i + 2, "*/") + 2).min(b.len());
                blank(i, to);
                i = to;
            }
            // An escaped character, as in a regular expression.
            None if b[i] == b'\\' => i += 2,
            None => {
                quote = matches!(b[i], b'"' | b'\'' | b'`').then_some(b[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("pattern of this file")
}

fn scripts(r: &mut Report, files: &[WebFile], servers: &[String], shown: &str) {
    let names: BTreeSet<&str> = files.iter().map(|f| f.name.as_str()).collect();
    let listed = |url: &str| {
        let url = if url.starts_with("//") { format!("https:{url}") } else { url.to_string() };
        servers.iter().any(|s| url == *s || url.starts_with(&format!("{s}/")) || url.starts_with(&format!("{s}?")))
    };
    let tag = re(r#"(?is)<(script|link|img|audio|video|source|iframe|track)\b([^<>]*)>"#);
    let address = re(r#"(?i)\s(?:src|href)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>"']+))"#);
    let inline = re(r#"(?is)<script\b([^<>]*)>(.*?)</script>"#);
    let handler = re(r#"(?i)<[a-z][^<>]*\s(on[a-z]+)\s*=\s*["']"#);
    let remote_code = re(concat!(
        r#"(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s+|\bimportScripts\s*\(\s*|\bnew\s+(?:Shared)?Worker\s*\(\s*)"#,
        r#"["'`]((?:https?:)?//[^"'`\s]+)"#
    ));
    let fixed_import = re(r#"(?m)^\s*(?:import|export)\b(?:[\w$*{}\s,]*?\bfrom\b)?\s*["']([^"'\s]+)["']"#);
    let any_address = re(r#"["'`(]\s*((?:https?|wss?)://[A-Za-z0-9.\-\[\]:]+[^"'`)\s]*)"#);
    let style_address = re(r#"(?:url\(\s*["']?|@import\s+["'])((?:https?:)?//[^"')\s]+)"#);
    let refused: [(bool, Regex, &str); 4] = [
        (true, re(r#"serviceWorker\s*\??\.\s*register\b"#), "a sealed game has no service worker (all its files are on disk already): remove it"),
        (false, re(r#"(?:^|[^\w$.])eval\s*\("#), "eval: a sealed game runs no code made from text"),
        (false, re(r#"\bnew\s+Function\s*\("#), "new Function: a sealed game runs no code made from text"),
        (false, re(r#"\b(?:getUserMedia|getDisplayMedia|requestMIDIAccess)\s*\(|\bgeolocation\s*\.|\bNotification\s*\.\s*requestPermission"#), "a sealed game is not given camera, microphone, screen, location, MIDI or notifications"),
    ];
    let needs_policy = re(r#"\bnew\s+(?:Shared)?Worker\s*\("#);
    let from_text = re(r#"\bcreateObjectURL\s*\(\s*new\s+Blob\b"#);
    let writes_html = re(r#"\.(?:inner|outer)HTML\s*\+?=|\binsertAdjacentHTML\s*\(|\bdocument\s*\.\s*write\s*\("#);
    let (mut policy, mut html_policy, mut worker_at, mut html_at) = (false, false, None, None);

    for f in files {
        let kind = f.name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        if !matches!(kind.as_str(), "html" | "htm" | "js" | "mjs" | "css" | "svg") || f.size > 8 << 20 {
            continue;
        }
        let Ok(data) = fs::read(&f.path) else { continue };
        let html = matches!(kind.as_str(), "html" | "htm" | "svg");
        let text = code(&String::from_utf8_lossy(&data), html);
        let at = |offset: usize| format!("{shown}{}:{}", f.name, 1 + text[..offset].matches('\n').count());
        policy |= text.contains("trustedTypes");
        html_policy |= text.contains("createHTML");
        // A file that another file names, resolved as the browser resolves it.
        let missing = |r: &mut Report, to: &str, offset: usize| {
            let to = to.split(['?', '#']).next().unwrap_or("");
            if to.is_empty() || to.contains(':') || to.contains('%') || to.contains("${") {
                return;
            }
            let mut parts: Vec<&str> = if to.starts_with('/') { vec![] } else { f.name.split('/').collect() };
            parts.pop();
            for p in to.split('/') {
                match p {
                    "" | "." => {}
                    ".." => drop(parts.pop()),
                    p => parts.push(p),
                }
            }
            let full = parts.join("/");
            if !names.contains(full.as_str()) && !to.ends_with('/') {
                let close = names.iter().find(|n| n.eq_ignore_ascii_case(&full));
                let mut hint = close.map_or(String::new(), |n| format!(" (there is {n:?}: capital letters count in a package)"));
                // "/my-game/assets/a.js" of an export that was built to lie in a folder of a web server.
                let mut rest = full.as_str();
                while let (true, Some((_, below))) = (to.starts_with('/') && hint.is_empty(), rest.split_once('/')) {
                    if names.contains(below) {
                        hint = " (the game was built to lie in a folder of a web server: build it with a relative base, in Vite `base: './'`, in webpack `output.publicPath: 'auto'`)".into();
                    }
                    rest = below;
                }
                r.add(true, at(offset), format!("{to:?} is not in the game{hint}"));
            }
        };

        if html {
            for c in inline.captures_iter(&text) {
                let (attributes, body) = (&c[1], c[2].trim());
                let data = attributes.contains("application/json") || attributes.contains("application/ld+json");
                if body.is_empty() || data || address.is_match(attributes) {
                    continue;
                }
                let why = if attributes.contains("importmap") {
                    "an import map is a script inside the page, which a sealed game does not run: `ignis build <folder>` resolves it, this form of build does not"
                } else {
                    "a sealed game runs no script written inside the page: move it into a .js file"
                };
                r.add(true, at(c.get(0).expect("whole match").start()), why);
            }
            for c in handler.captures_iter(&text) {
                let why = format!("{}=: a sealed game runs no script inside the page: use addEventListener in a .js file", &c[1]);
                r.add(true, at(c.get(1).expect("group of the pattern").start()), why);
            }
            for c in tag.captures_iter(&text) {
                let (name, attributes) = (c[1].to_ascii_lowercase(), &c[2]);
                let Some(a) = address.captures(attributes) else { continue };
                let url = (1..4).find_map(|i| a.get(i)).map_or("", |m| m.as_str());
                let offset = c.get(0).expect("whole match").start();
                let outside = url.starts_with("//") || url.starts_with("http:") || url.starts_with("https:");
                if name == "link" && outside && !attributes.contains("stylesheet") && !attributes.contains("preload") {
                    continue;
                }
                let media = matches!(name.as_str(), "img" | "audio" | "video" | "source" | "iframe" | "track");
                if outside && !(media && listed(url)) {
                    let why = if media {
                        format!("{url}: outside the package and not in \"servers\": put the file into web/")
                    } else {
                        format!("{url}: scripts and styles come only from the package: put the file into web/")
                    };
                    r.add(true, at(offset), why);
                } else if !outside {
                    missing(r, url, offset);
                }
            }
        }
        if kind == "css" || html {
            for c in style_address.captures_iter(&text) {
                if !listed(&c[1]) {
                    let why = format!("{}: outside the package: put the file into web/", &c[1]);
                    r.add(true, at(c.get(1).expect("group of the pattern").start()), why);
                }
            }
            if kind == "css" {
                continue;
            }
        }
        let mut seen = BTreeSet::new();
        for c in remote_code.captures_iter(&text) {
            let m = c.get(1).expect("group of the pattern");
            seen.insert(m.start());
            r.add(true, at(m.start()), format!("{}: code from outside the package never runs: put the file into web/", &c[1]));
        }
        if !html {
            // The imports as the parser reads them; a text that it cannot read is looked through line by line.
            let fixed: Vec<(String, usize)> = match crate::importmap::imports(&text) {
                Some(all) => all.into_iter().filter(|i| !i.dynamic).filter_map(|i| Some((i.name?, i.at.start as usize + 1))).collect(),
                None => fixed_import
                    .captures_iter(&text)
                    .filter_map(|c| c.get(1).map(|m| (m.as_str().to_string(), m.start())))
                    .collect(),
            };
            for (to, offset) in fixed.iter().map(|(to, offset)| (to.as_str(), *offset)) {
                if to.starts_with('.') || to.starts_with('/') {
                    missing(r, to, offset);
                } else if !to.contains(':') {
                    let why = format!("import {to:?}: a browser finds a module by its path or by an import map, and no map names this one: add it to the map of the page, or import \"./...\"");
                    r.add(true, at(offset), why);
                }
            }
        }
        for c in any_address.captures_iter(&text) {
            let m = c.get(1).expect("group of the pattern");
            let url = m.as_str();
            if seen.contains(&m.start()) || listed(url) || url.contains("//www.w3.org/") || url.contains("${") {
                continue;
            }
            let before = &text[m.start().saturating_sub(60)..m.start()];
            let asked = ["fetch(", "WebSocket(", "EventSource(", ".open("].iter().any(|w| before.contains(w));
            if asked {
                r.add(true, at(m.start()), format!("{url}: not in \"servers\" of ignis.game.json, so the game cannot reach it"));
            } else if !html {
                r.add(false, at(m.start()), format!("{url}: an address outside the package; only \"servers\" can be reached"));
            }
        }
        for (error, pattern, why) in &refused {
            for m in pattern.find_iter(&text) {
                r.add(*error, at(m.start()), *why);
            }
        }
        // Unity's loader keeps such a worker for files that ignis has unpacked already.
        let unity_loader = f.name.ends_with(".loader.js") && text.contains("createUnityInstance");
        // three.js decoder workers that are files of the game already (`loaders.rs`).
        let filed = files.iter().any(|f| f.name == crate::loaders::WORKERS_FILE)
            && (text.contains("'/* worker */'") || text.contains("\"/* worker */\""));
        if !unity_loader && !filed && needs_policy.is_match(&text) {
            if let Some(m) = from_text.find(&text) {
                let why = if f.name.contains("meshopt_decoder") {
                    "MeshoptDecoder works in a sealed game; its useWorkers() does not (it starts workers from a blob: address): leave that call out"
                } else {
                    "makes an address from text and starts workers: a sealed game runs no worker (or script) from a blob: address. Give such a worker a file of its own"
                };
                r.add(false, at(m.start()), why);
            }
        }
        if worker_at.is_none() {
            worker_at = needs_policy.find(&text).map(|m| at(m.start()));
        }
        if html_at.is_none() {
            html_at = writes_html.find(&text).map(|m| at(m.start()));
        }
    }
    if let (false, Some(at)) = (policy, worker_at) {
        r.add(true, at, "starts a worker: a sealed game refuses that without a Trusted Types policy. Run this first: globalThis.trustedTypes?.createPolicy('default', { createScriptURL: (url) => url });");
    }
    if let (false, Some(at)) = (html_policy, html_at) {
        r.add(true, at, "writes HTML from text: a sealed game refuses that. Use textContent or createElement, or add createHTML to a Trusted Types policy 'default'");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(files: &[(&str, &str)]) -> Vec<String> {
        let dir = tempfile::tempdir().unwrap();
        crate::scaffold::new_game(&dir.path().join("g"), "159.0.8154.113").unwrap();
        for (name, text) in files {
            fs::write(dir.path().join("g/web").join(name), text).unwrap();
        }
        check(&dir.path().join("g")).iter().map(|f| format!("{} {} {}", f.error, f.at, f.what)).collect()
    }

    #[test]
    fn a_missing_icon_a_big_file_and_a_key_are_named() {
        let dir = tempfile::tempdir().unwrap();
        let game = dir.path().join("g");
        crate::scaffold::new_game(&game, "159.0.8154.113").unwrap();
        fs::remove_file(game.join("icon.png")).unwrap();
        fs::write(game.join("web/g.secret"), "x").unwrap();
        // A sparse file: its length without its bytes. Above the warning limit.
        fs::File::create(game.join("web/level.pak")).unwrap().set_len(BIG + 1).unwrap();
        let all: Vec<(bool, String)> = check(&game).into_iter().map(|f| (f.error, f.at)).collect();
        for want in [(true, "icon.png"), (true, "web/g.secret"), (false, "web/level.pak")] {
            assert!(all.iter().any(|(error, at)| (*error, at.as_str()) == want), "{want:?} not in {all:?}");
        }
    }

    #[test]
    fn a_new_game_is_called_what_its_folder_is_called() {
        let dir = tempfile::tempdir().unwrap();
        for (folder, name, id) in [("my-game", "My Game", "com.example.my-game"), ("Zoe's game", "Zoe's Game", "com.example.zoe-s-game"), ("\u{ac8c}\u{c784}", "\u{ac8c}\u{c784}", "com.example.my-game")] {
            let game = dir.path().join(folder);
            crate::scaffold::new_game(&game, "159.0.8154.113").unwrap();
            let made = ignis_record::game::Game::parse(&std::fs::read(game.join("ignis.game.json")).unwrap()).unwrap();
            assert_eq!((made.name.as_str(), made.id.as_str()), (name, id), "{folder}");
        }
    }

    #[test]
    fn a_new_game_has_nothing_to_complain_about() {
        assert_eq!(found(&[]), Vec::<String>::new());
    }

    #[test]
    fn what_fails_in_a_package_is_named_with_file_and_line() {
        let all = found(&[
            ("a.html", "<script type=\"importmap\">{}</script>\n<img src=\"https://cdn.example/x.png\">\n<b onclick=\"x()\">\n<script src=\"gone.js\"></script>"),
            ("a.js", "import 'three';\nimport './Figure.js';\nnavigator.serviceWorker.register('s.js');\nfetch('https://api.example/x');\n// fetch('https://in.a.comment/')\n"),
        ]);
        for want in ["web/a.html:1", "web/a.html:2", "web/a.html:3", "web/a.html:4", "web/a.js:1", "web/a.js:2", "web/a.js:3", "web/a.js:4"] {
            assert!(all.iter().any(|f| f.starts_with(&format!("true {want} "))), "{want} not in {all:#?}");
        }
        assert!(!all.iter().any(|f| f.contains("comment")), "{all:#?}");
    }

    #[test]
    fn a_worker_needs_a_policy() {
        let without = "new Worker('w.js');";
        assert!(found(&[("game.js", without), ("w.js", "")]).iter().any(|f| f.contains("Trusted Types")));
    }
}
