//! What `ignis build` refuses, each with the same input that passes when nothing is wrong with it.

mod common;
use common::{Input, RUNTIME, key_file, manifest, png, write};
use ignis_build::Error;
use ignis_build::advisories::Advisories;
use ignis_build::build::{Options, build};
use ignis_record::files::FileList;
use ignis_record::record::{Channel, Platform};
use serde_json::{Value, json};
use std::fs;

fn refuse(i: &Input, change: impl FnOnce(&mut Options)) -> Error {
    let mut o = i.options();
    change(&mut o);
    let before = fs::read_dir(i.dir.path()).unwrap().count();
    let e = build(&o).expect_err("was accepted");
    assert_eq!(fs::read_dir(i.dir.path()).unwrap().count(), before, "a refused build left files behind: {e}");
    e
}

#[test]
fn a_good_input_passes() {
    let i = Input::new();
    let (r, key_is_new) = build(&i.options()).unwrap();
    assert!(!key_is_new);
    let out = i.path("out");
    for f in [
        "windows/game/app.ignis",
        "windows/game/game.swbn",
        "windows/runtime/runtime.exe",
        "macos/my-game.app/Contents/Info.plist",
        "macos/my-game.app/Contents/Resources/icon.icns",
        "macos/my-game.app/Contents/Resources/game/app.ignis",
        "macos/my-game.app/Contents/Resources/game/game.swbn",
        "macos/my-game.app/Contents/Frameworks/Runtime.app/Contents/MacOS/Runtime",
        "steam/app_build.vdf",
        "steam/depot_windows.vdf",
        "steam/depot_macos.vdf",
        "launcher-src/launcher/src/main.rs",
        "launcher-src/icon.ico",
        "launcher-src/launcher.rc",
        "build-report.json",
    ] {
        assert_eq!(out.join(f).is_file(), !cfg!(windows) || !f.contains("macos"), "{f}");
    }
    assert!(!r.ready_to_upload, "no launcher and a placeholder runtime");
    assert!(r.still_to_do.iter().any(|t| t.contains("placeholder")));
    // The report lists exactly what is there.
    r.targets["windows"].files.verify(&out.join("windows")).unwrap();
    if cfg!(not(windows)) {
        r.targets["macos"].files.verify(&out.join("macos")).unwrap();
    }
    // The game is in the package and nowhere else. No path of this machine and no key is anywhere.
    let here = i.dir.path().to_str().unwrap().to_string();
    for (name, data) in tree(&out) {
        assert_eq!(contains(&data, b"await login()"), name.contains("game.swbn"), "{name}");
        assert!(!contains(&data, here.as_bytes()), "{name}");
        assert!(!contains(&data, &[42; 32]) && !contains(&data, hex::encode([42; 32]).as_bytes()), "{name}");
    }
}

fn contains(data: &[u8], what: &[u8]) -> bool {
    data.windows(what.len()).any(|w| w == what)
}

fn tree(root: &std::path::Path) -> Vec<(String, Vec<u8>)> {
    let list = FileList::scan(root).unwrap();
    let files = list
        .files
        .iter()
        .map(|f| (format!("{} {}", f.path, f.executable), fs::read(root.join(&f.path)).unwrap()));
    files.chain(list.links.iter().map(|l| (l.path.clone(), l.target.clone().into_bytes()))).collect()
}

#[test]
fn the_same_input_gives_the_same_bytes() {
    let (a, b) = (Input::new(), Input::new());
    // Same content, but written later, in another order and into another folder.
    fs::remove_dir_all(b.path("web")).unwrap();
    b.web("core.wasm", fs::read(a.path("web/core.wasm")).unwrap());
    b.web("js/main.js", fs::read(a.path("web/js/main.js")).unwrap());
    b.web("index.html", fs::read(a.path("web/index.html")).unwrap());
    build(&a.options()).unwrap();
    build(&b.options()).unwrap();
    let (ta, tb) = (tree(&a.path("out")), tree(&b.path("out")));
    assert!(ta.len() > 30);
    for (x, y) in ta.iter().zip(&tb) {
        assert_eq!(x.0, y.0);
        assert!(x.1 == y.1, "{} differs", x.0);
    }
    assert_eq!(ta.len(), tb.len());
}

