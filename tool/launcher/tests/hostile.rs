//! What reaches the runtime, and what does not. `prepare` is the whole decision; the test in
//! `build/tests/end_to_end.rs` then runs the compiled launcher.

use ed25519_dalek::SigningKey;
use ignis_launcher::{Identity, Inherited, Layout, Plan, prepare};
use ignis_pack::manifest::Hash;
use ignis_record::bundle::{Seal, app_id};
use ignis_record::files::FileList;
use ignis_record::game::{Game, WindowMode};
use ignis_record::record::{Channel, Platform, Record};
use serde_json::json;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

struct Build {
    dir: TempDir,
    key: SigningKey,
    at: Layout,
}

const GAME: &str = "com.studio.game";

/// Not a real bundle: the launcher looks only at the size and the first bytes.
fn package(dir: &Path, version: u8) -> Seal {
    let data = [[version; 300], [b'x'; 300]].concat();
    fs::write(dir.join("game/game.swbn"), &data).unwrap();
    Seal { size: 600, block_size: 300, block_sha256: Hash(ignis_pack::sha256(&data[..300])) }
}

fn build(change: impl FnOnce(&mut Record)) -> Build {
    let dir = TempDir::new().unwrap();
    let key = SigningKey::from_bytes(&[7; 32]);
    let at = Layout { game: dir.path().join("game"), runtime: dir.path().join("runtime") };
    fs::create_dir(&at.game).unwrap();
    fs::create_dir(&at.runtime).unwrap();
    fs::write(at.runtime.join("browser"), b"program").unwrap();
    fs::write(at.runtime.join("lib.dat"), b"library").unwrap();
    let game = json!({
        "format": 1, "id": GAME, "name": "Game", "version": 1, "display_version": "1", "icon": "i.png",
        "runtime": "159.0.8154.113", "servers": [], "guard": "signed",
        "steam": {"app_id": 480, "depots": {"windows": 481}}
    });
    let mut r = Record {
        format: 2,
        platform: Platform::Windows,
        channel: Channel::Steam,
        game: Game::parse(game.to_string().as_bytes()).unwrap(),
        package: package(dir.path(), 1),
        program: "browser".into(),
        runtime: FileList::scan(&at.runtime).unwrap(),
    };
    change(&mut r);
    fs::write(at.game.join("app.ignis"), r.seal(&key).unwrap()).unwrap();
    Build { dir, key, at }
}

impl Build {
    fn identity(&self) -> Identity {
        Identity { id: GAME.into(), publisher: hex::encode(self.key.verifying_key().as_bytes()) }
    }
    fn start(&self, args: &[&str], env: &[(&str, &str)]) -> Result<Plan, String> {
        self.start_as(&self.identity(), args, env)
    }
    fn start_as(&self, me: &Identity, args: &[&str], env: &[(&str, &str)]) -> Result<Plan, String> {
        let system = vec![("PATH".into(), "/bin".into())];
        let inherited = Inherited {
            args: args.iter().map(OsString::from).collect(),
            env: env.iter().map(|(k, v)| (k.into(), v.into())).collect(),
        };
        prepare(me, Platform::Windows, &self.at, &system, &inherited).map_err(|e| e.0)
    }
}

#[test]
fn a_good_build_starts_with_exactly_these_switches() {
    let b = build(|_| {});
    let p = b.start(&[], &[]).unwrap();
    let want = [
        format!("--ignis-app={}", b.at.game.join("game.swbn").display()),
        format!("--ignis-app-id={}", app_id(b.key.verifying_key().as_bytes())),
        "--window-size=1280,720".into(),
    ];
    assert_eq!(p.args, want.map(OsString::from));
    assert_eq!(p.env, [("PATH".into(), OsString::from("/bin"))]);
    assert_eq!((p.program, p.cwd), (b.at.runtime.join("browser"), b.at.runtime.clone()));
    assert_eq!((p.dropped_args, p.dropped_env), (0, 0));
    let full = build(|r| r.game.window.mode = WindowMode::Fullscreen).start(&[], &[]).unwrap();
    assert_eq!(full.args[2..], ["--start-fullscreen"]);
}

