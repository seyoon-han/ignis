//! Checks a package the two ways a browser can:
//! - `stock`: what Chromium 159 does (`components/web_package/signed_web_bundles`): parse the integrity
//!   block as strict CBOR, re-encode its attributes, hash everything behind it with SHA-512, verify every
//!   Ed25519 signature over (that hash, the integrity block without signatures, the signature attributes).
//! - `fast`: what the Ignis runtime does with a block table (patch 0015): the same signatures, but over the
//!   SHA-512 that the signed table names; the content is checked group by group when it is read.
//! - [`check`]: what `ignis verify` does: one read of the content for the real SHA-512 and every group,
//!   both signature checks, the direct comparison of the table's SHA-512 with the content's, and the web
//!   bundle read as the browser reads it ([`crate::web_bundle`]). It says which part is wrong.

use crate::blocks::{self, Table};
use crate::web_bundle;
use ed25519_dalek::{Signature, VerifyingKey};
use ignis_record::bundle::app_id;
use sha2::{Digest, Sha512};
use std::fs::File;
use std::io::{Read, Seek};
use std::path::Path;

/// Chromium reads at most this much for the integrity block.
pub const MAX_BLOCK: u64 = 1 << 20;
const MAGIC: &[u8] = "🖋📦".as_bytes();
const VERSION: &[u8] = b"2b\0\0";

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Bytes(Vec<u8>),
    Text(String),
    Array(Vec<Value>),
    Map(Vec<(Value, Value)>),
    Simple(u8),
}

/// Chromium's rules (`components/cbor/rust/reader.rs`): shortest lengths, map keys in canonical order
/// without repeats, no floats, no indefinite lengths, at most 16 levels.
pub fn parse(mut input: &[u8]) -> Result<(Value, usize), String> {
    let len = input.len();
    let v = item(&mut input, 0)?;
    Ok((v, len - input.len()))
}

fn take<'a>(b: &mut &'a [u8], n: u64) -> Result<&'a [u8], String> {
    let n = usize::try_from(n).map_err(|_| "too long")?;
    if b.len() < n {
        return Err("CBOR ends early".into());
    }
    let (head, rest) = b.split_at(n);
    *b = rest;
    Ok(head)
}

pub(crate) fn header(b: &mut &[u8]) -> Result<(u8, u8, u64), String> {
    let first = take(b, 1)?[0];
    let (major, info) = (first >> 5, first & 31);
    let arg = match info {
        0..24 => info as u64,
        24..28 => {
            let n = 1u64 << (info - 24);
            let v = take(b, n)?.iter().fold(0u64, |a, x| a << 8 | *x as u64);
            if minimal(v) != n {
                return Err("CBOR length is not the shortest".into());
            }
            v
        }
        _ => return Err("CBOR with an unknown length".into()),
    };
    Ok((major, info, arg))
}

fn minimal(v: u64) -> u64 {
    match v {
        0..24 => 0,
        24..0x100 => 1,
        0x100..0x1_0000 => 2,
        0x1_0000..0x1_0000_0000 => 4,
        _ => 8,
    }
}

fn item(b: &mut &[u8], depth: usize) -> Result<Value, String> {
    if depth > 16 {
        return Err("CBOR nested too deep".into());
    }
    let (major, info, arg) = header(b)?;
    let int = || i64::try_from(arg).map_err(|_| "CBOR integer out of range".to_string());
    Ok(match major {
        0 => Value::Int(int()?),
        1 => Value::Int(!int()?),
        2 => Value::Bytes(take(b, arg)?.to_vec()),
        3 => Value::Text(String::from_utf8(take(b, arg)?.to_vec()).map_err(|_| "CBOR text is not UTF-8")?),
        4 => Value::Array((0..arg).map(|_| item(b, depth + 1)).collect::<Result<_, _>>()?),
        5 => {
            let mut entries: Vec<(Value, Value)> = vec![];
            for _ in 0..arg {
                let key = item(b, depth + 1)?;
                if !matches!(key, Value::Int(_) | Value::Bytes(_) | Value::Text(_)) {
                    return Err("CBOR map key of a wrong kind".into());
                }
                if entries.last().is_some_and(|(last, _)| encode(last) >= encode(&key)) {
                    return Err("CBOR map keys out of order or repeated".into());
                }
                let value = item(b, depth + 1)?;
                entries.push((key, value));
            }
            Value::Map(entries)
        }
        7 if (20..=23).contains(&info) => Value::Simple(info),
        _ => return Err("CBOR value of a kind that Chromium refuses".into()),
    })
}