/// The files between the signature and the end, found without the code under test.
fn package(i: &Input) -> Vec<u8> {
    fs::read(i.path("out/windows/game/game.swbn")).unwrap()
}

/// The JSON object that begins with `start` in the package.
fn json_in(package: &[u8], start: &str) -> Value {
    let at = package.windows(start.len()).position(|w| w == start.as_bytes()).expect(start);
    serde_json::Deserializer::from_slice(&package[at..]).into_iter().next().unwrap().unwrap()
}

/// Written by the reference tools (npm `wbn` 0.0.10 and `wbn-sign` 0.3.3) from the same three files and
/// key. Chromium itself is the judge in `prove/`. The block table is the only difference to what the build
/// writes now (`tests/blocks.rs`).
#[test]
fn the_bundle_is_the_one_that_the_reference_tools_write() {
    use ignis_build::bundle::{Body, Resource, write_without_table as write_bundle};
    let dir = tempfile::TempDir::new().unwrap();
    let key = ed25519_dalek::SigningKey::from_bytes(&[42; 32]);
    let file = |name: &str, headers: &[(&'static str, &str)], data: Vec<u8>| Resource {
        name: name.into(),
        headers: headers.iter().map(|(k, v)| (*k, v.to_string())).collect(),
        body: Body::Bytes(data),
    };
    let sevens = dir.path().join("sevens");
    write(&sevens, [[1; 5].as_slice(), &[7; 70001]].concat());
    let mut files = [
        file("a.js", &[("content-type", "text/javascript")], b"let a = 1;".to_vec()),
        file("assets/용 #%.bin", &[("content-type", "application/octet-stream"), ("x-y", "z")], vec![]),
        file("b", &[("content-type", "text/plain")], vec![]),
    ];
    let hash = |n: usize| Some(ignis_pack::sha256(&vec![7; n]));
    files[1].body = Body::File { path: sevens.clone(), offset: 5, size: 70000, sha256: hash(70000) };
    let out = dir.path().join("game.swbn");
    let seal = write_bundle(&out, &key, &files).unwrap();
    let bytes = fs::read(&out).unwrap();
    assert_eq!(seal.size, bytes.len() as u64);
    seal.verify(&out).unwrap();
    assert_eq!(
        hex::encode(ignis_pack::sha256(&bytes)),
        "b7ce0cd7a524096fbb70df272b46cc29e44cdc3f94db20b32be59f80cd3c4956"
    );

    // Content that is not what was listed.
    for (size, sha256) in [(70000, hash(69999)), (70002, None)] {
        files[1].body = Body::File { path: sevens.clone(), offset: 5, size, sha256 };
        assert!(matches!(write_bundle(&out, &key, &files), Err(Error::SelfCheck(_))));
    }
}

#[test]
fn a_file_that_changes_during_the_build_is_noticed() {
    let i = Input::new();
    let game = ignis_record::game::Game::parse(manifest().to_string().as_bytes()).unwrap();
    let key = ed25519_dalek::SigningKey::from_bytes(&[1; 32]);
    let listed = ignis_build::web::read(&i.path("web")).unwrap();
    let plain = || {
        let (files, start) = ignis_build::app::resources(&game, &listed, png(512)).unwrap();
        ignis_build::bundle::write_game(&i.path("game.swbn"), &key, &files, start).map(drop)
    };
    plain().unwrap();
    i.web("js/main.js", "export const token = await Login();");
    assert!(matches!(plain(), Err(Error::SelfCheck(_))));
}

#[test]
fn the_package_has_the_manifest_that_the_browser_wants() {
    let i = Input::new();
    build(&i.options()).unwrap();
    let p = package(&i);
    let m = json_in(&p, "{\"background_color\"");
    assert_eq!((&m["id"], &m["scope"], &m["version"]), (&json!("/"), &json!("/"), &json!("7")));
    assert_eq!((&m["start_url"], &m["name"]), (&json!("/index.html"), &json!("Cats & 용")));
    assert_eq!(m["permissions_policy"]["cross-origin-isolated"], json!(["self"]));
    assert_eq!(m["icons"][0]["sizes"], "512x512");
    let servers = b"connect-src 'self' blob: data: https://match.studio.com wss://play.studio.com; \
                    img-src 'self' blob: data: https://match.studio.com;";
    assert!(contains(&p, servers));
    assert!(contains(&p, b"/index.html") && contains(&p, b"application/wasm"));

    for name in [".well-known/manifest.webmanifest", ".well-known/ignis/x.js", ".Well-Known/Ignis/x.js"] {
        let i = Input::new();
        i.web(name, "{}");
        assert!(refuse(&i, |_| {}).to_string().contains("the package needs itself"), "{name}");
    }
    // Other files there belong to the studio.
    i.web(".well-known/security.txt", "x");
    let mut o = i.options();
    o.out = i.path("out2");
    build(&o).unwrap();
}

#[test]
fn a_list_of_files_that_the_browser_cannot_read_is_refused() {
    use ignis_build::bundle::{Body, Resource, write as write_bundle};
    let dir = tempfile::TempDir::new().unwrap();
    let key = ed25519_dalek::SigningKey::from_bytes(&[1; 32]);
    let files = |n: usize| -> Vec<Resource> {
        let file = |i| Resource { name: format!("{i:0100}"), headers: vec![], body: Body::Bytes(vec![]) };
        (0..n).map(file).collect()
    };
    write_bundle(&dir.path().join("a"), &key, &files(5500)).unwrap();
    let e = write_bundle(&dir.path().join("b"), &key, &files(6000)).unwrap_err();
    assert!(e.to_string().contains("at most 1024 KB"), "{e}");
}

#[test]
fn the_first_build_makes_the_key_and_no_build_replaces_it() {
    let i = Input::new();
    let (key, id) = (i.path("my-game.secret"), i.path("ignis.app-id"));
    fs::remove_file(&key).unwrap();
    // A refused build makes no key: `refuse` counts the files.
    refuse(&i, |o| o.web = i.path("no such folder"));
    let (first, new) = build(&i.options()).unwrap();
    assert!(new && key.is_file());
    let made = fs::read_to_string(&key).unwrap();
    let secret = made.trim().rsplit(' ').next().unwrap();
    assert_eq!(fs::read_to_string(&id).unwrap().trim(), first.app_id);
    for (name, data) in tree(&i.path("out")) {
        assert!(!contains(&data, secret.as_bytes()), "{name} contains the key");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(&key).unwrap().permissions().mode() & 0o777, 0o600);
    }

    // An update: same key, same id.
    let mut o = i.options();
    o.out = i.path("out2");
    let (second, new) = build(&o).unwrap();
    assert!(!new && second.app_id == first.app_id);
    assert_eq!(fs::read_to_string(&key).unwrap(), made);

    // The key is gone: no new one, because it would be another app without the saves.
    fs::remove_file(&key).unwrap();
    let e = refuse(&i, |o| o.out = i.path("out3")).to_string();
    assert!(e.contains("is missing") && e.contains(&first.app_id), "{e}");
    write(&key, key_file("com.studio.my-game", [9; 32]));
    let e = refuse(&i, |o| o.out = i.path("out3")).to_string();
    assert!(e.contains("not the key that") && !e.contains(&hex::encode([9; 32])), "{e}");
    write(&key, made);
    let mut o = i.options();
    o.out = i.path("out3");
    build(&o).unwrap();
}

