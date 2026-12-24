//! The library of Steam or Epic in the finished game, and the name `ignis:shop` in its scripts.

mod common;
use common::{Input, manifest, write};
use ed25519_dalek::SigningKey;
use ignis_build::build::{Options, build};
use ignis_build::engine;
use ignis_record::record::{Channel, Platform, RECORD_FILE, Record, shop_library};
use serde_json::json;
use std::fs;
use std::path::PathBuf;

/// No program, but with what the tool looks at in a file out of the shop's SDK.
fn library_bytes(channel: Channel, p: Platform) -> Vec<u8> {
    let (mut file, before) = match p {
        Platform::Windows => {
            let mut b = vec![0; 0x3c];
            b[..2].copy_from_slice(b"MZ");
            b.extend(0x40u32.to_le_bytes());
            b.extend(b"PE\0\0\x64\x86");
            b.extend([0; 16]);
            b.extend(0x2022u16.to_le_bytes());
            (b, "")
        }
        // Two systems in one file, as the shops ship it: Intel first.
        Platform::Macos => {
            let mut b = vec![];
            [0xcafe_babe_u32, 2].iter().for_each(|n| b.extend(n.to_be_bytes()));
            for (cpu, at) in [(0x0100_0007_u32, 64_u32), (0x0100_000c, 128)] {
                [cpu, 0, at, 16, 6].iter().for_each(|n| b.extend(n.to_be_bytes()));
            }
            for (cpu, at) in [(0x0100_0007_u32, 64), (0x0100_000c, 128)] {
                b.resize(at, 0);
                [0xfeed_facf_u32, cpu, 0, 6].iter().for_each(|n| b.extend(n.to_le_bytes()));
            }
            (b, "_")
        }
    };
    file.push(0);
    for name in ignis_launcher::shop::needs(channel).iter().map(|group| group.last().unwrap()) {
        file.extend([before.as_bytes(), name.to_bytes_with_nul()].concat());
    }
    file
}

/// The stand-in for a file out of the shop's SDK.
fn library(i: &Input, channel: Channel, p: Platform) -> PathBuf {
    let file = i.path("sdk").join(shop_library(channel, p).unwrap());
    write(&file, library_bytes(channel, p));
    file
}

fn epic(login: bool) -> serde_json::Value {
    let mut epic = json!({ "organization": "o-aaaabbbbccccdddd", "product": "0123456789abcdef0123456789abcdef",
        "artifacts": { "windows": "aaaa1111aaaa1111aaaa1111aaaa1111", "macos": "MyGameMac" } });
    if login {
        epic["login"] = json!({ "client": "xyza7891client", "client_secret": "Zm9v+YmFy/0123456789",
            "sandboxes": [{ "sandbox": "p-abcdefgh1234", "deployment": "0123456789abcdef0123456789abcdef" }] });
    }
    epic
}

fn places(o: &Options, p: Platform) -> (PathBuf, PathBuf) {
    let top = o.out.join(p.name());
    match p {
        Platform::Windows => (top.join("game"), top.join("shop")),
        Platform::Macos => {
            let contents = top.join("my-game.app/Contents");
            (contents.join("Resources/game"), contents.join("PlugIns/shop"))
        }
    }
}

#[test]
fn the_library_is_in_the_signed_list() {
    for channel in [Channel::Steam, Channel::Epic] {
        let i = Input::new();
        let mut m = manifest();
        m["epic"] = epic(true);
        i.set_manifest(&m);
        let mut o = i.options();
        o.channel = channel;
        o.shop_libraries = o.targets.iter().map(|p| (*p, library(&i, channel, *p))).collect();
        let (report, _) = build(&o).unwrap();
        assert!(!report.warnings.iter().any(|w| w.contains("--shop-library")), "{:?}", report.warnings);
        let key = SigningKey::from_bytes(&[42; 32]).verifying_key();
        for p in &o.targets {
            let (game, shop) = places(&o, *p);
            let name = shop_library(channel, *p).unwrap();
            assert!(fs::read(shop.join(name)).unwrap() == library_bytes(channel, *p));
            let record = Record::open(&fs::read(game.join(RECORD_FILE)).unwrap(), &key).unwrap();
            let list = record.shop.unwrap();
            assert_eq!((list.files.len(), list.files[0].path.as_str()), (1, name));
            list.verify(&shop).unwrap();
        }
    }
}

#[test]
fn without_a_library_the_build_says_so() {
    let i = Input::new();
    let o = i.options();
    let (report, _) = build(&o).unwrap();
    assert_eq!(report.warnings.iter().filter(|w| w.contains("--shop-library")).count(), o.targets.len());
    assert!(!places(&o, o.targets[0]).1.exists());
}