/// The canonical bytes. Keys compare by major type, length, then bytes, which is the order of their
/// encodings for the key kinds allowed here.
pub fn encode(v: &Value) -> Vec<u8> {
    let head = |major: u8, n: u64| -> Vec<u8> {
        let size = minimal(n) as usize;
        let info = match size {
            0 => n as u8,
            1 => 24,
            2 => 25,
            4 => 26,
            _ => 27,
        };
        [&[major << 5 | info][..], &n.to_be_bytes()[8 - size..]].concat()
    };
    match v {
        Value::Int(i) if *i >= 0 => head(0, *i as u64),
        Value::Int(i) => head(1, !*i as u64),
        Value::Bytes(b) => [head(2, b.len() as u64), b.clone()].concat(),
        Value::Text(t) => [head(3, t.len() as u64), t.as_bytes().to_vec()].concat(),
        Value::Array(a) => [head(4, a.len() as u64), a.iter().flat_map(encode).collect()].concat(),
        Value::Map(m) => {
            [head(5, m.len() as u64), m.iter().flat_map(|(k, v)| [encode(k), encode(v)].concat()).collect()]
                .concat()
        }
        Value::Simple(s) => vec![7 << 5 | s],
    }
}

fn get<'a>(map: &'a [(Value, Value)], key: &str) -> Option<&'a Value> {
    map.iter().find(|(k, _)| matches!(k, Value::Text(t) if t == key)).map(|(_, v)| v)
}

#[derive(Debug)]
pub struct Signer {
    pub attributes: Vec<u8>,
    /// `None` for a key type that Chromium skips.
    pub ed25519: Option<[u8; 32]>,
    pub signature: Vec<u8>,
}

#[derive(Debug)]
pub struct IntegrityBlock {
    pub size: u64,
    pub web_bundle_id: String,
    /// As Chromium re-encodes them, which is what the signature covers.
    pub attributes: Vec<u8>,
    pub table: Option<Vec<u8>>,
    /// `ignisBlocks` is there but no byte string: a table the runtime cannot use (full pass).
    pub table_not_bytes: bool,
    pub signers: Vec<Signer>,
}

impl IntegrityBlock {
    /// What every signature signs, given the SHA-512 of the content.
    pub fn payload(&self, sha512: &[u8; 64], signer: &Signer) -> Vec<u8> {
        let empty = [
            encode(&Value::Bytes(MAGIC.to_vec())),
            encode(&Value::Bytes(VERSION.to_vec())),
            self.attributes.clone(),
            encode(&Value::Array(vec![])),
        ];
        let empty = [vec![0x84], empty.concat()].concat();
        let mut out = vec![];
        for part in [&sha512[..], &empty, &signer.attributes] {
            out.extend((part.len() as u64).to_be_bytes());
            out.extend(part);
        }
        out
    }

