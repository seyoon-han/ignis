//! Every unsafe manifest value and every way to change the runtime folder, plus the good cases.

use ed25519_dalek::SigningKey;
use ignis_pack::manifest::Hash;
use ignis_record::Error;
use ignis_record::bundle::{Seal, app_id};
use ignis_record::files::{BLOCK, FileList, Link};
use ignis_record::game::{Game, check_origin};
use ignis_record::record::{Channel, Platform, Record};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn good() -> Value {
    json!({
        "format": 1, "id": "com.studio.my-game", "name": "용의 숲 귀환", "version": 7,
        "display_version": "1.2.0", "icon": "icon.png", "start": "index.html", "runtime": "159.0.8154.113",
        "window": {"width": 1920, "height": 1080, "mode": "fullscreen", "resizable": false},
        "servers": ["https://match.studio.com", "wss://play.studio.com:8443"],
        "graphics": "game", "guard": "signed",
        "steam": {"app_id": 480, "depots": {"windows": 481, "macos": 482}}
    })
}

fn parse(v: &Value) -> Result<Game, Error> {
    Game::parse(v.to_string().as_bytes())
}

/// The good manifest with one value replaced; `null` removes it.
fn with(pointer: &str, value: Value) -> Value {
    let mut v = good();
    let (parent, key) = pointer.rsplit_once('/').unwrap();
    let o = v.pointer_mut(parent).unwrap().as_object_mut().unwrap();
    if value.is_null() {
        o.remove(key)
    } else {
        o.insert(key.into(), value)
    };
    v
}

fn refused(pointer: &str, values: &[Value]) {
    for v in values {
        let r = parse(&with(pointer, v.clone()));
        assert!(matches!(r, Err(Error::Manifest { .. })), "{pointer} = {v} was accepted");
    }
}

#[test]
fn a_good_manifest_passes() {
    let g = parse(&good()).unwrap();
    assert_eq!(g.program(), "my-game");
    for (p, v) in [
        ("/name", json!("Half & Whole 100%")),
        ("/window", Value::Null),
        ("/steam", Value::Null),
        ("/display_version", json!("3")),
        ("/servers", json!(["https://match.studio.com", "https://xn--9t4b11yi5a.com"])),
    ] {
        parse(&with(p, v.clone())).unwrap_or_else(|e| panic!("{p} = {v}: {e}"));
    }
}

#[test]
fn the_address_for_updates_is_one_public_file() {
    let good = "https://dl.studio.com/my-game/update.json";
    assert_eq!(parse(&with("/update", json!(good))).unwrap().update.as_deref(), Some(good));
    let bad = [
        "http://dl.studio.com/update.json",
        "wss://dl.studio.com/update.json",
        "https://dl.studio.com",
        "https://dl.studio.com/",
        "https://dl.studio.com/a/",
        "https://dl.studio.com/a//u.json",
        "https://dl.studio.com/../u.json",
        "https://dl.studio.com/u.json?v=1",
        "https://dl.studio.com/u.json#a",
        "https://dl.studio.com/u json",
        "https://me@dl.studio.com/u.json",
        "https://dl.studio.com:443/u.json",
        "https://10.0.0.1/u.json",
        "https://localhost/u.json",
        "https://",
        "update.json",
        "https:/\u{e9}\u{e9}\u{e9}",
        "",
    ];
    refused("/update", &bad.map(|s| json!(s)));
}

#[test]
fn unsafe_ids_are_refused() {
    let long = format!("com.{}", "a".repeat(41));
    refused(
        "/id",
        &[
            json!("game"),
            json!("Com.Studio.Game"),
            json!("com.studio."),
            json!(".com.studio"),
            json!("com..game"),
            json!("../../etc"),
            json!("com/studio"),
            json!("com\\studio"),
            json!("com.studio game"),
            json!("com.-a.b"),
            json!("con.studio.game"),
            json!("com.studio.nul"),
            json!("com.studio.com1"),
            json!("com.스튜디오.game"),
            json!("com.studio.$(id)"),
            json!("com.studio.a\nb"),
            json!("a.b.c.d.e.f.g"),
            json!(long),
            json!(5),
            Value::Null,
        ],
    );
}

#[test]
fn unsafe_names_are_refused() {
    refused(
        "/name",
        &[
            json!(""),
            json!(" Game"),
            json!("Game "),
            json!("Game."),
            json!("a/b"),
            json!("a\\b"),
            json!("a\"b"),
            json!("a:b"),
            json!("a<b"),
            json!("a|b"),
            json!("a*b"),
            json!("a?b"),
            json!("CON"),
            json!("a\nb"),
            json!("a\0b"),
            json!(".."),
            json!("Game\u{202e}exe.gnp"),
            json!("Ga\u{200b}me"),
            json!("\u{feff}Game"),
            json!("x".repeat(61)),
        ],
    );
}

