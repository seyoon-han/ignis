//! The block table: its format, and what the signature over it proves and does not prove.
//! `verify::stock` is the check of a stock Chromium 159, `verify::fast` the start of the Ignis runtime.

use ed25519_dalek::{Signer as _, SigningKey};
use ignis_build::blocks::{self, Builder, Table};
use ignis_build::bundle::{Body, Resource, write, write_without_table};
use ignis_build::verify::{self, IntegrityBlock, Signer, Value, encode};
use ignis_record::bundle::app_id;
use sha2::{Digest, Sha512};
use std::fs;
use std::path::{Path, PathBuf};

const MB: u64 = 1 << 20;
const GB: u64 = 1 << 30;

fn noise(n: usize, seed: u64) -> Vec<u8> {
    let mut s = seed | 1;
    (0..n)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s as u8
        })
        .collect()
}

fn package(dir: &Path, body: usize, with_table: bool) -> PathBuf {
    let key = SigningKey::from_bytes(&[9; 32]);
    let files = [
        Resource {
            name: "index.html".into(),
            headers: vec![("content-type", "text/html".into())],
            body: Body::Bytes(b"<p>hi".to_vec()),
        },
        Resource {
            name: "big.bin".into(),
            headers: vec![("content-type", "application/octet-stream".into())],
            body: Body::Bytes(noise(body, 5)),
        },
    ];
    let out = dir.join(if with_table { "fast.swbn" } else { "plain.swbn" });
    if with_table { write(&out, &key, &files) } else { write_without_table(&out, &key, &files) }.unwrap();
    out
}

/// Integrity block and content of a package.
fn split(file: &Path) -> (IntegrityBlock, Vec<u8>) {
    let bytes = fs::read(file).unwrap();
    let ib = IntegrityBlock::parse(&bytes).unwrap();
    let content = bytes[ib.size as usize..].to_vec();
    (ib, content)
}

/// Signs `content` with `key` as the publisher would, but with any table and any SHA-512.
fn signed(key: &SigningKey, table: Option<Vec<u8>>, sha512: [u8; 64], content: &[u8], out: &Path) {
    let public = key.verifying_key().to_bytes();
    let text = |s: &str| Value::Text(s.into());
    let mut attrs = vec![(text("webBundleId"), text(&app_id(&public)))];
    if let Some(t) = &table {
        attrs.insert(0, (text(blocks::ATTRIBUTE), Value::Bytes(t.clone())));
    }
    let sig_attrs = Value::Map(vec![(text("ed25519PublicKey"), Value::Bytes(public.to_vec()))]);
    let mut ib = IntegrityBlock {
        size: 0,
        web_bundle_id: app_id(&public),
        attributes: encode(&Value::Map(attrs.clone())),
        table: None,
        table_not_bytes: false,
        signers: vec![Signer { attributes: encode(&sig_attrs), ed25519: Some(public), signature: vec![] }],
    };
    let signature = key.sign(&ib.payload(&sha512, &ib.signers[0])).to_bytes().to_vec();
    ib.signers[0].signature = signature.clone();
    let top = Value::Array(vec![
        Value::Bytes("🖋📦".as_bytes().to_vec()),
        Value::Bytes(b"2b\0\0".to_vec()),
        Value::Map(attrs),
        Value::Array(vec![Value::Array(vec![sig_attrs, Value::Bytes(signature)])]),
    ]);
    fs::write(out, [encode(&top), content.to_vec()].concat()).unwrap();
}

fn table_of(content: &[u8]) -> Table {
    let mut b = Builder::new(content.len() as u64);
    b.update(content);
    b.finish().unwrap()
}

fn flip(file: &Path, at: u64) {
    let mut b = fs::read(file).unwrap();
    b[at as usize] ^= 0x40;
    fs::write(file, b).unwrap();
}

#[test]
fn group_sizes_keep_the_table_small_for_any_game() {
    // (content, group size, entries, bytes of the attribute)
    for (content, group, entries) in [
        (1, 64 << 10, 1),
        (300 * MB, 64 << 10, 4800),
        (GB, 64 << 10, 16384),
        (GB + 1, 128 << 10, 8193),
        (10 * GB, 1 << 20, 10240),
        (100 * GB, 8 << 20, 12800),
        (1024 * GB, 64 << 20, 16384),
    ] {
        let g = blocks::group_log2(content);
        assert_eq!((1u64 << g, blocks::groups(content, g)), (group, entries), "{content}");
        assert_eq!(blocks::encoded_len(content), 80 + 32 * entries as usize);
        assert!(blocks::encoded_len(content) < 520 << 10);
    }
    assert!(blocks::group_log2(1024 * GB + 1) > blocks::MAX_GROUP_LOG2);
}

