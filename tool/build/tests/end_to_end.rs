//! The whole way on this machine: `ignis build` writes the launcher source, Cargo compiles it, a second
//! `ignis build` puts it in, and the finished .app is started with a fake runtime that prints what it got.
#![cfg(target_os = "macos")]

mod common;
use common::{Input, manifest, write};
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

const IGNIS: &str = env!("CARGO_BIN_EXE_ignis");

fn ignis(i: &Input, extra: &[&str]) -> Output {
    write(&i.path("holes.json"), json!({"format": 1, "published": "2026-12-20", "critical": []}).to_string());
    let p = |n: &str| i.path(n).into_os_string();
    Command::new(IGNIS)
        .arg("build")
        .args([
            "--web".into(),
            p("web"),
            "--game".into(),
            p("ignis.game.json"),
            "--runtimes".into(),
            p("runtimes"),
        ])
        .args(["--advisories".into(), p("holes.json")])
        .args(extra)
        .output()
        .unwrap()
}

fn text(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// Compiled once for all tests: it holds only the id and the key of the game, and these never change.
fn launcher() -> &'static Path {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT.get_or_init(|| {
        let i = Input::new();
        let o = ignis(&i, &["--out", i.path("out").to_str().unwrap()]);
        assert!(o.status.success(), "{}", text(&o));
        let target = Path::new(env!("CARGO_TARGET_TMPDIR")).join("launcher");
        let o = Command::new(env!("CARGO"))
            .args(["build", "--release", "--locked", "--offline", "--target-dir"])
            .arg(&target)
            .current_dir(i.path("out/launcher-src"))
            .env("IGNIS_LAUNCHER_TEST", "1")
            .output()
            .unwrap();
        assert!(o.status.success(), "{}", text(&o));
        target.join("release/ignis-launcher")
    })
}

struct Run {
    code: Option<i32>,
    err: String,
    got: Option<Value>,
}

fn run(app: &Path, args: &[&str], env: &[(&str, &str)]) -> Run {
    let o = Command::new(app).args(args).envs(env.iter().copied()).current_dir("/").output().unwrap();
    Run {
        code: o.status.code(),
        err: String::from_utf8_lossy(&o.stderr).into_owned(),
        got: serde_json::from_slice(&o.stdout).ok(),
    }
}

#[test]
fn a_built_game_starts_only_as_it_was_built() {
    let i = Input::new();
    let o = ignis(
        &i,
        &[
            "--out",
            i.path("out").to_str().unwrap(),
            "--target",
            "macos",
            "--launcher-macos",
            launcher().to_str().unwrap(),
        ],
    );
    assert!(o.status.success(), "{}", text(&o));

    // `canonicalize`: the temporary folder of macOS is behind a link, and the launcher resolves it.
    let contents = i.path("out/macos/my-game.app/Contents").canonicalize().unwrap();
    let app = contents.join("MacOS/my-game");
    let runtime = contents.join("Frameworks");

    // ---------- normal start ----------
    let clean = run(&app, &[], &[]);
    let got = clean.got.expect("the runtime was not started");
    assert_eq!(clean.code, Some(7), "the exit code of the runtime is passed on");
    assert_eq!(got["cwd"], runtime.to_str().unwrap());
    assert_eq!(
        got["args"],
        json!([
            format!("--ignis-app={}", contents.join("Resources/game/game.swbn").display()),
            "--ignis-app-id=df7wwi7bnsctfrvlza4pvtk6u6e34ddwwkjagnadtp5iwpjwrvqqaaic",
            "--window-size=1280,720",
        ])
    );

    // ---------- hostile start: byte for byte the same result ----------
    let hostile_args = [
        "--remote-debugging-port=9222",
        "--no-sandbox",
        "--load-extension=/tmp/x",
        "--user-data-dir=/tmp/x",
        "--ignis-app=/tmp/x",
        "-remote-debugging-pipe",
        "https://evil.com",
        "--",
        "+connect",
        "x --no-sandbox",
    ];
    let hostile_env = [
        ("SSLKEYLOGFILE", "/tmp/keys"),
        ("CHROME_LOG_FILE", "/tmp/x"),
        ("HTTPS_PROXY", "http://evil.com"),
        ("HOME", "/tmp/evil"),
        ("PATH", "/tmp/evil"),
        ("TMPDIR", "/tmp/evil"),
        ("USER", "evil"),
        ("NODE_OPTIONS", "--inspect"),
        ("MTL_CAPTURE_ENABLED", "1"),
        ("SteamAppId", "730"),
        ("LANG", "$(id)"),
        ("DYLD_LIBRARY_PATH", "/tmp/evil"),
    ];
    let bad = run(&app, &hostile_args, &hostile_env);
    let same = |a: &Value, b: &Value| {
        // LANG may or may not be set where this test runs.
        let strip = |v: &Value| {
            let mut v = v.clone();
            v["env"].as_object_mut().unwrap().retain(|k, _| k != "LANG" && !k.starts_with("LC_"));
            v
        };
        assert_eq!(strip(a), strip(b));
    };
    same(bad.got.as_ref().unwrap(), &got);
    assert!(bad.err.contains("ignored 10 command line argument(s)"), "{}", bad.err);
    let env = bad.got.as_ref().unwrap()["env"].as_object().unwrap().clone();
    for v in env.values() {
        assert!(!v.as_str().unwrap().contains("evil"), "{env:?}");
    }

    // ---------- what is allowed does arrive ----------
    let ok = run(
        &app,
        &[],
        &[("SteamAppId", "480"), ("LANG", "ko_KR.UTF-8")],
    );
    let ok = ok.got.unwrap();
    assert_eq!((&ok["env"]["SteamAppId"], &ok["env"]["LANG"]), (&json!("480"), &json!("ko_KR.UTF-8")));

    // Started through a link from somewhere else, the program still finds its own files.
    std::os::unix::fs::symlink(&app, i.path("link")).unwrap();
    same(&run(&i.path("link"), &[], &[]).got.unwrap(), &got);

    // ---------- changed files ----------
    let refused = |what: &str, text: &str| {
        let r = run(&app, &[], &[]);
        assert!(r.got.is_none() && r.code == Some(78), "{what} was accepted");
        assert!(r.err.contains(text) && r.err.contains("MESSAGE BOX: Its files are"), "{what}: {}", r.err);
    };
    write(&runtime.join("libevil.dylib"), "x");
    refused("extra library", "not on the list");
    fs::remove_file(runtime.join("libevil.dylib")).unwrap();
    let plist = runtime.join("Runtime.app/Contents/Info.plist");
    let original = fs::read(&plist).unwrap();
    write(&plist, "changed");
    refused("changed runtime file", "was changed");
    write(&plist, original);
    same(&run(&app, &[], &[]).got.unwrap(), &got);
    let record = contents.join("Resources/game/app.ignis");
    let mut b = fs::read(&record).unwrap();
    b[100] ^= 1;
    write(&record, &b);
    refused("changed record", "signature");
    b[100] ^= 1;
    write(&record, b);
    same(&run(&app, &[], &[]).got.unwrap(), &got);
    let package = contents.join("Resources/game/game.swbn");
    let mut b = fs::read(&package).unwrap();
    b[100] ^= 1;
    write(&package, b);
    refused("changed package", "game package");

    // ---------- the limit ----------
    // Whoever starts the runtime directly goes around the launcher. The runtime has to refuse by itself.
    let direct = run(&runtime.join(common::PROGRAM), &["--remote-debugging-port=9222"], &[]);
    assert_eq!(direct.got.unwrap()["args"], json!(["--remote-debugging-port=9222"]));
}

