//! The block table of a package: what lets the runtime start a game of any size without reading it first.
//!
//! The content of the bundle (every byte behind the integrity block) is cut into blocks of 64 KiB, and the
//! blocks into groups. The table holds one SHA-256 per group: the hash of the SHA-256 of its blocks. It
//! travels as the attribute `ignisBlocks` of the integrity block, together with the length and the SHA-512 of
//! the content. The attributes are signed, so the publisher's signature covers the table:
//!
//!   magic "IGB1" | block log2 (16) | group log2 | 0 0 | content length (u64 BE) | SHA-512 | group hashes
//!
//! Chromium ignores attributes it does not know and signs over the attribute map as it is, so a stock
//! browser still installs the package and checks it the long way. The format is described for the browser in
//! `components/web_package/ignis/signed_block_table.h` (patch 0015) and must stay the same on both sides.

use sha2::{Digest, Sha256, Sha512};
use std::fs::File;
use std::io::Read;
use std::path::Path;

pub const ATTRIBUTE: &str = "ignisBlocks";
pub const MAGIC: &[u8; 4] = b"IGB1";
pub const BLOCK_LOG2: u8 = 16;
pub const BLOCK: u64 = 1 << BLOCK_LOG2;
/// Keeps the table below 512 KiB, so the integrity block stays well inside Chromium's limit of 1 MiB.
pub const MAX_GROUPS: u64 = 16384;
/// A group is read and hashed as a whole when it is first used: at most 64 MiB (a package of 1 TiB).
pub const MAX_GROUP_LOG2: u8 = 26;
pub const HEAD: usize = 80;

pub type Hash = [u8; 32];

/// The smallest group that keeps the table at `MAX_GROUPS` entries or fewer.
pub fn group_log2(content: u64) -> u8 {
    (BLOCK_LOG2..).find(|g| groups(content, *g) <= MAX_GROUPS).expect("u64 content fits")
}

pub fn groups(content: u64, group_log2: u8) -> u64 {
    content.div_ceil(1 << group_log2)
}

/// Size of the attribute value for a content of this length.
pub fn encoded_len(content: u64) -> usize {
    HEAD + 32 * groups(content, group_log2(content)) as usize
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    pub content: u64,
    pub group_log2: u8,
    pub sha512: [u8; 64],
    pub groups: Vec<Hash>,
}

impl Table {
    pub fn group_size(&self) -> u64 {
        1 << self.group_log2
    }

    /// Offset in the content and length of group `i`.
    pub fn group(&self, i: usize) -> (u64, u64) {
        let start = i as u64 * self.group_size();
        (start, self.group_size().min(self.content - start))
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEAD + 32 * self.groups.len());
        out.extend(MAGIC);
        out.extend([BLOCK_LOG2, self.group_log2, 0, 0]);
        out.extend(self.content.to_be_bytes());
        out.extend(self.sha512);
        self.groups.iter().for_each(|g| out.extend(g));
        out
    }

    /// Strict: everything that the builder would not write is refused.
    pub fn parse(b: &[u8]) -> Result<Table, String> {
        if b.len() < HEAD || &b[..4] != MAGIC {
            return Err("not a block table".into());
        }
        let (block_log2, group_log2) = (b[4], b[5]);
        if block_log2 != BLOCK_LOG2 || b[6..8] != [0, 0] {
            return Err("block table of an unknown kind".into());
        }
        let content = u64::from_be_bytes(b[8..16].try_into().unwrap());
        if content == 0 || !(BLOCK_LOG2..=MAX_GROUP_LOG2).contains(&group_log2) {
            return Err("block table with impossible sizes".into());
        }
        let n = groups(content, group_log2);
        if n > MAX_GROUPS || b.len() as u64 != HEAD as u64 + 32 * n {
            return Err(format!("block table has {} bytes for {n} groups", b.len()));
        }
        Ok(Table {
            content,
            group_log2,
            sha512: b[16..80].try_into().unwrap(),
            groups: b[HEAD..].chunks(32).map(|c| c.try_into().unwrap()).collect(),
        })
    }
}

/// The hash that the table holds for the bytes of one group.
pub fn group_hash(data: &[u8]) -> Hash {
    let mut h = Sha256::new();
    data.chunks(BLOCK as usize).for_each(|b| h.update(Sha256::digest(b)));
    h.finalize().into()
}

/// Takes the content in order, in pieces of any size, and makes the table.
pub struct Builder {
    content: u64,
    group_log2: u8,
    seen: u64,
    sha512: Sha512,
    block: Sha256,
    group: Sha256,
    groups: Vec<Hash>,
}

impl Builder {
    pub fn new(content: u64) -> Self {
        let group_log2 = group_log2(content);
        Builder {
            content,
            group_log2,
            seen: 0,
            sha512: Sha512::new(),
            block: Sha256::new(),
            group: Sha256::new(),
            groups: Vec::with_capacity(groups(content, group_log2) as usize),
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.sha512.update(data);
        while !data.is_empty() {
            let room = BLOCK - self.seen % BLOCK;
            let (now, rest) = data.split_at(data.len().min(room as usize));
            self.block.update(now);
            self.seen += now.len() as u64;
            data = rest;
            if self.seen.is_multiple_of(BLOCK) || self.seen == self.content {
                self.end_block();
            }
        }
    }

    fn end_block(&mut self) {
        let block = std::mem::take(&mut self.block).finalize();
        self.group.update(block);
        if self.seen.is_multiple_of(1 << self.group_log2) || self.seen == self.content {
            self.groups.push(std::mem::take(&mut self.group).finalize().into());
        }
    }

    /// `None` if the content had another length than announced.
    pub fn finish(self) -> Option<Table> {
        (self.seen == self.content).then(|| Table {
            content: self.content,
            group_log2: self.group_log2,
            sha512: self.sha512.finalize().into(),
            groups: self.groups,
        })
    }
}

/// Reads the content of `file` from `offset` on and checks every group against `table`, on `threads`
/// threads. Returns the first group that differs. This is what the runtime does while it copies a package.
pub fn check_groups(
    file: &Path,
    offset: u64,
    table: &Table,
    threads: usize,
) -> std::io::Result<Option<usize>> {
    let len = std::fs::metadata(file)?.len();
    if len != offset + table.content {
        return Ok(Some(table.groups.len().min((len.saturating_sub(offset) / table.group_size()) as usize)));
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let bad = std::sync::Mutex::new(None::<usize>);
    std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads.max(1))
            .map(|_| {
                s.spawn(|| -> std::io::Result<()> {
                    let mut f = File::open(file)?;
                    let mut buf = vec![];
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if i >= table.groups.len() {
                            return Ok(());
                        }
                        let (start, size) = table.group(i);
                        buf.resize(size as usize, 0);
                        read_at(&mut f, offset + start, &mut buf)?;
                        if group_hash(&buf) != table.groups[i] {
                            let mut b = bad.lock().unwrap();
                            *b = Some(b.map_or(i, |old| old.min(i)));
                        }
                    }
                })
            })
            .collect();
        workers.into_iter().try_for_each(|w| w.join().expect("worker"))
    })?;
    Ok(bad.into_inner().unwrap())
}

pub(crate) fn read_at(f: &mut File, at: u64, buf: &mut [u8]) -> std::io::Result<()> {
    use std::io::{Seek, SeekFrom};
    f.seek(SeekFrom::Start(at))?;
    f.read_exact(buf)
}