#[test]
fn unsafe_paths_in_the_manifest_are_refused() {
    let stems = ["../icon", "/etc/icon", "a/../../icon", "C:/icon", "a\\icon", "a//icon", "nul", "~/../icon"];
    for (field, end) in [("/icon", ".png"), ("/start", ".html")] {
        refused(field, &stems.map(|p| json!(format!("{p}{end}"))));
    }
    refused("/icon", &[json!("icon.exe"), json!("icon.png\0")]);
    refused(
        "/start",
        &[json!("https://evil.com/a.html"), json!("index.html?x=1"), json!("index.html#a"), json!("a.js")],
    );
}

#[test]
fn unsafe_versions_and_windows_are_refused() {
    refused("/version", &[json!(0), json!(-1), json!(2147483648u64), json!(1.5), json!("1")]);
    refused(
        "/display_version",
        &[json!("1.2.3.4"), json!("v1"), json!("1.2-beta"), json!("01"), json!(""), json!("1,0")],
    );
    refused(
        "/runtime",
        &[
            json!("latest"),
            json!("159"),
            json!("^159.0.0.0"),
            json!("159.0.8154.*"),
            json!("../159.0.8154.113"),
            json!("159.0.8154.113/.."),
            json!("159.0.8154.0113"),
        ],
    );
    refused(
        "/window",
        &[
            json!({"width": 0}),
            json!({"width": 99999}),
            json!({"height": -1}),
            json!({"width": "1,1 --no-sandbox"}),
            json!({"mode": "kiosk"}),
            json!({"flags": "--no-sandbox"}),
        ],
    );
}

#[test]
fn unsafe_servers_are_refused() {
    for s in [
        "*",
        "https://*",
        "https://*.studio.com",
        "http://studio.com",
        "ws://studio.com",
        "studio.com",
        "file:///etc",
        "https://studio.com/",
        "https://studio.com/api",
        "https://user@studio.com",
        "https://u:p@studio.com",
        "https://studio.com?x",
        "https://studio.com#x",
        "https://studio.com:443",
        "https://studio.com:0",
        "https://studio.com:99999",
        "https://studio.com:080",
        "https://studio.com:",
        "https://Studio.com",
        "https://스튜디오.com",
        "https://localhost",
        "https://game.local",
        "https://127.0.0.1",
        "https://0x7f.1",
        "https://[::1]",
        "https://studio",
        "https://studio..com",
        "https://studio.com.",
        "https://-a.com",
        "https://studio.com;script-src *",
        "https://studio.com https://evil.com",
        "https://studio.com\\@evil.com",
        "",
    ] {
        assert!(check_origin(s).is_err(), "{s:?} was accepted");
        refused("/servers", &[json!([s])]);
    }
    refused("/servers", &[json!(["https://a.com", "https://a.com"]), json!("https://a.com")]);
    let many: Vec<String> = (0..65).map(|i| format!("https://s{i}.com")).collect();
    refused("/servers", &[json!(many)]);
}

#[test]
fn settings_that_contradict_each_other_are_refused() {
    refused("/guard", &[Value::Null, json!("none"), json!("Signed")]);
    refused("/graphics", &[json!("ultra"), json!("--enable-unsafe-webgpu")]);
    refused(
        "/steam",
        &[
            json!({"app_id": 0, "depots": {}}),
            json!({"app_id": 480, "depots": {"windows": 480}}),
            json!({"app_id": 480, "depots": {"windows": 5, "macos": 5}}),
            json!({"app_id": "480\" \"SetLive\" \"x", "depots": {}}),
        ],
    );
}

fn epic() -> Value {
    json!({
        "organization": "o-aaaabbbb", "product": "0123abcd", "artifacts": {"windows": "a1", "macos": "a2"},
        "login": {"client": "xyza7891", "client_secret": "AbC+/=9", "sandboxes": [
            {"sandbox": "live1", "deployment": "d1"}, {"sandbox": "dev1", "deployment": "d2"}]}
    })
}

