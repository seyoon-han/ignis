//! Where `ignis build` puts the files, what `ignis verify` says, and tables the runtime cannot use.

mod common;

use common::{Input, manifest};
use ed25519_dalek::{Signer as _, SigningKey};
use ignis_build::blocks::{self, Builder, Table};
use ignis_build::bundle::{Body, Resource, pad_items, write, write_game};
use ignis_build::verify::{self, IntegrityBlock, Signer, TableUse, Value, encode};
use ignis_build::web_bundle::{self, Entry};
use ignis_record::bundle::app_id;
use ignis_record::game::Game;
use serde_json::json;
use std::fs;
use std::path::Path;
use std::process::Command;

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

/// A game with a start list, a style sheet, many small files whose names sort before the start files, and
/// big files.
fn game_input() -> Input {
    let i = Input::new();
    i.web(
        "index.html",
        "<!doctype html><link rel=stylesheet href='css/look.css?v=2'><link rel=modulepreload href=\"/js/lib.js\">\
         <script type=module src=js/main.js></script><script src=https://cdn.example.com/x.js></script>\
         <img src=zz-big.pak>",
    );
    i.web("css/look.css", "body { color: red }");
    i.web("js/lib.js", "export const x = 1;");
    for n in 0..60 {
        i.web(&format!("a/small{n:02}.bin"), noise(50_000 + n * 7, n as u64));
    }
    i.web("level1.pak", noise(200_000, 77));
    i.web("aa-big.pak", noise(2_500_000, 1));
    i.web("zz-big.pak", noise(5_000_000, 2));
    let mut m = manifest();
    m["start"] = json!(["index.html", "core.wasm", "level1.pak"]);
    i.set_manifest(&m);
    i
}

/// Writes the package of `i` as `ignis build` does and reads it back as the browser would.
fn package(i: &Input, out: &str) -> (std::path::PathBuf, IntegrityBlock, Vec<Entry>) {
    let game = Game::parse(&fs::read(i.path("ignis.game.json")).unwrap()).unwrap();
    let web = ignis_build::web::read(&i.path("web")).unwrap();
    let (resources, start) = ignis_build::app::resources(&game, &web, common::png(64)).unwrap();
    let file = i.path(out);
    write_game(&file, &SigningKey::from_bytes(&[42; 32]), &resources, start).unwrap();
    let ib = IntegrityBlock::read(&file).unwrap();
    let mut f = fs::File::open(&file).unwrap();
    let b = web_bundle::read(&mut f, ib.size, &ib.web_bundle_id).unwrap();
    (file, ib, b.entries)
}

fn entry<'a>(entries: &'a [Entry], name: &str) -> &'a Entry {
    entries.iter().find(|e| e.url.ends_with(&format!("/{name}"))).unwrap_or_else(|| panic!("{name}"))
}

fn group_size(file: &Path) -> u64 {
    let (_, table) = verify::fast(file).unwrap().unwrap();
    table.group_size()
}

#[test]
fn the_start_files_lie_together_at_the_front() {
    let i = game_input();
    let (file, _, entries) = package(&i, "game.swbn");
    let group = group_size(&file);
    let start = [
        ".well-known/manifest.webmanifest",
        ".well-known/ignis/icon.png",
        "index.html",
        "css/look.css",
        "js/lib.js",
        "js/main.js",
        "core.wasm",
        "level1.pak",
    ];
    let size: u64 = start.iter().map(|n| entry(&entries, n).payload_length).sum();
    let end = start.iter().map(|n| entry(&entries, n)).map(|e| e.payload + e.payload_length).max().unwrap();
    // The groups that the runtime checks before the game reads anything else. A big start file begins at a
    // border, so it may leave one group less than full before it.
    let mut touched = std::collections::BTreeSet::new();
    for e in start.iter().map(|n| entry(&entries, n)) {
        touched.extend(e.payload / group..=(e.payload + e.payload_length.max(1) - 1) / group);
    }
    let big = start.iter().filter(|n| entry(&entries, n).payload_length > group).count() as u64;
    let groups = touched.len() as u64;
    assert!(
        groups <= size.div_ceil(group) + 1 + big,
        "start files in {groups} groups, {size} bytes, groups of {group}"
    );
    // The small ones of the page lie in the first group, with the list of files.
    for n in &start[..6] {
        assert_eq!(entry(&entries, n).payload / group, 0, "{n}");
    }
    // In the order of the start: manifest, page, what the page loads, the list of the game.
    let at = |n: &str| entry(&entries, n).payload;
    assert!(at(start[0]) < at(start[1]) && at(start[1]) < at("index.html"));
    assert!(at("index.html") < at("css/look.css"));
    assert!(at("css/look.css") < at("js/lib.js") && at("js/lib.js") < at("js/main.js"));
    assert!(at("js/main.js") < at("core.wasm") && at("core.wasm") < at("level1.pak"));
    // Everything else lies behind the start; a picture of the page is not a start file.
    for e in &entries {
        // The address of the folder is index.html too.
        if !start.iter().any(|n| e.url.ends_with(&format!("/{n}"))) && !e.url.ends_with('/') {
            assert!(e.payload > end, "{}", e.url);
        }
    }
    assert!(at("zz-big.pak") > end);
}