/// The runtime ends with code 171 if a switch or a value is not on its list.
#[test]
fn every_switch_is_on_the_list_of_the_runtime() {
    let list = include_str!("../app-switches.json");
    let list: serde_json::Value = serde_json::from_str(list).unwrap();
    let rules = list["app"].as_array().unwrap();
    let allowed = |arg: &OsString| {
        let arg = arg.to_str().unwrap().strip_prefix("--").unwrap();
        let (name, value) = arg.split_once('=').unwrap_or((arg, ""));
        let digits = |v: &str, max| (1..=max).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_digit());
        rules.iter().any(|r| {
            r["name"] == name
                && match r["value"].as_str().unwrap() {
                    "path" => Path::new(value).is_absolute() && !value.contains('"'),
                    "bundle-id" => value.len() == 56 && value.ends_with("aaic"),
                    "size" => value.split_once(',').is_some_and(|(w, h)| digits(w, 5) && digits(h, 5)),
                    "none" => !arg.contains('='),
                    other => panic!("unknown kind {other}"),
                }
        })
    };
    for change in [|_: &mut Record| {}, |r: &mut Record| r.game.window.mode = WindowMode::Fullscreen] {
        let args = build(change).start(&[], &[]).unwrap().args;
        assert!(args.len() == 3 && args.iter().all(allowed), "{args:?}");
        for required in rules.iter().filter(|r| r["required"] == true) {
            let name = format!("--{}=", required["name"].as_str().unwrap());
            assert!(args.iter().any(|a| a.to_str().unwrap().starts_with(&name)), "{name} is missing");
        }
    }
    assert!(!allowed(&"--user-data-dir=/tmp".into()) && !allowed(&"--ignis-app=game.swbn".into()));
}

#[test]
fn no_inherited_switch_gets_through() {
    let b = build(|_| {});
    let hostile = [
        "--remote-debugging-port=9222",
        "--remote-debugging-pipe",
        "--remote-allow-origins=*",
        "--no-sandbox",
        "--disable-gpu-sandbox",
        "--single-process",
        "--in-process-gpu",
        "--disable-web-security",
        "--load-extension=/tmp/x",
        "--disable-extensions-except=/tmp/x",
        "--user-data-dir=/tmp/x",
        "--ignis-app=/tmp/x.swbn",
        "--ignis-app-id=aerugqztij5biqquuk3mfwpsaibuegaqcitgfchwuosuofdjabzqaaic",
        "--ignis-install-game=/tmp/x.swbn",
        "--ignis-game-origins=https://evil.com",
        "--gpu-launcher=/tmp/x",
        "--renderer-cmd-prefix=/tmp/x",
        "--utility-cmd-prefix=/tmp/x",
        "--js-flags=--x",
        "--ssl-key-log-file=/tmp/x",
        "--proxy-server=evil.com",
        "--host-resolver-rules=MAP * evil.com",
        "--ignore-certificate-errors",
        "--enable-features=X",
        "--app=https://evil.com",
        "https://evil.com",
        "file:///etc/passwd",
        "-remote-debugging-port=9222",
        "/remote-debugging-port=9222",
        "--REMOTE-DEBUGGING-PORT=9222",
        "--",
        "",
        "-psn_0_12345",
        "+connect",
        "109775241021923456",
        "evil --no-sandbox",
        "한글",
        "\u{202e}",
    ];
    let clean = b.start(&[], &[]).unwrap().args;
    let p = b.start(&hostile, &[]).unwrap();
    assert_eq!(p.args, clean);
    assert_eq!(p.dropped_args, hostile.len());
}

#[test]
fn no_inherited_variable_gets_through_unless_listed() {
    let b = build(|_| {});
    let hostile = [
        ("SSLKEYLOGFILE", "/tmp/keys"),
        ("CHROME_LOG_FILE", "/tmp/x"),
        ("CHROME_HEADLESS", "1"),
        ("CHROME_USER_DATA_DIR", "/tmp/x"),
        ("CHROME_DEVEL_SANDBOX", ""),
        ("GOOGLE_API_KEY", "x"),
        ("DYLD_INSERT_LIBRARIES", "/tmp/x.dylib"),
        ("DYLD_LIBRARY_PATH", "/tmp"),
        ("LD_PRELOAD", "/tmp/x.so"),
        ("HTTPS_PROXY", "http://evil.com"),
        ("ALL_PROXY", "http://evil.com"),
        ("NODE_OPTIONS", "--inspect"),
        ("ELECTRON_RUN_AS_NODE", "1"),
        ("VK_ADD_LAYER_PATH", "/tmp"),
        ("VK_ICD_FILENAMES", "/tmp/x"),
        ("DAWN_DEBUG_BREAK_ON_ERROR", "1"),
        ("MTL_CAPTURE_ENABLED", "1"),
        ("ANGLE_DEFAULT_PLATFORM", "null"),
        ("PATH", "/tmp"),
        ("HOME", "/tmp"),
        ("USERPROFILE", "/tmp"),
        ("LOCALAPPDATA", "/tmp"),
        ("SystemRoot", "/tmp"),
        ("TMPDIR", "/tmp"),
        ("SteamPath", "/tmp"),
        ("COR_ENABLE_PROFILING", "1"),
        ("__COMPAT_LAYER", "x"),
        ("", "x"),
        // Listed names with values that do not fit.
        ("SteamAppId", "730"),
        ("SteamGameId", "480;x"),
        ("SteamEnv", "2"),
        ("LANG", "../../x"),
        ("LC_ALL", ""),
    ];
    let p = b.start(&[], &hostile).unwrap();
    assert_eq!(p.env, [("PATH".into(), OsString::from("/bin"))]);
    assert_eq!(p.dropped_env, hostile.len());

    let good =
        [("SteamAppId", "480"), ("SteamGameId", "480"), ("SteamClientLaunch", "1"), ("LANG", "ko_KR.UTF-8")];
    let p = b.start(&[], &good).unwrap();
    assert_eq!(p.env[1..], good.map(|(k, v)| (OsString::from(k), OsString::from(v))));
    let direct = build(|r| r.channel = Channel::Direct).start(&[], &good).unwrap();
    assert_eq!(direct.env.len(), 2, "Steam variables reached a build that is not for Steam");
}

