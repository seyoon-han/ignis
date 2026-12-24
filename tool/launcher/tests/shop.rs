//! The launcher and its child that holds the shop: the real code of both, between a stand-in library
//! (`examples/shop-library.rs`) and a stand-in browser (`examples/shop-browser.rs`), as programs that run. What only a real shop can
//! show has not been tried yet: docs/STORES.md.

use ed25519_dalek::SigningKey;
use ignis_pack::manifest::Hash;
use ignis_record::bundle::{Seal, app_id};
use ignis_record::files::FileList;
use ignis_record::game::Game;
use ignis_record::record::{Channel, Platform, Record, shop_library};
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;
use std::time::{Duration, Instant};
use tempfile::TempDir;

const PLATFORM: Platform = if cfg!(windows) { Platform::Windows } else { Platform::Macos };

/// Cargo builds the stand-ins before it runs the tests of the package (not with `--test shop` alone).
fn example(name: &str) -> PathBuf {
    let me = std::env::current_exe().unwrap();
    me.ancestors().map(|d| d.join("examples").join(name)).find(|f| f.is_file()).unwrap_or_else(|| panic!("no {name}"))
}

fn library() -> PathBuf {
    let name = match () {
        _ if cfg!(windows) => "shop_library.dll",
        _ if cfg!(target_os = "macos") => "libshop_library.dylib",
        _ => "libshop_library.so",
    };
    example(name)
}

/// Of the studio in these tests.
static KEY: LazyLock<SigningKey> = LazyLock::new(|| SigningKey::from_bytes(&[7; 32]));

struct Game1 {
    dir: TempDir,
    channel: Channel,
    /// The folder that the browser makes.
    saves: PathBuf,
}

struct Run {
    /// Milliseconds and line, as the browser got them.
    lines: Vec<(u64, String)>,
    args: String,
    library: Vec<String>,
    /// What the launcher and its child wrote into the folder of the saves.
    log: String,
    err: String,
    code: Option<i32>,
    took: Duration,
}

impl Run {
    fn said(&self) -> Vec<&str> {
        self.lines.iter().map(|(_, l)| l.as_str()).collect()
    }
    fn at(&self, start: &str) -> u64 {
        self.lines.iter().find(|(_, l)| l.starts_with(start)).unwrap_or_else(|| panic!("no {start:?}: {:?}", self.lines)).0
    }
}

fn game(channel: Channel, script: &str) -> Game1 {
    game_with(channel, script, &library())
}

fn game_with(channel: Channel, script: &str, library: &Path) -> Game1 {
    let dir = TempDir::new().unwrap();
    let at = |n: &str| dir.path().join(n);
    for d in ["game", "runtime", "shop"] {
        fs::create_dir(at(d)).unwrap();
    }
    let end = std::env::consts::EXE_SUFFIX;
    fs::copy(example(&format!("shop-launcher{end}")), at(&format!("my-game{end}"))).unwrap();
    fs::copy(example(&format!("shop-browser{end}")), at(&format!("runtime/browser{end}"))).unwrap();
    fs::write(at("runtime/script"), script).unwrap();
    fs::copy(library, at("shop").join(shop_library(channel, PLATFORM).unwrap())).unwrap();
    let data = [[1; 300], [b'x'; 300]].concat();
    fs::write(at("game/game.swbn"), &data).unwrap();
    let game = json!({
        "format": 1, "id": "com.studio.game", "name": "Game", "version": 4, "display_version": "1", "icon": "i.png",
        "runtime": "159.0.8154.113", "servers": [], "guard": "signed",
        "achievements": ["first_win", "overlay"],
        "steam": {"app_id": 480, "depots": {"windows": 481}},
        "epic": {"organization": "o1", "product": "prod1", "artifacts": {"windows": "a1", "macos": "a2"},
                 "login": {"client": "client1", "client_secret": "sec/ret=", "sandboxes": [
                     {"sandbox": "live", "deployment": "d-live"}, {"sandbox": "dev", "deployment": "d-dev"}]}}
    });
    let record = Record {
        format: 2,
        platform: PLATFORM,
        channel,
        game: Game::parse(game.to_string().as_bytes()).unwrap(),
        package: Seal { size: 600, block_size: 300, block_sha256: Hash(ignis_pack::sha256(&data[..300])) },
        program: format!("browser{end}"),
        runtime: FileList::scan(&at("runtime")).unwrap(),
        shop: Some(FileList::scan(&at("shop")).unwrap()),
    };
    let key = &KEY;
    fs::write(at("game/app.ignis"), record.seal(key).unwrap()).unwrap();
    let base = if cfg!(windows) { "home/Ignis Games" } else { "home/Library/Application Support/Ignis Games" };
    let id = app_id(key.verifying_key().as_bytes());
    let saves = at(base).join(&id[..if cfg!(windows) { 16 } else { 32 }]);
    fs::create_dir_all(&saves).unwrap();
    let me = json!({ "id": "com.studio.game", "publisher": hex::encode(key.verifying_key().as_bytes()) });
    fs::write(at("identity.json"), me.to_string()).unwrap();
    Game1 { dir, channel, saves }
}

impl Game1 {
    fn command(&self, how: &str, args: &[&str]) -> Command {
        let _ = fs::remove_file(self.dir.path().join("library.txt"));
        let _ = fs::remove_file(self.saves.join("ignis-crashes.txt"));
        let mut c = Command::new(self.dir.path().join(format!("my-game{}", std::env::consts::EXE_SUFFIX)));
        // A shop starts a game in the folder of its package.
        c.args(args).current_dir(&self.dir).env("IGNIS_STANDIN", how).env("SteamAppId", "730");
        c.env("IGNIS_STANDIN_LOG", self.dir.path().join("library.txt"));
        c
    }