#[test]
fn big_files_begin_at_a_group_border_and_small_ones_come_first() {
    let i = game_input();
    let (file, _, entries) = package(&i, "game.swbn");
    let group = group_size(&file);
    let big: Vec<_> = entries.iter().filter(|e| e.payload_length > group).collect();
    assert!(big.len() >= 3, "{group}");
    for e in &big {
        assert_eq!(e.payload % group, 0, "{} at {}", e.url, e.payload);
    }
    // Behind the start: the small files by name, then the big ones by name.
    let a = entry(&entries, "a/small59.bin");
    assert!(a.payload < entry(&entries, "aa-big.pak").payload);
    assert!(entry(&entries, "aa-big.pak").payload < entry(&entries, "zz-big.pak").payload);
    // And the package is one the browser accepts, both ways.
    assert!(verify::stock(&file).is_ok());
    assert!(verify::check(&file, 4).unwrap().problems().is_empty());
}

#[test]
fn the_places_stay_from_one_version_to_the_next() {
    let i = game_input();
    let (first, _, before) = package(&i, "1.swbn");
    let (again, _, _) = package(&i, "2.swbn");
    assert_eq!(fs::read(&first).unwrap(), fs::read(&again).unwrap(), "the same input, the same bytes");
    let place = |entries: &[Entry], n: &str| entry(entries, n).payload;

    // New content of the same size in a big file: nothing moves.
    i.web("aa-big.pak", noise(2_500_000, 99));
    let (_, _, changed) = package(&i, "3.swbn");
    for e in &before {
        assert_eq!(changed.iter().find(|c| c.url == e.url).unwrap().payload, e.payload, "{}", e.url);
    }
    // A small file grows: the big files keep their groups.
    i.web("a/small07.bin", noise(50_100, 5));
    let (_, _, grown) = package(&i, "4.swbn");
    for n in ["aa-big.pak", "zz-big.pak"] {
        assert_eq!(place(&grown, n), place(&before, n), "{n}");
    }
}

#[test]
fn padding_fills_any_gap_but_one_to_three_bytes() {
    for gap in 0..70_000u64 {
        let items = pad_items(gap);
        assert_eq!(items.is_none(), (1..4).contains(&gap), "{gap}");
        if let Some(items) = items {
            let size: u64 = items.iter().map(|n| 3 + head_len(*n) + n).sum();
            assert_eq!(size, gap);
        }
    }
    for gap in [1u64 << 20, (1 << 26) - 1, 65_542, 65_543, 261, 28] {
        assert!(pad_items(gap).is_some(), "{gap}");
    }
}

fn head_len(n: u64) -> u64 {
    match n {
        0..24 => 1,
        24..0x100 => 2,
        0x100..0x1_0000 => 3,
        0x1_0000..0x1_0000_0000 => 5,
        _ => 9,
    }
}