#[test]
fn a_key_that_does_not_belong_to_the_game_is_refused_without_repeating_it() {
    let hex_key = hex::encode([42; 32]);
    for (text, why) in [
        (key_file("com.studio.other", [42; 32]), "belongs to \"com.studio.other\""),
        (hex_key.clone(), "not a key file"),
        (format!("ignis-game-key-2 com.studio.my-game {hex_key}"), "not a key file"),
        (key_file("com.studio.my-game", [42; 32]).replace("2a2a\n", "2a\n"), "not a key file"),
        (String::new(), "not a key file"),
    ] {
        let i = Input::new();
        write(&i.path("my-game.secret"), &text);
        let e = refuse(&i, |_| {}).to_string();
        assert!(e.contains(why) && !e.contains("2a2a"), "{e}");
    }
    let i = Input::new();
    for to in ["web/my-game.secret", "out/my-game.secret", "web/../out/x"] {
        assert!(refuse(&i, |o| o.key = i.path(to)).to_string().contains("must not be inside"), "{to}");
    }
}

#[test]
fn unsafe_manifest_values_are_refused() {
    // One per kind; the complete list is in record/tests/refusals.rs.
    for (field, value) in [
        ("id", json!("../evil")),
        ("name", json!("x\"\n\"SetLive\" \"default")),
        ("servers", json!(["*"])),
        ("start", json!("../index.html")),
        ("runtime", json!("../../159")),
        ("guard", json!("none")),
        ("extra", json!(1)),
    ] {
        let i = Input::new();
        let mut m = manifest();
        m[field] = value;
        i.set_manifest(&m);
        let e = refuse(&i, |_| {});
        assert!(matches!(e, Error::Record(ignis_record::Error::Manifest { .. })), "{field}: {e}");
    }
}

