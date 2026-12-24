//! Text files of the output: Steam scripts, macOS bundle description, Windows resources, launcher source.

use ignis_record::game::{Game, Steam};
use ignis_record::record::Platform;
use serde_json::json;

/// Steam's build script. `Preview` makes the first run upload nothing, and there is no `SetLive`: what
/// players get is switched by a person on Steam's site.
pub fn app_build(g: &Game, s: &Steam, targets: &[(Platform, u32)]) -> String {
    let depots: String =
        targets.iter().map(|(p, d)| format!("\t\t\"{d}\" \"depot_{}.vdf\"\n", p.name())).collect();
    format!(
        "\"AppBuild\"\n{{\n\t\"AppID\" \"{}\"\n\t\"Desc\" \"{} version {}\"\n\t\"Preview\" \"1\"\n\
         \t\"ContentRoot\" \"..\\\"\n\t\"BuildOutput\" \"..\\steam-output\\\"\n\t\"Depots\"\n\t{{\n{depots}\t}}\n}}\n",
        s.app_id, g.id, g.version
    )
}

pub fn depot_build(depot: u32, p: Platform) -> String {
    format!(
        "\"DepotBuild\"\n{{\n\t\"DepotID\" \"{depot}\"\n\t\"ContentRoot\" \"..\\{}\\\"\n\t\"FileMapping\"\n\t{{\n\
         \t\t\"LocalPath\" \"*\"\n\t\t\"DepotPath\" \".\"\n\t\t\"Recursive\" \"1\"\n\t}}\n\
         \t\"FileExclusion\" \"*.pdb\"\n\t\"FileExclusion\" \".DS_Store\"\n}}\n",
        p.name()
    )
}

fn xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn info_plist(g: &Game, min_os: &str) -> String {
    let text = |k: &str, v: &str| format!("\t<key>{k}</key>\n\t<string>{}</string>\n", xml(v));
    let mut s = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \
         \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n",
    );
    s += &text("CFBundleDevelopmentRegion", "en");
    s += &text("CFBundleDisplayName", &g.name);
    s += &text("CFBundleExecutable", g.program());
    s += &text("CFBundleIconFile", "icon.icns");
    s += &text("CFBundleIdentifier", &g.id);
    s += &text("CFBundleInfoDictionaryVersion", "6.0");
    s += &text("CFBundleName", &g.name);
    s += &text("CFBundlePackageType", "APPL");
    s += &text("CFBundleShortVersionString", &g.display_version);
    s += &text("CFBundleVersion", &g.version.to_string());
    s += &text("LSApplicationCategoryType", "public.app-category.games");
    s += &text("LSMinimumSystemVersion", min_os);
    s += "\t<key>NSHighResolutionCapable</key>\n\t<true/>\n</dict>\n</plist>\n";
    s
}

/// Name, version and icon of the launcher for Explorer and Task Manager. Compiled with Microsoft's rc.exe.
pub fn windows_resources(g: &Game) -> String {
    let mut v: Vec<&str> = g.display_version.split('.').collect();
    v.resize(4, "0");
    let v = v.join(",");
    let value = |k: &str, t: &str| format!("      VALUE \"{k}\", \"{t}\\0\"\n");
    // Without FileVersion .NET and PowerShell show none of the others.
    let strings = value("FileDescription", &g.name)
        + &value("FileVersion", &g.display_version)
        + &value("InternalName", g.program())
        + &value("ProductName", &g.name)
        + &value("ProductVersion", &g.display_version)
        + &value("OriginalFilename", &format!("{}.exe", g.program()));
    format!(
        "#pragma code_page(65001)\n1 ICON \"icon.ico\"\n1 VERSIONINFO\nFILEVERSION {v}\nPRODUCTVERSION {v}\n\
         FILEOS 0x40004L\nFILETYPE 0x1L\nBEGIN\n  BLOCK \"StringFileInfo\"\n  BEGIN\n    BLOCK \"040904b0\"\n    BEGIN\n\
         {strings}    END\n  END\n  BLOCK \"VarFileInfo\"\n  BEGIN\n    VALUE \"Translation\", 0x409, 1200\n  END\nEND\n"
    )
}