#[test]
fn a_big_file_may_be_the_first_or_the_last_and_the_group_size_may_grow() {
    // Sizes around the border where padding makes the content need the next group size (1 GiB of 64 KiB
    // groups): only the plan is made, nothing is written.
    let key = SigningKey::from_bytes(&[1; 32]);
    let id = app_id(&key.verifying_key().to_bytes());
    let file = |name: &str, size: u64| Resource {
        name: name.into(),
        headers: vec![("content-type", "application/octet-stream".into())],
        body: Body::File { path: "/nonexistent".into(), offset: 0, size, sha256: None },
    };
    for big in [(1u64 << 30) - 300_000, (1 << 30) - 70_000, (1 << 30) - 1000, 1 << 30] {
        let files = [file("a", 70_000), file("b", 100), file("c", big - 100)];
        let plan = ignis_build::bundle::plan(&id, &files, Some(1)).unwrap();
        let g = blocks::group_log2(plan.length);
        assert!(blocks::groups(plan.length, g) <= blocks::MAX_GROUPS);
    }
}

#[test]
fn an_old_start_and_a_start_list() {
    let old = Game::parse(manifest().to_string().as_bytes()).unwrap();
    assert_eq!((old.start.page.as_str(), old.start.files.len()), ("index.html", 0));
    let mut m = manifest();
    m["start"] = json!("menu.html");
    let g = Game::parse(m.to_string().as_bytes()).unwrap();
    assert_eq!(serde_json::to_value(&g).unwrap()["start"], json!("menu.html"));
    m["start"] = json!(["menu.html", "a/b.wasm"]);
    let g = Game::parse(m.to_string().as_bytes()).unwrap();
    assert_eq!((g.start.page.as_str(), &g.start.files[..]), ("menu.html", &["a/b.wasm".to_string()][..]));
    assert_eq!(serde_json::to_value(&g).unwrap()["start"], json!(["menu.html", "a/b.wasm"]));
    let back: Game = serde_json::from_value(serde_json::to_value(&g).unwrap()).unwrap();
    assert_eq!(back, g);
    let bads =
        [json!([]), json!(["a.js"]), json!(["menu.html", "../x"]), json!(["menu.html", "a", "a"]), json!(1)];
    for bad in bads {
        m["start"] = bad.clone();
        assert!(Game::parse(m.to_string().as_bytes()).is_err(), "{bad}");
    }
    // A start file that is not in the web build.
    let i = Input::new();
    let mut m = manifest();
    m["start"] = json!(["index.html", "missing.pak"]);
    i.set_manifest(&m);
    let e = ignis_build::build::build(&i.options()).unwrap_err();
    assert!(e.to_string().contains("the start file \"missing.pak\" is missing"), "{e}");
}

#[test]
fn links_of_a_page() {
    let html = br#"<script src="a.js"></script><SCRIPT type=module src='../b.mjs?x#y'></SCRIPT>
        <link rel="preload stylesheet" href="/c%20d.css"><link rel=icon href=i.png><link href=e.css rel=stylesheet>
        <script src="//cdn/x.js"></script><script src="data:text/javascript,1"></script><script>inline</script>"#;
    let links = ignis_build::app::page_links("game/index.html", html);
    assert_eq!(links, ["game/a.js", "b.mjs", "c d.css", "game/e.css"]);
}

// ---------- ignis verify ----------

fn table_of(content: &[u8]) -> Table {
    let mut b = Builder::new(content.len() as u64);
    b.update(content);
    b.finish().unwrap()
}

/// Signs `content` with any table and any SHA-512, as only the key holder can.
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

/// The content of a good package of `ignis build`.
fn good_content(dir: &Path) -> Vec<u8> {
    let key = SigningKey::from_bytes(&[9; 32]);
    let file = |name: &str, kind: &str, data: Vec<u8>| Resource {
        name: name.into(),
        headers: vec![("content-type", kind.into())],
        body: Body::Bytes(data),
    };
    let files = [
        file(".well-known/manifest.webmanifest", "application/manifest+json", b"{}".to_vec()),
        file("index.html", "text/html", b"<p>hi".to_vec()),
        file("big.bin", "application/octet-stream", noise(300_000, 3)),
    ];
    let out = dir.join("good.swbn");
    write(&out, &key, &files).unwrap();
    let bytes = fs::read(&out).unwrap();
    let ib = IntegrityBlock::parse(&bytes).unwrap();
    bytes[ib.size as usize..].to_vec()
}

fn ignis_verify(file: &Path) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_ignis")).arg("verify").arg(file).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    (out.status.success(), text)
}