    fn library(&self) -> Vec<String> {
        let text = fs::read_to_string(self.dir.path().join("library.txt")).unwrap_or_default();
        text.lines().map(|l| l.split_once(' ').unwrap().1.to_string()).collect()
    }

    fn log(&self) -> String {
        fs::read_to_string(self.saves.join("ignis-crashes.txt")).unwrap_or_default()
    }

    fn run(&self, how: &str, args: &[&str]) -> Run {
        let t0 = Instant::now();
        let o = self.command(how, args).output().unwrap();
        let (out, err) = (String::from_utf8(o.stdout).unwrap(), String::from_utf8_lossy(&o.stderr).into_owned());
        let mut out = out.lines();
        let args = out.next().unwrap_or("").to_string();
        let split = |l: &str| l.split_once(' ').map(|(t, l)| (t.parse().unwrap(), l.to_string())).unwrap();
        let lines = out.map(split).collect();
        let (library, log) = (self.library(), self.log());
        assert!(!library.iter().any(|l| l == "ANOTHER THREAD"), "{library:?}");
        // Nothing that opens a door is ever in the log or in a message.
        for word in ["c0de", "sec/ret", "jwt", &hex::encode("ignis-game")] {
            assert!(!log.contains(word) && !err.contains(word), "{log} {err}");
        }
        let r = Run { lines, args, library, log, err, code: o.status.code(), took: t0.elapsed() };
        // Nothing of the shop is ever on the browser's command line.
        let plain = ["--ignis-app=", "--ignis-app-id=", "--window-size="];
        let count = 3 + ignis_launcher::system::is_elevated() as usize;
        assert!(r.args.matches("--").count() == count && plain.iter().all(|p| r.args.contains(p)), "{}", r.args);
        eprintln!("{:?} {how}: {:?} {:?} {}", self.channel, r.lines, r.library, r.log);
        r
    }
}

const EPIC_START: [&str; 11] = [
    "-AUTH_LOGIN=unused",
    "-AUTH_PASSWORD=c0de_1-2",
    "-AUTH_TYPE=exchangecode",
    "-epicapp=whatever",
    "-epicenv=Prod",
    "-EpicPortal",
    "-epicusername=Zoë Example",
    "-epicuserid=0123",
    "-epiclocale=es-MX",
    "-epicsandboxid=dev",
    "-epicdeploymentid=d-dev",
];

const ASK: &str = "until shop\nsay ticket 1\nuntil ticket 1\nend 7";

#[test]
fn a_good_steam() {
    let g = game(
        Channel::Steam,
        "until shop\nsay ticket 1\nuntil ticket 1\nsay ticket 2\nuntil ticket 2\nsay unlock 3 first_win\nuntil unlock 3\n\
         say unlock 4 other\nuntil unlock 4\nsay room K7QF-2M\nuntil join\nsay room -\nsay unlock 5 overlay\nuntil overlay\nend 7",
    );
    let r = g.run("", &[]);
    let ticket = hex::encode("ignis-game");
    assert_eq!(
        r.said(),
        [
            "shop steam ko -",
            &format!("ticket 1 ok {ticket}"),
            &format!("ticket 2 ok {ticket}"),
            "unlock 3 ok",
            "unlock 4 refused",
            "join K7QF-2M",
            "unlock 5 ok",
            "overlay 1",
            "end"
        ]
    );
    // The number of the signed record, not the one from outside.
    let want = [
        "app 480",
        "unlock first_win",
        "store",
        "presence connect=+ignis_room K7QF-2M",
        "presence connect=",
        "unlock overlay",
        "store",
        "goodbye",
    ];
    assert_eq!(r.library, want);
    assert_eq!((r.code, r.log.as_str()), (Some(7), ""));
    assert!(r.at("shop") < 1500 && r.took < Duration::from_secs(5), "{:?} {:?}", r.lines, r.took);
}

#[test]
fn an_invitation_starts_the_game() {
    let g = game(Channel::Steam, "until join\nend 7");
    assert_eq!(g.run("", &["+ignis_room", "K7QF"]).said(), ["shop steam ko -", "join K7QF", "end"]);
    assert_eq!(g.run("started-by-friend", &[]).said(), ["shop steam ko -", "join FROM-STEAM", "end"]);
    let g = game(Channel::Steam, "until shop\nsleep 400\nend 7");
    for bad in [
        &["+ignis_room"][..],
        &["+ignis_room", "a b"],
        // The word for "no room".
        &["+ignis_room", "-"],
        &["+ignis_room", "--no-sandbox=1"],
        &["+ignis_room", "x\ny"],
        &["+ignis_room", &"a".repeat(65)],
        &["+ignis_room", "A", "+ignis_room", "B"],
        &["+connect_room", "109775241021923456"],
        &["+connect", "203.0.113.5"],
    ] {
        let r = g.run("", bad);
        assert_eq!(r.said(), ["shop steam ko -", "end"], "{bad:?}");
        assert!(r.err.contains(&format!("ignored {} command line", bad.len())), "{bad:?} {}", r.err);
    }
}

