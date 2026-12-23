//! The Ignis browser on the developer's computer: where it is and which Chromium it is.

use std::path::{Path, PathBuf};
use std::process::Command;

fn usual_places() -> Vec<PathBuf> {
    let mut all = vec![];
    if cfg!(target_os = "macos") {
        all.push(PathBuf::from("/Applications/Ignis.app"));
        all.extend(std::env::var_os("HOME").map(|h| Path::new(&h).join("Applications/Ignis.app")));
    } else if cfg!(windows) {
        for base in ["LOCALAPPDATA", "ProgramFiles"] {
            // chrome.exe: older builds.
            for name in [r"Ignis\Application\ignis.exe", r"Ignis\Application\chrome.exe"] {
                all.extend(std::env::var_os(base).map(|b| Path::new(&b).join(name)));
            }
        }
    }
    all
}

/// The program to start: what `--browser` or `IGNIS_BROWSER` names (the app or the program in it), else
/// the installed Ignis.
pub fn find(given: Option<&Path>) -> Result<PathBuf, String> {
    let named = given.map(Path::to_path_buf).or_else(|| std::env::var_os("IGNIS_BROWSER").map(PathBuf::from));
    let places = named.clone().map_or_else(usual_places, |p| vec![p]);
    let found = places.iter().filter_map(|p| program(p)).next();
    found.ok_or_else(|| match named {
        Some(p) => format!("no program at {}", p.display()),
        None => {
            let looked: Vec<String> = places.iter().map(|p| p.display().to_string()).collect();
            format!("Ignis is not installed (looked at {})", looked.join(", "))
        }
    })
}

fn program(path: &Path) -> Option<PathBuf> {
    let path = std::path::absolute(path).ok()?;
    if path.extension().is_some_and(|e| e == "app") {
        let inside = path.join("Contents/MacOS").join(path.file_stem()?);
        return inside.is_file().then_some(inside);
    }
    path.is_file().then_some(path)
}

/// The `.app` around a program on macOS.
pub fn app_of(program: &Path) -> Option<&Path> {
    program.ancestors().find(|a| a.extension().is_some_and(|e| e == "app"))
}

/// One value of the app's `Info.plist` (macOS).
pub fn plist(app: &Path, key: &str) -> Option<String> {
    let out = Command::new("/usr/bin/plutil")
        .args(["-extract", key, "raw", "-o", "-"])
        .arg(app.join("Contents/Info.plist"))
        .output()
        .ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// For example "159.0.8154.113".
pub fn version(program: &Path) -> Option<String> {
    let looks = |v: &str| v.split('.').count() == 4 && v.split('.').all(|n| n.parse::<u32>().is_ok());
    if let Some(app) = app_of(program) {
        return plist(app, "CFBundleShortVersionString").filter(|v| looks(v));
    }
    // On Windows the program's folder holds one folder with the version as its name.
    let beside = std::fs::read_dir(program.parent()?).ok()?;
    let mut all: Vec<String> = beside.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    all.retain(|v| looks(v));
    all.sort_by_key(|v| v.split('.').map(|n| n.parse::<u32>().unwrap_or(0)).collect::<Vec<_>>());
    all.pop()
}