#[test]
fn a_missing_or_wrong_runtime_is_refused() {
    let check = |change: &dyn Fn(&Input), text: &str| {
        let i = Input::new();
        change(&i);
        let e = refuse(&i, |_| {});
        assert!(matches!(e, Error::Runtime(_)) && e.to_string().contains(text), "{e}");
    };
    check(&|i| fs::remove_dir_all(i.path("runtimes")).unwrap(), "not found");
    let last = if cfg!(windows) { "windows" } else { "macos" };
    let text = format!("159.0.8154.113 for {last}: not found");
    check(&|i| fs::remove_dir_all(i.runtime(last)).unwrap(), &text);
    check(&|i| fs::remove_dir_all(i.runtime("windows/files")).unwrap(), "files folder is missing");
    check(&|i| fs::remove_file(i.runtime("windows/files/runtime.exe")).unwrap(), "is missing");
    let info = |i: &Input, field: &str, value: Value| {
        let p = i.runtime("windows/runtime.json");
        let mut v: Value = serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
        v[field] = value;
        write(&p, v.to_string());
    };
    check(&|i| info(i, "version", json!("158.0.0.1")), "the folder holds 158.0.0.1");
    check(&|i| info(i, "platform", json!("macos")), "the folder holds");
    check(&|i| info(i, "program", json!("../../../web/index.html")), "is missing");
    check(&|i| info(i, "released", json!("2026-02-29")), "must be a date");
    check(&|i| info(i, "unknown", json!(1)), "unknown field");
}

