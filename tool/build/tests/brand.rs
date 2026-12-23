//! The game's name and icon in the finished game's copy of the runtime, and what else naming changes there.

mod common;

use common::{Input, key_file, manifest, write};
use ed25519_dalek::VerifyingKey;
use ignis_build::brand::only_named;
use ignis_build::build::{Options, build};
use ignis_record::files::FileList;
use ignis_record::record::{Platform, Record};
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Quotation marks of every allowed kind, an ampersand, a per cent sign and Korean.
const ODD: &str = "“Cats” 'and' Dogs & 100% 고양이";

fn sixty() -> String {
    "가나다라마바사아자차".repeat(6)
}

/// Builds the game with this id and name into `out`.
fn game(i: &Input, out: &str, id: &str, name: &str, key: u8, target: Platform) -> Options {
    let mut m = manifest();
    m["id"] = json!(id);
    m["name"] = json!(name);
    i.set_manifest(&m);
    let secret = i.path(&format!("{out}.secret"));
    write(&secret, key_file(id, [key; 32]));
    // The tool notes beside the game which key is this game's; here the next build is another game.
    let _ = fs::remove_file(i.path("ignis.app-id"));
    let o = Options { out: i.path(out), key: secret, targets: vec![target], ..i.options() };
    build(&o).unwrap_or_else(|e| panic!("{e}"));
    o
}

/// What the launcher does before it starts anything: the runtime's files are the ones the record lists.
fn the_launcher_accepts(out: &Path, record: &str, runtime: &str) {
    let report: serde_json::Value = serde_json::from_slice(&fs::read(out.join("build-report.json")).unwrap()).unwrap();
    let publisher: [u8; 32] = hex::decode(report["publisher"].as_str().unwrap()).unwrap().try_into().unwrap();
    let record = Record::open(&fs::read(out.join(record)).unwrap(), &VerifyingKey::from_bytes(&publisher).unwrap());
    record.unwrap().runtime.verify(&out.join(runtime)).unwrap();
}

#[cfg(not(windows))]
mod mac {
    use super::*;

    const SLOT: &str = "macos/files/Runtime.app/Contents/Info.plist";

    fn text(plist: &Path, key: &str) -> Option<String> {
        let v = plist::Value::from_file(plist).unwrap();
        v.as_dictionary().unwrap().get(key).and_then(|v| v.as_string()).map(str::to_string)
    }

    fn contents(o: &Options, program: &str) -> std::path::PathBuf {
        o.out.join(format!("macos/{program}.app/Contents"))
    }

    fn check(o: &Options, program: &str, name: &str) {
        let inner = contents(o, program).join("Frameworks/Runtime.app/Contents");
        assert_eq!(text(&inner.join("Info.plist"), "CFBundleName").as_deref(), Some(name));
        assert_eq!(text(&inner.join("Info.plist"), "CFBundleDisplayName").as_deref(), Some(name));
        assert_eq!(text(&inner.join("Info.plist"), "CFBundleIdentifier").as_deref(), Some("org.example.runtime"));
        assert_eq!(text(&inner.join("Info.plist"), "CFBundleIconName"), None);
        let icon = text(&inner.join("Info.plist"), "CFBundleIconFile").unwrap();
        let games = fs::read(contents(o, program).join("Resources/icon.icns")).unwrap();
        assert_eq!(fs::read(inner.join("Resources").join(icon)).unwrap(), games);
        let out = o.out.join("macos");
        let top = format!("{program}.app/Contents");
        let report = o.out.join("build-report.json");
        fs::copy(&report, out.join("build-report.json")).unwrap();
        the_launcher_accepts(&out, &format!("{top}/Resources/game/app.ignis"), &format!("{top}/Frameworks"));
        fs::remove_file(out.join("build-report.json")).unwrap();
    }

    const INNER: &str = "macos/files/Runtime.app/Contents";

    /// The runtime's Info.plist with more keys, as the property list's own XML.
    fn add_keys(i: &Input, keys: &str) {
        let file = i.runtime(SLOT);
        let was = fs::read_to_string(&file).unwrap();
        write(&file, was.replace("</dict></plist>", &format!("{keys}</dict></plist>")));
    }