#[test]
fn the_table_does_not_depend_on_how_the_bytes_arrive() {
    let b = blocks::BLOCK as usize;
    for len in [1, b - 1, b, b + 1, 3 * b, 3 * b + 7, 1_000_003] {
        let data = noise(len, len as u64);
        let whole = table_of(&data);
        let mut parts = Builder::new(len as u64);
        let mut at = 0;
        for step in [1usize, 7, 65535, 65537, 3, 200_000].iter().cycle() {
            if at == len {
                break;
            }
            let n = (*step).min(len - at);
            parts.update(&data[at..at + n]);
            at += n;
        }
        assert_eq!(parts.finish().unwrap(), whole, "{len}");
        assert_eq!(whole.sha512, <[u8; 64]>::from(Sha512::digest(&data)));
        for (i, hash) in whole.groups.iter().enumerate() {
            let (start, size) = whole.group(i);
            assert_eq!(
                blocks::group_hash(&data[start as usize..(start + size) as usize]),
                *hash,
                "{len} {i}"
            );
        }
    }
    // Another length than announced.
    let mut short = Builder::new(10);
    short.update(&[1; 9]);
    assert!(short.finish().is_none());
    let mut long = Builder::new(10);
    long.update(&[1; 11]);
    assert!(long.finish().is_none());
}

#[test]
fn a_damaged_table_is_refused() {
    let t = table_of(&noise(300_000, 1));
    let good = t.encode();
    assert_eq!(Table::parse(&good).unwrap(), t);
    let changed = |at: usize, v: u8| {
        let mut b = good.clone();
        b[at] = v;
        b
    };
    for bad in [
        good[..good.len() - 1].to_vec(),                             // a hash cut
        [good.clone(), vec![0; 32]].concat(),                        // a group too many
        changed(0, b'X'),                                            // magic
        changed(4, 17),                                              // block size
        changed(5, 15),                                              // group below a block
        changed(5, 27),                                              // group above 64 MiB
        changed(6, 1),                                               // reserved
        [&good[..8], &[0; 8], &good[16..]].concat(),                 // no content
        [&good[..8], &u64::MAX.to_be_bytes(), &good[16..]].concat(), // content that needs more groups
    ] {
        assert!(Table::parse(&bad).is_err(), "{:?}", &bad[..16]);
    }
}

#[test]
fn stock_chromium_accepts_the_table_and_ignis_needs_no_read() {
    let dir = tempfile::TempDir::new().unwrap();
    let fast = package(dir.path(), 3_000_000, true);
    let plain = package(dir.path(), 3_000_000, false);

    // A stock browser: the attribute is ignored, and its bytes are signed as they stand.
    let ib = verify::stock(&fast).unwrap();
    assert!(ib.table.is_some());
    assert!(verify::stock(&plain).unwrap().table.is_none());

    // Ignis: the signature over the table, then every group when it is read.
    let (ib, table) = verify::fast(&fast).unwrap().unwrap();
    let (_, content) = split(&fast);
    assert_eq!(table, table_of(&content));
    assert_eq!(blocks::check_groups(&fast, ib.size, &table, 4).unwrap(), None);
    // An old package goes the long way.
    assert!(verify::fast(&plain).unwrap().is_none());

    // Both packages serve the same files; the one of today's build puts big.bin at a group border, and
    // its integrity block grew by the table.
    let served = |file: &Path| {
        let (ib, content) = split(file);
        let mut f = fs::File::open(file).unwrap();
        let b = ignis_build::web_bundle::read(&mut f, ib.size, &ib.web_bundle_id).unwrap();
        let body = |e: &ignis_build::web_bundle::Entry| {
            content[e.payload as usize..][..e.payload_length as usize].to_vec()
        };
        b.entries.iter().map(|e| (e.url.clone(), body(e))).collect::<Vec<_>>()
    };
    assert_eq!(served(&plain), served(&fast));
    assert!(split(&plain).1.len() < content.len());
    assert_eq!(split(&plain).0.size + blocks::encoded_len(content.len() as u64) as u64 + 15, ib.size);
}

