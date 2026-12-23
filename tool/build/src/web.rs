//! Lists the web build. Links, special files and names that would mean something else on another
//! system are refused.

use crate::{At, Error, Result};
use ignis_pack::manifest::check_path;
use ignis_record::files::hash_file;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

pub struct WebFile {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub sha256: [u8; 32],
}

pub struct WebBuild {
    pub files: Vec<WebFile>,
    /// Folder settings of the operating system. Left out and reported.
    pub skipped: Vec<String>,
}

const JUNK: [&str; 3] = [".DS_Store", "Thumbs.db", "desktop.ini"];

pub fn read(root: &Path) -> Result<WebBuild> {
    read_where(root, &|_| true)
}

/// As `read`, without what `keep` says no to (a path below `root`; a folder left out is not looked into).
pub fn read_where(root: &Path, keep: &dyn Fn(&str) -> bool) -> Result<WebBuild> {
    if !fs::symlink_metadata(root).at(root)?.is_dir() {
        return Err(Error::Web(format!("{} is not a folder", root.display())));
    }
    let mut b = WebBuild { files: vec![], skipped: vec![] };
    walk(root, "", keep, &mut b)?;
    b.files.sort_by(|x, y| x.name.cmp(&y.name));
    b.skipped.sort();
    let mut seen = BTreeSet::new();
    for f in &b.files {
        if !seen.insert(f.name.to_lowercase()) {
            return Err(Error::Web(format!("{:?} exists twice, apart from capital letters", f.name)));
        }
    }
    Ok(b)
}

/// Chromium makes every isolated app use Trusted Types. Code that was written for a web server mostly
/// does not know them, and then `new Worker("x.js")` fails with an error that only a developer sees.
pub fn trusted_types_warning(files: &[WebFile]) -> Result<Option<String>> {
    let (mut first, mut handled) = (None, false);
    for f in files.iter().filter(|f| [".js", ".mjs", ".html"].iter().any(|e| f.name.ends_with(e))) {
        let text = fs::read(&f.path).at(&f.path)?;
        let has = |what: &[&str]| what.iter().any(|w| text.windows(w.len()).any(|t| t == w.as_bytes()));
        handled |= has(&["trustedTypes"]);
        if first.is_none() && has(&["new Worker(", ".innerHTML", "serviceWorker.register("]) {
            first = Some(&f.name);
        }
    }
    Ok(first.filter(|_| !handled).map(|name| {
        format!(
            "{name} starts workers or writes HTML from text, which a sealed game refuses without a Trusted \
             Types policy. Run this before it: globalThis.trustedTypes?.createPolicy('default', \
             {{ createScriptURL: (u) => u, createHTML: (h) => h }}); (`ignis check` names file and line)"
        )
    }))
}

fn walk(root: &Path, below: &str, keep: &dyn Fn(&str) -> bool, out: &mut WebBuild) -> Result<()> {
    let dir = root.join(below);
    for e in fs::read_dir(&dir).at(&dir)? {
        let e = e.at(&dir)?;
        let (path, name) = (e.path(), e.file_name());
        let name = name.to_str().ok_or_else(|| Error::Web(format!("name is not Unicode: {name:?}")))?;
        let full = if below.is_empty() { name.to_string() } else { format!("{below}/{name}") };
        if !keep(&full) {
            continue;
        }
        let kind = e.file_type().at(&path)?;
        if kind.is_symlink() {
            return Err(Error::Web(format!("{full:?} is a link; it could lead out of the folder")));
        }
        check_path(&full).map_err(|_| Error::Web(format!("{full:?} is not a safe name on every system")))?;
        if kind.is_dir() {
            walk(root, &full, keep, out)?;
        } else if !kind.is_file() {
            return Err(Error::Web(format!("{full:?} is not a plain file")));
        } else if JUNK.contains(&name) {
            out.skipped.push(full);
        } else {
            let (size, sha256) = hash_file(&path).at(&path)?;
            out.files.push(WebFile { name: full, path, size, sha256 });
        }
    }
    Ok(())
}