    #[test]
    fn a_finished_game_is_not_offered_as_a_web_browser() {
        const CLAIMS: &str = "<key>CFBundleURLTypes</key><array><dict><key>CFBundleURLSchemes</key>\
            <array><string>http</string><string>https</string><string>file</string></array></dict></array>\
            <key>CFBundleDocumentTypes</key><array><dict><key>LSItemContentTypes</key>\
            <array><string>public.html</string></array></dict></array>";
        const WEB: &str = "<string>NSUserActivityTypeBrowsingWeb</string>";
        for (kinds, left) in [(WEB.to_string(), None), (format!("{WEB}<string>org.example.other</string>"), Some(1))] {
            let i = Input::new();
            add_keys(&i, &format!("{CLAIMS}<key>NSUserActivityTypes</key><array>{kinds}</array>"));
            let o = game(&i, "out", "com.studio.first", "First", 1, Platform::Macos);
            let inner = contents(&o, "first").join("Frameworks/Runtime.app/Contents/Info.plist");
            let v = plist::Value::from_file(&inner).unwrap();
            let dict = v.as_dictionary().unwrap();
            assert!(!dict.contains_key("CFBundleURLTypes"), "it still claims addresses");
            assert!(!dict.contains_key("CFBundleDocumentTypes"), "it still claims files");
            let kept = dict.get("NSUserActivityTypes").and_then(|v| v.as_array());
            assert_eq!(kept.map(Vec::len), left, "{kept:?}");
            assert_eq!(kept.and_then(|k| k[0].as_string()), left.map(|_| "org.example.other"));
        }
    }

    #[test]
    fn the_camera_and_microphone_questions_name_the_game_in_every_language() {
        const ENGLISH: &str = "\"Runtime Shortcut\" = \"Runtime Shortcut\";\n\
            NSCameraUsageDescription = \"Once Runtime has access, websites will be able to ask you for access.\";\n\
            NSLocationUsageDescription = \"Once Runtime has access, websites will be able to ask you for access.\";\n\
            NSMicrophoneUsageDescription = \"Once Runtime has access, websites will be able to ask you for access.\";\n";
        const KOREAN: &str = "\"NSCameraUsageDescription\" = \"Runtime에 액세스 = 권한을 부여하면\";\n\
            NSHumanReadableCopyright = \"Copyright Runtime\";\n\
            \"NSMicrophoneUsageDescription\" = \"Runtime에 액세스 권한을 부여하면\";";
        let i = Input::new();
        let slot = |l: &str| i.runtime(&format!("{INNER}/Resources/{l}.lproj/InfoPlist.strings"));
        write(&slot("en"), ENGLISH);
        write(&slot("ko"), KOREAN);
        let o = game(&i, "out", "com.studio.first", ODD, 1, Platform::Macos);
        let made = |l: &str| {
            let at = format!("Frameworks/Runtime.app/Contents/Resources/{l}.lproj/InfoPlist.strings");
            fs::read_to_string(contents(&o, "first").join(at)).unwrap()
        };
        let asks = |line: &str| line.contains("NSCameraUsage") || line.contains("NSMicrophoneUsage");
        for (l, was) in [("en", ENGLISH), ("ko", KOREAN)] {
            let want: String = was
                .split_inclusive('\n')
                .map(|line| if asks(line) { line.replace("Runtime", ODD) } else { line.to_string() })
                .collect();
            assert_eq!(made(l), want, "{l}");
            assert_eq!(fs::read_to_string(slot(l)).unwrap(), was, "the runtime slot was written to");
        }
        the_name_is_listed(&o, "first");
    }

    fn the_name_is_listed(o: &Options, program: &str) {
        let out = o.out.join("macos");
        fs::copy(o.out.join("build-report.json"), out.join("build-report.json")).unwrap();
        let top = format!("{program}.app/Contents");
        the_launcher_accepts(&out, &format!("{top}/Resources/game/app.ignis"), &format!("{top}/Frameworks"));
        fs::remove_file(out.join("build-report.json")).unwrap();
    }