#[test]
fn what_the_signature_proves() {
    let dir = tempfile::TempDir::new().unwrap();
    let fast = package(dir.path(), 2_000_000, true);
    let (ib, content) = split(&fast);
    let at = |p: &str| dir.path().join(p);

    // Changed content: the start does not see it, the first read of that group does; stock refuses.
    fs::copy(&fast, at("content")).unwrap();
    flip(&at("content"), ib.size + 1_500_000);
    let (_, table) = verify::fast(&at("content")).unwrap().unwrap();
    assert_eq!(
        blocks::check_groups(&at("content"), ib.size, &table, 2).unwrap(),
        Some(1_500_000 / (64 << 10))
    );
    assert!(verify::stock(&at("content")).is_err());

    // Blocks at the edges: first and last byte of the content.
    for (name, offset) in [("first", ib.size), ("last", ib.size + content.len() as u64 - 1)] {
        fs::copy(&fast, at(name)).unwrap();
        flip(&at(name), offset);
        let (_, t) = verify::fast(&at(name)).unwrap().unwrap();
        let group = (offset - ib.size) / t.group_size();
        assert_eq!(blocks::check_groups(&at(name), ib.size, &t, 1).unwrap(), Some(group as usize));
    }

    // A changed table, length or hash inside the signed attribute: the signature fails on both ways.
    let table_at = fs::read(&fast).unwrap().windows(4).position(|w| w == blocks::MAGIC).unwrap() as u64;
    for (name, offset) in [("table", table_at + 100), ("length", table_at + 15), ("sha512", table_at + 20)] {
        fs::copy(&fast, at(name)).unwrap();
        flip(&at(name), offset);
        assert!(verify::fast(&at(name)).is_err(), "{name}");
        assert!(verify::stock(&at(name)).is_err(), "{name}");
    }

    // Longer or shorter file: refused at the start, before any content is used.
    let bytes = fs::read(&fast).unwrap();
    fs::write(at("longer"), [&bytes[..], b"x"].concat()).unwrap();
    fs::write(at("shorter"), &bytes[..bytes.len() - 1]).unwrap();
    for name in ["longer", "shorter"] {
        assert!(verify::fast(&at(name)).unwrap_err().contains("bytes"), "{name}");
        assert!(verify::stock(&at(name)).is_err(), "{name}");
    }
}

#[test]
fn the_table_cannot_be_dropped_or_swapped_without_the_key() {
    let dir = tempfile::TempDir::new().unwrap();
    let fast = package(dir.path(), 1_000_000, true);
    let bytes = fs::read(&fast).unwrap();
    let (ib, content) = split(&fast);
    let (v, _) = verify::parse(&bytes).unwrap();
    let Value::Array(mut top) = v else { panic!() };
    let Value::Map(attrs) = &top[2] else { panic!() };

    // Downgrade to "no table" with the old signature: the attributes are signed.
    let without: Vec<_> =
        attrs.iter().filter(|(k, _)| *k != Value::Text(blocks::ATTRIBUTE.into())).cloned().collect();
    top[2] = Value::Map(without);
    fs::write(dir.path().join("dropped"), [encode(&Value::Array(top.clone())), content.clone()].concat())
        .unwrap();
    // Without a table the runtime takes the stock way, and that one finds the signature wrong.
    assert!(verify::fast(&dir.path().join("dropped")).unwrap().is_none());
    assert!(verify::stock(&dir.path().join("dropped")).unwrap_err().contains("signature"));

    // Another publisher's table and signature: the id belongs to the first key.
    let other = SigningKey::from_bytes(&[3; 32]);
    signed(
        &other,
        Some(table_of(&content).encode()),
        table_of(&content).sha512,
        &content,
        &dir.path().join("o"),
    );
    let (oib, _) = verify::fast(&dir.path().join("o")).unwrap().unwrap();
    assert_ne!(oib.web_bundle_id, ib.web_bundle_id);

    // A signature entry of an unknown kind is skipped by Chromium and makes the block longer: the content
    // then starts later, but it is still the signed content.
    let Value::Array(mut stack) = top[3].clone() else { panic!() };
    stack.push(Value::Array(vec![Value::Map(vec![]), Value::Bytes(vec![1; 300])]));
    let (v, _) = verify::parse(&bytes).unwrap();
    let Value::Array(mut top) = v else { panic!() };
    top[3] = Value::Array(stack);
    let longer = dir.path().join("longer-block");
    fs::write(&longer, [encode(&Value::Array(top)), content.clone()].concat()).unwrap();
    let (lib, t) = verify::fast(&longer).unwrap().unwrap();
    assert!(lib.size > ib.size);
    assert_eq!(blocks::check_groups(&longer, lib.size, &t, 2).unwrap(), None);
    assert!(verify::stock(&longer).is_ok());
}