#[test]
fn a_good_epic() {
    let g = game(
        Channel::Epic,
        "until shop\nsay unlock 1 first_win\nsay ticket 1\nuntil unlock 1\nsay ticket 2\nuntil ticket 2\nsay room ECHO\n\
         until join\nsay room EVIL\nsleep 300\nsay room -\nsleep 300\nend 7",
    );
    let r = g.run("", &EPIC_START);
    let mut said = r.said();
    // The two first questions wait for two different logins.
    said[1..3].sort();
    let want = ["shop epic es-419 -", "ticket 1 ok jwt.100.1", "unlock 1 ok", "ticket 2 ok jwt.100.2", "join ECHO", "end"];
    assert_eq!(said, want);
    let library: Vec<&str> = r.library.iter().map(String::as_str).filter(|l| !l.starts_with("connect 2 1 jwt")).collect();
    let want = [
        "start 4 com.studio.game 4",
        "platform 11 prod1 dev client1 sec/ret= d-dev 2",
        "login 2 3 c0de_1-2 1 0",
        "new user 400",
        "unlock 1 300 first_win 1",
        "invite 300 \"\"",
        "invite 300 \"ECHO\"",
        "finished 1 7 8 invite-1 0",
        "invite 300 \"EVIL\"",
        "finished 1 7 8 invite-1 10",
        "finished 1 7 8 invite-1 10",
        "invite 300 \"\"",
        "goodbye",
    ];
    assert_eq!(library, want);
    assert!(r.library.contains(&"connect 2 1 jwt.100.0 16".into()), "{:?}", r.library);
    // Six arguments of eleven are used, and the code is not in any message.
    assert!(r.err.contains("ignored 5 command line") && r.log.is_empty(), "{} {}", r.err, r.log);
}