#[cfg(unix)]
#[test]
fn paths_that_escape_are_refused() {
    use std::os::unix::fs::symlink;
    let check = |change: &dyn Fn(&Input), text: &str| {
        let i = Input::new();
        write(&i.path("private/outside.txt"), "not part of the game");
        change(&i);
        let e = refuse(&i, |_| {}).to_string();
        assert!(e.contains(text), "{e}");
    };
    check(&|i| symlink(i.path("private/outside.txt"), i.path("web/link.txt")).unwrap(), "is a link");
    check(&|i| symlink(i.path("private"), i.path("web/dir")).unwrap(), "is a link");
    check(&|i| symlink("index.html", i.path("web/inside.html")).unwrap(), "is a link");
    check(&|i| i.web("nul.js", ""), "not a safe name");
    check(&|i| i.web("a\\..\\..\\b.js", ""), "not a safe name");
    check(&|i| i.web("a:stream", ""), "not a safe name");
    check(&|i| symlink("/etc", i.runtime("macos/files/etc")).unwrap(), "leaves the folder");
    check(&|i| symlink("../../../../web", i.runtime("macos/files/up")).unwrap(), "leaves the folder");
    check(&|i| symlink("runtime.exe", i.runtime("windows/files/x.exe")).unwrap(), "is a link");
    check(
        &|i| {
            fs::rename(i.path("icon.png"), i.path("private/icon.png")).unwrap();
            symlink(i.path("private/icon.png"), i.path("icon.png")).unwrap();
        },
        "not a plain file",
    );
    check(
        &|i| {
            fs::rename(i.path("web"), i.path("real")).unwrap();
            symlink(i.path("real"), i.path("web")).unwrap();
        },
        "is not a folder",
    );
}

#[test]
fn output_in_the_wrong_place_is_refused() {
    let i = Input::new();
    assert!(refuse(&i, |o| o.out = i.path("web")).to_string().contains("exists already"));
    assert!(refuse(&i, |o| o.out = i.path("web/out")).to_string().contains("inside the web build"));
}

#[cfg(windows)]
#[test]
fn a_mac_game_is_refused_on_windows() {
    let e = refuse(&Input::new(), |o| o.targets.push(Platform::Macos));
    assert!(e.to_string().contains("must be built on a Mac"), "{e}");
}

#[test]
fn a_build_that_fails_halfway_leaves_nothing() {
    let i = Input::new();
    refuse(&i, |o| o.launchers = [(o.targets[0], i.path("no-such-launcher"))].into());
}