/// The limit of the proof: the publisher's key can sign a SHA-512 that is not the one of the content. Ignis
/// then serves what the table describes; a stock browser refuses the package. Only the key holder can do
/// this, and that one can sign any content anyway. `ignis build` makes both from the same pass.
#[test]
fn a_hash_that_does_not_belong_to_the_content() {
    let dir = tempfile::TempDir::new().unwrap();
    let key = SigningKey::from_bytes(&[9; 32]);
    let (_, content) = split(&package(dir.path(), 500_000, true));
    let t = table_of(&content);
    let mut lie = t.clone();
    lie.sha512[0] ^= 1;
    let file = dir.path().join("lie");
    signed(&key, Some(lie.encode()), lie.sha512, &content, &file);
    let (ib, got) = verify::fast(&file).unwrap().unwrap();
    assert_eq!(blocks::check_groups(&file, ib.size, &got, 2).unwrap(), None);
    assert!(verify::stock(&file).is_err());

    // A table of the wrong size, signed: refused at the start by its length.
    let mut wrong = t.clone();
    wrong.content += 1;
    signed(&key, Some(wrong.encode()), wrong.sha512, &content, &file);
    assert!(verify::fast(&file).is_err());
    // The same with a table that has a group too few for its length: the runtime cannot use it and takes the
    // full pass, like a stock browser; the signature over the real SHA-512 holds.
    let mut few = t.encode();
    few.truncate(few.len() - 32);
    signed(&key, Some(few), t.sha512, &content, &file);
    assert!(verify::fast(&file).unwrap().is_none());
    assert!(verify::stock(&file).is_ok());
}

#[test]
fn canonical_cbor_is_required_like_in_chromium() {
    // Non-shortest length, keys out of order, repeated keys, indefinite length, float.
    for bad in [
        &[0x18, 0x01][..],
        &[0xa2, 0x61, b'b', 0, 0x61, b'a', 0],
        &[0xa2, 0x61, b'a', 0, 0x61, b'a', 0],
        &[0x5f],
        &[0xf9, 0, 0],
    ] {
        assert!(verify::parse(bad).is_err(), "{bad:?}");
    }
    let good = [0xa2, 0x61, b'a', 0, 0x62, b'a', b'a', 0x40];
    let (v, n) = verify::parse(&good).unwrap();
    assert_eq!((encode(&v), n), (good.to_vec(), good.len()));
}

/// The scan for secrets reads a big file in pieces of 64 MiB: a token across the border is found once and
/// whole, and the start of a piece is no word boundary.
#[test]
fn a_secret_across_pieces_of_a_big_file_is_found_once() {
    use ignis_build::secrets::scan;
    use ignis_build::web::WebFile;
    let dir = tempfile::TempDir::new().unwrap();
    let piece = 64usize << 20;
    let mut data = vec![b'.'; piece + 4096];
    let token = b"AKIAABCDEFGHIJKLMNOP";
    data[piece - 7..piece - 7 + token.len()].copy_from_slice(token);
    // Glued to a word: no finding, also where a piece begins.
    data[piece + 99] = b'x';
    data[piece + 100..piece + 100 + token.len()].copy_from_slice(token);
    let path = dir.path().join("big.pak");
    fs::write(&path, &data).unwrap();
    let file = WebFile { name: "big.pak".into(), path, size: data.len() as u64, sha256: [0; 32] };
    let found = scan(&[file], &[], &[]).unwrap().refused;
    assert_eq!(found.iter().map(|f| f.offset).collect::<Vec<_>>(), vec![piece - 7]);
}

/// The same bytes are checked by the browser's unit test (`signed_block_table_unittest.cc`, patch 0015):
/// 200,000 bytes of `i * 31 + 7`, which makes four groups of one block.
#[test]
fn the_table_is_the_one_the_browser_expects() {
    let content: Vec<u8> = (0..200_000u32).map(|i| (i * 31 + 7) as u8).collect();
    let encoded = table_of(&content).encode();
    assert_eq!(encoded.len(), 80 + 4 * 32);
    assert_eq!(
        hex::encode(sha2::Sha256::digest(&encoded)),
        "a50e168b7638a5cbb1b1d076203b472523022ed1603bc5f0de6d987016a50338"
    );
}