#[test]
fn ids_at_epic_are_plain_words() {
    parse(&with("/epic", epic())).unwrap();
    let changed = |pointer: &str, v: Value| {
        let mut e = epic();
        *e.pointer_mut(pointer).unwrap() = v;
        e
    };
    let mut no_login = epic();
    no_login.as_object_mut().unwrap().remove("login");
    parse(&with("/epic", no_login)).unwrap();
    let long = "a".repeat(65);
    // Each of these would change what the upload tool or a script does.
    for id in ["", "-mode=UploadBinary", "a b", "a\"b", "$(id)", "a`b", "a;b", "a%b", "a\nb", "é", "../a", "_a", &long] {
        for at in ["/organization", "/product", "/artifacts/windows", "/artifacts/macos", "/login/client",
                   "/login/sandboxes/0/sandbox", "/login/sandboxes/1/deployment"] {
            refused("/epic", &[changed(at, json!(id))]);
        }
    }
    for secret in ["", "a b", "a\"b", "$(id)", "a`b", "a\nb", "é", &"a".repeat(129)] {
        refused("/epic", &[changed("/login/client_secret", json!(secret))]);
    }
    refused(
        "/epic",
        &[
            changed("/artifacts/macos", json!("a1")),
            changed("/login/sandboxes", json!([])),
            changed("/login/sandboxes/1/sandbox", json!("live1")),
            json!({"organization": "o", "product": "p", "artifacts": {}, "upload_secret": "x"}),
        ],
    );
}

#[test]
fn achievements_have_names_that_every_shop_takes() {
    parse(&with("/achievements", json!(["first_win", "ACH_2"]))).unwrap();
    let many: Vec<String> = (0..501).map(|n| format!("a{n}")).collect();
    refused(
        "/achievements",
        &[json!([""]), json!(["a b"]), json!(["first-win"]), json!(["a", "a"]), json!(["ü"]), json!(["a".repeat(65)]), json!(many)],
    );
}

#[test]
fn unknown_and_repeated_fields_are_refused() {
    refused("/switches", &[json!("--no-sandbox")]);
    refused("/format", &[json!(2), Value::Null]);
    let text = good().to_string();
    let twice = text.replacen('{', "{\"id\":\"com.evil.game\",", 1);
    assert!(Game::parse(twice.as_bytes()).is_err(), "two ids were accepted");
    assert!(Game::parse(text.as_bytes()).is_ok());
}

#[test]
fn a_byte_order_mark_is_not_an_error_and_utf_16_is_named() {
    let text = format!("\u{feff}{}", good());
    assert!(Game::parse(text.as_bytes()).is_ok(), "Windows PowerShell writes a mark in front of UTF-8");
    let wide: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let said = Game::parse(&wide).unwrap_err().to_string();
    assert!(said.contains("UTF-16"), "{said}");
}

// ---------- runtime folder ----------

fn folder() -> TempDir {
    let d = TempDir::new().unwrap();
    let v = d.path().join("X.framework/Versions");
    fs::create_dir_all(v.join("A")).unwrap();
    fs::write(v.join("A/lib"), b"library").unwrap();
    fs::write(d.path().join("app"), b"program").unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("A", v.join("Current")).unwrap();
        std::os::unix::fs::symlink("Versions/Current/lib", d.path().join("X.framework/lib")).unwrap();
    }
    d
}

#[test]
fn an_unchanged_folder_passes() {
    let d = folder();
    let list = FileList::scan(d.path()).unwrap();
    assert_eq!((list.files.len(), list.links.len()), (2, if cfg!(unix) { 2 } else { 0 }));
    list.verify(d.path()).unwrap();
    // Opening the folder in the Finder must not break the game.
    fs::write(d.path().join(".DS_Store"), b"x").unwrap();
    list.verify(d.path()).unwrap();
    assert_eq!(FileList::scan(d.path()).unwrap(), list);
}

#[test]
fn every_change_to_the_folder_is_noticed() {
    let list = FileList::scan(folder().path()).unwrap();
    let check = |change: &dyn Fn(&Path)| {
        let d = folder();
        change(d.path());
        list.verify(d.path()).unwrap_err()
    };
    assert!(matches!(check(&|p| fs::write(p.join("app"), b"Program").unwrap()), Error::Changed(_)));
    assert!(matches!(check(&|p| fs::write(p.join("app"), b"program+").unwrap()), Error::Changed(_)));
    assert!(matches!(check(&|p| fs::remove_file(p.join("app")).unwrap()), Error::Missing(_)));
    assert!(matches!(check(&|p| fs::write(p.join("version.dll"), b"x").unwrap()), Error::Extra(_)));
    assert!(matches!(
        check(&|p| fs::write(p.join("X.framework/Versions/A/new"), b"").unwrap()),
        Error::Extra(_)
    ));
}

