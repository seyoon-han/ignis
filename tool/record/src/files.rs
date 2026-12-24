//! The exact content of the runtime folder. A list of known files alone would miss the usual attack on
//! a Windows program, which is one more DLL next to it, so extra files are an error too.

use crate::{Error, Result};
use ignis_pack::manifest::{Hash, check_path};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileList {
    pub files: Vec<Entry>,
    /// macOS frameworks need these (`Versions/Current`). Never on Windows.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub path: String,
    pub size: u64,
    /// SHA-256 of the file, or of the list of its blocks when it is larger than one [`BLOCK`].
    pub hash: Hash,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub executable: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub path: String,
    pub target: String,
}

/// The runtime's largest file is most of its size, and all of it is read at every start. Files above
/// this size are checked block by block, on several cores at the same time.
pub const BLOCK: u64 = 4 << 20;
/// Part of what is hashed for a file of several blocks: such a value never equals that of a small file
/// that contains the same list.
const BLOCKS_MAGIC: &[u8; 8] = b"IGNBLK01";

/// The Finder writes this file into any folder a player opens. It is not code and nothing loads it.
const TOLERATED: &str = ".DS_Store";

/// Chromium's log on Windows, for what goes wrong before somebody says where the log belongs: beside the program. Browser
/// patch 0043 stops that; for a file that is there all the same see [`FileList::verify_but`].
pub const RUNTIME_LOG: &str = "debug.log";

/// What is on disk, by name only. Links are reported, never followed.
struct Found {
    files: Vec<String>,
    links: Vec<Link>,
}

fn walk(root: &Path, below: &str, out: &mut Found) -> Result<()> {
    for e in fs::read_dir(root.join(below))? {
        let e = e?;
        let name = e.file_name();
        let name = name.to_str().ok_or_else(|| Error::UnsafePath(format!("{name:?} is not Unicode")))?;
        let path = if below.is_empty() { name.to_string() } else { format!("{below}/{name}") };
        let kind = e.file_type()?;
        if kind.is_symlink() {
            let target = fs::read_link(e.path())?;
            let target = target.to_str().ok_or_else(|| Error::UnsafePath(path.clone()))?.to_string();
            out.links.push(Link { path, target });
        } else if kind.is_dir() {
            walk(root, &path, out)?;
        } else if kind.is_file() {
            out.files.push(path);
        } else {
            return Err(Error::UnsafePath(format!("{path} is not a plain file")));
        }
    }
    Ok(())
}

pub fn hash_file(path: &Path) -> std::io::Result<(u64, [u8; 32])> {
    let (mut f, mut h, mut size) = (File::open(path)?, Sha256::new(), 0);
    let mut buf = vec![0; 1 << 20];
    loop {
        match f.read(&mut buf)? {
            0 => return Ok((size, h.finalize().into())),
            n => {
                size += n as u64;
                h.update(&buf[..n]);
            }
        }
    }
}

/// SHA-256 of `len` bytes at `from`. The file must hold them, and must end there if `last`.
fn hash_block(path: &Path, from: u64, len: u64, last: bool) -> io::Result<[u8; 32]> {
    let (mut f, mut h) = (File::open(path)?, Sha256::new());
    f.seek(SeekFrom::Start(from))?;
    let (mut buf, mut left) = (vec![0; len.min(1 << 20) as usize], len);
    while left > 0 {
        let n = left.min(buf.len() as u64) as usize;
        f.read_exact(&mut buf[..n])?;
        h.update(&buf[..n]);
        left -= n as u64;
    }
    if last && f.read(&mut [0])? != 0 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "the file grew"));
    }
    Ok(h.finalize().into())
}

/// The value of [`Entry::hash`] for every file, in order.
fn hash_all(root: &Path, files: &[(&str, u64)]) -> Vec<io::Result<[u8; 32]>> {
    let mut blocks = vec![];
    for (i, (_, size)) in files.iter().enumerate() {
        let mut at = 0;
        loop {
            let len = (size - at).min(BLOCK);
            blocks.push((i, at, len, at + len == *size));
            at += len;
            if at == *size {
                break;
            }
        }
    }
    let one = |b: &(usize, u64, u64, bool)| Ok((b.0, hash_block(&root.join(files[b.0].0), b.1, b.2, b.3)));
    let mut done = each(&blocks, one).expect("the job gives no error").into_iter().peekable();
    let mut out = vec![];
    for (i, (_, size)) in files.iter().enumerate() {
        let mut mine = vec![];
        while let Some((_, hash)) = done.next_if(|(of, _)| *of == i) {
            mine.push(hash);
        }
        out.push(mine.into_iter().collect::<io::Result<Vec<_>>>().map(|hashes| match hashes[..] {
            [only] => only,
            _ => {
                let mut h = Sha256::new();
                h.update(BLOCKS_MAGIC);
                h.update(size.to_le_bytes());
                hashes.iter().for_each(|b| h.update(b));
                h.finalize().into()
            }
        }));
    }
    out
}

/// Run `job` for every item on up to eight threads and return the first error in item order.
fn each<T: Sync, R: Send>(items: &[T], job: impl Fn(&T) -> Result<R> + Sync) -> Result<Vec<R>> {
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
    let mut done: Vec<(usize, Result<R>)> = std::thread::scope(|s| {
        let run = || {
            let mut mine = vec![];
            while let Some(i) = Some(next.fetch_add(1, Ordering::Relaxed)).filter(|i| *i < items.len()) {
                mine.push((i, job(&items[i])));
            }
            mine
        };
        let workers: Vec<_> = (0..threads).map(|_| s.spawn(run)).collect();
        workers.into_iter().flat_map(|w| w.join().expect("worker does not panic")).collect()
    });
    done.sort_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, r)| r).collect()
}