#[test]
fn epic_counts_only_its_own_exact_arguments() {
    let g = game(Channel::Epic, ASK);
    let start = |change: &dyn Fn(&mut Vec<&'static str>)| {
        let mut args = EPIC_START.to_vec();
        change(&mut args);
        let r = g.run("", &args);
        (r.said()[1].to_string(), r.said()[0].to_string(), r.library.len())
    };
    let good = "ticket 1 ok jwt.100.1".to_string();
    assert_eq!(start(&|_| {}).0, good);
    // An older launcher does not name the deployment. The sandbox decides it.
    assert_eq!(start(&|a| a.truncate(10)).0, good);
    let refused: [(&str, &dyn Fn(&mut Vec<&'static str>)); 14] = [
        ("no arguments", &|a| a.clear()),
        ("other sandbox", &|a| a[9] = "-epicsandboxid=evil"),
        ("no sandbox", &|a| a[9] = "-x"),
        ("deployment of another sandbox", &|a| a[10] = "-epicdeploymentid=d-live"),
        ("empty deployment", &|a| a[10] = "-epicdeploymentid"),
        ("sandbox twice", &|a| a.push("-epicsandboxid=dev")),
        ("code twice", &|a| a.push("-AUTH_PASSWORD=other")),
        ("empty code", &|a| a[1] = "-AUTH_PASSWORD="),
        ("code with a space", &|a| a[1] = "-AUTH_PASSWORD=a b"),
        ("code with another start", &|a| a[1] = "--AUTH_PASSWORD=ab"),
        ("small letters", &|a| a[1] = "-auth_password=ab"),
        ("password", &|a| a[2] = "-AUTH_TYPE=password"),
        ("developer login", &|a| a[2] = "-AUTH_TYPE=developer"),
        ("a user name", &|a| a[0] = "-AUTH_LOGIN=me@example.com"),
    ];
    for (what, change) in refused {
        let (ticket, shop, calls) = start(change);
        assert_eq!(ticket, "ticket 1 offline", "{what}");
        assert_eq!(shop, if what == "no arguments" { "shop epic - not-running" } else { "shop epic es-419 not-running" }, "{what}");
        assert_eq!(calls, 0, "{what}: the library was called");
    }
    assert_eq!(start(&|a| a[8] = "-epiclocale=xx").1, "shop epic - -");
    assert_eq!(start(&|a| a[8] = "-epiclocale=ko\nshop steam ko").1, "shop epic - -");
}

/// A shop that says no, or that is not there: at once, and with the right word.
#[test]
fn a_shop_that_says_no() {
    let steam = game(Channel::Steam, ASK);
    let epic = game(Channel::Epic, ASK);
    for (g, how, shop, ticket) in [
        (&steam, "refuse", "shop steam - not-running", "ticket 1 offline"),
        (&steam, "offline", "shop steam ko -", "ticket 1 offline"),
        (&steam, "no-rights", "shop steam ko -", "ticket 1 refused"),
        (&epic, "refuse", "shop epic es-419 library", "ticket 1 offline"),
        (&epic, "no-code", "shop epic es-419 -", "ticket 1 refused"),
        (&epic, "offline", "shop epic es-419 -", "ticket 1 offline"),
        (&epic, "no-token", "shop epic es-419 -", "ticket 1 refused"),
    ] {
        let r = g.run(how, &EPIC_START);
        // The game hears why before it has the answer.
        let why = &["problem no-answer"][..usize::from(how == "offline")];
        assert_eq!(r.said(), [&[shop][..], why, &[ticket, "end"]].concat(), "{how}");
        assert!(r.at("ticket") < 2500 && r.code == Some(7), "{how}: {:?}", r.lines);
    }
    let r = game(Channel::Epic, "until shop\nsay unlock 1 first_win\nuntil unlock\nend 0").run("no-rights", &EPIC_START);
    assert_eq!(r.said()[1], "unlock 1 refused");
}

/// Late or silent: the greeting comes after 2 s, every answer after at most 10 s, and the game ends when it wants to.
#[test]
fn a_library_that_is_late_or_hangs() {
    std::thread::scope(|s| {
        s.spawn(|| {
            // Its start takes 4 s. The language is lost, the question is not.
            let r = game(Channel::Steam, ASK).run("late", &[]);
            // The game may tell its player, and takes it back when the shop answers after all.
            assert_eq!(r.said()[..2], ["shop steam - no-answer", "problem -"]);
            // The browser's clock starts a little after the launcher's: 0.1 s later on a busy Mac.
            assert!((1500..3000).contains(&r.at("shop")), "{:?}", r.lines);
            assert!(r.said()[2].starts_with("ticket 1 ok ") && (3500..6000).contains(&r.at("ticket")), "{:?}", r.lines);
        });
        for (channel, how) in [
            (Channel::Steam, "hang-at-start"),
            (Channel::Steam, "hang"),
            (Channel::Steam, "silent"),
            (Channel::Epic, "hang"),
            (Channel::Epic, "silent"),
            (Channel::Epic, "other-thread"),
        ] {
            s.spawn(move || {
                let r = game(channel, ASK).run(how, &EPIC_START);
                // The reason comes before the answer, and only once.
                let known = r.said()[0].ends_with(" no-answer");
                let want = &["problem no-answer", "ticket 1 offline", "end"][usize::from(known)..];
                assert_eq!((&r.said()[1..], known), (want, how == "hang-at-start"), "{how}");
                let waited = r.at("ticket") - r.at("shop");
                assert!((9900..11500).contains(&waited), "{how}: {:?}", r.lines);
                assert_eq!(r.code, Some(7), "{how}");
                assert!(r.took < Duration::from_secs(17), "{how}: {:?}", r.took);
                assert_eq!(r.log.contains(" why=the library hung at the end of the game\n"), how.starts_with("hang"), "{how}: {}", r.log);
            });
        }
        for (channel, how) in [(Channel::Steam, "hang-at-end"), (Channel::Epic, "hang-at-end"), (Channel::Steam, "crash-at-end")] {
            s.spawn(move || {
                let r = game(channel, "until shop\nend 7").run(how, &EPIC_START);
                assert!(r.took < Duration::from_secs(6), "{how}: {:?}", r.took);
                assert_eq!(r.code, Some(7), "{how}");
                let why = if how == "crash-at-end" { "why=access violation, at the end of the game\n" } else { "why=the library hung at the end of the game\n" };
                assert!(r.log.ends_with(why) && r.log.lines().count() == 1, "{how}: {}", r.log);
            });
        }
    });
}

/// The library takes only the child with it: the launcher stays until the game ends. The browser sees at once that the
/// shop is gone, and the log of the game says which library it was and how it ended.
#[test]
fn a_library_that_crashes() {
    let violation = if cfg!(windows) { "exit=0xc0000005" } else { "exit=0x0000008b" };
    for (channel, how, before, exit) in [
        (Channel::Steam, "crash", 1, violation),
        (Channel::Epic, "crash", 1, violation),
        (Channel::Steam, "crash-at-start", 0, violation),
        (Channel::Epic, "crash-at-start", 0, violation),
        (Channel::Steam, "exit-at-start", 0, "exit=0x00000003"),
    ] {
        let ask = if before == 1 { "say ticket 1\nuntil ticket 1\nsleep 700" } else { "sleep 700\nsay ticket 1" };
        let script = &format!("until shop\n{ask}\nend 7");
        let r = game(channel, script).run(how, &EPIC_START);
        assert_eq!(r.said()[before..], ["closed", "end"], "{how}");
        assert!(r.at("closed") < 3000, "{how}: {:?}", r.lines);
        assert_eq!(r.code, Some(7), "{how}");
        let why = if how == "exit-at-start" { "the library ended the process" } else { "access violation" };
        let end = format!(" {exit} why={why}, the game went on without the shop\n");
        let about = format!("Z version=159.0.8154.113 process=shop library={}", shop_library(channel, PLATFORM).unwrap());
        // macOS says SIGBUS (10) or SIGSEGV (11) for the same mistake.
        let log = r.log.replace("exit=0x0000008a", violation);
        assert!(log.starts_with("20") && log.contains(&about) && log.ends_with(&end) && log.lines().count() == 1, "{how}: {log}");
    }
}

/// What a library starts (the shop's own program, say) gets nothing of ours. Otherwise it would hold the pipe open, and
/// the browser would never see that the child is gone. Elsewhere than on Windows it could even read the questions.
#[test]
fn a_program_of_the_library_holds_no_pipe() {
    for how in ["program", "program,crash"] {
        let r = game(Channel::Steam, "until shop\nsay ticket 1\nuntil closed\nend 7").run(how, &[]);
        let crash = how.ends_with("crash");
        assert_eq!(r.said().contains(&"closed"), crash, "{how}: {:?}", r.lines);
        assert!(!crash || r.at("closed") < 3000, "{how}: {:?}", r.lines);
        assert!(r.library.iter().any(|l| l == "program started"), "{:?}", r.library);
    }
}

/// Every start without its shop writes a line. A full file begins anew, as the browser does it.
#[test]
fn a_full_log_begins_anew() {
    let g = game(Channel::Steam, "until shop\nsleep 700\nend 7");
    let mut c = g.command("crash-at-start", &[]);
    fs::write(g.saves.join("ignis-crashes.txt"), "old line\n".repeat(8 << 10)).unwrap();
    assert_eq!(c.output().unwrap().status.code(), Some(7));
    let log = g.log();
    assert!(log.starts_with("20") && log.contains(" why=access violation") && log.lines().count() == 1, "{} bytes", log.len());
}

/// Epic's second login failed once at the start of the game. Achievements and invitations come back while it runs.
#[test]
fn epic_tries_its_second_login_again() {
    let ask = "until shop\nsay unlock 1 first_win\nuntil unlock 1\nsleep 28000\nsay unlock 2 first_win\nuntil unlock 2\n\
               sleep 4000\nsay unlock 3 first_win\nuntil unlock 3\nend 7";
    let r = game(Channel::Epic, ask).run("connect-fails-once", &EPIC_START);
    let want = ["problem no-answer", "unlock 1 offline", "unlock 2 offline", "problem -", "unlock 3 ok", "end"];
    assert_eq!(r.said()[1..], want);
    assert_eq!(r.library.iter().filter(|l| l.starts_with("connect ")).count(), 2);
}

/// The player accepts an invitation outside of the game, and the shop starts the game a second time. That one ends at
/// once, and the first one hears of the room.
#[test]
fn a_second_start_brings_its_room() {
    // The first one stays longer than the second, or the second would rightly get its turn.
    let g = game(Channel::Steam, "only\nuntil shop\nuntil join\nsleep 2500\nend 7");
    // From a start that nobody heard: too old to count.
    fs::create_dir_all(g.saves.join("Shop")).unwrap();
    fs::write(g.saves.join("Shop/ignis-room"), "YESTERDAY").unwrap();
    let first = g.command("pid", &[]).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    holder(&g);
    std::thread::sleep(Duration::from_millis(700));
    let second = g.command("pid", &["+ignis_room", "FIRST"]).output().unwrap();
    assert_eq!(second.status.code(), Some(0));
    // Steam's library was not asked for a second time.
    assert!(g.library().iter().all(|l| !l.starts_with("pid ")), "{:?}", g.library());
    let o = first.wait_with_output().unwrap();
    let out = String::from_utf8(o.stdout).unwrap();
    let joins: Vec<&str> = out.lines().filter_map(|l| l.split_once(" join ").map(|(_, room)| room)).collect();
    assert_eq!((joins, o.status.code()), (vec!["FIRST"], Some(7)), "{out}");
    assert!(!g.saves.join("Shop/ignis-room").exists());
}

/// The player closes the game and starts it again at once, while the old one still waits for its library.
#[test]
fn a_new_start_waits_for_the_old_library() {
    let g = game(Channel::Steam, "until shop\nuntil join\nsay ticket 1\nuntil ticket 1\nend 7");
    let old = g.command("pid,hang-at-end", &["+ignis_room", "OLD"]).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    holder(&g);
    // The browser has ended by now, and the library has 2 s for its goodbye.
    std::thread::sleep(Duration::from_millis(900));
    let r = g.run("", &["+ignis_room", "NEW"]);
    assert_eq!({ old }.wait().unwrap().code(), Some(7));
    let said = r.said();
    assert!(said.contains(&"join NEW") && !said.contains(&"join OLD"), "{said:?}");
    assert!(said.iter().any(|l| l.starts_with("ticket 1 ok ")) && r.code == Some(7), "{said:?}");
}

/// At the first start the browser makes the folder of the saves, perhaps after the crash. The launcher makes none.
#[test]
fn the_log_waits_for_its_folder() {
    // Without its library the child makes no folder.
    let game = |script| {
        let g = game(Channel::Steam, script);
        fs::remove_dir(&g.saves).unwrap();
        fs::remove_dir_all(g.dir.path().join("shop")).unwrap();
        g
    };
    let g = game("until shop\nsleep 700\nend 7");
    assert_eq!(g.run("", &[]).code, Some(7));
    assert!(!g.saves.exists());
    let g = game("until shop\nsleep 3000\nend 7");
    let launcher = g.command("", &[]).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    fs::create_dir_all(&g.saves).unwrap();
    assert_eq!({ launcher }.wait().unwrap().code(), Some(7));
    assert_eq!(g.log().lines().count(), 1, "{}", g.log());
}

/// The number of the process that holds the library.
fn holder(g: &Game1) -> u32 {
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(n) = g.library().iter().find_map(|l| l.strip_prefix("pid ").map(|n| n.parse().unwrap())) {
            return n;
        }
        assert!(Instant::now() < until, "the library was not started");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[cfg(unix)]
fn runs(pid: u32) -> bool {
    // A dead process that nobody has asked for yet still has its number.
    let o = Command::new("ps").args(["-o", "stat=", "-p", &pid.to_string()]).output().unwrap();
    let state = String::from_utf8(o.stdout).unwrap();
    !state.trim().is_empty() && !state.trim().starts_with('Z')
}
#[cfg(windows)]
fn runs(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, WAIT_TIMEOUT};
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
    // SAFETY: plain calls.
    unsafe {
        let h = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        let runs = !h.is_null() && WaitForSingleObject(h, 0) == WAIT_TIMEOUT;
        CloseHandle(h);
        runs
    }
}

/// Nothing of a shop is left behind: not when the launcher is ended by force while the game goes on, and not when the
/// browser ends without closing anything. Also with a library that never comes back.
#[test]
fn no_orphan() {
    for how in ["pid", "pid,hang", "pid,hang-at-end", "pid,hang-at-start"] {
        let g = game(Channel::Steam, "until shop\nsay ticket 1\nsleep 7000\nend 7");
        let mut launcher = g.command(how, &[]).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        let child = holder(&g);
        std::thread::sleep(Duration::from_millis(400));
        assert!(runs(child) && child != launcher.id(), "{how}");
        launcher.kill().unwrap();
        launcher.wait().unwrap();
        let t0 = Instant::now();
        while runs(child) {
            assert!(t0.elapsed() < Duration::from_secs(3), "{how}: the launcher is gone, its child is not");
            std::thread::sleep(Duration::from_millis(20));
        }
        eprintln!("{how}: gone {:?} after the launcher", t0.elapsed());

        let g = game(Channel::Steam, "until shop\nsay ticket 1\nsleep 500\ndie");
        let launcher = g.command(how, &[]).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        let child = holder(&g);
        assert_eq!({ launcher }.wait().unwrap().code(), Some(9), "{how}");
        assert!(!runs(child), "{how}: the browser is gone, and the launcher left a child behind");
    }
}

/// The child has the browser's pipe, and nothing else that the launcher holds or was given.
#[test]
fn the_child_gets_one_handle() {
    let g = game(Channel::Steam, "until shop\nend 7");
    let mark = fs::File::create(g.dir.path().join("canary.txt")).unwrap();
    let mut c = g.command("handles", &[]);
    #[cfg(unix)]
    {
        use std::os::{fd::AsRawFd, unix::process::CommandExt};
        let fd = mark.as_raw_fd();
        // SAFETY: allowed between the start of a process and its program. The new number is inherited.
        unsafe { c.pre_exec(move || if libc::dup2(fd, 50) == 50 { Ok(()) } else { Err(std::io::Error::last_os_error()) }) };
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Foundation::{HANDLE_FLAG_INHERIT, SetHandleInformation};
        // SAFETY: a plain call.
        assert!(unsafe { SetHandleInformation(mark.as_raw_handle(), HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) } != 0);
    }
    assert_eq!(c.output().unwrap().status.code(), Some(7));
    drop(mark);
    let all = g.library().iter().find_map(|l| l.strip_prefix("handles ").map(String::from)).unwrap();
    eprintln!("{all}");
    let all: Vec<&str> = all.split(", ").collect();
    assert_eq!(all.iter().filter(|h| h.ends_with("pipe")).count(), 1, "{all:?}");
    if cfg!(windows) {
        assert!(!all.iter().any(|h| h.starts_with("process") || h.contains("canary")), "{all:?}");
    } else {
        // Its own: the library that it holds open, the lock, and the list that it is just reading.
        assert_eq!(all[..3], ["0 null", "1 null", "2 null"]);
        assert!(all.len() <= 6 && !all.iter().any(|h| h.starts_with("50 ")), "{all:?}");
    }
}

/// The launcher is gone before its child has begun: the child ends too, and never starts a second game.
#[cfg(unix)]
#[test]
fn a_child_without_its_launcher() {
    use std::os::{fd::OwnedFd, unix::net::UnixStream};
    let g = game(Channel::Steam, ASK);
    let (browser, pipe) = UnixStream::pair().unwrap();
    // The browser goes on for a while: the end of the pipe is not what ends the child.
    std::thread::spawn(move || (std::thread::sleep(Duration::from_secs(4)), drop(browser)));
    let t0 = Instant::now();
    // Process 1 is never the one that started a test.
    let o = g.command("", &[]).env("IGNIS_SHOP_OF", "1").stdin(OwnedFd::from(pipe)).output().unwrap();
    assert!(t0.elapsed() < Duration::from_secs(3), "{:?}", t0.elapsed());
    assert_eq!((o.status.code(), o.stdout.len()), (Some(42), 0), "{}", String::from_utf8_lossy(&o.stdout));
}

/// Whoever sets the child's variable by hand gets an ordinary start.
#[test]
fn nobody_else_makes_a_child() {
    let g = game(Channel::Steam, ASK);
    let o = g.command("", &[]).env("IGNIS_SHOP_OF", "1").stdin(Stdio::null()).output().unwrap();
    assert_eq!(o.status.code(), Some(7), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(String::from_utf8(o.stdout).unwrap().contains("ticket 1 ok "));
}

#[test]
fn a_library_that_talks_nonsense() {
    let steam = game(
        Channel::Steam,
        "until shop\nsay ticket 0\nsay ticket 1\nsay ticket 2\nsay ticket 3\nuntil ticket\nuntil ticket\nuntil ticket\nuntil ticket\n\
         say room AB\nsay unlock 5 overlay\nuntil unlock\nsleep 300\nend 7",
    );
    let r = steam.run("absurd", &[]);
    let mut said = r.said();
    said[2..6].sort();
    let offline: Vec<String> = (0..4).map(|n| format!("ticket {n} offline")).collect();
    let [a, b, c, d] = &offline[..] else { unreachable!() };
    let want = ["shop steam - -", "problem no-answer", a, b, c, d, "problem -", "unlock 5 ok", "end"];
    assert_eq!(said, want);

    let ask = game(Channel::Epic, ASK);
    for (how, ticket) in [
        ("absurd", "ticket 1 refused"),
        ("long-token", "ticket 1 offline"),
        ("two-lines", "ticket 1 offline"),
        ("empty", "ticket 1 offline"),
    ] {
        let r = ask.run(how, &EPIC_START);
        let said = r.said();
        assert_eq!(said[said.len() - 2..], [ticket, "end"], "{how}");
        assert_eq!(said.contains(&"problem no-answer"), ticket.ends_with("offline"), "{how}: {said:?}");
    }
    let long = ask.run("fits", &EPIC_START);
    assert_eq!(long.said()[1].len(), 8 * 1024 - 1);
}

/// 100 messages a tick at most, and of these only the last ones go on. The question still gets its answer in time.
#[test]
fn a_library_that_never_stops_calling() {
    for channel in [Channel::Steam, Channel::Epic] {
        let g = game(channel, "until shop\nsleep 1000\nsay ticket 1\nuntil ticket 1\nend 7");
        let r = g.run("endless", &EPIC_START);
        let count = |start: &str| r.said().iter().filter(|l| l.starts_with(start)).count() as u64;
        let ticks = r.at("end") / 50 + 2;
        assert!((10..=ticks).contains(&count("join")) && count("overlay") <= ticks, "{channel:?}: {:?}", r.lines);
        assert!(count("ticket 1 ok ") == 1 && r.code == Some(7), "{channel:?}: {:?}", r.lines);
        assert!(r.at("ticket") < 5_000 && r.took < Duration::from_secs(16), "{channel:?}: {:?}", r.took);
    }
}

/// The browser is ours, but a line that it would never send ends the connection, and nothing else.
#[test]
fn a_browser_that_talks_nonsense() {
    let many = "a".repeat(65);
    for line in [
        "junk 9000",
        "say ",
        "say ticket",
        "say ticket -1",
        "say ticket 1 game",
        "say ticket 99999999999",
        "say  ticket 1",
        "say unlock 1",
        "say room",
        "say room a b",
        "say room ü",
        &format!("say room {many}"),
        "say hello",
        "say shop steam ko",
    ] {
        let g = game(Channel::Steam, &format!("until shop\n{line}\nsleep 200\nsay ticket 9\nuntil ticket 9\nend 7"));
        let r = g.run("", &[]);
        // The connection ends, and with it the child: nothing answers any more. The game does not notice more than that.
        assert!(!r.said().iter().any(|l| l.starts_with("ticket")), "{line}: {:?}", r.lines);
        assert!(r.code == Some(7) && r.library.last().unwrap() == "goodbye", "{line}: {:?}", r.err);
    }
    let ask: String = (1..=12).map(|n| format!("say ticket {n}\n")).collect();
    let r = game(Channel::Steam, &format!("until shop\n{ask}until ticket 12\nend 7")).run("silent", &[]);
    assert_eq!(r.said().iter().filter(|l| l.ends_with(" busy")).count(), 4, "{:?}", r.lines);
}

/// The game is worth more than its shop: a damaged library is left out, and nothing of it runs.
#[test]
fn a_library_that_is_not_the_one_of_the_studio() {
    let name = shop_library(Channel::Steam, PLATFORM).unwrap();
    let r = |change: &dyn Fn(&std::path::Path)| {
        let g = game(Channel::Steam, ASK);
        change(&g.dir.path().join("shop"));
        let r = g.run("", &[]);
        assert_eq!(r.code, Some(7));
        assert!(r.library.is_empty() && r.log.contains(" why=no shop in this start: "), "{}", r.log);
        assert_eq!(r.said(), ["shop none - files", "ticket 1 none", "end"]);
    };
    r(&|shop| fs::remove_file(shop.join(name)).unwrap());
    r(&|shop| fs::remove_dir_all(shop).unwrap());
    r(&|shop| fs::write(shop.join("version.dll"), "x").unwrap());
    r(&|shop| {
        let mut b = fs::read(shop.join(name)).unwrap();
        *b.last_mut().unwrap() ^= 1;
        fs::write(shop.join(name), b).unwrap();
    });
}

/// The Finder writes `.DS_Store` into a folder that a player opens, and nothing loads it: the shop stays. For any other
/// file that is not on the signed list there is no shop, whatever its name is.
#[test]
fn only_the_finders_file_may_lie_beside_the_library() {
    let with = |extra: &str| {
        let g = game(Channel::Steam, ASK);
        let file = g.dir.path().join("shop").join(extra);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, "x").unwrap();
        g.run("", &[])
    };
    let r = with(".DS_Store");
    assert_eq!((r.said()[0], r.log.as_str()), ("shop steam ko -", ""));
    let another = shop_library(Channel::Epic, PLATFORM).unwrap();
    for extra in [another, "winmm.dll", "library.log", "debug.log", "steam_appid.txt", "x.DS_Store", ".DS_Store.dll", ".DS_Store/winmm.dll"] {
        let r = with(extra);
        assert!(r.library.is_empty() && r.log.contains("why=no shop in this start: folder contains a file that is not on the list: "), "{extra}: {}", r.log);
        assert_eq!((r.said()[0], r.code), ("shop none - files", Some(7)), "{extra}");
    }
}

/// The way to repair is the one of the shop that the game came from.
#[test]
fn the_player_reads_how_to_repair() {
    let words = |c| ignis_launcher::shop::repair(&game(c, "end 7").dir.path().join("shop"), PLATFORM);
    assert!(words(Channel::Steam).contains("Verify integrity of game files"));
    assert!(words(Channel::Epic).contains("Epic Games Launcher"));
    assert_eq!(ignis_launcher::shop::repair(Path::new("no such folder"), PLATFORM), "Please repair it or install it again.");
}

/// Whatever a library writes, and however it ends: the package stays as it was, and the files lie beside the saves.
#[test]
fn nothing_is_written_into_the_package() {
    let package = |g: &Game1| {
        let mut all = BTreeMap::new();
        let mut todo = vec![g.dir.path().to_path_buf()];
        while let Some(d) = todo.pop() {
            for f in fs::read_dir(d).unwrap().map(|f| f.unwrap().path()) {
                // The two places of these tests that are not the package: the home folder and the stand-in's notes.
                if f == g.dir.path().join("home") || f == g.dir.path().join("library.txt") {
                    continue;
                }
                let content = if f.is_dir() { None } else { Some(ignis_pack::sha256(&fs::read(&f).unwrap())) };
                if content.is_none() {
                    todo.push(f.clone());
                }
                all.insert(f.clone(), (content, fs::metadata(&f).unwrap().modified().unwrap()));
            }
        }
        all
    };
    for (channel, args, more) in [(Channel::Steam, &[][..], None), (Channel::Epic, &EPIC_START[..], Some("cache"))] {
        for how in ["files", "files,crash", "files,hang-at-end"] {
            let g = game(channel, ASK);
            fs::remove_dir(&g.saves).unwrap();
            let before = package(&g);
            let r = g.run(how, args);
            assert_eq!((r.code, package(&g) == before), (Some(7), true), "{how}: {:?}", package(&g).keys());
            let mut there: Vec<_> =
                fs::read_dir(g.saves.join("Shop")).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
            there.sort();
            let expected: Vec<_> = more.into_iter().chain(["ignis-lock", "library.dmp", "library.log", "steam_appid.txt"]).collect();
            assert_eq!(there, expected, "{how}");
        }
    }
    // Without that folder there is no shop: never a second choice.
    let g = game(Channel::Steam, ASK);
    fs::write(g.saves.join("Shop"), "a file").unwrap();
    let before = package(&g);
    let r = g.run("files", &[]);
    assert_eq!(r.said(), ["shop none - library", "ticket 1 none", "end"]);
    assert!(r.library.is_empty() && package(&g) == before && r.log.contains("why=no shop in this start: "), "{}", r.log);
}

/// A player without a network is no reason for a slow end or for a line about a fault.
#[test]
fn epic_without_a_network_ends_at_once() {
    for (how, script) in [("offline", "until shop\nsay ticket 1\nuntil ticket 1\nend 7"), ("silent", "until shop\nend 7")] {
        let r = game(Channel::Epic, script).run(how, &EPIC_START);
        let after = r.took.as_millis() as u64 - r.at("end");
        assert!(r.code == Some(7) && after < 1500 && r.log.is_empty(), "{how}: {after} ms after the end, {}", r.log);
    }
}

/// The child stands in a folder where everybody may write, and its program lies in one where many may. When a library
/// asks for another one by its name alone, Windows must look in neither.
#[cfg(windows)]
#[test]
fn no_library_from_the_folders_around() {
    let g = game(Channel::Steam, ASK);
    fs::copy(example("shop_helper.dll"), g.dir.path().join("beside.dll")).unwrap();
    let r = g.run("planted", &[]);
    for place in ["planted", "beside"] {
        assert!(r.library.contains(&format!("{place}.dll not loaded")), "{:?}", r.library);
    }
}

/// Steam's library loads Steam's own client from the folder of Steam, with LOAD_WITH_ALTERED_SEARCH_PATH, and the
/// client brings two more libraries from there (seen in the files of December 2026). That must go on working, and so must
/// the other common way: a library names the folder with SetDllDirectory and asks by name.
#[cfg(windows)]
#[test]
fn a_client_from_its_own_folder() {
    let g = game(Channel::Steam, ASK);
    let steam = g.dir.path().join("home/Steam");
    fs::create_dir(&steam).unwrap();
    for name in ["shop_client.dll", "shop_helper.dll"] {
        fs::copy(example(name), steam.join(name)).unwrap();
    }
    for how in ["client", "client-by-name"] {
        let r = g.run(how, &[]);
        assert!(r.library.contains(&"client says 7".to_string()), "{how}: {:?}", r.library);
    }
}

/// Signed, but not what it says it is.
#[test]
fn a_file_that_is_no_library() {
    let other = match () {
        _ if cfg!(windows) => Some(PathBuf::from(r"C:\Windows\System32\winmm.dll")),
        _ => ["/lib/x86_64-linux-gnu/libm.so.6", "/lib/aarch64-linux-gnu/libm.so.6"].map(PathBuf::from).into_iter().find(|p| p.exists()),
    };
    for (content, shop, ticket) in [
        (Some(b"not a library".to_vec()), "shop none - library", "ticket 1 none"),
        (other.map(|p| fs::read(p).unwrap()), "shop steam - library", "ticket 1 offline"),
    ] {
        let Some(content) = content else { continue };
        let g = game(Channel::Steam, ASK);
        let at = |n: &str| g.dir.path().join(n);
        fs::write(at("shop").join(shop_library(Channel::Steam, PLATFORM).unwrap()), content).unwrap();
        // Seal it again, as the studio's tool would.
        let mut record = Record::open(&fs::read(at("game/app.ignis")).unwrap(), &KEY.verifying_key()).unwrap();
        record.shop = Some(FileList::scan(&at("shop")).unwrap());
        fs::write(at("game/app.ignis"), record.seal(&KEY).unwrap()).unwrap();
        assert_eq!(g.run("", &[]).said(), [shop, ticket, "end"]);
    }
}

/// The shops' own libraries, on a computer where neither shop runs: IGNIS_REAL is a folder with the files as their
/// makers ship them. Everything must end by itself and soon, with an answer to each question.
#[test]
#[ignore = "needs the shops' own libraries"]
fn the_real_libraries() {
    let real = PathBuf::from(std::env::var_os("IGNIS_REAL").expect("IGNIS_REAL: a folder with the libraries"));
    let script = "until shop\nsay ticket 1\nuntil ticket 1\nsay unlock 2 first_win\nuntil unlock 2\nsay room K7QF-2M\nsleep 1500\nend 7";
    let mut ran = 0;
    for (channel, args) in [(Channel::Steam, &[][..]), (Channel::Epic, &[][..]), (Channel::Epic, &EPIC_START[..])] {
        let library = real.join(shop_library(channel, PLATFORM).unwrap());
        if !library.is_file() {
            eprintln!("not here: {}", library.display());
            continue;
        }
        ran += 1;
        let r = game_with(channel, script, &library).run("", args);
        eprintln!("  code {:?}, {:?} in all", r.code, r.took);
        let said = r.said();
        let no = |l: &str| ["offline", "refused", "busy"].iter().any(|c| l.ends_with(c));
        assert!(said[0].starts_with(if channel == Channel::Steam { "shop steam " } else { "shop epic " }), "{said:?}");
        assert!(said[1].starts_with("ticket 1 ") && no(said[1]) && said[2].starts_with("unlock 2 ") && no(said[2]), "{said:?}");
        assert_eq!((said[3..].to_vec(), r.code), (vec!["end"], Some(7)));
        // Epic's servers do not know this client. That they say so, and soon, shows that the way there and back works.
        let asked = channel == Channel::Epic && !args.is_empty();
        assert!(!asked || said[1] == "ticket 1 refused", "{said:?}");
        assert!(r.at("ticket") < 6000 && r.took < Duration::from_secs(12), "{:?} {:?}", r.lines, r.took);
        assert!(!r.log.contains("exit=") && !r.log.contains("hung"), "{}", r.log);
    }
    assert!(ran > 0, "no library in {}", real.display());
}