#[test]
fn verify_passes_a_good_package_and_reads_it_as_the_browser() {
    let dir = tempfile::TempDir::new().unwrap();
    let content = good_content(dir.path());
    let key = SigningKey::from_bytes(&[9; 32]);
    let t = table_of(&content);
    let file = dir.path().join("p");
    signed(&key, Some(t.encode()), t.sha512, &content, &file);
    let (ok, text) = ignis_verify(&file);
    assert!(ok, "{text}");
    assert!(text.contains("web bundle: 4 addresses") && text.contains("signature: valid"), "{text}");
}

/// Random bytes with a right table and signature once passed `verify`.
#[test]
fn verify_refuses_what_is_not_a_web_bundle() {
    let dir = tempfile::TempDir::new().unwrap();
    let key = SigningKey::from_bytes(&[9; 32]);
    let junk = noise(200_000, 15);
    let t = table_of(&junk);
    let file = dir.path().join("junk");
    signed(&key, Some(t.encode()), t.sha512, &junk, &file);
    let (ok, text) = ignis_verify(&file);
    assert!(!ok, "{text}");
    let why = "the bundle is not a web bundle the browser can read: wrong magic bytes";
    assert!(text.contains(why), "{text}");
    assert!(!text.contains("signature is invalid"), "{text}");

    // A real bundle signed by another key: its addresses belong to the app of the first one. And one whose
    // response head was spoiled.
    let content = good_content(dir.path());
    let t = table_of(&content);
    signed(&SigningKey::from_bytes(&[4; 32]), Some(t.encode()), t.sha512, &content, &file);
    let (ok, text) = ignis_verify(&file);
    assert!(!ok && text.contains("belongs to another app"), "{text}");
    let mut spoiled = content.clone();
    let at = spoiled.windows(7).position(|w| w == b":status").unwrap();
    spoiled[at + 8] = b'X';
    let t = table_of(&spoiled);
    signed(&key, Some(t.encode()), t.sha512, &spoiled, &file);
    let (ok, text) = ignis_verify(&file);
    assert!(!ok && text.contains(":status is not 3 digits"), "{text}");
}

/// A table whose SHA-512 is not the content's printed "every group checked", then "signature
/// is invalid". Now it says what is wrong.
#[test]
fn verify_names_a_sha512_that_does_not_belong_to_the_content() {
    let dir = tempfile::TempDir::new().unwrap();
    let key = SigningKey::from_bytes(&[9; 32]);
    let content = good_content(dir.path());
    let t = table_of(&content);
    let mut lie = t.clone();
    lie.sha512[0] ^= 1;
    let file = dir.path().join("lie");
    signed(&key, Some(lie.encode()), lie.sha512, &content, &file);
    let c = verify::check(&file, 2).unwrap();
    assert_eq!(c.sha512, t.sha512);
    assert_eq!(c.bad_group, None);
    assert!(c.bundle.is_ok());
    assert_eq!(
        c.problems(),
        ["the table names another SHA-512 than the content has: the browser would end the game; stock \
          browsers refuse the package"]
    );
    let (ok, text) = ignis_verify(&file);
    assert!(!ok && text.contains("REFUSED: the table names another SHA-512"), "{text}");

    // Signed over the real SHA-512, but the table names another one: the runtime refuses it at the start.
    signed(&key, Some(lie.encode()), t.sha512, &content, &file);
    let p = verify::check(&file, 2).unwrap().problems();
    assert!(p.len() == 1 && p[0].contains("the signature covers the content's"), "{p:?}");

    // A changed byte of the content: the group and the signature.
    signed(&key, Some(t.encode()), t.sha512, &content, &file);
    let mut b = fs::read(&file).unwrap();
    let last = b.len() - 20;
    b[last] ^= 1;
    fs::write(&file, b).unwrap();
    let p = verify::check(&file, 3).unwrap().problems();
    assert_eq!(p.len(), 1, "{p:?}");
    assert!(p[0].starts_with("the content was changed after it was signed"), "{p:?}");
    assert!(p[0].contains(&format!("group {} ", t.groups.len() - 1)), "{p:?}");
}