/// The launcher as a Cargo workspace of its own. The files are the ones this tool was compiled from.
pub fn launcher_source(g: &Game, publisher: &str) -> Vec<(&'static str, String)> {
    let identity = serde_json::json!({ "id": g.id, "publisher": publisher });
    let workspace = "[workspace]\nresolver = \"2\"\nmembers = [\"launcher\", \"record\", \"pack\"]\n\n[profile.release]\n\
                     lto = \"thin\"\ncodegen-units = 1\nstrip = true\npanic = \"abort\"\n";
    // The stand-ins at its end are for the tests of this folder.
    let launcher = include_str!("../../launcher/Cargo.toml").split("\n# Stand-ins").next().expect("a first part");
    let mut files = vec![
        ("Cargo.toml", workspace.to_string()),
        ("Cargo.lock", include_str!("../launcher.lock").to_string()),
        // Also for a build by hand from this folder: the program must not need vcruntime140.dll.
        (".cargo/config.toml", "[target.'cfg(windows)']\nrustflags = [\"-Ctarget-feature=+crt-static\"]\n".to_string()),
        ("launcher/identity.json", format!("{identity}\n")),
        ("launcher/Cargo.toml", launcher.to_string()),
        ("record/Cargo.toml", include_str!("../../record/Cargo.toml").to_string()),
        ("pack/Cargo.toml", include_str!("../../pack/Cargo.toml").to_string()),
        ("launcher.rc", windows_resources(g)),
    ];
    macro_rules! source {
        ($($to:literal <- $from:literal),+ $(,)?) => { $(files.push(($to, include_str!($from).to_string()));)+ };
    }
    source! {
        "launcher/build.rs" <- "../../launcher/build.rs",
        "launcher/src/main.rs" <- "../../launcher/src/main.rs",
        "launcher/src/lib.rs" <- "../../launcher/src/lib.rs",
        "launcher/src/app_switches.rs" <- "../../launcher/src/app_switches.rs",
        "launcher/src/dialog.rs" <- "../../launcher/src/dialog.rs",
        "launcher/src/rights.rs" <- "../../launcher/src/rights.rs",
        "launcher/src/shop.rs" <- "../../launcher/src/shop.rs",
        "launcher/src/shop/epic.rs" <- "../../launcher/src/shop/epic.rs",
        "launcher/src/shop/child.rs" <- "../../launcher/src/shop/child.rs",
        "launcher/src/shop/library.rs" <- "../../launcher/src/shop/library.rs",
        "launcher/src/shop/link.rs" <- "../../launcher/src/shop/link.rs",
        "launcher/src/shop/steam.rs" <- "../../launcher/src/shop/steam.rs",
        "launcher/src/shop/words.rs" <- "../../launcher/src/shop/words.rs",
        "launcher/src/system.rs" <- "../../launcher/src/system.rs",
        "record/src/lib.rs" <- "../../record/src/lib.rs",
        "record/src/bundle.rs" <- "../../record/src/bundle.rs",
        "record/src/files.rs" <- "../../record/src/files.rs",
        "record/src/game.rs" <- "../../record/src/game.rs",
        "record/src/record.rs" <- "../../record/src/record.rs",
        "pack/src/lib.rs" <- "../../pack/src/lib.rs",
        "pack/src/manifest.rs" <- "../../pack/src/manifest.rs",
        "pack/src/signed.rs" <- "../../pack/src/signed.rs",
    }
    files
}

/// `update.json`: what the browser reads at the address in `"update"` of `ignis.game.json`. The package lies in the
/// same folder as this file. The browser takes nothing that has another size or hash, or an older version.
pub fn update_file(game: &Game, package: &str, bytes: u64, sha256: &[u8; 32]) -> String {
    let entry = json!({ "version": game.version.to_string(), "src": package, "size": bytes, "sha256": hex::encode(sha256) });
    format!("{:#}\n", json!({ "versions": [entry] }))
}

pub const NEXT_STEPS: &str = "\
Before upload
=============

1. Compile the launcher (this folder), once per id and publisher key. An update of the game does not
   need a new launcher.
     macOS:   cargo build --release --locked
     Windows: rc /fo launcher.res launcher.rc
              cargo rustc --release --locked -p ignis-launcher --bin ignis-launcher -- -C link-arg=launcher.res
   Set this first, or the program will contain folder names of your PC:
     RUSTFLAGS=--remap-path-prefix=<Cargo home>=/cargo --remap-path-prefix=<this folder>=/src
   Two compilations give the same bytes only with the same path for Cargo's target folder.
2. macOS only: sign the runtime with your own Developer ID first and put the signed runtime into the
   runtime slot. Signing changes the files, and the launcher checks every one of them.
   `ignis build` writes the game's name and icon into its copy of the runtime; give it the same identity
   with --sign-macos IDENTITY, so that it can sign the runtime's app again. It signs the shop's library
   (--shop-library-macos) with it as well: macOS loads none that another team signed.
3. Run `ignis build` again with --launcher-windows FILE and --launcher-macos FILE.
4. Sign the launcher (Windows) and the finished .app from the outside, without --deep (macOS).
   macOS: then notarize and staple.
5. Steam: remove \"Preview\" from steam/app_build.vdf when its output looks right.
   Epic: epic/upload-<system> shows the builds that are there; with the word \"upload\" behind it, it uploads.
";