#[test]
fn a_library_of_another_shop_or_system_is_refused() {
    let i = Input::new();
    let mut m = manifest();
    m["epic"] = epic(false);
    i.set_manifest(&m);
    let p = i.options().targets[0];
    let refused = |channel, file: PathBuf| {
        let mut o = i.options();
        o.channel = channel;
        o.shop_libraries.insert(p, file);
        let why = build(&o).map(|_| ()).unwrap_err().to_string();
        assert!(!o.out.exists(), "something was written: {why}");
        why
    };
    let steam = library(&i, Channel::Steam, p);
    assert!(refused(Channel::Direct, steam.clone()).contains("has no shop"));
    assert!(refused(Channel::Epic, steam.clone()).contains("is not EOSSDK"));
    assert!(refused(Channel::Epic, library(&i, Channel::Epic, p)).contains("\"login\""));
    fs::remove_file(&steam).unwrap();
    assert!(refused(Channel::Steam, steam).contains("is not steam_api64.dll"));
}

/// The right name, but not what the launcher can load. The players would have no shop, and nobody would say so.
#[test]
fn a_file_that_the_launcher_cannot_use_is_refused() {
    let i = Input::new();
    let mut m = manifest();
    m["epic"] = epic(true);
    i.set_manifest(&m);
    for (channel, p) in [Channel::Steam, Channel::Epic].iter().flat_map(|c| i.options().targets.iter().map(|p| (*c, *p)).collect::<Vec<_>>()) {
        let good = library_bytes(channel, p);
        let try_with = |bytes: &[u8]| {
            let file = library(&i, channel, p);
            fs::write(&file, bytes).unwrap();
            let mut o = i.options();
            o.channel = channel;
            o.shop_libraries.insert(p, file);
            let r = build(&o).map(|_| ()).map_err(|e| e.to_string());
            assert!(r.is_ok() || !o.out.exists(), "something was written");
            let _ = fs::remove_dir_all(&o.out);
            r
        };
        let (last, before) = (ignis_launcher::shop::needs(channel).last().unwrap()[0].to_str().unwrap(), good.len());
        let other_system = if p == Platform::Windows { Platform::Macos } else { Platform::Windows };
        let mut old_machine = good.clone();
        match p {
            // steam_api.dll for 32 bits, renamed.
            Platform::Windows => old_machine[0x44..0x46].copy_from_slice(&0x014c_u16.to_le_bytes()),
            // Only the part for Intel is left.
            Platform::Macos => old_machine[4..8].copy_from_slice(&1_u32.to_be_bytes()),
        }
        let system = if p == Platform::Windows { "Windows (x64)" } else { "(arm64)" };
        for wrong in [&b"some text"[..], b"", b"MZ", &library_bytes(channel, other_system), &old_machine] {
            assert!(try_with(wrong).unwrap_err().contains(system), "{channel:?} {}", p.name());
        }
        // The SDK is too old: the last function is not there yet, and a longer name does not count.
        let mut old = good[..before - 1].to_vec();
        old.extend(b"Later\0");
        let why = try_with(&old).unwrap_err();
        assert!(why.contains(&format!("has no {last}")) && why.contains("newer SDK"), "{why}");
        let mut alone = good.clone();
        if p == Platform::Macos {
            alone.drain(..128);
        }
        try_with(&alone).unwrap();
        try_with(&good).unwrap();
    }
}

/// A website says with an import map which file stands in for a module that only the program has. The finished game must get the real one.
#[test]
fn a_module_of_the_program_keeps_its_name() {
    let i = Input::new();
    let export = i.path("page");
    let map = r#"{"imports": {"ignis:sample": "./none.js", "short": "ignis:other", "lib": "./lib.js"}, "scopes": {"./": {"ignis:sample": "./none.js"}}}"#;
    write(&export.join("index.html"), format!("<!doctype html><script type=\"importmap\">{map}</script><script type=\"module\" src=\"main.js\"></script>"));
    let main = "import { one } from \"ignis:sample\";\nimport two from 'short';\nimport { a } from \"lib\";\nconst b = await import('ignis:sample'), c = await import(a);\n";
    write(&export.join("main.js"), main);
    write(&export.join("none.js"), "export const one = {};");
    write(&export.join("lib.js"), "export const a = 'ignis:sample';");
    let project = engine::open(&export).unwrap();
    let read = |name: &str| fs::read_to_string(project.web.join(name)).unwrap();
    let new = read("main.js");
    for kept in ["from \"ignis:sample\"", "import('ignis:sample')", "two from \"ignis:other\"", "from \"./lib.js\""] {
        assert!(new.contains(kept), "{kept}: {new}");
    }
    // Also for an address that is put together while the game runs.
    let helper = read("ignis-import.js");
    assert!(helper.contains("lib.js") && !helper.contains("ignis:sample") && !helper.contains("none.js"), "{helper}");
    assert!(!read("index.html").contains("importmap"));
    let notes = project.fitted.unwrap().1;
    for name in ["ignis:sample", "ignis:other"] {
        assert_eq!(notes.iter().filter(|n| **n == format!("{name} comes from the program itself")).count(), 1, "{notes:?}");
    }
}
