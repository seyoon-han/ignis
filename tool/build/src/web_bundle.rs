//! Reads the web bundle inside a package the way Chromium 159 reads it for an isolated app
//! (`components/web_package/web_bundle_parser.cc`, `rust/parser.rs`, `rust/http.rs`, and the checks of
//! `isolated_web_apps/reading/validator.cc`): the same reads, the same limits, the same refusals. A package
//! that passes here opens in the browser; one that fails here, fails there with the same reason.

use crate::verify::{Value, header, parse};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

/// What the browser reads first: the array head, magic, version and the head of the section lengths.
const FIRST_READ: u64 = 24;
const MAX_SECTION_LENGTHS: u64 = 8192;
const MAX_METADATA_SECTION: u64 = 1 << 20;
const MAX_RESPONSE_HEADERS: u64 = 512 << 10;
const MAX_ITEM_HEAD: u64 = 9;
const FIRST_RESPONSE_READ: u64 = 4096;
const MAGIC: &[u8] = "🌐📦".as_bytes();
const KNOWN: [&str; 4] = ["index", "critical", "primary", "responses"];

/// One address of the index.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub url: String,
    /// Of the payload, counted from the first byte of the bundle.
    pub payload: u64,
    pub payload_length: u64,
    pub status: u16,
    pub headers: Vec<(String, String)>,
}

#[derive(Debug)]
pub struct Bundle {
    pub entries: Vec<Entry>,
    pub index_size: u64,
    /// Bytes of the responses section that no address points to: the padding of `ignis build`.
    pub padding: u64,
}

/// Reads at most `n` bytes from `at`; fewer at the end of the file, like the browser's data source.
fn read_at(f: &mut File, at: u64, n: u64) -> Result<Vec<u8>, String> {
    let mut out = vec![];
    f.seek(SeekFrom::Start(at)).map_err(|e| e.to_string())?;
    f.take(n).read_to_end(&mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Exactly `n` bytes from `at`, or the reason why not.
fn read_exact_at(f: &mut File, at: u64, n: u64, what: &str) -> Result<Vec<u8>, String> {
    let out = read_at(f, at, n)?;
    if (out.len() as u64) < n {
        return Err(format!("{what} goes beyond the end of the file"));
    }
    Ok(out)
}

fn byte_string<'a>(b: &mut &'a [u8], what: &str) -> Result<&'a [u8], String> {
    match header(b) {
        Ok((2, _, n)) if n <= b.len() as u64 => {
            let (s, rest) = b.split_at(n as usize);
            *b = rest;
            Ok(s)
        }
        _ => Err(format!("cannot read {what}")),
    }
}

fn exact(bytes: &[u8], what: &str) -> Result<Value, String> {
    match parse(bytes) {
        Ok((v, n)) if n == bytes.len() => Ok(v),
        Ok(_) => Err(format!("{what}: bytes after the CBOR value")),
        Err(e) => Err(format!("{what} is not valid CBOR: {e}")),
    }
}