#[test]
fn values_from_the_record_stay_inside_their_switch() {
    // The manifest checks forbid this already. It must hold for the path of the build as well.
    let dir = TempDir::new().unwrap();
    // Windows allows no quotation mark in a path.
    let odd = dir.path().join(if cfg!(windows) { "a --no-sandbox b" } else { "a --no-sandbox \"b" });
    let b = build(|_| {});
    fs::rename(b.dir.path(), &odd).unwrap();
    let at = Layout { game: odd.join("game"), runtime: odd.join("runtime") };
    let none = Inherited { args: vec![], env: vec![] };
    let p = prepare(&b.identity(), Platform::Windows, &at, &vec![], &none).unwrap();
    assert_eq!(p.args.len(), 3);
    assert_eq!(p.args.iter().filter(|a| a.to_str().unwrap().contains("--no-sandbox")).count(), 1);
}

#[test]
fn a_changed_build_does_not_start() {
    let check = |what: &str, change: &dyn Fn(&Build)| {
        let b = build(|_| {});
        change(&b);
        let e = b.start(&[], &[]).err().unwrap_or_else(|| panic!("{what} was accepted"));
        println!("{what}: {e}");
        e
    };
    let edit = |p: &Path, at: usize| {
        let mut b = fs::read(p).unwrap();
        b[at] ^= 1;
        fs::write(p, b).unwrap();
    };
    assert!(
        check("changed runtime file", &|b| edit(&b.at.runtime.join("browser"), 0)).contains("was changed")
    );
    assert!(
        check("missing runtime file", &|b| fs::remove_file(b.at.runtime.join("lib.dat")).unwrap())
            .contains("missing")
    );
    assert!(
        check("extra DLL", &|b| fs::write(b.at.runtime.join("dwmapi.dll"), b"x").unwrap())
            .contains("not on the list")
    );
    assert!(check("changed record", &|b| edit(&b.at.game.join("app.ignis"), 200)).contains("signature"));
    let package_file = |b: &Build| b.at.game.join("game.swbn");
    assert!(check("changed package signature", &|b| edit(&package_file(b), 200)).contains("was changed"));
    let cut = |b: &Build| fs::write(package_file(b), &fs::read(package_file(b)).unwrap()[..599]).unwrap();
    assert!(check("cut package", &cut).contains("was changed"));
    // Correct in itself, but not the package that belongs to this build.
    let older = |b: &Build| {
        package(b.dir.path(), 2);
    };
    assert!(check("older package", &older).contains("not the one"));
    check("missing record", &|b| fs::remove_file(b.at.game.join("app.ignis")).unwrap());
    check("missing package", &|b| fs::remove_file(b.at.game.join("game.swbn")).unwrap());
}

#[test]
fn a_build_of_someone_else_does_not_start() {
    let b = build(|_| {});
    let mut me = b.identity();
    me.publisher = hex::encode(SigningKey::from_bytes(&[8; 32]).verifying_key().as_bytes());
    assert!(b.start_as(&me, &[], &[]).unwrap_err().contains("signature"));
    // Same studio, other game: its data folder and Steam id must not be used.
    let mut me = b.identity();
    me.id = "com.studio.other".into();
    assert!(b.start_as(&me, &[], &[]).unwrap_err().contains("this launcher is for"));
    // The file as it is in the source tree, before `ignis build` fills it in.
    let blank: Identity = serde_json::from_str(include_str!("../identity.json")).unwrap();
    assert!(b.start_as(&blank, &[], &[]).unwrap_err().contains("without a publisher key"));
}

#[test]
fn a_build_for_the_other_system_does_not_start() {
    let b = build(|r| r.platform = Platform::Macos);
    assert!(b.start(&[], &[]).unwrap_err().contains("another system"));
}
