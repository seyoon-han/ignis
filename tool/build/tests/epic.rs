//! `--channel epic`: the upload folder and the scripts. The stand-in browser plays Epic's upload tool: it prints
//! what it was started with.

mod common;
use common::{Input, manifest, write};
use ignis_build::Error;
use ignis_build::build::{Options, build};
use ignis_record::record::{Channel, Platform};
use serde_json::{Value, json};
use std::path::Path;
use std::process::{Command, Output};

const TOOL: &str = env!("CARGO_BIN_EXE_fake-runtime");
const PROGRAM: &str = if cfg!(windows) { "my-game.exe" } else { "my-game.app/Contents/MacOS/my-game" };
const HERE: Platform = if cfg!(windows) { Platform::Windows } else { Platform::Macos };

fn ids() -> Value {
    json!({ "organization": "o-aaaabbbbccccdddd", "product": "0123456789abcdef0123456789abcdef",
            "artifacts": { "windows": "aaaa1111aaaa1111aaaa1111aaaa1111", "macos": "MyGameMac" } })
}

/// A folder with a space and letters that are not in ASCII: many players' and studios' folders are like that.
fn built(launcher: bool) -> (Input, std::path::PathBuf) {
    let i = Input::new();
    let mut m = manifest();
    m["epic"] = ids();
    i.set_manifest(&m);
    let mut o = i.options();
    o.channel = Channel::Epic;
    o.out = i.path("Zoë builds");
    if launcher {
        write(&i.path("launcher"), "compiled");
        o.launchers = o.targets.iter().map(|p| (*p, i.path("launcher"))).collect();
    }
    build(&o).unwrap();
    let out = o.out.clone();
    (i, out)
}

fn script(out: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut c = if cfg!(windows) {
        let mut c = Command::new("powershell");
        c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]).arg(out.join("epic/upload-windows.ps1"));
        c
    } else {
        let mut c = Command::new("sh");
        c.arg(out.join("epic/upload-macos.sh"));
        c
    };
    c.args(args).env_remove("EPIC_CLIENT_ID").env_remove("EPIC_CLIENT_SECRET");
    // The stand-in ends with the code in this file of its working folder, else with 7.
    write(&out.join("work/exit-code"), "0");
    c.envs(env.iter().copied()).current_dir(out.join("work")).output().unwrap()
}

const KEYS: [(&str, &str); 2] = [("EPIC_CLIENT_ID", "xyzaTool"), ("EPIC_CLIENT_SECRET", "s3cr3t+/=")];

fn started_with(o: &Output) -> (Vec<String>, Value) {
    let text = String::from_utf8_lossy(&o.stdout);
    let v: Value = serde_json::from_str(text.trim()).unwrap_or_else(|e| panic!("{e}: {text}{}", String::from_utf8_lossy(&o.stderr)));
    (serde_json::from_value(v["args"].clone()).unwrap(), v["env"].clone())
}

#[test]
fn the_first_run_only_asks_what_is_there() {
    let (_i, out) = built(false);
    let artifact = if cfg!(windows) { "aaaa1111aaaa1111aaaa1111aaaa1111" } else { "MyGameMac" };
    let o = script(&out, &[TOOL], &KEYS);
    let (args, env) = started_with(&o);
    assert_eq!(
        args,
        [
            "-OrganizationId=o-aaaabbbbccccdddd",
            "-ProductId=0123456789abcdef0123456789abcdef",
            &format!("-ArtifactId={artifact}"),
            "-ClientId=xyzaTool",
            "-ClientSecretEnvVar=EPIC_CLIENT_SECRET",
            "-mode=ListBinaries",
        ]
    );
    assert_eq!(env["EPIC_CLIENT_SECRET"], KEYS[1].1);
    assert!(!out.join(format!("epic/cloud-{}", HERE.name())).exists());
}