#[test]
fn a_large_file_is_checked_in_blocks() {
    let block = BLOCK as usize;
    for size in [block - 1, block, block + 1, 2 * block, 2 * block + 7] {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("big");
        let good: Vec<u8> = (0..size).map(|i| (i / 4099 + i) as u8).collect();
        fs::write(&file, &good).unwrap();
        let list = FileList::scan(dir.path()).unwrap();
        list.verify(dir.path()).unwrap();
        // One changed byte in every block, at its start and at its end.
        for at in (0..size).step_by(block).flat_map(|b| [b, (b + block).min(size) - 1]) {
            let mut bad = good.clone();
            bad[at] ^= 1;
            fs::write(&file, &bad).unwrap();
            assert!(
                matches!(list.verify(dir.path()), Err(Error::Changed(p)) if p == "big"),
                "{size} at {at}"
            );
        }
        for other in [&good[..size - 1], &[&good[..], b"x"].concat()[..]] {
            fs::write(&file, other).unwrap();
            assert!(matches!(list.verify(dir.path()), Err(Error::Changed(_))), "{size} -> {}", other.len());
        }
        if size >= 2 * block {
            let mut swapped = good.clone();
            swapped[..2 * block].rotate_left(block);
            fs::write(&file, &swapped).unwrap();
            assert!(list.verify(dir.path()).is_err(), "{size}, two blocks swapped");
        }
    }
}

#[cfg(unix)]
#[test]
fn changed_links_are_noticed() {
    use std::os::unix::fs::symlink;
    let list = FileList::scan(folder().path()).unwrap();
    let check = |change: &dyn Fn(&Path)| {
        let d = folder();
        change(d.path());
        list.verify(d.path()).unwrap_err()
    };
    let current = "X.framework/Versions/Current";
    let e = check(&|p| {
        fs::remove_file(p.join(current)).unwrap();
        symlink("/tmp", p.join(current)).unwrap();
    });
    assert!(matches!(e, Error::Extra(_)), "{e}");
    assert!(matches!(check(&|p| fs::remove_file(p.join(current)).unwrap()), Error::Missing(_)));
    // A listed file replaced by a link to the same bytes elsewhere could be changed after the check.
    let e = check(&|p| {
        fs::rename(p.join("app"), p.parent().unwrap().join("ignis-test-elsewhere")).unwrap();
        symlink(p.parent().unwrap().join("ignis-test-elsewhere"), p.join("app")).unwrap();
    });
    let _ = fs::remove_file(std::env::temp_dir().join("ignis-test-elsewhere"));
    assert!(matches!(e, Error::Missing(_)), "{e}");
}

#[cfg(unix)]
#[test]
fn links_that_leave_the_folder_are_refused() {
    for target in ["/etc", "/app", "../..", "../../outside", "nowhere", "Versions/../../..", "self"] {
        let d = folder();
        let name = if target == "self" { "self" } else { "bad" };
        std::os::unix::fs::symlink(target, d.path().join(name)).unwrap();
        assert!(matches!(FileList::scan(d.path()), Err(Error::UnsafePath(_))), "{target} was accepted");
    }
}

// ---------- launch record ----------

fn record() -> Record {
    let d = folder();
    Record {
        format: 2,
        platform: Platform::Macos,
        channel: Channel::Steam,
        game: parse(&good()).unwrap(),
        package: Seal { size: 1000, block_size: 300, block_sha256: Hash([1; 32]) },
        program: "app".into(),
        runtime: FileList::scan(d.path()).unwrap(),
        shop: None,
    }
}

/// The shop's folder holds the one library of this shop for this system, and nothing else.
#[test]
fn the_library_of_the_shop_has_one_name() {
    let list = |names: &[&str]| {
        let d = TempDir::new().unwrap();
        names.iter().for_each(|n| std::fs::write(d.path().join(n), n).unwrap());
        Some(FileList::scan(d.path()).unwrap())
    };
    let epic: ignis_record::game::Epic = serde_json::from_value(epic()).unwrap();
    let with = |channel, names: &[&str], login: bool| {
        let mut r = record();
        r.channel = channel;
        r.game.epic = Some(epic.clone());
        if !login {
            r.game.epic.as_mut().unwrap().login = None;
        }
        r.shop = list(names);
        r.validate().is_ok()
    };
    assert!(with(Channel::Steam, &["libsteam_api.dylib"], false));
    assert!(with(Channel::Epic, &["libEOSSDK-Mac-Shipping.dylib"], true));
    assert!(!with(Channel::Epic, &["libEOSSDK-Mac-Shipping.dylib"], false));
    assert!(!with(Channel::Epic, &["libsteam_api.dylib"], true));
    assert!(!with(Channel::Steam, &["steam_api64.dll"], true));
    assert!(!with(Channel::Direct, &["libsteam_api.dylib"], true));
    assert!(!with(Channel::Steam, &["libsteam_api.dylib", "more.dylib"], true));
    assert!(!with(Channel::Steam, &[], true));
}