/// A table this runtime does not know is no refusal; the package takes the full pass, like a stock
/// browser. The C++ side (patch 0019) does the same.
#[test]
fn a_table_of_an_unknown_form_takes_the_full_pass() {
    let dir = tempfile::TempDir::new().unwrap();
    let key = SigningKey::from_bytes(&[9; 32]);
    let content = good_content(dir.path());
    let t = table_of(&content);
    let good = t.encode();
    let changed = |at: usize, v: u8| {
        let mut b = good.clone();
        b[at] = v;
        b
    };
    let file = dir.path().join("unknown");
    for unknown in [
        changed(3, b'2'),                            // IGB2
        changed(4, 17),                              // other block size
        changed(5, 27),                              // group above 64 MiB
        changed(6, 1),                               // reserved
        [&good[..8], &[0; 8], &good[16..]].concat(), // no content
        good[..good.len() - 32].to_vec(),            // a hash too few
        b"IGB9 something new".to_vec(),
    ] {
        signed(&key, Some(unknown.clone()), t.sha512, &content, &file);
        assert!(verify::fast(&file).unwrap().is_none());
        let c = verify::check(&file, 2).unwrap();
        assert!(matches!(c.table, TableUse::Unknown(_)));
        assert!(c.problems().is_empty(), "{:?}", c.problems());
        let (ok, text) = ignis_verify(&file);
        assert!(ok && text.contains("the browser takes today's full pass"), "{text}");
    }
    // A table that is not a byte string (a text in its place): the same full pass.
    signed_with(&key, Value::Text("IGB1".into()), t.sha512, &content, &file);
    assert!(verify::fast(&file).unwrap().is_none());
    let c = verify::check(&file, 2).unwrap();
    assert_eq!(c.table, TableUse::Unknown("not a byte string".into()));
    assert!(c.problems().is_empty(), "{:?}", c.problems());
    let (ok, text) = ignis_verify(&file);
    assert!(ok && text.contains("(not a byte string): the browser takes today's full pass"), "{text}");
    // Malformed attributes stay a refusal: the table twice.
    let mut b = fs::read(&file).unwrap();
    let at = b.windows(11).position(|w| w == blocks::ATTRIBUTE.as_bytes()).unwrap();
    let at_id = b.windows(11).position(|w| w == b"webBundleId").unwrap();
    b[at_id..at_id + 11].copy_from_slice(blocks::ATTRIBUTE.as_bytes());
    assert!(at < at_id);
    fs::write(&file, b).unwrap();
    assert!(verify::check(&file, 1).unwrap_err().contains("repeated"));
    assert!(!ignis_verify(&file).0);
}

/// As [`signed`], with any value for the attribute `ignisBlocks`.
fn signed_with(key: &SigningKey, table: Value, sha512: [u8; 64], content: &[u8], out: &Path) {
    let public = key.verifying_key().to_bytes();
    let text = |s: &str| Value::Text(s.into());
    let attrs = vec![(text(blocks::ATTRIBUTE), table), (text("webBundleId"), text(&app_id(&public)))];
    let sig_attrs = Value::Map(vec![(text("ed25519PublicKey"), Value::Bytes(public.to_vec()))]);
    let ib = IntegrityBlock {
        size: 0,
        web_bundle_id: app_id(&public),
        attributes: encode(&Value::Map(attrs.clone())),
        table: None,
        table_not_bytes: false,
        signers: vec![Signer { attributes: encode(&sig_attrs), ed25519: Some(public), signature: vec![] }],
    };
    let signature = key.sign(&ib.payload(&sha512, &ib.signers[0])).to_bytes().to_vec();
    let top = Value::Array(vec![
        Value::Bytes("🖋📦".as_bytes().to_vec()),
        Value::Bytes(b"2b\0\0".to_vec()),
        Value::Map(attrs),
        Value::Array(vec![Value::Array(vec![sig_attrs, Value::Bytes(signature)])]),
    ]);
    fs::write(out, [encode(&top), content.to_vec()].concat()).unwrap();
}

/// No more threads than groups, and a file that is shorter than its table is refused without
/// hashing groups.
#[test]
fn verify_uses_no_more_threads_than_groups() {
    let dir = tempfile::TempDir::new().unwrap();
    let key = SigningKey::from_bytes(&[9; 32]);
    let content = good_content(dir.path());
    let t = table_of(&content);
    let file = dir.path().join("p");
    signed(&key, Some(t.encode()), t.sha512, &content, &file);
    let c = verify::check(&file, 64).unwrap();
    assert_eq!(c.threads, t.groups.len());
    let b = fs::read(&file).unwrap();
    fs::write(&file, &b[..b.len() - 1]).unwrap();
    let c = verify::check(&file, 64).unwrap();
    assert!(c.problems()[0].contains("the browser refuses the package at the start"), "{:?}", c.problems());
    assert_eq!(c.bad_group, None);
}