#[test]
fn the_word_upload_sends_the_folder() {
    let (_i, out) = built(true);
    let o = script(&out, &[TOOL, "upload"], &KEYS);
    let (args, _) = started_with(&o);
    assert!(o.status.success());
    let get = |name: &str| {
        let found: Vec<_> = args.iter().filter_map(|a| a.strip_prefix(&format!("-{name}="))).collect();
        assert_eq!(found.len(), 1, "{name}: {args:?}");
        found[0].to_string()
    };
    let same = |name: &str, want: std::path::PathBuf| {
        assert_eq!(Path::new(&get(name)).canonicalize().unwrap(), want.canonicalize().unwrap(), "{name}")
    };
    assert_eq!(get("mode"), "UploadBinary");
    same("BuildRoot", out.join(HERE.name()));
    same("FileIgnoreList", out.join("epic/leave-out.txt"));
    assert_eq!(get("BuildVersion"), format!("7-1.2.0-{}", HERE.name()));
    assert_eq!((get("AppLaunch").as_str(), get("AppArgs").as_str()), (PROGRAM, ""));
    // Epic: the folder for temporary files must not be the upload folder.
    assert!(!Path::new(&get("CloudDir")).starts_with(out.join(HERE.name())));
    assert!(args.iter().all(|a| !a.contains(KEYS[1].1)), "the secret is on the command line: {args:?}");
    if cfg!(not(windows)) {
        same("FileAttributeList", out.join("epic/programs-macos.txt"));
        let list = std::fs::read_to_string(out.join("epic/programs-macos.txt")).unwrap();
        assert_eq!(list, "\"my-game.app/Contents/Frameworks/Runtime.app/Contents/MacOS/Runtime\" executable\n");
    }
}

#[test]
fn nothing_goes_up_by_mistake() {
    let (_i, out) = built(false);
    let mut runs = vec![
        (vec![], KEYS.to_vec(), "BuildPatchTool"),
        (vec![TOOL, "Upload"], KEYS.to_vec(), "second word"),
        (vec![TOOL, "publish"], KEYS.to_vec(), "second word"),
        (vec![TOOL], vec![KEYS[0]], "EPIC_CLIENT_SECRET"),
        (vec![TOOL], vec![KEYS[1]], "EPIC_CLIENT_ID"),
        // Without the launcher there is no game.
        (vec![TOOL, "upload"], KEYS.to_vec(), "compile the launcher first"),
    ];
    for (args, env, says) in runs.drain(..) {
        let o = script(&out, &args, &env);
        let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        assert!(!o.status.success() && text.contains(says), "{args:?}: {text}");
        assert!(!text.contains("\"args\""), "{args:?} started the tool");
    }
}

/// A refused upload must not look like a good one.
#[test]
fn the_exit_code_of_the_tool_is_the_code_of_the_script() {
    let (_i, out) = built(true);
    for what in ["list", "upload"] {
        let mut o = script(&out, &[TOOL, what], &KEYS);
        assert_eq!(o.status.code(), Some(0));
        let work = out.join("elsewhere");
        std::fs::create_dir_all(&work).unwrap();
        write(&work.join("exit-code"), "9");
        let mut c = if cfg!(windows) { Command::new("powershell") } else { Command::new("sh") };
        if cfg!(windows) {
            c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]).arg(out.join("epic/upload-windows.ps1"));
        } else {
            c.arg(out.join("epic/upload-macos.sh"));
        }
        o = c.args([TOOL, what]).envs(KEYS).current_dir(&work).output().unwrap();
        assert_eq!(o.status.code(), Some(9), "{what}");
    }
}

#[test]
fn the_ids_must_be_there() {
    let i = Input::new();
    let mut o = i.options();
    o.channel = Channel::Epic;
    let refused = |i: &Input, o: &Options| match build(o) {
        Err(Error::Option(why)) => {
            assert!(!i.path("out").exists());
            why
        }
        other => panic!("{:?}", other.map(|_| ())),
    };
    assert!(refused(&i, &o).contains("--channel epic needs \"epic\""));
    let mut m = manifest();
    m["epic"] = ids();
    m["epic"]["artifacts"].as_object_mut().unwrap().remove(HERE.name());
    i.set_manifest(&m);
    o.targets = vec![HERE];
    assert!(refused(&i, &o).contains(&format!("epic.artifacts.{} is not set", HERE.name())));
}

/// Nothing of one shop lies in the output for another one.
#[test]
fn each_channel_has_its_own_scripts() {
    let i = Input::new();
    let mut m = manifest();
    m["epic"] = ids();
    i.set_manifest(&m);
    for (channel, steam, epic) in [(Channel::Steam, true, false), (Channel::Epic, false, true), (Channel::Direct, false, false)] {
        let mut o = i.options();
        o.channel = channel;
        o.out = i.path(&format!("{channel:?}"));
        build(&o).unwrap();
        assert_eq!((o.out.join("steam").exists(), o.out.join("epic").exists()), (steam, epic), "{channel:?}");
    }
}
