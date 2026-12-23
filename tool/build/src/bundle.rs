//! Writes `game.swbn`, a signed web bundle as Chromium 159 reads it: format b2 inside an integrity
//! block 2b. Chromium accepts only canonical CBOR: shortest lengths, map keys sorted.
//!
//! The integrity block also carries the block table (`blocks.rs`), so that the Ignis runtime can start the
//! game without reading all of it. Stock browsers ignore it.

use crate::blocks::{self, Builder};
use crate::{At, Error, Result};
use ed25519_dalek::{Signer, SigningKey};
use ignis_pack::manifest::Hash;
use ignis_record::bundle::{Seal, app_id};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs::File;
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// Chromium reads the list of files in one piece and refuses more than this.
const MAX_INDEX: usize = 1 << 20;

pub enum Body {
    Bytes(Vec<u8>),
    /// `size` bytes of a file from `offset` on. The build stops if they have another hash than this.
    File {
        path: PathBuf,
        offset: u64,
        size: u64,
        sha256: Option<[u8; 32]>,
    },
}

pub struct Resource {
    /// Path in the app without the first slash, not escaped.
    pub name: String,
    /// Small letters only. `content-type` is required.
    pub headers: Vec<(&'static str, String)>,
    pub body: Body,
}

/// The resources stay in their order; big ones begin at group borders.
pub fn write(out: &Path, key: &SigningKey, resources: &[Resource]) -> Result<Seal> {
    write_as(out, key, resources, Some(resources.len()), true)
}

/// As [`write`], for a game: the first `start` resources are what the game reads first and stay together
/// in this order at the front; all others follow sorted by name, the small ones first ([`plan`]).
pub fn write_game(out: &Path, key: &SigningKey, resources: &[Resource], start: usize) -> Result<Seal> {
    write_as(out, key, resources, Some(start), true)
}

/// Without the block table and without the layout of [`plan`]: the same bytes as the reference tools write,
/// and the way a package of an older `ignis build` looks to the runtime.
pub fn write_without_table(out: &Path, key: &SigningKey, resources: &[Resource]) -> Result<Seal> {
    write_as(out, key, resources, None, false)
}

/// One item of the responses array.
enum Part {
    Resource(usize),
    /// An item that no address points to, of this many bytes in all ([`pad_items`]).
    Pad(u64),
}

/// Where everything goes. The runtime checks a group of the content as a whole when a file in it is first
/// read, so:
/// - the start files lie together at the front, in few groups;
/// - every file bigger than a group begins at a group border, so it covers the fewest groups, and an update
///   that changes other files leaves its groups as they are;
/// - the order does not depend on anything but the names, so it is the same from one version to the next.
///
/// Group borders are counted from the first byte of the content, which is the first byte of the bundle.
/// The group size depends on the length, and the list of files (which comes first) on where the files lie:
/// so the plan is made again until nothing changes.
pub struct Plan {
    parts: Vec<Part>,
    front: Vec<u8>,
    /// Of the content, that is of the whole bundle.
    pub length: u64,
}

/// `start`: how many resources lead; `None` keeps the order as it is and adds no padding.
pub fn plan(id: &str, resources: &[Resource], start: Option<usize>) -> Result<Plan> {
    let mut heads = vec![];
    let mut sizes = vec![];
    for r in resources {
        let mut headers = vec![(bytes(b":status"), bytes(b"200"))];
        headers.extend(r.headers.iter().map(|(k, v)| (bytes(k.as_bytes()), bytes(v.as_bytes()))));
        let size = match &r.body {
            Body::Bytes(b) => b.len() as u64,
            Body::File { size, .. } => *size,
        };
        heads.push([head(ARRAY, 2), bytes(&map(headers)), head(BYTES, size)].concat());
        sizes.push(size);
    }
    let layout = start.is_some();
    let start = start.unwrap_or(resources.len()).min(resources.len());
    let by_name = |mut v: Vec<usize>| {
        v.sort_by(|a, b| resources[*a].name.cmp(&resources[*b].name));
        v
    };
    let unpadded: u64 = heads.iter().zip(&sizes).map(|(h, s)| h.len() as u64 + s).sum();
    let mut g = blocks::group_log2(unpadded);
    let mut front_len = 0u64;
    let mut nudge = 0u64;
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..200 {
        if g > blocks::MAX_GROUP_LOG2 {
            break;
        }
        let group = 1u64 << g;
        let (small, big): (Vec<usize>, Vec<usize>) =
            (start..resources.len()).partition(|i| sizes[*i] <= group);
        let order = (0..start).chain(by_name(small)).chain(by_name(big));

        let mut parts = vec![];
        let mut pos = front_len;
        if nudge > 0 {
            parts.push(Part::Pad(nudge));
            pos += nudge;
        }
        let mut at = vec![0; resources.len()];
        for i in order {
            let h = heads[i].len() as u64;
            if layout && sizes[i] > group {
                let mut gap = (group - (pos + h) % group) % group;
                if gap > 0 && pad_items(gap).is_none() {
                    gap += group;
                }
                if gap > 0 {
                    parts.push(Part::Pad(gap));
                    pos += gap;
                }
            }
            at[i] = pos;
            parts.push(Part::Resource(i));
            pos += h + sizes[i];
        }
        let end = head(BYTES, 8).len() as u64 + 8;
        let needed = blocks::group_log2(pos + end);
        if needed > g {
            g = needed;
            continue;
        }
        if needed < g {
            // The padding of the larger group size made the bundle shorter than that size needs: fill.
            let least = (blocks::MAX_GROUPS << (g - 1)) + 1;
            let gap = (least - (pos + end)).max(4);
            parts.push(Part::Pad(gap));
            pos += gap;
        }
        let items: u64 = parts
            .iter()
            .map(|p| match p {
                Part::Pad(n) => pad_items(*n).map_or(0, |v| v.len() as u64),
                Part::Resource(_) => 1,
            })
            .sum();
        let responses_head = head(ARRAY, items).len() as u64;
        let Some(section) = front_len.checked_sub(responses_head) else {
            front_len = responses_head;
            continue;
        };
        let mut index = vec![];
        for (i, r) in resources.iter().enumerate() {
            let place = array(&[head_int(at[i] - section), head_int(heads[i].len() as u64 + sizes[i])]);
            for path in addresses(&r.name) {
                index.push((text(&format!("isolated-app://{id}/{path}")), place.clone()));
            }
        }
        let index = map(index);
        if index.len() > MAX_INDEX {
            return Err(Error::Web(format!(
                "the list of files is {} KB, and the browser reads at most 1024 KB. Put small files together",
                index.len() / 1024
            )));
        }
        let sections =
            array(&[text("index"), head_int(index.len() as u64), text("responses"), head_int(pos - section)]);
        let front = [
            head(ARRAY, 5),
            bytes("🌐📦".as_bytes()),
            bytes(b"b2\0\0"),
            bytes(&sections),
            head(ARRAY, 2),
            index,
            head(ARRAY, items),
        ]
        .concat();
        if front.len() as u64 == front_len {
            return Ok(Plan { parts, front, length: pos + end });
        }
        // The list of files can grow and shrink by turns when an offset sits at a border of its CBOR length:
        // then move the files a little.
        if !seen.insert((front.len(), g, nudge)) {
            nudge += 8;
        }
        front_len = front.len() as u64;
    }
    if g > blocks::MAX_GROUP_LOG2 {
        let gb = unpadded / 1_000_000_000;
        return Err(Error::Web(format!("the game has {gb} GB; packages end at 1 TiB")));
    }
    Err(Error::SelfCheck("the files of the package found no fixed place".into()))
}

/// The sizes of the payloads of the items that fill exactly `gap` bytes: each item is
/// `[bstr(empty map), bstr(n zeros)]`, `3 + head(n) + n` bytes. One item fits any gap of 4 to 27 bytes and
/// most others; the few that it cannot fill take two. Nothing fills 1 to 3 bytes.
pub fn pad_items(gap: u64) -> Option<Vec<u64>> {
    let one = |gap: u64| {
        [1u64, 2, 3, 5, 9].into_iter().find_map(|h| {
            let n = gap.checked_sub(3 + h)?;
            (head(BYTES, n).len() as u64 == h).then_some(n)
        })
    };
    match gap {
        0 => Some(vec![]),
        _ => one(gap).map(|n| vec![n]).or_else(|| one(gap.checked_sub(4)?).map(|n| vec![0, n])),
    }
}

fn write_as(
    out: &Path,
    key: &SigningKey,
    resources: &[Resource],
    start: Option<usize>,
    with_table: bool,
) -> Result<Seal> {
    let public = key.verifying_key().to_bytes();
    let id = app_id(&public);
    let Plan { parts, front, length } = plan(&id, resources, start)?;

    // The signature and the table stand in front of what they cover, but their sizes are known: leave room.
    let table_size = with_table.then(|| blocks::encoded_len(length));
    let block = |table: Option<&[u8]>, signature: &[u8; 64]| {
        let stack = array(&[array(&[key_attribute(&public), bytes(signature)])]);
        integrity_block(&id, table, &stack)
    };
    let block_size = block(table_size.map(|n| vec![0; n]).as_deref(), &[0; 64]).len();
    let mut o = Out { to: BufWriter::new(File::create(out).at(out)?), hash: Builder::new(length) };
    o.to.write_all(&vec![0; block_size]).at(out)?;
    o.write_all(&front).at(out)?;
    let zeros = vec![0; 1 << 16];
    for part in &parts {
        let i = match part {
            Part::Pad(gap) => {
                for n in pad_items(*gap).expect("planned") {
                    o.write_all(&[0x82, 0x41, 0xa0]).at(out)?;
                    o.write_all(&head(BYTES, n)).at(out)?;
                    let mut left = n;
                    while left > 0 {
                        let now = left.min(zeros.len() as u64);
                        o.write_all(&zeros[..now as usize]).at(out)?;
                        left -= now;
                    }
                }
                continue;
            }
            Part::Resource(i) => *i,
        };
        let r = &resources[i];
        let size = match &r.body {
            Body::Bytes(b) => b.len() as u64,
            Body::File { size, .. } => *size,
        };
        let mut headers = vec![(bytes(b":status"), bytes(b"200"))];
        headers.extend(r.headers.iter().map(|(k, v)| (bytes(k.as_bytes()), bytes(v.as_bytes()))));
        o.write_all(&[head(ARRAY, 2), bytes(&map(headers)), head(BYTES, size)].concat()).at(out)?;
        match &r.body {
            Body::Bytes(b) => o.write_all(b).at(out)?,
            Body::File { path, offset, size, sha256 } => {
                let mut f = File::open(path).at(path)?;
                f.seek(SeekFrom::Start(*offset)).at(path)?;
                let (mut f, mut h, mut left) = (f.take(*size), Sha256::new(), *size);
                let mut buf = vec![0; 1 << 16];
                while left > 0 {
                    let n = f.read(&mut buf).at(path)?;
                    if n == 0 {
                        break;
                    }
                    h.update(&buf[..n]);
                    o.write_all(&buf[..n]).at(out)?;
                    left -= n as u64;
                }
                if left > 0 || sha256.is_some_and(|want| <[u8; 32]>::from(h.finalize()) != want) {
                    return Err(Error::SelfCheck(format!("{} changed during the build", r.name)));
                }
            }
        }
    }
    o.write_all(&head(BYTES, 8)).at(out)?;
    o.write_all(&length.to_be_bytes()).at(out)?;

    let made = o
        .hash
        .finish()
        .ok_or_else(|| Error::SelfCheck("the bundle has another length than planned".into()))?;
    let encoded = made.encode();
    let table = with_table.then_some(&encoded[..]);
    let mut message = vec![];
    for part in [made.sha512.to_vec(), integrity_block(&id, table, &head(ARRAY, 0)), key_attribute(&public)] {
        message.extend((part.len() as u64).to_be_bytes());
        message.extend(part);
    }
    let block = block(table, &key.sign(&message).to_bytes());
    assert_eq!(block.len(), block_size, "the room left for the integrity block");
    let mut file = o.to.into_inner().map_err(|e| e.into_error()).at(out)?;
    file.seek(SeekFrom::Start(0)).at(out)?;
    file.write_all(&block).at(out)?;
    file.sync_all().at(out)?;
    Ok(Seal {
        size: block_size as u64 + length,
        block_size: block_size as u64,
        block_sha256: Hash(ignis_pack::sha256(&block)),
    })
}

/// Hashes what it writes.
struct Out {
    to: BufWriter<File>,
    hash: Builder,
}

impl Write for Out {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.to.write_all(b)?;
        self.hash.update(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.to.flush()
    }
}

fn integrity_block(id: &str, table: Option<&[u8]>, signatures: &[u8]) -> Vec<u8> {
    let mut attributes = vec![(text("webBundleId"), text(id))];
    attributes.extend(table.map(|t| (text(blocks::ATTRIBUTE), bytes(t))));
    let attributes = map(attributes);
    array(&[bytes("🖋📦".as_bytes()), bytes(b"2b\0\0"), attributes, signatures.to_vec()])
}

fn key_attribute(public: &[u8; 32]) -> Vec<u8> {
    map(vec![(text("ed25519PublicKey"), bytes(public))])
}

/// Chromium compares addresses as text, so every spelling that a web server would accept has to be there.
fn addresses(name: &str) -> BTreeSet<String> {
    // A folder is its index.html.
    let folder = name.strip_suffix("index.html").filter(|f| f.is_empty() || f.ends_with('/'));
    let names = [Some(name), folder].into_iter().flatten();
    names.flat_map(|n| [escape(n), escape_all(n)]).collect()
}

/// How Chromium itself writes a path (`url_canon_path.cc`).
pub fn escape(name: &str) -> String {
    let special = |b| matches!(b, 0..=b' ' | b'"' | b'#' | b'%' | b'<' | b'>' | b'?' | b'\\' | b'^' | b'`' | b'{'..=b'}' | 0x7f..);
    percent(name, special)
}

/// What `encodeURIComponent` makes of every part of the path.
fn escape_all(name: &str) -> String {
    percent(name, |b| !b.is_ascii_alphanumeric() && !b"-_.!~*'()/".contains(&b))
}

fn percent(name: &str, special: impl Fn(u8) -> bool) -> String {
    name.bytes().map(|b| if special(b) { format!("%{b:02X}") } else { char::from(b).to_string() }).collect()
}

const INT: u8 = 0;
const BYTES: u8 = 2;
const TEXT: u8 = 3;
const ARRAY: u8 = 4;
const MAP: u8 = 5;

fn head(kind: u8, n: u64) -> Vec<u8> {
    let kind = kind << 5;
    match n {
        0..24 => vec![kind | n as u8],
        24..0x100 => vec![kind | 24, n as u8],
        0x100..0x1_0000 => [&[kind | 25][..], &(n as u16).to_be_bytes()].concat(),
        0x1_0000..0x1_0000_0000 => [&[kind | 26][..], &(n as u32).to_be_bytes()].concat(),
        _ => [&[kind | 27][..], &n.to_be_bytes()].concat(),
    }
}

fn head_int(n: u64) -> Vec<u8> {
    head(INT, n)
}

fn bytes(b: &[u8]) -> Vec<u8> {
    [&head(BYTES, b.len() as u64), b].concat()
}

fn text(s: &str) -> Vec<u8> {
    [&head(TEXT, s.len() as u64), s.as_bytes()].concat()
}

fn array(items: &[Vec<u8>]) -> Vec<u8> {
    [head(ARRAY, items.len() as u64), items.concat()].concat()
}

/// Takes keys and values that are encoded already. A key begins with its length, so sorting the encoded
/// keys sorts by length first, as the format wants.
fn map(mut entries: Vec<(Vec<u8>, Vec<u8>)>) -> Vec<u8> {
    entries.sort();
    let mut out = head(MAP, entries.len() as u64);
    entries.iter().for_each(|(k, v)| out.extend([&k[..], v].concat()));
    out
}