/// The runtime ends with 171 and says nothing. The launcher has to tell the player.
#[test]
fn the_player_gets_a_sentence_when_the_runtime_refuses_its_start() {
    let i = Input::new();
    for (code, message) in [("171", true), ("172", false), ("0", false)] {
        write(&i.runtime("macos/files/exit-code"), code);
        let out = i.path(code);
        let launcher = launcher().to_str().unwrap();
        let o =
            ignis(&i, &["--target", "macos", "--out", out.to_str().unwrap(), "--launcher-macos", launcher]);
        assert!(o.status.success(), "{}", text(&o));
        let r = run(&out.join("macos/my-game.app/Contents/MacOS/my-game"), &[], &[]);
        assert!(r.got.is_some() && r.code == code.parse().ok(), "{code}: {:?} {}", r.code, r.err);
        assert_eq!(r.err.contains("MESSAGE BOX: Please install it again"), message, "{code}: {}", r.err);
    }
}

#[test]
fn the_command_line_refuses_what_it_does_not_understand() {
    let i = Input::new();
    let out = i.path("out");
    let out = out.to_str().unwrap();
    for (extra, text_wanted) in [
        (&["--out", out, "--skip-advisories"][..], "--advisories FILE, or"),
        (&["--out", out, "--target", "linux"], "unknown target"),
        (&["--out", out, "--channel", "epic"], "unknown channel"),
        (&["--out", out, "--no-check", "1"], "unknown option --no-check"),
        (&["--out", out, "--out", out], "given twice"),
        (&["--out", out, "extra"], "unexpected"),
        (&["--out"], "needs a value"),
        (&[], "missing --out"),
    ] {
        let o = ignis(&i, extra);
        assert!(!o.status.success() && text(&o).contains(text_wanted), "{extra:?}: {}", text(&o));
        assert!(!i.path("out").exists());
    }
    let o = ignis(&i, &["--out", out]);
    assert!(
        o.status.success() && text(&o).contains("days old") && text(&o).contains("ready to upload: no"),
        "{}",
        text(&o)
    );
    assert!(!text(&o).contains("NEW SIGNING KEY"), "{}", text(&o));

    // The first build of a game: one sentence about the new key, and never the key.
    fs::remove_file(i.path("my-game.secret")).unwrap();
    fs::remove_file(i.path("ignis.app-id")).unwrap();
    let o = ignis(&i, &["--out", i.path("out1").to_str().unwrap()]);
    let key = fs::read_to_string(i.path("my-game.secret")).unwrap();
    assert!(text(&o).contains("players lose their saves"), "{}", text(&o));
    assert!(!text(&o).contains(key.trim().rsplit(' ').next().unwrap()));

    let mut m = manifest();
    m["runtime"] = json!("150.0.7000.1");
    i.set_manifest(&m);
    let o = ignis(&i, &["--out", i.path("out2").to_str().unwrap()]);
    assert!(text(&o).starts_with("REFUSED: runtime: 150.0.7000.1 for windows: not found"), "{}", text(&o));
}