/// The bundle starts at `start` in `file`, right after the integrity block, as the browser of an isolated
/// app is told. `web_bundle_id` is the id of the signed package.
pub fn read(file: &mut File, start: u64, web_bundle_id: &str) -> Result<Bundle, String> {
    let file_length = file.metadata().map_err(|e| e.to_string())?.len();

    // Top level: [magic, version, section-lengths, sections, length].
    let first = read_at(file, start, FIRST_READ)?;
    let mut b = &first[..];
    match header(&mut b) {
        Ok((4, _, 5)) => {}
        Ok((4, _, 6)) => return Err("bundle of version b1, which Chromium no longer reads".into()),
        _ => return Err("wrong magic bytes or wrong size of the top-level array".into()),
    }
    if byte_string(&mut b, "the magic bytes")? != MAGIC {
        return Err("wrong magic bytes".into());
    }
    if byte_string(&mut b, "the version")? != b"b2\0\0" {
        return Err("the version is not b2".into());
    }
    let lengths_len = match header(&mut b) {
        Ok((2, _, n)) => n,
        _ => return Err("cannot read the size of section-lengths".into()),
    };
    if lengths_len >= MAX_SECTION_LENGTHS {
        return Err("section-lengths is 8192 bytes or more".into());
    }
    let at = start + (first.len() - b.len()) as u64;

    // Section lengths, then the head of the sections array.
    let data = read_at(file, at, lengths_len + MAX_ITEM_HEAD)?;
    if (data.len() as u64) < lengths_len {
        return Err("cannot read section-lengths".into());
    }
    let (lengths, mut rest) = data.split_at(lengths_len as usize);
    let Value::Array(lengths) = exact(lengths, "section-lengths")? else {
        return Err("section-lengths is not an array".into());
    };
    if lengths.len() % 2 != 0 {
        return Err("section-lengths has an odd number of items".into());
    }
    let before = rest.len();
    match header(&mut rest) {
        Ok((4, _, n)) if n == lengths.len() as u64 / 2 => {}
        Ok((4, _, _)) => return Err("the number of sections differs from section-lengths".into()),
        _ => return Err("cannot read the number of sections".into()),
    }
    let mut offset = at + lengths_len + (before - rest.len()) as u64;
    let mut sections: Vec<(String, u64, u64)> = vec![];
    for pair in lengths.chunks(2) {
        let [Value::Text(name), Value::Int(len @ 0..)] = pair else {
            return Err("cannot parse section-lengths".into());
        };
        if sections.iter().any(|(n, _, _)| n == name) {
            return Err(format!("section {name:?} is there twice"));
        }
        sections.push((name.clone(), offset, *len as u64));
        offset = offset.checked_add(*len as u64).ok_or("section offsets overflow")?;
    }
    let Some((name, responses_at, responses_len)) = sections.last().cloned() else {
        return Err("the responses section is not the last section".into());
    };
    if name != "responses" {
        return Err("the responses section is not the last section".into());
    }

    let mut entries = vec![];
    let mut index_size = 0;
    for (name, at, len) in &sections[..sections.len() - 1] {
        if !["index", "critical", "primary"].contains(&name.as_str()) {
            continue;
        }
        if *len > MAX_METADATA_SECTION {
            return Err(format!("section {name:?} is larger than 1 MB, which the browser does not read"));
        }
        let data = read_exact_at(file, *at, *len, &format!("section {name:?}"))?;
        let value = exact(&data, &format!("section {name:?}"))?;
        match (name.as_str(), value) {
            ("index", Value::Map(map)) => {
                index_size = *len;
                for (key, place) in map {
                    let Value::Text(url) = key else { return Err("index: an address is not text".into()) };
                    let Value::Array(place) = place else {
                        return Err("index: a value is not an array".into());
                    };
                    let [Value::Int(o @ 0..), Value::Int(l @ 0..)] = place[..] else {
                        return Err("index: a value is not [offset, length]".into());
                    };
                    let (o, l) = (o as u64, l as u64);
                    if o.checked_add(l).is_none_or(|end| end > responses_len) {
                        return Err(format!("index: the response of {url} lies outside its section"));
                    }
                    entries.push((url, responses_at + o, l));
                }
            }
            ("index", _) => return Err("the index section is not a map".into()),
            ("critical", Value::Array(names)) => {
                for n in names {
                    match n {
                        Value::Text(n) if KNOWN.contains(&n.as_str()) => {}
                        _ => {
                            return Err(
                                "the critical section names a section the browser does not know".into()
                            );
                        }
                    }
                }
            }
            ("critical", _) => return Err("the critical section is not an array".into()),
            // An isolated app has no primary address: its start is in the manifest.
            ("primary", _) => return Err("a primary URL is there; an isolated app must not have one".into()),
            _ => unreachable!(),
        }
    }
    if entries.is_empty() {
        return Err("the bundle has no index section, or an empty one".into());
    }

    let mut used: Vec<(u64, u64)> = entries.iter().map(|(_, at, len)| (*at, *len)).collect();
    used.sort();
    used.dedup();
    let array_head = read_at(file, responses_at, MAX_ITEM_HEAD)?;
    let mut h = &array_head[..];
    let head_len = match header(&mut h) {
        Ok((4, _, _)) => (array_head.len() - h.len()) as u64,
        _ => 0,
    };
    let padding = responses_len.saturating_sub(head_len + used.iter().map(|(_, l)| l).sum::<u64>());
    let base = format!("isolated-app://{web_bundle_id}/");
    let mut out = vec![];
    for (url, at, len) in entries {
        let path = if let Some(p) = url.strip_prefix(&base) {
            p
        } else if url.starts_with("isolated-app://") {
            return Err(format!("{url} belongs to another app than {web_bundle_id}"));
        } else if url.split('/').next().is_some_and(|f| f.contains(':')) || url.starts_with("//") {
            return Err(format!("{url} is not an address of this app"));
        } else {
            // Relative: the browser reads it against the app's origin.
            url.trim_start_matches('/')
        };
        if path.contains('#') || path.contains('?') {
            return Err(format!("{url}: an address in an app has no query and no fragment"));
        }
        let (status, headers, payload, payload_length) =
            response(file, at, len).map_err(|e| format!("the response of {url}: {e}"))?;
        out.push(Entry {
            url: format!("{base}{path}"),
            payload: payload - start,
            payload_length,
            status,
            headers,
        });
    }

    // The last 8 bytes give the length of the bundle. The browser of an isolated app is told where the
    // bundle starts and does not read them; other readers do.
    let tail = read_exact_at(file, file_length.saturating_sub(9), 9, "the length at the end")?;
    if tail[0] != 0x48 || u64::from_be_bytes(tail[1..].try_into().expect("8 bytes")) != file_length - start {
        return Err("the last 8 bytes do not give the length of the bundle".into());
    }
    Ok(Bundle { entries: out, index_size, padding })
}