    pub fn read(file: &Path) -> Result<Self, String> {
        let mut head = vec![];
        File::open(file).and_then(|f| f.take(MAX_BLOCK).read_to_end(&mut head)).map_err(|e| e.to_string())?;
        Self::parse(&head)
    }

    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let (v, size) = parse(bytes)?;
        let Value::Array(top) = v else { return Err("integrity block is not an array".into()) };
        let [Value::Bytes(magic), Value::Bytes(version), Value::Map(attributes), Value::Array(stack)] =
            &top[..]
        else {
            return Err("integrity block has the wrong parts".into());
        };
        if magic != MAGIC || version != VERSION {
            return Err("not an integrity block of version 2b".into());
        }
        let Some(Value::Text(id)) = get(attributes, "webBundleId") else {
            return Err("integrity block without webBundleId".into());
        };
        let (table, table_not_bytes) = match get(attributes, blocks::ATTRIBUTE) {
            None => (None, false),
            Some(Value::Bytes(t)) => (Some(t.clone()), false),
            Some(_) => (None, true),
        };
        let mut signers = vec![];
        for (i, entry) in stack.iter().enumerate() {
            let Value::Array(e) = entry else { return Err("signature entry is not an array".into()) };
            let [Value::Map(attrs), Value::Bytes(signature)] = &e[..] else {
                return Err("signature entry has the wrong parts".into());
            };
            if get(attrs, "ecdsaP256SHA256PublicKey").is_some() {
                return Err("ECDSA signatures are not checked here".into());
            }
            let ed25519 = match get(attrs, "ed25519PublicKey") {
                Some(Value::Bytes(k)) => {
                    Some(<[u8; 32]>::try_from(&k[..]).map_err(|_| "Ed25519 key length")?)
                }
                Some(_) => return Err("Ed25519 key is not a byte string".into()),
                None if i == 0 => return Err("first signature of an unknown type".into()),
                None => None,
            };
            if ed25519.is_some() && signature.len() != 64 {
                return Err("Ed25519 signature length".into());
            }
            signers.push(Signer {
                attributes: encode(&Value::Map(attrs.clone())),
                ed25519,
                signature: signature.clone(),
            });
        }
        if signers.is_empty() {
            return Err("no signature".into());
        }
        let first = signers[0].ed25519.expect("checked above");
        if app_id(&first) != *id && !signers.iter().any(|s| s.ed25519.is_some_and(|k| app_id(&k) == *id)) {
            return Err("webBundleId belongs to none of the keys".into());
        }
        Ok(IntegrityBlock {
            size: size as u64,
            web_bundle_id: id.clone(),
            attributes: encode(&Value::Map(attributes.clone())),
            table,
            table_not_bytes,
            signers,
        })
    }

    fn check_signatures(&self, sha512: &[u8; 64]) -> Result<(), String> {
        for s in &self.signers {
            let Some(key) = s.ed25519 else { continue };
            let key = VerifyingKey::from_bytes(&key).map_err(|e| e.to_string())?;
            let sig = Signature::from_slice(&s.signature).map_err(|e| e.to_string())?;
            key.verify_strict(&self.payload(sha512, s), &sig).map_err(|_| "the signature is invalid")?;
        }
        Ok(())
    }
}

/// The check of a stock Chromium 159: reads every byte.
pub fn stock(file: &Path) -> Result<IntegrityBlock, String> {
    let ib = IntegrityBlock::read(file)?;
    let mut f = File::open(file).map_err(|e| e.to_string())?;
    let mut skip = vec![0; ib.size as usize];
    f.read_exact(&mut skip).map_err(|e| e.to_string())?;
    let mut h = Sha512::new();
    let mut buf = vec![0; 10_000_000];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    ib.check_signatures(&h.finalize().into())?;
    Ok(ib)
}

/// What the runtime makes of the attribute `ignisBlocks`.
#[derive(Debug, Clone, PartialEq)]
pub enum TableUse {
    /// No attribute: the stock way.
    None,
    /// A table this runtime cannot use (another format, sizes it does not know, a wrong number of hashes):
    /// not a refusal; the runtime takes today's full pass, like a stock browser.
    Unknown(String),
    Usable(Table),
}

pub fn table_use(ib: &IntegrityBlock) -> TableUse {
    if ib.table_not_bytes {
        return TableUse::Unknown("not a byte string".into());
    }
    match &ib.table {
        None => TableUse::None,
        Some(raw) => match Table::parse(raw) {
            Ok(t) => TableUse::Usable(t),
            Err(why) => TableUse::Unknown(why),
        },
    }
}