// ---------- for the record of before and after (run by hand) ----------

/// `IGNIS_TEST_SAMPLES=DIR cargo test --test layout -- --ignored write_samples`: packages for an older `ignis
/// verify`.
#[test]
#[ignore]
fn write_samples() {
    let dir = std::path::PathBuf::from(std::env::var("IGNIS_TEST_SAMPLES").unwrap());
    let key = SigningKey::from_bytes(&[9; 32]);
    let content = good_content(&dir);
    let t = table_of(&content);
    signed(&key, Some(t.encode()), t.sha512, &content, &dir.join("good.swbn"));
    let junk = noise(200_000, 15);
    let tj = table_of(&junk);
    signed(&key, Some(tj.encode()), tj.sha512, &junk, &dir.join("junk.swbn"));
    let mut lie = t.clone();
    lie.sha512[0] ^= 1;
    signed(&key, Some(lie.encode()), lie.sha512, &content, &dir.join("lie.swbn"));
    let mut igb2 = t.encode();
    igb2[3] = b'2';
    signed(&key, Some(igb2), t.sha512, &content, &dir.join("unknown-table.swbn"));
    let mut few = t.encode();
    few.truncate(few.len() - 32);
    signed(&key, Some(few), t.sha512, &content, &dir.join("hash-too-few.swbn"));
    signed_with(&key, Value::Text("IGB1".into()), t.sha512, &content, &dir.join("table-as-text.swbn"));
}

/// `IGNIS_TEST_PACKAGE=FILE cargo test --test layout -- --ignored --nocapture measure_layout`: where the files of
/// a package lie.
#[test]
#[ignore]
fn measure_layout() {
    let file = std::path::PathBuf::from(std::env::var("IGNIS_TEST_PACKAGE").unwrap());
    let ib = IntegrityBlock::read(&file).unwrap();
    let group = match verify::table_use(&ib) {
        TableUse::Usable(t) => t.group_size(),
        _ => 1 << blocks::group_log2(fs::metadata(&file).unwrap().len() - ib.size),
    };
    let mut f = fs::File::open(&file).unwrap();
    let entries = web_bundle::read(&mut f, ib.size, &ib.web_bundle_id).unwrap().entries;
    let start = [
        ".well-known/manifest.webmanifest",
        ".well-known/ignis/icon.png",
        "index.html",
        "css/look.css",
        "js/lib.js",
        "js/main.js",
        "core.wasm",
        "level1.pak",
    ];
    let mut touched = std::collections::BTreeSet::new();
    for e in start.iter().map(|n| entry(&entries, n)) {
        touched.extend(e.payload / group..=(e.payload + e.payload_length.max(1) - 1) / group);
    }
    let size: u64 = start.iter().map(|n| entry(&entries, n).payload_length).sum();
    let small: std::collections::BTreeSet<u64> = start
        .iter()
        .map(|n| entry(&entries, n))
        .filter(|e| e.payload_length <= group)
        .map(|e| e.payload / group)
        .collect();
    println!("small start files (manifest, page, its scripts and style, icon) lie in groups {small:?}");
    let big: Vec<_> = entries.iter().filter(|e| e.payload_length > group && !e.url.ends_with('/')).collect();
    let aligned = big.iter().filter(|e| e.payload % group == 0).count();
    println!(
        "groups of {} KiB: start files ({} KB) touch {} groups {:?}; big files at a group border: {aligned} of {}",
        group >> 10,
        size / 1000,
        touched.len(),
        touched.iter().take(3).chain(touched.iter().rev().take(1)).collect::<Vec<_>>(),
        big.len()
    );
}

/// Writes the package of the test game (see [`game_input`]) to `IGNIS_TEST_PACKAGE`.
#[test]
#[ignore]
fn write_game_package() {
    let i = game_input();
    let (file, _, _) = package(&i, "game.swbn");
    fs::copy(file, std::env::var("IGNIS_TEST_PACKAGE").unwrap()).unwrap();
}
