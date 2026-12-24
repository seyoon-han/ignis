//! Finished web exports of engines and bundlers (Unity, Godot, Vite, webpack), made fit for a sealed game
//! without a step by the developer. The work is done on a copy; the developer's files are never changed, and
//! the rules of the page stay as they are.

use crate::fetch::{self, Fetched};
use crate::importmap::{self, ImportMap, resolve_url};
use crate::{At, Error, Result, loaders, web};
use regex::Regex;
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Unity,
    Godot,
    Other,
}

/// What a folder that the command line names holds, and where its parts go.
pub struct Project {
    /// Holds `ignis.game.json`, the key, `dist/` and `.ignis/`. For an export this is a folder beside it,
    /// because an engine or a bundler writes the export folder anew.
    pub dir: PathBuf,
    /// The developer's web files.
    pub source: PathBuf,
    /// What goes into the game: `source`, or the fitted copy of it.
    pub web: PathBuf,
    /// True when the folder named is a finished web export and not a game folder.
    pub export: bool,
    /// Set when `web` is a copy: the engine, and what was changed.
    pub fitted: Option<(Kind, Vec<String>)>,
    /// `--fetch`: scripts that an import map takes from another server may be downloaded.
    pub fetch: bool,
}

/// Marks the copy, so that only a folder that was made here is ever emptied.
const MARK: &str = "fitted by ignis; written anew each time\n";

pub fn open(folder: &Path) -> Result<Project> {
    open_with(folder, false)
}

/// `fetch` lets an import map's scripts from another server be downloaded (`fetch.rs`).
pub fn open_with(folder: &Path, fetch: bool) -> Result<Project> {
    open_at(folder, fetch, None)
}

/// `settings` is the folder of an `ignis.game.json` that is kept elsewhere than beside the export (`--game`):
/// the key, `dist/` and `.ignis/` go there too.
pub fn open_at(folder: &Path, fetch: bool, settings: Option<&Path>) -> Result<Project> {
    let folder = std::path::absolute(folder).at(folder)?;
    let named = folder.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let game_folder = folder.join("ignis.game.json").is_file() || folder.join("web").is_dir();
    let export = !game_folder && page_of(&folder).is_some();
    // A page with an import map runs as it is: it is not source that a bundler has still to build.
    if export
        && !has_import_map(&folder)
        && (folder.join("package.json").is_file() || folder.join("node_modules").is_dir())
    {
        return Err(Error::Option(format!(
            "{} is the source of a project: build it first (npm run build) and give the folder that comes out, mostly dist/",
            folder.display()
        )));
    }
    if let Some(of) = named.strip_suffix("-ignis")
        && !folder.join("web").is_dir()
        && folder.with_file_name(of).is_dir()
    {
        return Err(Error::Option(format!(
            "{} is where ignis keeps the key and settings of {of}: give that folder instead",
            folder.display()
        )));
    }
    if settings.is_some() && !export {
        let why = "--game goes with the folder of a finished web export (it has an index.html and no settings of its own)";
        return Err(Error::Option(why.into()));
    }
    let dir = match settings {
        Some(dir) => dir.to_path_buf(),
        None if export => folder.with_file_name(format!("{named}-ignis")),
        None => folder.clone(),
    };
    let source = if export { folder } else { folder.join("web") };
    let mut project = Project { dir, web: source.clone(), source, export, fitted: None, fetch };
    // A game folder is fitted only when it holds an engine's export; code that the developer writes is theirs.
    if project.source.is_dir()
        && (export || kind_of(&project.source) != Kind::Other || has_import_map(&project.source))
    {
        refit(&mut project)?;
    }
    Ok(project)
}

/// Writes the fitted copy again from the source.
pub fn refit(project: &mut Project) -> Result<()> {
    let work = project.dir.join(".ignis");
    let to = work.join("web");
    let mark = work.join("web.mark");
    if to.exists() {
        if fs::read_to_string(&mark).ok().as_deref() != Some(MARK) {
            return Err(Error::Option(format!("{} is in the way: move it", to.display())));
        }
        fs::remove_dir_all(&to).at(&to)?;
    }
    fs::create_dir_all(&work).at(&work)?;
    fs::write(&mark, MARK).at(&mark)?;
    let mut fetched = Fetched::open(&project.dir, project.fetch)?;
    project.fitted = Some(fit_with(&project.source, &to, &mut fetched)?);
    project.web = to;
    Ok(())
}

/// The first page of an export: `index.html`, or the one page of a Godot export with another name.
pub fn page_of(folder: &Path) -> Option<String> {
    if folder.join("index.html").is_file() {
        return Some("index.html".into());
    }
    let names: Vec<String> =
        fs::read_dir(folder).ok()?.flatten().filter_map(|e| e.file_name().into_string().ok()).collect();
    let mut pages = names
        .iter()
        .filter_map(|n| n.strip_suffix(".html"))
        .filter(|stem| names.iter().any(|n| n.strip_suffix(".pck") == Some(stem)));
    let one = pages.next()?;
    pages.next().is_none().then(|| format!("{one}.html"))
}