impl FileList {
    /// Describe a folder. The result is valid (see [`FileList::validate`]) or an error.
    pub fn scan(root: &Path) -> Result<Self> {
        let mut found = Found { files: vec![], links: vec![] };
        walk(root, "", &mut found)?;
        found.files.retain(|p| p.rsplit('/').next() != Some(TOLERATED));
        found.files.sort();
        found.links.sort_by(|a, b| a.path.cmp(&b.path));
        let mut sizes = vec![];
        for p in &found.files {
            sizes.push((p.as_str(), fs::metadata(root.join(p))?.len()));
        }
        let mut files = vec![];
        for ((path, size), hash) in sizes.iter().zip(hash_all(root, &sizes)) {
            let executable = is_executable(&root.join(path))?;
            files.push(Entry { path: path.to_string(), size: *size, hash: Hash(hash?), executable });
        }
        let list = Self { files, links: found.links };
        list.validate()?;
        Ok(list)
    }

    /// Every path is plain and unique, and every link stays inside and leads to something listed.
    pub fn validate(&self) -> Result<()> {
        let mut seen = BTreeSet::new();
        for p in self.files.iter().map(|f| &f.path).chain(self.links.iter().map(|l| &l.path)) {
            check_path(p).map_err(|_| Error::UnsafePath(format!("{p:?}")))?;
            if !seen.insert(p.to_lowercase()) {
                return Err(Error::UnsafePath(format!("{p:?} is there twice")));
            }
        }
        let links: BTreeMap<&str, &str> =
            self.links.iter().map(|l| (l.path.as_str(), l.target.as_str())).collect();
        for l in &self.links {
            let end = resolve(&l.path, &links).ok_or_else(|| {
                Error::UnsafePath(format!("{:?} -> {:?} leaves the folder", l.path, l.target))
            })?;
            let inside = format!("{end}/");
            if !self.files.iter().any(|f| f.path == end || f.path.starts_with(&inside)) {
                return Err(Error::UnsafePath(format!("{:?} -> {:?} leads nowhere", l.path, l.target)));
            }
        }
        Ok(())
    }

    /// Compare a folder with this list: nothing missing, nothing changed, nothing extra.
    pub fn verify(&self, root: &Path) -> Result<()> {
        self.verify_but(root, None).map(drop)
    }

    /// The same, but directly in the folder there may be one more file with exactly the name `also`: an ordinary file, no
    /// link and no folder. Nobody opens it here. The result says whether it is there.
    pub fn verify_but(&self, root: &Path, also: Option<&str>) -> Result<bool> {
        self.validate()?;
        let mut found = Found { files: vec![], links: vec![] };
        walk(root, "", &mut found)?;
        let files: BTreeSet<&str> = found.files.iter().map(String::as_str).collect();
        let listed: BTreeSet<&str> = self.files.iter().map(|f| f.path.as_str()).collect();
        if let Some(p) = listed.difference(&files).next() {
            return Err(Error::Missing(p.to_string()));
        }
        let mut there = false;
        for p in files.difference(&listed).filter(|p| p.rsplit('/').next() != Some(TOLERATED)) {
            if also != Some(p) {
                return Err(Error::Extra(p.to_string()));
            }
            there = true;
        }
        for l in &found.links {
            if !self.links.contains(l) {
                return Err(Error::Extra(format!("link {} -> {}", l.path, l.target)));
            }
        }
        if let Some(l) = self.links.iter().find(|l| !found.links.contains(l)) {
            return Err(Error::Missing(l.path.clone()));
        }
        // The sizes first: they are cheap and find most damage.
        let mut sizes = vec![];
        for f in &self.files {
            if fs::metadata(root.join(&f.path))?.len() != f.size {
                return Err(Error::Changed(f.path.clone()));
            }
            sizes.push((f.path.as_str(), f.size));
        }
        for (f, hash) in self.files.iter().zip(hash_all(root, &sizes)) {
            let changed =
                |e: &io::Error| matches!(e.kind(), io::ErrorKind::UnexpectedEof | io::ErrorKind::InvalidData);
            match hash {
                Ok(h) if h == f.hash.0 => {}
                Err(e) if !changed(&e) => return Err(e.into()),
                _ => return Err(Error::Changed(f.path.clone())),
            }
        }
        Ok(there)
    }

    pub fn total_size(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }
}

/// Follow links by text only. `None` when the way leaves the folder, is absolute or never ends.
fn resolve(path: &str, links: &BTreeMap<&str, &str>) -> Option<String> {
    let mut todo: Vec<String> = path.split('/').rev().map(String::from).collect();
    let mut at: Vec<String> = vec![];
    let mut followed = 0;
    while let Some(part) = todo.pop() {
        match part.as_str() {
            // An absolute target starts with an empty part.
            "" => return None,
            "." => {}
            ".." => {
                at.pop()?;
            }
            _ => {
                at.push(part);
                if let Some(target) = links.get(at.join("/").as_str()) {
                    followed += 1;
                    if followed > 40 || target.contains('\\') {
                        return None;
                    }
                    at.pop();
                    todo.extend(target.trim_end_matches('/').split('/').rev().map(String::from));
                }
            }
        }
    }
    Some(at.join("/"))
}

#[cfg(unix)]
pub fn is_executable(p: &Path) -> std::io::Result<bool> {
    use std::os::unix::fs::PermissionsExt;
    Ok(fs::metadata(p)?.permissions().mode() & 0o100 != 0)
}

#[cfg(not(unix))]
pub fn is_executable(_: &Path) -> std::io::Result<bool> {
    Ok(false)
}