#[test]
fn every_kind_of_secret_is_refused_without_repeating_it() {
    // Put together here so that this file does not trip other people's scanners.
    let x = |n| "aB3dE6gH9k".repeat(n);
    // A header alone is no key (secrets.rs, its tests have every spelling of one).
    let block = |kind: &str| format!("-----{0} {kind}KEY-----\n{1}\n-----{2} {kind}KEY-----", "BEGIN", x(7), "END");
    let samples = [
        ("js/a.js", format!("k='{}'", block("RSA PRIVATE ").replace('\n', "\\n"))),
        ("js/a.js", block("PRIVATE ")),
        ("js/a.js", format!("id:'AKI{}'", "AABCDEFGHIJKLMNOP")),
        ("js/a.js", format!("'gh{}_{}'", "p", x(4))),
        ("js/a.js", format!("glp{}-{}", "at", x(2))),
        ("js/a.js", format!("xox{}-{}", "b", x(3))),
        ("js/a.js", format!("sk_{}_{}", "live", x(3))),
        ("js/a.js", format!("sk-{}-{}", "ant", x(3))),
        ("js/a.js", format!("npm_{}abcdef", x(3))),
        ("config.json", r#"{"type" : "service_account"}"#.to_string()),
        ("js/a.js", format!("postgres://admin:{}@db.studio.com/x", x(1))),
        ("js/a.js", format!("steam_web_api_key = \"{}\"", "0123456789ABCDEF".repeat(2))),
        ("js/a.js", hex::encode([42; 32])),
        ("js/a.js", hex::encode_upper([42; 32])),
        (".env", "A=1".into()),
        ("js/.env.production", "A=1".into()),
        (".git/config", "x".into()),
        (".npmrc", "x".into()),
        ("cert/studio.pfx", "x".into()),
        ("publisher.secret", "x".into()),
    ];
    for (name, text) in &samples {
        let i = Input::new();
        i.web(name, text);
        let e = refuse(&i, |_| {});
        assert!(matches!(&e, Error::Secrets(f) if f.iter().all(|f| f.file == *name)), "{name} {text}: {e}");
        assert!(text.len() < 20 || !e.to_string().contains(text.as_str()), "the message shows the secret");
    }
    // Inside a binary file too.
    let i = Input::new();
    i.web("core.wasm", [&[0u8, 0xff, 0x80][..], samples[3].1.as_bytes(), &[0xff]].concat());
    assert!(matches!(refuse(&i, |_| {}), Error::Secrets(_)));
    // The signing key as raw bytes.
    let i = Input::new();
    i.web("core.wasm", [&[1u8; 9][..], &[42; 32], &[1]].concat());
    assert!(matches!(refuse(&i, |_| {}), Error::Secrets(_)));
}

#[test]
fn harmless_text_is_not_taken_for_a_secret() {
    let i = Input::new();
    i.web("js/a.js", "const password = prompt('password'); // -----BEGIN PUBLIC KEY-----\nlet sk_live = 1, AKIA = 'AKIA'; \
                      fetch('https://user.studio.com:8443/api@2'); steam.key('enter'); type='service_account'");
    i.web(".environment/x.js", "");
    build(&i.options()).unwrap();
}

#[test]
fn doubtful_finds_are_reported_and_a_refusal_can_be_lifted_by_hand() {
    let i = Input::new();
    i.web("js/a.js", format!("key: 'AIza{}'", "aB3dE6gH9k_-abc".repeat(3).split_at(35).0));
    i.web("js/a.js.map", "{}");
    i.web("data.bin.gz", [0x1f, 0x8b, 8]);
    i.web(".DS_Store", "x");
    i.web("docs/example.env", "");
    i.web("docs/.env", "EXAMPLE=1");
    let Error::Secrets(found) = refuse(&i, |_| {}) else { panic!() };
    assert_eq!(found.len(), 1);
    let mut o = i.options();
    o.allowed_findings = vec![found[0].fingerprint.clone()];
    let (r, _) = build(&o).unwrap();
    for text in [
        "Google API key",
        "source map",
        "not searched",
        "left out: .DS_Store",
        "allowed by hand",
        "not against reading",
    ] {
        assert!(r.warnings.iter().any(|w| w.contains(text)), "no warning about {text}: {:?}", r.warnings);
    }
    // Permission for one find does not cover another.
    i.web("docs/.env", "EXAMPLE=1");
    i.web("js/.env", "REAL=1");
    refuse(&i, |o| o.allowed_findings = vec![found[0].fingerprint.clone()]);
}

#[test]
fn code_without_trusted_types_is_reported() {
    let warned = |code: &str| {
        let i = Input::new();
        i.web("js/main.js", code);
        build(&i.options()).unwrap().0.warnings.iter().any(|w| w.contains("js/main.js starts workers"))
    };
    assert!(warned("new Worker('/w.js')") && warned("p.innerHTML = '<b>'"));
    assert!(!warned("fetch('/x')"));
    assert!(!warned("trustedTypes.createPolicy('default', {}); new Worker('/w.js')"));
}

/// Chromium's early log, when somebody has started the runtime where it lies. The launcher deletes such a file, so it must
/// not be on the list of the game.
#[test]
fn the_log_of_the_runtime_is_no_part_of_a_game() {
    let i = Input::new();
    write(&i.runtime("windows/files/debug.log"), "ERROR");
    build(&i.options()).unwrap();
    let out = i.path("out/windows");
    assert!(out.join("runtime/runtime.exe").exists() && !out.join("runtime/debug.log").exists());
    let list = FileList::scan(&out.join("runtime")).unwrap();
    assert!(!list.files.is_empty() && list.files.iter().all(|f| f.path != "debug.log"));
}

#[test]
fn a_runtime_with_known_holes_is_refused_unless_told_so() {
    let list = |fixed: &[&str]| {
        let v =
            json!({"format": 1, "published": "2026-12-20", "critical": [{"id": "CVE-1", "fixed_in": fixed}]});
        Advisories::parse(v.to_string().as_bytes()).unwrap()
    };
    let i = Input::new();
    let e = refuse(&i, |o| o.advisories = Some(list(&["159.0.8154.114"])));
    assert!(matches!(e, Error::Vulnerable { .. }) && e.to_string().contains("CVE-1"));
    let mut o = i.options();
    o.advisories = Some(list(&["159.0.8154.114"]));
    o.accept_vulnerable = Some("internal test".into());
    assert!(build(&o).unwrap().0.warnings.iter().any(|w| w.contains("CVE-1") && w.contains("internal test")));

    for (fixed, open) in [
        (&["159.0.8154.113"][..], false),
        (&["158.0.8100.9"], false),
        (&["159.0.8154.113", "160.0.8200.5"], false),
        (&["158.0.8100.9", "160.0.8200.5"], true),
        (&["160.0.8200.5"], true),
    ] {
        assert_eq!(!list(fixed).holes(RUNTIME).is_empty(), open, "{fixed:?}");
    }
    assert!(
        Advisories::parse(br#"{"format":1,"published":"2026-12-20","critical":[{"id":"x","fixed_in":[]}]}"#)
            .is_err()
    );
}

#[test]
fn other_wrong_inputs_are_refused() {
    let i = Input::new();
    fs::remove_file(i.path("web/index.html")).unwrap();
    assert!(refuse(&i, |_| {}).to_string().contains("start page"));

    let i = Input::new();
    for data in [png(300), b"GIF89a".to_vec(), png(512)[..900].to_vec()] {
        write(&i.path("icon.png"), data);
        assert!(matches!(refuse(&i, |_| {}), Error::Icon(_)));
    }

    let i = Input::new();
    let mut m = manifest();
    let (set, missing) = if cfg!(windows) { ("macos", "windows") } else { ("windows", "macos") };
    m["steam"]["depots"] = json!({ set: 481 });
    i.set_manifest(&m);
    assert!(refuse(&i, |_| {}).to_string().contains(&format!("depots.{missing}")));
    m.as_object_mut().unwrap().remove("steam");
    i.set_manifest(&m);
    assert!(refuse(&i, |_| {}).to_string().contains("--channel steam needs"));
    let mut o = i.options();
    o.channel = Channel::Direct;
    build(&o).unwrap();
    assert!(!i.path("out/steam").exists());
}

#[test]
fn a_ready_build_says_so_only_with_launcher_and_real_runtime() {
    let i = Input::new();
    for p in ["windows", "macos"] {
        let f = i.runtime(p).join("runtime.json");
        write(&f, fs::read_to_string(&f).unwrap().replace("true", "false"));
    }
    write(&i.path("launcher"), "compiled");
    let mut o = i.options();
    if cfg!(not(windows)) {
        o.launchers = [(Platform::Windows, i.path("launcher"))].into();
    }
    assert!(!build(&o).unwrap().0.ready_to_upload);
    o.out = i.path("out2");
    o.launchers = o.targets.iter().map(|p| (*p, i.path("launcher"))).collect();
    assert!(build(&o).unwrap().0.ready_to_upload);
    assert!(i.path("out2/windows/my-game.exe").is_file());

    // One version number is one package, from the first build that was ready.
    let mut n = 2;
    let mut warned = || {
        n += 1;
        o.out = i.path(&format!("out{n}"));
        let (r, _) = build(&o).unwrap();
        assert!(r.ready_to_upload);
        r.warnings.iter().any(|w| w.contains("raise \"version\""))
    };
    assert!(!warned());
    i.web("js/main.js", "export const token = 2;");
    assert!(warned() && warned());
    let mut m = manifest();
    m["version"] = json!(8);
    i.set_manifest(&m);
    assert!(!warned());
}