pub fn kind_of(web: &Path) -> Kind {
    let build = fs::read_dir(web.join("Build")).into_iter().flatten().flatten();
    for e in build {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.ends_with(".loader.js") || name == "UnityLoader.js" {
            return Kind::Unity;
        }
    }
    let godot = page_of(web)
        .and_then(|p| fs::read_to_string(web.join(p)).ok())
        .is_some_and(|t| t.contains("GODOT_CONFIG"));
    if godot { Kind::Godot } else { Kind::Other }
}

/// Copies `source` to `to` and changes the copy. Says what it changed.
pub fn fit(source: &Path, to: &Path) -> Result<(Kind, Vec<String>)> {
    // No folder to keep downloads in: none are made.
    fit_with(source, to, &mut Fetched::open(&to.join("nothing-recorded"), false)?)
}

fn fit_with(source: &Path, to: &Path, fetched: &mut Fetched) -> Result<(Kind, Vec<String>)> {
    let kind = kind_of(source);
    let mut names = vec![];
    let (files, left_out) = sources(source)?;
    for f in &files {
        let target = to.join(&f.name);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).at(parent)?;
        }
        fs::copy(&f.path, &target).at(&f.path)?;
        names.push(f.name.clone());
    }
    let changes = left_out.iter().map(|f| format!("left out: {f}")).collect();
    let mut copy = Copy { root: to, names, changes };
    match kind {
        Kind::Unity => unity(&mut copy)?,
        Kind::Godot => godot(&mut copy)?,
        Kind::Other => {}
    }
    inline_scripts(&mut copy)?;
    import_maps(&mut copy, fetched)?;
    loader_workers(&mut copy)?;
    trusted_types(&mut copy)?;
    Ok((kind, copy.changes))
}

struct Copy<'a> {
    root: &'a Path,
    names: Vec<String>,
    changes: Vec<String>,
}

impl Copy<'_> {
    fn path(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }

    /// The text of a file; `None` when it is not UTF-8.
    fn text(&self, name: &str) -> Result<Option<String>> {
        let path = self.path(name);
        Ok(String::from_utf8(fs::read(&path).at(&path)?).ok())
    }

    fn write(&mut self, name: &str, data: &str) -> Result<()> {
        let path = self.path(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).at(parent)?;
        }
        fs::write(&path, data).at(&path)?;
        if !self.names.iter().any(|n| n == name) {
            self.names.push(name.to_string());
        }
        Ok(())
    }

    fn ending(&self, ends: &[&str]) -> Vec<String> {
        self.names.iter().filter(|n| ends.iter().any(|e| n.ends_with(e))).cloned().collect()
    }
}

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("pattern of this file")
}

const PACKED: [&str; 3] = [".unityweb", ".br", ".gz"];