#[test]
fn a_record_opens_only_unchanged_and_with_the_right_key() {
    let key = SigningKey::from_bytes(&[3; 32]);
    let bytes = record().seal(&key).unwrap();
    assert_eq!(Record::open(&bytes, &key.verifying_key()).unwrap(), record());
    let other = SigningKey::from_bytes(&[4; 32]).verifying_key();
    assert!(Record::open(&bytes, &other).is_err());
    for i in 0..bytes.len() {
        let mut b = bytes.clone();
        b[i] ^= 1;
        assert!(Record::open(&b, &key.verifying_key()).is_err(), "byte {i} is not protected");
    }
    assert!(Record::open(&[&bytes[..], b"x"].concat(), &key.verifying_key()).is_err());
    assert!(Record::open(&bytes[..bytes.len() - 1], &key.verifying_key()).is_err());
}

#[test]
fn another_kind_of_block_cannot_pass_as_a_record() {
    let key = SigningKey::from_bytes(&[3; 32]);
    let body = serde_json::to_vec(&record()).unwrap();
    let mut b = ignis_pack::signed::seal(b"ANOTHER1", &body, &key);
    assert!(Record::open(&b, &key.verifying_key()).is_err());
    b[..8].copy_from_slice(b"IGNAPP01");
    assert!(Record::open(&b, &key.verifying_key()).is_err());
}

#[test]
fn a_signed_but_senseless_record_is_refused() {
    let key = SigningKey::from_bytes(&[3; 32]);
    let sign = |r: &Record| {
        let b = ignis_pack::signed::seal(b"IGNAPP01", &serde_json::to_vec(r).unwrap(), &key);
        Record::open(&b, &key.verifying_key())
    };
    sign(&record()).unwrap();
    let changes: [fn(&mut Record); 9] = [
        |r| r.program = "../../bin/sh".into(),
        |r| r.program = "missing".into(),
        |r| r.runtime.files[0].path = "../app".into(),
        |r| r.runtime.links.push(Link { path: "x".into(), target: "/etc".into() }),
        |r| r.package.block_size = 0,
        |r| r.package.block_size = 1000,
        |r| (r.package.size, r.package.block_size) = (3 << 20, 2 << 20),
        |r| r.game.steam = None,
        |r| {
            r.runtime.links = vec![Link { path: "x".into(), target: "app".into() }];
            r.platform = Platform::Windows;
        },
    ];
    for (i, change) in changes.iter().enumerate() {
        let mut r = record();
        change(&mut r);
        assert!(sign(&r).is_err(), "change {i} was accepted");
    }
}

// ---------- game package ----------

/// The pair is from Chromium's own tests (`signed_web_bundle_id_unittest.cc`), so both sides agree.
#[test]
fn the_app_id_is_the_one_chromium_makes() {
    let key = [
        0x01, 0x23, 0x43, 0x43, 0x33, 0x42, 0x7a, 0x14, 0x42, 0x14, 0xa2, 0xb6, 0xc2, 0xd9, 0xf2, 0x02, 0x03,
        0x42, 0x18, 0x10, 0x12, 0x26, 0x62, 0x88, 0xf6, 0xa3, 0xa5, 0x47, 0x14, 0x69, 0x00, 0x73,
    ];
    assert_eq!(app_id(&key), "aerugqztij5biqquuk3mfwpsaibuegaqcitgfchwuosuofdjabzqaaic");
}

#[test]
fn a_seal_fits_one_package() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("game.swbn");
    let good: Vec<u8> = (0..200u8).collect();
    let seal = Seal { size: 200, block_size: 50, block_sha256: Hash(ignis_pack::sha256(&good[..50])) };
    let check = |data: &[u8]| {
        fs::write(&file, data).unwrap();
        seal.verify(&file)
    };
    check(&good).unwrap();
    for i in 0..50 {
        let mut b = good.clone();
        b[i] ^= 1;
        assert!(matches!(check(&b), Err(Error::Package(_))), "byte {i}");
    }
    assert!(check(&good[..199]).is_err() && check(&[&good[..], b"x"].concat()).is_err());
    assert!(check(b"").is_err());
    // Behind the block only the runtime looks.
    let mut b = good.clone();
    b[50] ^= 1;
    check(&b).unwrap();
    fs::remove_file(&file).unwrap();
    assert!(seal.verify(&file).unwrap_err().to_string().contains("game.swbn"));
}
