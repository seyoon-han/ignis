//! A small game and a placeholder runtime for both systems.
#![allow(dead_code)]

use ignis_build::advisories::Advisories;
use ignis_build::build::Options;
use ignis_record::record::{Channel, Platform};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

pub const RUNTIME: &str = "159.0.8154.113";
pub const PROGRAM: &str = "Runtime.app/Contents/MacOS/Runtime";

pub struct Input {
    pub dir: TempDir,
}

pub fn write(p: &Path, data: impl AsRef<[u8]>) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, data).unwrap();
}

pub fn png(size: u32) -> Vec<u8> {
    let mut out = vec![];
    let mut e = png::Encoder::new(&mut out, size, size);
    e.set_color(png::ColorType::Rgb);
    let data: Vec<u8> =
        (0..size * size).flat_map(|i| [(i % size / 4) as u8, (i / size / 4) as u8, 90]).collect();
    e.write_header().unwrap().write_image_data(&data).unwrap();
    out
}

pub fn manifest() -> Value {
    json!({
        "format": 1, "id": "com.studio.my-game", "name": "Cats & 용", "version": 7, "display_version": "1.2.0",
        "icon": "icon.png", "runtime": RUNTIME, "servers": ["https://match.studio.com", "wss://play.studio.com"],
        "graphics": "game", "guard": "signed",
        "steam": {"app_id": 480, "depots": {"windows": 481, "macos": 482}}
    })
}

pub fn key_file(game: &str, key: [u8; 32]) -> String {
    format!("ignis-game-key-1 {game} {}\n", hex::encode(key))
}

impl Input {
    pub fn new() -> Self {
        let i = Self { dir: TempDir::new().unwrap() };
        i.web("index.html", "<script type=module src=js/main.js></script>");
        i.web("js/main.js", "export const token = await login();");
        i.web("core.wasm", (0..3_000_000u32).map(|n| (n.wrapping_mul(n) >> 7) as u8).collect::<Vec<_>>());
        write(&i.path("icon.png"), png(512));
        i.set_manifest(&manifest());
        write(&i.path("my-game.secret"), key_file("com.studio.my-game", [42; 32]));

        let info = |platform: &str, program: &str| {
            json!({"version": RUNTIME, "platform": platform, "program": program, "released": "2026-12-08",
                   "min_os": if platform == "macos" { "12.0" } else { "10.0" }, "placeholder": true})
        };
        write(&i.runtime("windows/runtime.json"), info("windows", "runtime.exe").to_string());
        write(&i.runtime("windows/files/runtime.exe"), "placeholder, not a program");
        write(&i.runtime("windows/files/locales/en-US.pak"), "placeholder");
        write(&i.runtime("macos/runtime.json"), info("macos", PROGRAM).to_string());
        let fake = i.runtime("macos/files").join(PROGRAM);
        fs::create_dir_all(fake.parent().unwrap()).unwrap();
        fs::copy(env!("CARGO_BIN_EXE_fake-runtime"), &fake).unwrap();
        write(&i.runtime("macos/files/Runtime.app/Contents/Info.plist"), RUNTIME_PLIST);
        i
    }
    pub fn path(&self, p: &str) -> PathBuf {
        self.dir.path().join(p)
    }
    pub fn runtime(&self, p: &str) -> PathBuf {
        self.path("runtimes").join(RUNTIME).join(p)
    }
    pub fn web(&self, name: &str, data: impl AsRef<[u8]>) {
        write(&self.path("web").join(name), data);
    }
    pub fn set_manifest(&self, v: &Value) {
        write(&self.path("ignis.game.json"), v.to_string());
    }
    pub fn options(&self) -> Options {
        Options {
            web: self.path("web"),
            game: self.path("ignis.game.json"),
            runtimes: self.path("runtimes"),
            out: self.path("out"),
            key: self.path("my-game.secret"),
            targets: if cfg!(windows) {
                vec![Platform::Windows]
            } else {
                vec![Platform::Windows, Platform::Macos]
            },
            channel: Channel::Steam,
            advisories: Some(Advisories { format: 1, published: "2026-12-20".into(), critical: vec![] }),
            accept_vulnerable: None,
            allowed_findings: vec![],
            launchers: BTreeMap::new(),
            shop_libraries: BTreeMap::new(),
            sign_macos: None,
        }
    }
}

const RUNTIME_PLIST: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>Runtime</string>
<key>CFBundleIdentifier</key><string>org.example.runtime</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleName</key><string>Runtime</string>
</dict></plist>
"#;