/// The start of the Ignis runtime: reads the integrity block and the length of the file, nothing else.
/// `Ok(None)` for a package without a table, or with one the runtime cannot use: it takes the stock way.
pub fn fast(file: &Path) -> Result<Option<(IntegrityBlock, Table)>, String> {
    let ib = IntegrityBlock::read(file)?;
    let TableUse::Usable(table) = table_use(&ib) else { return Ok(None) };
    let len = std::fs::metadata(file).map_err(|e| e.to_string())?.len();
    if len != ib.size + table.content {
        return Err(format!("the file has {len} bytes, the signed table says {}", ib.size + table.content));
    }
    ib.check_signatures(&table.sha512)?;
    Ok(Some((ib, table)))
}

/// Everything `ignis verify` found out about a package.
#[derive(Debug)]
pub struct Checked {
    pub ib: IntegrityBlock,
    pub table: TableUse,
    /// Of the content as it is.
    pub sha512: [u8; 64],
    /// The first group that is not what the table says, if the table is usable and fits the file.
    pub bad_group: Option<usize>,
    /// The file does not have the length that a usable table names.
    pub wrong_length: Option<String>,
    /// The signatures over the real SHA-512: the check of a stock browser.
    pub stock: Result<(), String>,
    /// The signatures over the table's SHA-512: the start of the runtime. Only with a usable table.
    pub fast: Option<Result<(), String>>,
    pub bundle: Result<web_bundle::Bundle, String>,
    pub seconds: f64,
    pub threads: usize,
}

impl Checked {
    /// Each thing that is wrong, in words. Empty for a good package.
    pub fn problems(&self) -> Vec<String> {
        let mut out = vec![];
        let invalid = "the signature is invalid: the package was changed after it was signed, or signed with \
                       another key";
        match &self.table {
            TableUse::Usable(t) => {
                if let Some(w) = &self.wrong_length {
                    out.push(format!("{w}: the browser refuses the package at the start"));
                }
                let fast_ok = matches!(self.fast, Some(Ok(())));
                if let (Some(g), true) = (self.bad_group, fast_ok) {
                    let (at, _) = t.group(g);
                    out.push(format!(
                        "the content was changed after it was signed: group {g} (content bytes from {at}) is not \
                         what the signed table says; the browser ends the game when it reads it, stock browsers \
                         refuse the package"
                    ));
                } else if t.sha512 != self.sha512 {
                    out.push(match (fast_ok, self.stock.is_ok()) {
                        (true, _) => {
                            "the table names another SHA-512 than the content has: the browser would end \
                                      the game; stock browsers refuse the package"
                                .into()
                        }
                        (false, true) => "the table names another SHA-512 than the content has, and the \
                                          signature covers the content's: the browser refuses the package at \
                                          the start"
                            .into(),
                        (false, false) => {
                            format!("{invalid}; also, the table names another SHA-512 than the content has")
                        }
                    });
                } else if !fast_ok && self.wrong_length.is_none() {
                    out.push(invalid.into());
                }
                if let (Some(g), false) = (self.bad_group, fast_ok) {
                    let (at, _) = t.group(g);
                    out.push(format!(
                        "group {g} (content bytes from {at}) is not what the table says: the browser ends the game \
                         when it reads it"
                    ));
                }
            }
            TableUse::None | TableUse::Unknown(_) => {
                if self.stock.is_err() {
                    out.push(invalid.into());
                }
            }
        }
        match &self.bundle {
            Err(e) => out.push(format!("the bundle is not a web bundle the browser can read: {e}")),
            Ok(b) if !b.entries.iter().any(|e| e.url.ends_with("/.well-known/manifest.webmanifest")) => out
                .push(
                    "the bundle has no /.well-known/manifest.webmanifest: the browser cannot install it"
                        .into(),
                ),
            Ok(_) => {}
        }
        out
    }
}

