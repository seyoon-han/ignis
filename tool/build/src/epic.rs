//! The scripts for Epic's upload tool, BuildPatchTool. It has no dry run, so the first run of a script only asks
//! which builds are there: that proves the ids and the key and changes nothing. What players get is switched by a
//! person in the Developer Portal.

use ignis_record::files::FileList;
use ignis_record::game::{Epic, Game};
use ignis_record::record::Platform;

/// Files that the Finder writes on its own. Everything else in the upload folder belongs to the game.
pub const LEAVE_OUT: &str = "W\"*.DS_Store\"\n";

/// Epic takes a version once per artifact, whatever the system, and no spaces in it.
fn version(g: &Game, p: Platform) -> String {
    format!("{}-{}-{}", g.version, g.display_version, p.name())
}

/// What the Epic launcher starts, seen from the upload folder.
fn program(g: &Game, p: Platform) -> String {
    match p {
        Platform::Windows => format!("{}.exe", g.program()),
        Platform::Macos => format!("{0}.app/Contents/MacOS/{0}", g.program()),
    }
}

/// Epic marks only the program that it starts itself. The others have to be named, or macOS starts none of them.
pub fn programs(g: &Game, p: Platform, files: &FileList) -> String {
    let own = program(g, p);
    let others = files.files.iter().filter(|f| p == Platform::Macos && f.executable && f.path != own);
    others.map(|f| format!("\"{}\" executable\n", f.path)).collect()
}

/// Name and text. A macOS build goes up from a Mac or from Linux: a Windows disk keeps neither links nor the marks
/// of programs.
pub fn scripts(g: &Game, e: &Epic, p: Platform, artifact: &str) -> Vec<(String, String)> {
    let fill = |text: &str| {
        text.replace("@ID@", &g.id)
            .replace("@VERSION@", &format!("{} ({})", g.version, g.display_version))
            .replace("@PLATFORM@", p.name())
            .replace("@ORGANIZATION@", &e.organization)
            .replace("@PRODUCT@", &e.product)
            .replace("@ARTIFACT@", artifact)
            .replace("@PROGRAM@", &program(g, p))
            .replace("@BUILD@", &version(g, p))
    };
    let mut out = vec![(format!("upload-{}.sh", p.name()), fill(include_str!("epic/upload.sh")))];
    if p == Platform::Windows {
        out.push((format!("upload-{}.ps1", p.name()), fill(include_str!("epic/upload.ps1"))));
    }
    out
}