    #[test]
    fn two_games_from_one_runtime_each_carry_their_own_name() {
        let i = Input::new();
        let slot = fs::read(i.runtime(SLOT)).unwrap();
        let long = sixty();
        assert_eq!(long.chars().count(), 60);
        let a = game(&i, "out-a", "com.studio.first", ODD, 1, Platform::Macos);
        let b = game(&i, "out-b", "com.studio.second", &long, 2, Platform::Macos);
        check(&a, "first", ODD);
        check(&b, "second", &long);
        assert_eq!(fs::read(i.runtime(SLOT)).unwrap(), slot, "the runtime slot was written to");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn an_app_with_a_signature_is_signed_again() {
        let i = Input::new();
        let codesign = |args: &[&str], app: &Path| {
            std::process::Command::new("/usr/bin/codesign").args(args).arg(app).status().unwrap().success()
        };
        assert!(codesign(&["--force", "--sign", "-"], &i.runtime("macos/files/Runtime.app")));
        assert!(i.runtime("macos/files/Runtime.app/Contents/_CodeSignature/CodeResources").is_file());
        let o = game(&i, "out", "com.studio.signed", ODD, 3, Platform::Macos);
        check(&o, "signed", ODD);
        let inner = contents(&o, "signed").join("Frameworks/Runtime.app");
        assert!(codesign(&["--verify", "--strict"], &inner), "the signature does not hold");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn an_app_that_was_changed_after_signing_is_not_signed_again() {
        let i = Input::new();
        let extra = i.runtime(&format!("{INNER}/Resources/data.txt"));
        write(&extra, "as signed");
        let signed = std::process::Command::new("/usr/bin/codesign")
            .args(["--force", "--sign", "-"])
            .arg(i.runtime("macos/files/Runtime.app"))
            .status();
        assert!(signed.unwrap().success());
        write(&extra, "changed since");
        let o = Options { targets: vec![Platform::Macos], ..i.options() };
        let e = build(&o).expect_err("a changed app was signed again").to_string();
        assert!(e.contains("signature does not hold"), "{e}");
        assert!(!o.out.exists());
    }
}

/// Needs a real Windows program with a version resource, for example the runtime's own:
/// `IGNIS_TEST_PE=/path/to/ignis.exe cargo test --test brand`.
#[test]
fn a_windows_program_takes_the_name() {
    let Some(pe) = std::env::var_os("IGNIS_TEST_PE") else {
        eprintln!("skipped: IGNIS_TEST_PE is not set");
        return;
    };
    let original = fs::read(pe).unwrap();
    let i = Input::new();
    fs::write(i.runtime("windows/files/runtime.exe"), &original).unwrap();
    let long = sixty();
    let a = game(&i, "out-a", "com.studio.first", ODD, 1, Platform::Windows);
    let b = game(&i, "out-b", "com.studio.second", &long, 2, Platform::Windows);
    assert_eq!(fs::read(i.runtime("windows/files/runtime.exe")).unwrap(), original, "the runtime slot was written to");
    for (o, name) in [(&a, ODD), (&b, long.as_str())] {
        let out = o.out.join("windows");
        fs::copy(o.out.join("build-report.json"), out.join("build-report.json")).unwrap();
        the_launcher_accepts(&out, "game/app.ignis", "runtime");
        let new = fs::read(out.join("runtime/runtime.exe")).unwrap();
        compare(&original, &new, name, &fs::read(o.out.join("launcher-src/icon.ico")).unwrap());
    }
}

/// A signature would no longer hold after the change, so a signed program is left as it is. The signature here is
/// only its entry in the header (PE32+: directory 4 of the optional header).
#[test]
fn a_signed_windows_program_is_left_alone() {
    let Some(pe) = std::env::var_os("IGNIS_TEST_PE") else {
        eprintln!("skipped: IGNIS_TEST_PE is not set");
        return;
    };
    let mut data = fs::read(pe).unwrap();
    let header = u32::from_le_bytes(data[0x3c..0x40].try_into().unwrap()) as usize;
    let entry = header + 24 + 112 + 4 * 8;
    data[entry..entry + 8].copy_from_slice(&[0, 1, 0, 0, 8, 0, 0, 0]);
    let i = Input::new();
    let program = i.path("signed.exe");
    fs::write(&program, &data).unwrap();
    let ico = ignis_build::icon::convert(&common::png(256)).unwrap().ico;
    let named = ignis_build::brand::windows(&program, "Name", &ico).unwrap();
    assert!(matches!(&named, ignis_build::brand::Named::Kept(why) if why.contains("signed")), "{named:?}");
    assert_eq!(fs::read(&program).unwrap(), data);
}

/// Every resource of `old` is in `new` as it was, except two lines of the version strings, the first icon group's
/// content, and the one image added for it.
fn compare(old: &[u8], new: &[u8], name: &str, ico: &[u8]) {
    let parse = |d: &[u8]| editpe::Image::parse(d.to_vec()).unwrap().resource_directory().unwrap().clone();
    let (old, new) = (parse(old), parse(new));
    let was = old.get_version_info().unwrap().unwrap();
    let is = new.get_version_info().unwrap().unwrap();
    assert_eq!(was.info, is.info);
    assert_eq!(was.strings.len(), is.strings.len());
    for (w, s) in was.strings.iter().zip(&is.strings) {
        for key in ["FileDescription", "ProductName"] {
            assert_eq!(s.strings.get(key).map(|v| v.trim_end_matches('\0')), Some(name), "{key}");
        }
        for (key, value) in &w.strings {
            if !["FileDescription", "ProductName"].contains(&key.trim_end_matches('\0')) {
                assert_eq!(s.strings.get(key), Some(value), "{key}");
            }
        }
        assert_eq!(w.strings.len(), s.strings.len());
    }
    // The program's icon is its first group: that one now shows the game's image, under its old name and place.
    let groups = |r: &editpe::ResourceDirectory| match r.root().get(&editpe::ResourceEntryName::ID(14)) {
        Some(editpe::ResourceEntry::Table(t)) => t.entries().into_iter().cloned().collect::<Vec<_>>(),
        _ => panic!("no icon groups"),
    };
    assert_eq!(groups(&old), groups(&new), "a group was added, renamed or moved");
    let first = named(&groups(&old)[0]);
    let (old, new) = (all(old.root()), all(new.root()));
    let group = new.iter().find(|(k, _)| k.starts_with(&format!("ID(14)/{first}/"))).unwrap().1;
    assert_eq!(&group[..18], &[&[0, 0, 1, 0, 1, 0], &ico[6..18]].concat()[..]);
    let id = u16::from_le_bytes([group[18], group[19]]);
    assert_eq!(new.get(&format!("ID(3)/ID({id})/ID(1033)")).map(Vec::as_slice), Some(&ico[22..]));
    for (path, data) in &old {
        if !path.starts_with("ID(16)/") && !path.starts_with(&format!("ID(14)/{first}/")) {
            assert_eq!(new.get(path), Some(data), "{path}");
        }
    }
    let added: Vec<&String> = new.keys().filter(|k| !old.contains_key(*k)).collect();
    assert_eq!(added, [&format!("ID(3)/ID({id})/ID(1033)")]);
}

fn named(name: &editpe::ResourceEntryName) -> String {
    match name {
        editpe::ResourceEntryName::ID(id) => format!("ID({id})"),
        editpe::ResourceEntryName::Name(n) => format!("Name({})", String::from_utf8_lossy(n).replace('\0', "")),
    }
}

/// Every piece of data with its path of names.
fn all(table: &editpe::ResourceTable) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    for name in table.entries() {
        let at = named(name);
        match table.get(name).unwrap() {
            editpe::ResourceEntry::Table(t) => out.extend(all(t).into_iter().map(|(k, v)| (format!("{at}/{k}"), v))),
            editpe::ResourceEntry::Data(d) => {
                out.insert(at, d.data().to_vec());
            }
        }
    }
    out
}

/// The list of the named copy is signed for the game: nothing but what naming writes may differ from the runtime's.
#[test]
fn only_what_naming_writes_may_differ_from_the_runtime() {
    let dir = tempfile::tempdir().unwrap();
    let may = ["app/program", "app/Info.plist", "app/_CodeSignature/"].map(String::from).to_vec();
    let made = |change: &dyn Fn(&Path)| {
        let d = dir.path().join("copy");
        let _ = fs::remove_dir_all(&d);
        for f in ["app/program", "app/Info.plist", "app/engine", "app/en.pak"] {
            write(&d.join(f), "as it was");
        }
        change(&d);
        FileList::scan(&d).unwrap()
    };
    let before = made(&|_| {});
    let named = made(&|d| {
        for f in ["app/program", "app/Info.plist", "app/_CodeSignature/CodeResources"] {
            write(&d.join(f), "named");
        }
    });
    only_named(&may, &before, &named).unwrap();
    let cases: [(&str, &dyn Fn(&Path)); 3] = [
        ("app/engine", &|d| write(&d.join("app/engine"), "other")),
        ("app/added", &|d| write(&d.join("app/added"), "new")),
        ("app/en.pak", &|d| fs::remove_file(d.join("app/en.pak")).unwrap()),
    ];
    for (file, change) in cases {
        let e = only_named(&may, &before, &made(change)).expect_err(file).to_string();
        assert!(e.contains(file), "{e}");
    }
    #[cfg(unix)]
    {
        let linked = made(&|d| std::os::unix::fs::symlink("engine", d.join("app/link")).unwrap());
        only_named(&may, &before, &linked).expect_err("a new link");
    }
}

#[test]
fn a_name_that_cannot_be_carried_is_refused_and_says_why() {
    for (name, why) in [("Say \"cheese\"", "must not contain \""), ("Half 1/2", "no /"), (&*"a".repeat(61), "1 to 60")] {
        let i = Input::new();
        let mut m = manifest();
        m["name"] = json!(name);
        i.set_manifest(&m);
        let e = build(&i.options()).unwrap_err().to_string();
        assert!(e.contains("name") && e.contains(why), "{name}: {e}");
        assert!(!i.path("out").exists());
    }
}