/// One response: [headers: bstr .cbor {* bstr => bstr}, payload: bstr]. Returns the status, the headers,
/// where the payload starts in the file and its length.
#[allow(clippy::type_complexity)]
fn response(f: &mut File, at: u64, len: u64) -> Result<(u16, Vec<(String, String)>, u64, u64), String> {
    let mut data = read_at(f, at, len.min(FIRST_RESPONSE_READ))?;
    let mut b = &data[..];
    if !matches!(header(&mut b), Ok((4, _, 2))) {
        return Err("it is not an array of 2".into());
    }
    let header_len = match header(&mut b) {
        Ok((2, _, n)) => n,
        _ => return Err("cannot read the length of its headers".into()),
    };
    if header_len >= MAX_RESPONSE_HEADERS {
        return Err("its headers are 512 KB or more".into());
    }
    let consumed = (data.len() - b.len()) as u64;
    let need = (consumed + header_len + MAX_ITEM_HEAD).min(len);
    if (data.len() as u64) < need {
        data = read_at(f, at, need)?;
    }
    let mut b = &data[consumed as usize..];
    if (b.len() as u64) < header_len {
        return Err("its headers go beyond the end".into());
    }
    let (raw, rest) = b.split_at(header_len as usize);
    b = rest;
    let Value::Map(map) = exact(raw, "its headers").map_err(|_| "cannot parse its headers")? else {
        return Err("cannot parse its headers".into());
    };
    let mut status = None;
    let mut headers = vec![];
    for (k, v) in map {
        let (Value::Bytes(k), Value::Bytes(v)) = (k, v) else {
            return Err("cannot parse its headers".into());
        };
        match &k[..] {
            b":status" if status.is_none() => match &v[..] {
                [a @ b'0'..=b'9', b @ b'0'..=b'9', c @ b'0'..=b'9'] => {
                    status = Some((a - b'0') as u16 * 100 + (b - b'0') as u16 * 10 + (c - b'0') as u16)
                }
                _ => return Err(":status is not 3 digits".into()),
            },
            [b':', ..] => return Err("it has a pseudo-header other than one :status".into()),
            _ => {
                if !header_name(&k) || !header_value(&v) {
                    return Err(format!("the header {:?} is not valid", String::from_utf8_lossy(&k)));
                }
                let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
                headers.push((text(&k), text(&v)));
            }
        }
    }
    let Some(status) = status else { return Err("it has no :status".into()) };
    let before = b.len();
    let payload_len = match header(&mut b) {
        Ok((2, _, n)) => n,
        _ => return Err("cannot read the length of its payload".into()),
    };
    if payload_len > 0 && !headers.iter().any(|(k, _)| k == "content-type") {
        return Err("it is not empty and has no content-type".into());
    }
    let heads = consumed + header_len + (before - b.len()) as u64;
    if heads.checked_add(payload_len) != Some(len) {
        return Err("its length differs from the index".into());
    }
    Ok((status, headers, at + heads, payload_len))
}

/// `rust/http.rs`: a token in small letters.
fn header_name(n: &[u8]) -> bool {
    !n.is_empty()
        && n.iter()
            .all(|&b| b.is_ascii_graphic() && !b"\"(),/:;<=>?@[\\]{}".contains(&b) && !b.is_ascii_uppercase())
}

fn header_value(v: &[u8]) -> bool {
    let vchar = |b: &u8| b.is_ascii_graphic() || *b >= 0x80;
    match v {
        [] => true,
        [b] => vchar(b),
        [first, mid @ .., last] => {
            vchar(first) && vchar(last) && mid.iter().all(|b| vchar(b) || *b == b' ' || *b == b'\t')
        }
    }
}