fn unity(copy: &mut Copy) -> Result<()> {
    let refuse = |why: String| Err(Error::Web(why));
    if copy.names.iter().any(|n| n == "Build/UnityLoader.js") {
        return refuse(
            "this export was made by Unity 2019 or older, which a sealed game cannot start: build it with Unity 2020 or newer"
                .into(),
        );
    }
    // The loader first: an export that cannot be fitted is refused before any work.
    let blob = re(
        r#"var\s+(\w+)\s*=\s*URL\.createObjectURL\(\s*new Blob\(\s*\[\s*\w+\s*\]\s*,\s*\{\s*type\s*:\s*["'](?:application|text)/javascript["']\s*\}\s*\)\s*\)\s*;"#,
    );
    let plain = re(r"\.src\s*=\s*\w+\.frameworkUrl\b");
    let config = re(r"\b(\w+)\.frameworkUrl\b");
    for name in copy.ending(&[".loader.js"]) {
        if !name.starts_with("Build/") {
            continue;
        }
        let Some(js) = copy.text(&name)? else { continue };
        let found: Vec<_> = blob.captures_iter(&js).collect();
        match (found.as_slice(), config.captures(&js)) {
            ([one], Some(config)) => {
                let new = format!("var {}={}.frameworkUrl;", &one[1], &config[1]);
                let whole = one.get(0).expect("whole match").range();
                let js = [&js[..whole.start], &new, &js[whole.end..]].concat();
                copy.write(&name, &js)?;
                copy.changes.push(format!(
                    "Unity: {name} now loads the framework from its own address, not from a blob: address (a sealed game runs no script from blob:)"
                ));
            }
            ([], _) if plain.is_match(&js) => {}
            _ => {
                return refuse(format!(
                    "{name}: this Unity loader starts the framework in a way that ignis does not know, so the sealed game would stay on the loading bar. \
                     Build with Unity 6 or 2022 with the default or minimal WebGL template and no changes to the loader. If it is one of these, send us this loader file"
                ));
            }
        }
    }

    let packed: Vec<String> = copy.ending(&PACKED).into_iter().filter(|n| n.starts_with("Build/")).collect();
    if !packed.is_empty() {
        let mut renamed = vec![];
        for name in &packed {
            let plain = PACKED.iter().find_map(|e| name.strip_suffix(e)).expect("ends in one of these");
            if copy.names.iter().any(|n| n == plain) {
                return refuse(format!("both {plain} and {name} are in the export: delete the old one"));
            }
            unpack(&copy.path(name), &copy.path(plain), name)?;
            let file = |n: &str| n.rsplit('/').next().unwrap_or(n).to_string();
            renamed.push((file(name), file(plain)));
            copy.names.retain(|n| n != name);
            copy.names.push(plain.to_string());
        }
        // Longest first: one name can be the end of another.
        renamed.sort_by_key(|(old, _)| std::cmp::Reverse(old.len()));
        let mut named = 0;
        for page in copy.ending(&[".html", ".js", ".json", ".webmanifest"]) {
            if page.starts_with("Build/") {
                continue;
            }
            let Some(mut text) = copy.text(&page)? else { continue };
            let before = named;
            for (old, new) in &renamed {
                named += text.matches(old.as_str()).count();
                text = text.replace(old.as_str(), new);
            }
            if named > before {
                copy.write(&page, &text)?;
            }
        }
        if named == 0 {
            return refuse(format!(
                "Build/ holds compressed files ({}), and no page names them, so ignis cannot point the page at the unpacked files: use Unity's default or minimal WebGL template, or set Compression Format to Disabled",
                packed.join(", ")
            ));
        }
        copy.changes.push(format!(
            "Unity: unpacked {} compressed files of Build/ and pointed the page at them (a sealed game has no server that says Content-Encoding)",
            packed.len()
        ));
    }

    // The PWA template registers a service worker, which a sealed game has none of and needs none of.
    let register = re(r#"navigator\.serviceWorker\.register\(\s*["']ServiceWorker\.js["']\s*\)"#);
    for page in copy.ending(&[".html", ".js"]) {
        let Some(text) = copy.text(&page)? else { continue };
        if register.is_match(&text) {
            copy.write(&page, &register.replace_all(&text, "Promise.resolve()"))?;
            copy.changes.push(format!(
                "Unity: {page} no longer registers the service worker (all files are on disk already)"
            ));
        }
    }
    Ok(())
}

fn unpack(from: &Path, to: &Path, name: &str) -> Result<()> {
    let mut input = BufReader::new(fs::File::open(from).at(from)?);
    let mut start = [0; 2];
    input.read_exact(&mut start).at(from)?;
    let whole = std::io::Cursor::new(start).chain(input);
    let mut output = fs::File::create(to).at(to)?;
    let done = if start == [0x1f, 0x8b] {
        std::io::copy(&mut flate2::bufread::GzDecoder::new(BufReader::new(whole)), &mut output)
    } else {
        std::io::copy(&mut brotli_decompressor::Decompressor::new(whole, 64 << 10), &mut output)
    };
    done.map_err(|e| {
        Error::Web(format!("{name} cannot be unpacked (neither Gzip nor Brotli, or damaged): {e}"))
    })?;
    fs::remove_file(from).at(from)
}

fn godot(copy: &mut Copy) -> Result<()> {
    // The engine registers a service worker when the export is a Progressive Web App; `ignis check` refuses
    // the call even when it is never reached.
    let register = re(r"navigator\.serviceWorker\.register\(\s*this\.config\.serviceWorker\s*\)");
    for script in copy.ending(&[".js"]) {
        let Some(text) = copy.text(&script)? else { continue };
        if register.is_match(&text) {
            copy.write(&script, &register.replace_all(&text, "Promise.resolve()"))?;
            copy.changes.push(format!(
                "Godot: {script} no longer registers a service worker (all files are on disk already)"
            ));
        }
    }
    // The page asks for the registration when the export says to add the headers; a sealed game has them.
    let asked = re(r#""serviceWorker"\s*:\s*"[^"]+""#);
    for page in copy.ending(&[".html"]) {
        let Some(text) = copy.text(&page)? else { continue };
        if text.contains("GODOT_CONFIG") && asked.is_match(&text) {
            copy.write(&page, &asked.replace_all(&text, "\"serviceWorker\":\"\""))?;
            copy.changes.push(format!(
                "Godot: {page} no longer asks for the service worker (a sealed game has the headers it adds)"
            ));
        }
    }
    Ok(())
}

/// A sealed game runs no script written inside a page: each moves into a file beside the page. Blocks that are
/// data (shaders, templates, JSON) stay where they are.
fn inline_scripts(copy: &mut Copy) -> Result<()> {
    let tag = re(TAG);
    let source = re(r#"(?i)(?:^|\s)src\s*="#);
    let later = re(r#"(?i)\s(?:defer|async)(?:\s*=\s*(?:"[^"]*"|'[^']*'|[^\s"'>]+))?"#);
    for page in copy.ending(&[".html", ".htm"]) {
        let Some(text) = copy.text(&page)? else { continue };
        let (folder, file) = page.rsplit_once('/').map_or(("", page.as_str()), |(d, f)| (d, f));
        let stem = file.rsplit_once('.').map_or(file, |(s, _)| s);
        let mut moved = vec![];
        let new = tag.replace_all(&text, |c: &regex::Captures| {
            let keep = c[0].to_string();
            let (Some(attributes), Some(body)) = (c.get(1), c.get(2)) else { return keep };
            let (attributes, body) = (attributes.as_str(), body.as_str());
            let typed = attribute(attributes, "type").unwrap_or_default().to_ascii_lowercase();
            let runs = matches!(typed.as_str(), "" | "module" | "text/javascript" | "application/javascript");
            if !runs || source.is_match(attributes) || body.trim().is_empty() {
                return keep;
            }
            let name = format!("ignis-{stem}-{}.js", moved.len() + 1);
            moved.push((name.clone(), body.to_string()));
            // Inside the page `defer` and `async` do nothing to a classic script; on a file they would.
            let attributes =
                if typed == "module" { attributes.into() } else { later.replace_all(attributes, "") };
            format!("<script{attributes} src=\"{name}\"></script>")
        });
        if moved.is_empty() {
            continue;
        }
        let new = new.into_owned();
        let count = moved.len();
        for (name, body) in moved {
            let name = if folder.is_empty() { name } else { format!("{folder}/{name}") };
            if copy.names.contains(&name) {
                return Err(Error::Web(format!(
                    "{name} is a name that ignis needs itself: rename your file"
                )));
            }
            copy.write(&name, &body)?;
        }
        copy.write(&page, &new)?;
        copy.changes.push(format!(
            "moved {count} script(s) written inside {page} into files (a sealed game runs none inside a page)"
        ));
    }
    Ok(())
}

/// A script block of a page: its attributes and its text. A comment is matched too, so that a script inside one is left alone.
const TAG: &str = r#"(?is)<!--.*?-->|<script\b((?:[^>"']|"[^"]*"|'[^']*')*)>(.*?)</script\s*>"#;

fn attribute(attributes: &str, name: &str) -> Option<String> {
    let found = re(&format!(r#"(?i)(?:^|\s){name}\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+))"#))
        .captures(attributes)?;
    (1..4).find_map(|i| found.get(i)).map(|m| m.as_str().trim().to_string())
}

/// What the page's web app manifest says the game is called (the name, then the short name) and looks like
/// (its largest square PNG that a program can use). Sites that can be installed have one.
pub fn declared(folder: &Path, page: &str) -> (Vec<String>, Option<Vec<u8>>) {
    let small = |file: &str, most: u64| {
        let path = folder.join(file);
        let fits = fs::symlink_metadata(&path).is_ok_and(|m| m.is_file() && m.len() <= most);
        fits.then(|| fs::read(path).ok()).flatten()
    };
    let none = (vec![], None);
    let link = re(r#"(?is)<link\b((?:[^>"']|"[^"]*"|'[^']*')*)>"#);
    let Some(at) = link
        .captures_iter(page)
        .filter_map(|c| c.get(1))
        .filter(|a| attribute(a.as_str(), "rel").is_some_and(|r| r.eq_ignore_ascii_case("manifest")))
        .find_map(|a| inside("", &attribute(a.as_str(), "href")?))
    else {
        return none;
    };
    let Some(json) = small(&at, 1 << 20).and_then(|t| serde_json::from_slice::<serde_json::Value>(&t).ok())
    else {
        return none;
    };
    let names = ["name", "short_name"];
    let names = names.iter().filter_map(|key| json[*key].as_str()).map(|n| n.trim().to_string()).collect();
    let beside = at.rsplit_once('/').map_or("", |(folder, _)| folder);
    let icon = json["icons"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|i| small(&inside(beside, i["src"].as_str()?)?, 8 << 20))
        .filter(|png| crate::icon::convert(png).is_ok())
        // The width stands at the same place in every PNG.
        .max_by_key(|png| png.get(16..20).map_or(0, |w| u32::from_be_bytes([w[0], w[1], w[2], w[3]])));
    (names, icon)
}

/// `href` as a path below the web folder, seen from `base` in it; none for another server or a way out.
fn inside(base: &str, href: &str) -> Option<String> {
    let href = href.split(['?', '#']).next()?;
    if href.contains(':') || href.contains('\\') || href.starts_with("//") {
        return None;
    }
    let mut parts: Vec<&str> =
        if href.starts_with('/') { vec![] } else { base.split('/').filter(|p| !p.is_empty()).collect() };
    for part in href.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    (!parts.is_empty()).then(|| parts.join("/"))
}

fn has_import_map(folder: &Path) -> bool {
    let tag = re(TAG);
    let page = page_of(folder).and_then(|p| fs::read_to_string(folder.join(p)).ok()).unwrap_or_default();
    tag.captures_iter(&page)
        .any(|c| c.get(1).is_some_and(|a| attribute(a.as_str(), "type").as_deref() == Some("importmap")))
}

/// The files that go into the game. A folder that runs as it is through an import map may hold `node_modules`: then only the packages
/// that the map or the game's own files name go in, and of the names that begin with a dot only `.well-known`. Second: what was left
/// out of the game's own files.
fn sources(source: &Path) -> Result<(Vec<web::WebFile>, Vec<String>)> {
    if !source.join("node_modules").is_dir() || !has_import_map(source) {
        let all = web::read(source)?;
        return Ok((all.files, all.skipped));
    }
    let dotted = RefCell::new(vec![]);
    let own = |path: &str| {
        let name = path.rsplit('/').next().unwrap_or(path);
        if name.starts_with('.') && name != ".well-known" {
            dotted.borrow_mut().push(path.to_string());
            return false;
        }
        !matches!(path, "node_modules" | "package.json" | "package-lock.json")
    };
    let read = web::read_where(source, &own)?;
    let mut files = read.files;
    let mut left_out = [read.skipped, dotted.take()].concat();
    left_out.sort();
    let named = re(r"node_modules/((?:@[\w.-]+/)?[\w.-]+)/");
    let mut packages = BTreeSet::new();
    for f in files.iter().filter(|f| [".html", ".js", ".mjs", ".json"].iter().any(|e| f.name.ends_with(e))) {
        let text = String::from_utf8_lossy(&fs::read(&f.path).at(&f.path)?).into_owned();
        packages.extend(named.captures_iter(&text).map(|c| c[1].to_string()));
    }
    for package in &packages {
        let below = format!("node_modules/{package}");
        let dir = source.join(&below);
        // A package that a tool such as pnpm keeps elsewhere is a link: take what it points at.
        if !dir.is_dir() {
            continue;
        }
        let real = fs::canonicalize(&dir).at(&dir)?;
        let inside =
            |path: &str| !path.split('/').any(|part| part.starts_with('.') || part == "node_modules");
        for mut f in web::read_where(&real, &inside)?.files {
            f.name = format!("{below}/{}", f.name);
            files.push(f);
        }
    }
    Ok((files, left_out))
}

/// The path or address that each script of the game names, rewritten from the page's import map.
struct Imports<'a> {
    map: &'a ImportMap,
    have: HashSet<String>,
    /// Names that were given a path, the files that held them, and whether an `import()` makes its address while the game runs.
    changed: usize,
    files: usize,
    computed: bool,
    /// Modules of the program itself that the scripts name.
    own: BTreeSet<String>,
    fetched: &'a mut Fetched,
    /// Off for files that no page loads.
    fetching: bool,
    /// The address that each downloaded file came from, and the files to write into the copy.
    from: HashMap<String, String>,
    add: Vec<(String, String)>,
}

impl Imports<'_> {
    /// One script with its imports rewritten, if any were. `follow` gets the files it imports (and whether by `import()`), `wrong` what
    /// leads nowhere in the script's own load.
    fn rewrite(
        &mut self,
        name: &str,
        text: &str,
        follow: &mut Vec<(String, bool)>,
        wrong: &mut Vec<String>,
    ) -> Option<String> {
        let here = format!("/{name}");
        // Where the script's addresses start from: its place in the game, or the server it was downloaded from.
        let from = self.from.get(name).cloned().unwrap_or_else(|| here.clone());
        let shown = match name.rsplit_once('-') {
            Some((page, number))
                if number.ends_with(".js") && page.rsplit('/').next()?.starts_with("ignis-") =>
            {
                format!("the script inside {}.html", page.replace("ignis-", ""))
            }
            _ => self.from.get(name).map_or(name, String::as_str).to_string(),
        };
        let mut edits = vec![];
        for import in importmap::imports(text)? {
            let at = import.at.start as usize..import.at.end as usize;
            let Some(spec) = import.name else {
                edits.push((
                    at.clone(),
                    format!("(globalThis.ignisImport??String)({},{})", &text[at], js_string(&here)),
                ));
                self.computed = true;
                continue;
            };
            if spec.starts_with(importmap::OWN) {
                self.own.insert(spec);
                continue;
            }
            let to = match self.map.resolve(&spec, &from) {
                Ok(to) if to.starts_with(importmap::OWN) => {
                    edits.push((at, js_string(&to)));
                    self.own.insert(to);
                    continue;
                }
                Ok(to) => to,
                Err(why) => {
                    // An `import()` of a name nobody has (a decoder's script asks for Node's "module") fails only if it is reached.
                    if !import.dynamic {
                        wrong.push(format!("{shown}: imports {why}"));
                    }
                    continue;
                }
            };
            let as_written = resolve_url(&spec, &from);
            if !to.starts_with('/') {
                if !self.fetching {
                    // A file that no page loads: the sealed game could not load it, so it is left out.
                    if !import.dynamic {
                        wrong.push(format!("{shown}: imports from another server"));
                    }
                    continue;
                }
                match self.fetch(&to) {
                    Ok(Some(file)) => {
                        follow.push((file.clone(), import.dynamic));
                        edits.push((at, js_string(&relative(&format!("/{file}"), &here))));
                        self.changed += 1;
                    }
                    // Written as a full address in the script itself: `ignis check` speaks of it.
                    Ok(None) if as_written.as_ref() == Some(&to) => {}
                    Ok(None) => wrong.push(format!(
                        "{shown}: the import map takes \"{spec}\" from {to}, and a sealed game loads no script from another server: add --fetch and ignis downloads it into the game once, or put the files into the folder and point the map at them"
                    )),
                    Err(why) => wrong.push(format!("{shown}: {why}")),
                }
                continue;
            }
            let file = to[1..].split(['?', '#']).next().unwrap_or_default();
            if self.have.contains(file) {
                follow.push((file.to_string(), import.dynamic));
            } else {
                wrong.push(format!(
                    "{shown}: imports \"{spec}\", which means {file}, and that file is not in the folder"
                ));
                continue;
            }
            if as_written.as_ref() != Some(&to) || from != here {
                edits.push((at, js_string(&relative(&to, &here))));
                self.changed += 1;
            }
        }
        if edits.is_empty() {
            return None;
        }
        self.files += 1;
        let mut new = text.to_string();
        for (at, with) in edits.into_iter().rev() {
            new.replace_range(at, &with);
        }
        Some(new)
    }

    /// The file of the game that holds the script at `url`, downloaded or as recorded.
    fn fetch(&mut self, url: &str) -> std::result::Result<Option<String>, String> {
        let file = fetch::file_of(url);
        if !self.from.contains_key(&file) {
            let Some(script) = self.fetched.get(url)? else { return Ok(None) };
            self.from.insert(file.clone(), script.from);
            self.have.insert(file.clone());
            self.add.push((file.clone(), script.text));
        }
        Ok(Some(file))
    }
}

fn js_string(s: &str) -> String {
    serde_json::to_string(s).expect("a string")
}

/// `to` (`/a/b.js`) as the script at `from` (`/a/c/d.js`) can name it: `../b.js`.
fn relative(to: &str, from: &str) -> String {
    let (path, tail) = to.split_at(to.find(['?', '#']).unwrap_or(to.len()));
    let mut here: Vec<&str> = from.split('/').skip(1).collect();
    here.pop();
    let there: Vec<&str> = path.split('/').skip(1).collect();
    let same = here.iter().zip(&there[..there.len() - 1]).take_while(|(a, b)| a == b).count();
    let up = "../".repeat(here.len() - same);
    let up = if up.is_empty() { "./" } else { &up };
    format!("{up}{}{tail}", there[same..].join("/"))
}

const IMPORT_FILE: &str = "ignis-import.js";

const IMPORTER: &str = "\
// Added by ignis: an address that import() puts together while the game runs goes through the page's import map, as it did before.
(() => {
  const map = MAP;
  const local = (url) => (url.protocol === location.protocol && url.host === location.host ? url.pathname + url.search + url.hash : url.href);
  globalThis.ignisImport = (spec, from) => {
    const name = String(spec), base = new URL(from, location.href);
    const path = /^(\\/|\\.\\.?\\/|[a-z][a-z0-9+.-]*:)/i.test(name), wanted = path ? local(new URL(name, base)) : name;
    const scoped = map.scopes.filter(([at]) => at === from || (at.endsWith('/') && from.startsWith(at))).map(([, entries]) => entries);
    for (const entries of [...scoped, map.imports]) {
      for (const [key, to] of entries) {
        if (to !== null && (wanted === key || (key.endsWith('/') && wanted.startsWith(key)))) return to + wanted.slice(key.length);
      }
    }
    return path ? wanted : name;
  };
})();
";

/// Pages with an import map: every import becomes the path it means, and the map leaves the page.
fn import_maps(copy: &mut Copy, fetched: &mut Fetched) -> Result<()> {
    let tag = re(TAG);
    let mut maps: Vec<(String, ImportMap)> = vec![];
    let mut entries = vec![];
    for page in copy.ending(&[".html", ".htm"]) {
        let Some(text) = copy.text(&page)? else { continue };
        let base = format!("/{page}");
        let mut found = None;
        let new =
            tag.replace_all(&text, |c: &regex::Captures| {
                let keep = c[0].to_string();
                let (Some(attributes), Some(body)) = (c.get(1), c.get(2)) else { return keep };
                let src = attribute(attributes.as_str(), "src");
                if attribute(attributes.as_str(), "type").as_deref() != Some("importmap") {
                    entries.extend(src.and_then(|s| {
                        resolve_url(&s, &base).or_else(|| resolve_url(&format!("./{s}"), &base))
                    }));
                    return keep;
                }
                found = Some((src, body.as_str().to_string()));
                String::new()
            });
        let Some((src, body)) = found else { continue };
        let refuse = |why: String| Error::Web(format!("{page}: the import map: {why}"));
        let json = match src {
            Some(src) => {
                let at = resolve_url(&src, &base)
                    .or_else(|| resolve_url(&format!("./{src}"), &base))
                    .unwrap_or_default();
                let name = at.trim_start_matches('/').to_string();
                if !copy.names.contains(&name) {
                    return Err(refuse(format!("{src} is not in the folder")));
                }
                copy.text(&name)?.ok_or_else(|| refuse(format!("{src} is not text")))?
            }
            None => body,
        };
        maps.push((page.clone(), ImportMap::parse(&json, &base).map_err(refuse)?));
        let new = new.into_owned();
        copy.write(&page, &new)?;
    }
    let Some((first, map)) = maps.first() else { return Ok(()) };
    if let Some((other, _)) = maps.iter().find(|(_, m)| m != map) {
        return Err(Error::Web(format!(
            "{first} and {other} have different import maps, and a game has one set of files: keep one page"
        )));
    }

    let mut work = Imports {
        map,
        have: copy.names.iter().cloned().collect(),
        changed: 0,
        files: 0,
        computed: false,
        own: BTreeSet::new(),
        fetched,
        fetching: true,
        from: HashMap::new(),
        add: vec![],
    };
    // What the pages' scripts reach comes first: only there is a name that leads nowhere an error.
    let mut next: Vec<(String, bool)> =
        entries.iter().map(|e: &String| (e.trim_start_matches('/').to_string(), false)).collect();
    let mut seen = HashSet::new();
    let mut wrong = vec![];
    while let Some((name, _)) = next.pop() {
        if !work.have.contains(&name) || !seen.insert(name.clone()) {
            continue;
        }
        let Some(text) = copy.text(&name)? else { continue };
        if let Some(new) = work.rewrite(&name, &text, &mut next, &mut wrong) {
            copy.write(&name, &new)?;
        }
        for (file, text) in work.add.drain(..) {
            copy.write(&file, &text)?;
        }
    }
    work.fetched.save()?;
    work.fetching = false;
    if work.fetched.used() > 0 {
        copy.changes.push(format!(
            "took {} scripts from other servers into the game, as {} beside it records them (sha256); later builds use the same bytes",
            work.fetched.used(),
            fetch::RECORD
        ));
    }
    if !wrong.is_empty() {
        wrong.sort();
        wrong.dedup();
        wrong.truncate(12);
        return Err(Error::Web(wrong.join("\n")));
    }
    // Then the rest: workers, scripts whose address is made at run time, and files that nothing loads. One of those that imports a name
    // nobody has could not load in a browser either; it is left out, with every file that needs it.
    let (mut broken, mut needs) = (HashSet::new(), vec![]);
    for name in copy.ending(&[".js", ".mjs"]) {
        if seen.contains(&name) {
            continue;
        }
        let Some(text) = copy.text(&name)? else { continue };
        let (mut follow, mut lost) = (vec![], vec![]);
        if let Some(new) = work.rewrite(&name, &text, &mut follow, &mut lost) {
            copy.write(&name, &new)?;
        }
        if !lost.is_empty() {
            broken.insert(name.clone());
        }
        needs.extend(follow.into_iter().filter(|(_, dynamic)| !dynamic).map(|(to, _)| (name.clone(), to)));
    }
    loop {
        let before = broken.len();
        for (name, to) in &needs {
            if broken.contains(to) {
                broken.insert(name.clone());
            }
        }
        if broken.len() == before {
            break;
        }
    }
    for name in &broken {
        let path = copy.path(name);
        fs::remove_file(&path).at(&path)?;
    }
    copy.names.retain(|n| !broken.contains(n));
    if !broken.is_empty() {
        copy.changes.push(format!(
            "left out {} scripts that no page loads and a sealed game could not: they import from another server, or names that the import map does not have",
            broken.len()
        ));
    }
    copy.changes.extend(work.own.iter().map(|name| format!("{name} comes from the program itself")));
    let (changed, files, computed) = (work.changed, work.files, work.computed);
    let pages: Vec<String> = maps.iter().map(|(p, _)| p.clone()).collect();
    let done = if changed == 0 {
        "nothing imported through it".to_string()
    } else {
        format!("{changed} imports in {files} files now name their files")
    };
    copy.changes.push(format!(
        "resolved the import map of {}: {done}, and the map left the page (a sealed game runs no script inside a page)",
        pages.join(", ")
    ));
    if computed {
        if copy.names.iter().any(|n| n == IMPORT_FILE) {
            return Err(Error::Web(format!(
                "{IMPORT_FILE} is a name that ignis needs itself: rename your file"
            )));
        }
        let pairs = |e: &[(String, Option<String>)]| serde_json::to_value(e).expect("strings");
        let map = serde_json::json!({
            "imports": pairs(&maps[0].1.imports),
            "scopes": maps[0].1.scopes.iter().map(|(at, e)| (at, pairs(e))).collect::<Vec<_>>(),
        });
        copy.write(IMPORT_FILE, &IMPORTER.replace("MAP", &map.to_string()))?;
        for page in &pages {
            add_script(copy, page, IMPORT_FILE)?;
        }
        copy.changes.push(format!(
            "added {IMPORT_FILE} for the import() calls that put their address together while the game runs"
        ));
    }
    Ok(())
}

/// Decoder workers that three.js loaders build from text become files of the game (see `loaders.rs`).
fn loader_workers(copy: &mut Copy) -> Result<()> {
    let mut scripts = vec![];
    for name in copy.ending(&[".js", ".mjs"]) {
        if let Some(text) = copy.text(&name)? {
            scripts.push((name, text));
        }
    }
    for (name, text) in &mut scripts {
        if let Some(new) = loaders::without_text_code(text) {
            copy.write(name, &new)?;
            copy.changes.push(format!(
                "wrote the two functions that {name} makes from text as ordinary functions (a sealed game makes none from text; no rule of the seal changes)"
            ));
            *text = new;
        }
    }
    let made = loaders::workers(&scripts);
    for loader in &made.without_decoder {
        copy.changes.push(format!(
            "note: {loader} is used, and its decoder files are not in the folder: set its path to a folder of the game that holds them (three.js ships them in examples/jsm/libs/)"
        ));
    }
    if made.workers.is_empty() {
        return Ok(());
    }
    let names = made.workers.iter().map(|w| w.file.as_str()).chain([loaders::WORKERS_FILE]);
    if let Some(taken) = names.clone().find(|n| copy.names.iter().any(|have| have == n)) {
        return Err(Error::Web(format!("{taken} is a name that ignis needs itself: rename your file")));
    }
    for worker in &made.workers {
        copy.write(&worker.file, &worker.text)?;
    }
    copy.write(loaders::WORKERS_FILE, &loaders::page_script(&made.workers))?;
    for page in copy.ending(&[".html", ".htm"]) {
        add_script(copy, &page, loaders::WORKERS_FILE)?;
    }
    let mut kinds: Vec<&str> = made.workers.iter().map(|w| w.loader).collect();
    kinds.sort_unstable();
    kinds.dedup();
    copy.changes.push(format!(
        "wrote the decoder workers of three.js {} as files of the game and added {} (a sealed game runs no script from a blob: address; no rule of the seal changes)",
        kinds.join(" and "),
        loaders::WORKERS_FILE
    ));
    Ok(())
}

/// Puts a script first on a page.
fn add_script(copy: &mut Copy, page: &str, file: &str) -> Result<()> {
    let head = re(r"(?i)<head(?:\s[^>]*)?>");
    let doctype = re(r"(?i)<!doctype[^>]*>");
    let Some(text) = copy.text(page)? else { return Ok(()) };
    let at = head.find(&text).or_else(|| doctype.find(&text)).map_or(0, |m| m.end());
    // The page may lie in a folder of the export.
    let up = "../".repeat(page.matches('/').count());
    copy.write(page, &format!("{}<script src=\"{up}{file}\"></script>{}", &text[..at], &text[at..]))
}

pub const POLICY_FILE: &str = "ignis-trusted-types.js";

const POLICY: &str = "\
// Added by ignis. A sealed game takes no plain text as the address of a script or worker, and none as HTML.
// This lets the game's own addresses through, and HTML: script inside that HTML still does not run, and no
// other rule of the page changes.
if (globalThis.trustedTypes && !trustedTypes.defaultPolicy) {
  trustedTypes.createPolicy('default', {
    createScriptURL: (url) => {
      const to = new URL(url, document.baseURI);
      return to.protocol === location.protocol && to.host === location.host ? url : null;
    },
    createHTML: (html) => html,
  });
}
";

/// Engines and bundlers write code for a web server: it gives plain text where a sealed game wants a Trusted
/// Types value. One default policy, first on every page, unless the export makes its own.
fn trusted_types(copy: &mut Copy) -> Result<()> {
    let own = re(r#"createPolicy\s*\(\s*["'`]default["'`]"#);
    let needs = re(
        r"\bnew\s+(?:Shared)?Worker\b|\bimportScripts\b|\.src\s*=|\.(?:inner|outer)HTML\s*\+?=|\binsertAdjacentHTML\b|\bdocument\s*\.\s*write\b",
    );
    let mut wanted = false;
    for name in copy.ending(&[".js", ".mjs", ".html", ".htm"]) {
        let Some(text) = copy.text(&name)? else { continue };
        if own.is_match(&text) {
            return Ok(());
        }
        wanted |= needs.is_match(&text);
    }
    if !wanted {
        return Ok(());
    }
    if copy.names.iter().any(|n| n == POLICY_FILE) {
        return Err(Error::Web(format!("{POLICY_FILE} is a name that ignis needs itself: rename your file")));
    }
    let mut pages = vec![];
    for page in copy.ending(&[".html", ".htm"]) {
        if copy.text(&page)?.is_some() {
            add_script(copy, &page, POLICY_FILE)?;
            pages.push(page);
        }
    }
    if !pages.is_empty() {
        copy.write(POLICY_FILE, POLICY)?;
        copy.changes.push(format!(
            "added {POLICY_FILE} to {}: a Trusted Types policy that lets the game's own script addresses and HTML through",
            pages.join(", ")
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