/// Reads the content once, for the real SHA-512 and, with a usable table, every group on up to `threads`
/// threads; then checks the signatures both ways and reads the bundle as the browser does.
pub fn check(file: &Path, threads: usize) -> Result<Checked, String> {
    let ib = IntegrityBlock::read(file)?;
    let len = std::fs::metadata(file).map_err(|e| e.to_string())?.len();
    if len < ib.size {
        return Err("the file ends inside its integrity block".into());
    }
    let table = table_use(&ib);
    let wrong_length = match &table {
        TableUse::Usable(t) if len != ib.size + t.content => {
            Some(format!("the file has {len} bytes, the signed table says {}", ib.size + t.content))
        }
        _ => None,
    };
    let groups = match &table {
        TableUse::Usable(t) if wrong_length.is_none() => Some(t),
        _ => None,
    };
    let t = std::time::Instant::now();
    let (sha512, bad_group, threads) =
        hash_content(file, ib.size, len - ib.size, groups, threads).map_err(|e| e.to_string())?;
    let seconds = t.elapsed().as_secs_f64();
    let stock = ib.check_signatures(&sha512);
    let fast = match &table {
        TableUse::Usable(t) if wrong_length.is_none() => Some(ib.check_signatures(&t.sha512)),
        _ => None,
    };
    let bundle = File::open(file)
        .map_err(|e| e.to_string())
        .and_then(|mut f| web_bundle::read(&mut f, ib.size, &ib.web_bundle_id));
    Ok(Checked { ib, table, sha512, bad_group, wrong_length, stock, fast, bundle, seconds, threads })
}

/// One read of `length` bytes from `start`: this thread reads in order, one thread hashes SHA-512, and with
/// a table up to `threads` threads hash the groups. Memory: about (threads + 3) pieces, a piece being one
/// group (8 MiB without a table). Returns the SHA-512, the first group that differs, and the threads used.
fn hash_content(
    file: &Path,
    start: u64,
    length: u64,
    table: Option<&Table>,
    threads: usize,
) -> std::io::Result<([u8; 64], Option<usize>, usize)> {
    use std::sync::mpsc::{Receiver, sync_channel};
    use std::sync::{Arc, Mutex};
    let piece = table.map_or(8 << 20, |t| t.group_size());
    let pieces = length.div_ceil(piece) as usize;
    let workers = if table.is_some() { threads.clamp(1, pieces.max(1)) } else { 0 };
    let mut f = File::open(file)?;
    f.seek(std::io::SeekFrom::Start(start))?;
    let bad = Mutex::new(None::<usize>);
    let (to_sha, from_reader) = sync_channel::<Arc<Vec<u8>>>(1);
    let (to_groups, for_groups) = sync_channel::<(usize, Arc<Vec<u8>>)>(0);
    let for_groups = Mutex::new(for_groups);
    std::thread::scope(|s| -> std::io::Result<_> {
        let sha = std::thread::Builder::new().spawn_scoped(s, move || {
            let mut h = Sha512::new();
            from_reader.iter().for_each(|p| h.update(&p[..]));
            <[u8; 64]>::from(h.finalize())
        })?;
        let (bad, for_groups) = (&bad, &for_groups);
        let work = move |rx: &Mutex<Receiver<(usize, Arc<Vec<u8>>)>>| loop {
            let next = rx.lock().expect("no panic while held").recv();
            let Ok((i, data)) = next else { return };
            if blocks::group_hash(&data) != table.expect("workers only with a table").groups[i] {
                let mut b = bad.lock().expect("no panic while held");
                *b = Some(b.map_or(i, |old| old.min(i)));
            }
        };
        let mut started = vec![];
        for _ in 0..workers {
            started.push(std::thread::Builder::new().spawn_scoped(s, move || work(for_groups))?);
        }
        let mut read = Ok(());
        for i in 0..pieces {
            let size = piece.min(length - i as u64 * piece) as usize;
            let mut buf = vec![0; size];
            if let Err(e) = f.read_exact(&mut buf) {
                read = Err(e);
                break;
            }
            let buf = Arc::new(buf);
            if to_sha.send(buf.clone()).is_err() {
                break;
            }
            if workers > 0 && to_groups.send((i, buf)).is_err() {
                break;
            }
        }
        drop((to_sha, to_groups));
        started.into_iter().for_each(|w| w.join().expect("a group worker does not panic"));
        let sha512 = sha.join().expect("the SHA-512 thread does not panic");
        read?;
        let first_bad = *bad.lock().expect("no panic while held");
        Ok((sha512, first_bad, workers.max(1)))
    })
}
