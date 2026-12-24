//! `ignis build <folder>`: everything that the long form of `ignis build` wants, taken from the game
//! folder and the installed browser. The launcher is compiled here when none is given.

use crate::build::{Options, build};
use crate::{At, Error, Result, browser, check, engine, scaffold};
use ignis_record::game::Game;
use ignis_record::record::{Channel, Platform};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// What the command line said; the rest is filled in.
#[derive(Default)]
pub struct Given {
    pub sign_macos: Option<String>,
    pub runtimes: Option<PathBuf>,
    pub browser: Option<PathBuf>,
    pub out: Option<PathBuf>,
    pub target: Option<Platform>,
    pub channel: Option<Channel>,
    pub launcher: Option<PathBuf>,
    pub shop_library: Option<PathBuf>,
    pub fetch: bool,
    /// The `ignis.game.json` of a web export, where it is not the one in `<folder>-ignis/`.
    pub game: Option<PathBuf>,
}

pub struct Ready {
    /// Holds `ignis.game.json`; for an export, the folder beside it.
    pub project: PathBuf,
    /// The folder named is a finished web export.
    pub export: bool,
    pub options: Options,
    /// Made while the launcher was prepared, so the final build does not see it as new.
    pub key_is_new: bool,
    /// The program that the player starts.
    pub program: PathBuf,
    /// The signed package inside it: what a player who has the browser installs.
    pub package: PathBuf,
}

fn refuse<T>(why: impl Into<String>) -> Result<T> {
    Err(Error::Option(why.into()))
}

pub fn prepare(folder: &Path, given: Given) -> Result<Ready> {
    let settings = given.game.as_deref().map(settings_folder).transpose()?;
    let project = engine::open_at(folder, given.fetch, settings.as_deref())?;
    if let Some((_, changes)) = &project.fitted {
        changes.iter().for_each(|c| println!("fitted: {c}"));
        if !changes.is_empty() {
            println!("  (on a copy, {}: your files are not changed)", project.web.display());
        }
    }
    if project.export {
        adopt(&project, &given)?;
    }
    // The key is made beside the settings: a repository there must not take it in.
    let ignore = project.dir.join(".gitignore");
    if settings.is_some() && !ignore.exists() {
        fs::write(&ignore, IGNORE).at(&ignore)?;
    }
    let (dir, web) = (project.dir.clone(), project.web.clone());
    let shown = if project.export { "" } else { "web/" };
    let found = check::check_web(&dir, &web, shown, true);
    let errors: Vec<String> = found.iter().filter(|f| f.error).map(|f| format!("  {}: {}", f.at, f.what)).collect();
    if !errors.is_empty() {
        return refuse(format!("this game would not work as a program. Mend this first (`ignis check` tells it again):\n{}", errors.join("\n")));
    }
    let manifest = dir.join("ignis.game.json");
    let game = Game::parse(&fs::read(&manifest).at(&manifest)?)?;
    let platform = match given.target {
        Some(p) => p,
        None if cfg!(windows) => Platform::Windows,
        None if cfg!(target_os = "macos") => Platform::Macos,
        None => return refuse("a program is built on Windows or macOS"),
    };
    let channel = given.channel.unwrap_or(Channel::Direct);
    let out = given.out.clone().unwrap_or_else(|| dir.join("dist").join(format!("v{}", game.version)));
    if fs::symlink_metadata(&out).is_ok() {
        let why = format!(
            "{} exists already. For a new release raise \"version\" in ignis.game.json; to build version {} again, delete that folder",
            out.display(),
            game.version
        );
        return refuse(why);
    }
    fs::create_dir_all(out.parent().unwrap_or(&dir)).at(&out)?;
    let runtimes = match given.runtimes.clone().or_else(|| std::env::var_os("IGNIS_RUNTIMES").map(PathBuf::from)) {
        Some(r) => r,
        None if dir.join("runtimes").is_dir() => dir.join("runtimes"),
        None => from_browser(&dir, &game, platform, given.browser.as_deref())?,
    };
    let list = runtimes.join("advisories.json");
    let advisories = match fs::read(&list) {
        Ok(data) => Some(crate::advisories::Advisories::parse(&data)?),
        Err(_) => None,
    };
    let options = Options {
        web,
        game: manifest,
        runtimes,
        out,
        key: dir.join(format!("{}.secret", game.program())),
        targets: vec![platform],
        channel,
        advisories,
        accept_vulnerable: None,
        allowed_findings: vec![],
        launchers: BTreeMap::new(),
        shop_libraries: given.shop_library.iter().map(|f| (platform, f.clone())).collect(),
        sign_macos: given.sign_macos.clone(),
    };
    let (launcher, key_is_new) = match given.launcher {
        Some(l) => (l, false),
        None => compile_launcher(&dir, &options, platform)?,
    };
    let program = match platform {
        Platform::Macos => options.out.join("macos").join(format!("{}.app", game.program())),
        Platform::Windows => options.out.join("windows").join(format!("{}.exe", game.program())),
    };
    let package = match platform {
        Platform::Macos => program.join("Contents/Resources/game/game.swbn"),
        Platform::Windows => options.out.join("windows/game/game.swbn"),
    };
    let options = Options { launchers: BTreeMap::from([(platform, launcher)]), ..options };
    Ok(Ready { project: dir, export: project.export, options, key_is_new, program, package })
}

const IGNORE: &str = "*.secret\n.ignis/\ndist/\n";

/// The folder of the file that `--game` names.
fn settings_folder(file: &Path) -> Result<PathBuf> {
    if file.file_name() != Some("ignis.game.json".as_ref()) || !file.is_file() {
        return refuse(format!("--game {}: give the ignis.game.json of this game", file.display()));
    }
    let file = std::path::absolute(file).at(file)?;
    Ok(file.parent().unwrap_or(Path::new(".")).to_path_buf())
}

/// The folder beside an export: `ignis.game.json` and an icon, written once, then the developer's to change.
fn adopt(project: &engine::Project, given: &Given) -> Result<()> {
    let dir = &project.dir;
    let manifest = dir.join("ignis.game.json");
    if manifest.exists() {
        return Ok(());
    }
    let page = engine::page_of(&project.source).unwrap_or_else(|| "index.html".into());
    let text = fs::read_to_string(project.source.join(&page)).unwrap_or_default();
    let folder = project.source.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let (names, icon) = engine::declared(&project.source, &text);
    // A name a program can carry: what the web app manifest says, else the page's title.
    let title = names.into_iter().find(|n| fits(n)).or_else(|| title_of(&text));
    // "build" or "dist" says nothing about the game; its page's title does.
    let generic = ["build", "builds", "dist", "export", "web", "webgl", "html5", "public", "out", "output", "release"];
    let generic = generic.contains(&folder.to_ascii_lowercase().as_str());
    let id_from = match &title {
        Some(t) if generic => t.clone(),
        _ => folder.clone(),
    };
    let name = title.unwrap_or(folder);
    let runtime = runtime_here(given)?;
    let (json, name) = scaffold::manifest(&id_from, &name, &page, &runtime)?;
    fs::create_dir_all(dir).at(dir)?;
    let put = |file: &str, data: &[u8]| {
        let path = dir.join(file);
        if path.exists() { Ok(()) } else { fs::write(&path, data).at(&path) }
    };
    let icon = match icon {
        Some(png) => png,
        None => scaffold::icon()?,
    };
    put("icon.png", &icon)?;
    put(".gitignore", IGNORE.as_bytes())?;
    put("ignis.game.json", json.as_bytes())?;
    println!("a new folder for this export: {}", dir.display());
    println!("  it holds the settings of \"{name}\" (ignis.game.json), the icon and, after this build, the signing key.");
    println!("  Keep it. Export into the same place as before; for a release raise \"version\" there.");
    Ok(())
}

/// A name that a program on both systems can carry.
fn fits(name: &str) -> bool {
    let not = ['&', '<', '>', '{', ':', '/', '\\', '"', '?', '*', '|'];
    !name.is_empty() && !name.contains(not) && name.chars().count() <= 60
}

/// The page's title, without the engine's words in it, and without a subtitle where the whole cannot be a name.
fn title_of(page: &str) -> Option<String> {
    let start = page.find("<title>")? + 7;
    let title = &page[start..start + page[start..].find("</title>")?];
    let title = title.rsplit('|').next().unwrap_or(title).trim();
    let mut title = title.trim_start_matches("Unity WebGL Player").trim_start_matches("Unity Web Player").trim();
    if !fits(title) {
        let cuts = [":", " - ", " \u{2013} ", " \u{2014} "];
        let cut = cuts.iter().filter_map(|c| title.find(c)).min();
        title = title[..cut.unwrap_or(title.len())].trim();
    }
    fits(title).then(|| title.to_string())
}

/// The version of the runtime that this build will use.
fn runtime_here(given: &Given) -> Result<String> {
    let runtimes = given.runtimes.clone().or_else(|| std::env::var_os("IGNIS_RUNTIMES").map(PathBuf::from));
    if let Some(dir) = runtimes {
        let versions: Vec<String> = fs::read_dir(&dir)
            .at(&dir)?
            .flatten()
            .filter(|e| e.path().is_dir())
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        return match versions.as_slice() {
            [one] => Ok(one.clone()),
            _ => refuse(format!("{} holds {} runtimes: write ignis.game.json with the \"runtime\" you want", dir.display(), versions.len())),
        };
    }
    let program = browser::find(given.browser.as_deref()).map_err(|why| {
        Error::Runtime(format!("{why}. Install it, or give --browser PATH (the app or its program), or --runtimes DIR"))
    })?;
    browser::version(&program)
        .ok_or_else(|| Error::Runtime(format!("the version of {} cannot be read: give --runtimes DIR", program.display())))
}

/// A runtimes folder made of the installed browser: for the developer's own builds.
fn from_browser(dir: &Path, game: &Game, platform: Platform, named: Option<&Path>) -> Result<PathBuf> {
    let here = if cfg!(windows) { Platform::Windows } else { Platform::Macos };
    if platform != here {
        return refuse(format!(
            "no runtime for {}: build on that system, or give --runtimes DIR with <version>/{}/ in it",
            platform.name(),
            platform.name()
        ));
    }
    let program = browser::find(named).map_err(|why| {
        Error::Runtime(format!("{why}. Install it, or give --browser PATH (the app or its program), or --runtimes DIR"))
    })?;
    let Some(version) = browser::version(&program) else {
        return Err(Error::Runtime(format!("the version of {} cannot be read: give --runtimes DIR", program.display())));
    };
    if version != game.runtime {
        return refuse(format!(
            "ignis.game.json says \"runtime\": \"{}\", the browser here is {version}: change it to \"{version}\", or give --runtimes DIR with {}",
            game.runtime, game.runtime
        ));
    }
    let root = dir.join(".ignis").join("runtimes");
    let to = root.join(&version).join(platform.name());
    // The copy is made once for one browser.
    let written = fs::metadata(&program).and_then(|m| m.modified()).at(&program)?;
    let mark = format!("{} {:?}", program.display(), written);
    if fs::read_to_string(to.join("from")).is_ok_and(|m| m == mark) {
        return Ok(root);
    }
    if to.exists() {
        fs::remove_dir_all(&to).at(&to)?;
    }
    let files = to.join("files");
    fs::create_dir_all(&files).at(&files)?;
    let (inside, min_os) = if let Some(app) = browser::app_of(&program) {
        // A clone on the same disk takes no space; `-R` alone where clones are not possible.
        let copied = |flags: &str| Command::new("/bin/cp").arg(flags).arg(app).arg(&files).status().is_ok_and(|s| s.success());
        if !copied("-Rc") && !copied("-R") {
            return Err(Error::Runtime(format!("{} could not be copied", app.display())));
        }
        let name = app.file_name().unwrap_or_default().to_string_lossy();
        let inside = program.strip_prefix(app).unwrap_or(&program).to_string_lossy();
        (format!("{name}/{inside}"), browser::plist(app, "LSMinimumSystemVersion").unwrap_or_else(|| "12.0".into()))
    } else {
        let folder = program.parent().unwrap_or(Path::new("."));
        let name = program.file_name().unwrap_or_default().to_string_lossy().into_owned();
        fs::copy(&program, files.join(&name)).at(&program)?;
        copy_tree(&folder.join(&version), &files.join(&version))?;
        // The installer puts the trust list of games beside the browser's program: without it no program starts.
        let trust = folder.join("ignis-iwa-trust");
        if !trust.is_file() {
            let why = format!("{} is missing, so the program would not start: install Ignis again, or give --runtimes DIR", trust.display());
            return Err(Error::Runtime(why));
        }
        fs::copy(&trust, files.join("ignis-iwa-trust")).at(&trust)?;
        (name, "10.0".into())
    };
    let info = serde_json::json!({ "version": version, "platform": platform.name(), "program": inside,
        "released": date(written), "min_os": min_os });
    let json = to.join("runtime.json");
    fs::write(&json, info.to_string()).at(&json)?;
    let from = to.join("from");
    fs::write(&from, mark).at(&from)?;
    println!("runtime: a copy of the browser installed here ({})", program.display());
    Ok(root)
}

/// Everything but the installer's own folder.
fn copy_tree(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to).at(to)?;
    for e in fs::read_dir(from).at(from)? {
        let e = e.at(from)?;
        if e.file_name() == "Installer" {
            continue;
        }
        let target = to.join(e.file_name());
        if e.file_type().at(&e.path())?.is_dir() {
            copy_tree(&e.path(), &target)?;
        } else {
            fs::copy(e.path(), &target).at(&target)?;
        }
    }
    Ok(())
}

/// "2026-12-22" of a time, in UTC.
fn date(t: std::time::SystemTime) -> String {
    let days = t.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64 / 86400);
    // Civil date from days since 1970 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{:04}-{m:02}-{d:02}", yoe + era * 400 + i64::from(m <= 2))
}

/// The launcher holds the game's id and key, so it is compiled for each game, from source that a first
/// build writes.
fn compile_launcher(dir: &Path, options: &Options, platform: Platform) -> Result<(PathBuf, bool)> {
    let cargo = cargo().ok_or_else(|| {
        let flag = platform.name();
        Error::Option(format!(
            "the program's launcher is compiled for your game, which needs Rust: install it from https://rustup.rs and run this again (or give --launcher-{flag} FILE)"
        ))
    })?;
    let work = dir.join(".ignis").join(format!("launcher-{}", platform.name()));
    if work.exists() {
        fs::remove_dir_all(&work).at(&work)?;
    }
    fs::create_dir_all(&work).at(&work)?;
    let first = Options {
        out: work.join("source"),
        web: options.web.clone(),
        game: options.game.clone(),
        runtimes: options.runtimes.clone(),
        key: options.key.clone(),
        targets: options.targets.clone(),
        channel: options.channel,
        advisories: options.advisories.clone(),
        accept_vulnerable: None,
        allowed_findings: vec![],
        launchers: BTreeMap::new(),
        shop_libraries: options.shop_libraries.clone(),
        sign_macos: options.sign_macos.clone(),
    };
    let (_, key_is_new) = build(&first)?;
    let source = work.join("source").join("launcher-src");
    let data = std::env::var_os("LOCALAPPDATA").filter(|_| cfg!(windows)).map(PathBuf::from);
    let target = launcher_target(&std::path::absolute(dir).at(dir)?, data);
    if !target.ends_with("launcher-target") {
        println!("note: the project lies deep, so the launcher is compiled in {}", target.display());
    }
    println!("compiling the launcher (the first time takes a minute or two)");
    // Without this the program would hold the names of folders of this computer.
    let home = std::env::var_os("CARGO_HOME").map(PathBuf::from).or_else(|| home().map(|h| h.join(".cargo")));
    let mut flags = format!("--remap-path-prefix={}=/src", source.display());
    if let Some(h) = home {
        flags += &format!("\x1f--remap-path-prefix={}=/cargo", h.display());
    }
    flags += &format!("\x1f--remap-path-prefix={}=/target", target.display());
    // A player's computer may lack Microsoft's C library (vcruntime140.dll): it goes into the program.
    if platform == Platform::Windows {
        flags += "\x1f-Ctarget-feature=+crt-static";
    }
    let mut c = Command::new(&cargo);
    let resources = cfg!(windows)
        && platform == Platform::Windows
        && Command::new(rc()).args(["/nologo", "/fo", "launcher.res", "launcher.rc"]).current_dir(&source).status().is_ok_and(|s| s.success());
    if resources {
        c.args(["rustc", "--release", "--locked", "-p", "ignis-launcher", "--bin", "ignis-launcher"]);
    } else {
        c.args(["build", "--release", "--locked"]);
        if cfg!(windows) {
            println!("note: rc.exe of the Windows SDK was not found: the program has no name and icon of its own in Explorer");
        }
    }
    c.arg("--manifest-path").arg(source.join("Cargo.toml")).arg("--target-dir").arg(&target).env("CARGO_ENCODED_RUSTFLAGS", flags);
    if resources {
        c.args(["--", "-C"]).arg(format!("link-arg={}", source.join("launcher.res").display()));
    }
    let done = c.output().at(&cargo)?;
    if !done.status.success() {
        let said = String::from_utf8_lossy(&done.stderr);
        let lines: Vec<&str> = said.lines().collect();
        let last = lines[lines.len().saturating_sub(15)..].join("\n");
        return refuse(format!("the launcher did not compile (is your Rust current? `rustup update`):\n{last}"));
    }
    let file = if cfg!(windows) { "ignis-launcher.exe" } else { "ignis-launcher" };
    Ok((target.join("release").join(file), key_is_new))
}

/// Where cargo compiles the launcher. Microsoft's linker takes no path of more than 260 characters, and the files below this folder take
/// about 130 of them: for a project that lies deep it is below the user's own data folder (`data`, on Windows) instead.
fn launcher_target(dir: &Path, data: Option<PathBuf>) -> PathBuf {
    let here = dir.join(".ignis").join("launcher-target");
    match data {
        Some(data) if here.as_os_str().len() > 124 => {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            std::hash::Hash::hash(dir, &mut h);
            data.join("Ignis").join("lt").join(format!("{:016x}", std::hash::Hasher::finish(&h)))
        }
        _ => here,
    }
}

/// Microsoft's rc.exe: on PATH in a Developer PowerShell, else the newest in the Windows SDK that came with
/// the build tools.
fn rc() -> PathBuf {
    if Command::new("rc").arg("/?").output().is_ok() {
        return "rc".into();
    }
    let kits = std::env::var_os("ProgramFiles(x86)").map(|p| PathBuf::from(p).join("Windows Kits").join("10").join("bin"));
    let versions = kits.and_then(|k| fs::read_dir(k).ok()).into_iter().flatten().flatten();
    let mut found: Vec<PathBuf> = versions.map(|e| e.path().join("x64").join("rc.exe")).filter(|p| p.is_file()).collect();
    found.sort();
    found.pop().unwrap_or_else(|| "rc".into())
}

fn home() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

fn cargo() -> Option<PathBuf> {
    let name = if cfg!(windows) { "cargo.exe" } else { "cargo" };
    let named = std::env::var_os("CARGO").map(PathBuf::from);
    let path = std::env::var_os("PATH").unwrap_or_default();
    let on_path = std::env::split_paths(&path).map(|d| d.join(name)).find(|p| p.is_file());
    named.or(on_path).or_else(|| home().map(|h| h.join(".cargo/bin").join(name)).filter(|p| p.is_file()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_new_game_has_the_name_and_icon_that_its_site_declares() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("icons")).unwrap();
        let png = crate::scaffold::icon().unwrap();
        std::fs::write(dir.path().join("icons/big.png"), &png).unwrap();
        std::fs::write(dir.path().join("icons/site.webmanifest"), r#"{"name":"Fjord 84","short_name":"Fjord",
            "icons":[{"src":"gone.png"},{"src":"mark.svg"},{"src":"../../out.png"},{"src":"big.png?v=2"}]}"#)
            .unwrap();
        let page = r#"<link rel="icon" href="x.png"><link href="./icons/site.webmanifest" rel="manifest">"#;
        let (names, icon) = crate::engine::declared(dir.path(), page);
        assert_eq!(names, ["Fjord 84", "Fjord"]);
        assert_eq!(icon, Some(png));
        for other in ["https://example.org/m.json", "../m.json", "none.json"] {
            let page = format!(r#"<link rel="manifest" href="{other}">"#);
            assert_eq!(crate::engine::declared(dir.path(), &page), (vec![], None), "{other}");
        }
    }

    #[test]
    fn settings_kept_elsewhere_than_beside_the_export_are_taken_from_there() {
        let dir = tempfile::tempdir().unwrap();
        let export = dir.path().join("game/dist");
        std::fs::create_dir_all(&export).unwrap();
        std::fs::write(export.join("index.html"), "<title>Fjord</title>").unwrap();
        let settings = dir.path().join("ignis.game.json");
        assert!(super::settings_folder(&settings).is_err(), "no such file");
        std::fs::write(&settings, "{}").unwrap();
        let at = super::settings_folder(&settings).unwrap();
        let project = crate::engine::open_at(&export, false, Some(&at)).unwrap();
        assert!(project.export);
        assert_eq!((project.dir.as_path(), project.source.as_path()), (dir.path(), export.as_path()));
        // A game folder has its settings already.
        std::fs::create_dir(dir.path().join("web")).unwrap();
        assert!(crate::engine::open_at(dir.path(), false, Some(&at)).is_err());
    }

    /// A colon cannot stand in a file name: before, such a title made a program called "My Game".
    #[test]
    fn a_title_with_a_colon_names_the_game_by_what_stands_before_it() {
        let title = |t: &str| super::title_of(&format!("<title>{t}</title>"));
        let name = title("Fjord 84: a rally stage in your browser").unwrap();
        let (json, name) = crate::scaffold::manifest(&name, &name, "index.html", "159.0.1.2").unwrap();
        assert_eq!(name, "Fjord 84");
        assert!(json.contains(r#""id": "com.example.fjord-84""#), "{json}");
        // A title that can be a name stays whole, and one that cannot be helped is left out.
        assert_eq!(title("Fjord - a game").as_deref(), Some("Fjord - a game"));
        assert_eq!(title("A/B: one, two"), None);
    }

    #[test]
    fn a_deep_project_compiles_its_launcher_in_a_short_folder() {
        let data = std::path::PathBuf::from("/data");
        let near = std::path::Path::new("/games/one");
        let deep = near.join("a".repeat(120));
        assert_eq!(super::launcher_target(near, Some(data.clone())), near.join(".ignis/launcher-target"));
        let short = super::launcher_target(&deep, Some(data.clone()));
        assert!(short.starts_with(&data) && short.as_os_str().len() < 40, "{}", short.display());
        assert_eq!(super::launcher_target(&deep, Some(data)), short, "the next build finds it again");
        assert_eq!(super::launcher_target(&deep, None), deep.join(".ignis/launcher-target"));
    }

    #[test]
    fn dates() {
        let at = |days: u64| super::date(std::time::UNIX_EPOCH + std::time::Duration::from_secs(days * 86400 + 7));
        assert_eq!(at(0), "1970-01-01");
        for day in [59, 60, 11016, 20809, 20815] {
            assert_eq!(crate::runtime::days(&at(day)), Some(day as i64), "{}", at(day));
        }
    }
}

#[cfg(all(test, windows))]
mod installed_browser {
    use super::*;

    /// An installed Ignis as its installer lays it out.
    #[test]
    fn a_runtime_made_of_the_installed_browser_has_the_trust_list_of_games() {
        let dir = tempfile::tempdir().unwrap();
        let app = dir.path().join("Application");
        fs::create_dir_all(app.join("159.0.1.2")).unwrap();
        for file in ["chrome.exe", "159.0.1.2/chrome.dll"] {
            fs::write(app.join(file), file).unwrap();
        }
        let game = Game::parse(br#"{"format":1,"id":"com.example.g","name":"G","version":1,"display_version":"1","icon":"icon.png","runtime":"159.0.1.2","window":{"width":1280,"height":720},"graphics":"game","servers":[],"guard":"signed"}"#).unwrap();
        let made = || from_browser(dir.path(), &game, Platform::Windows, Some(&app.join("chrome.exe")));
        assert!(made().unwrap_err().to_string().contains("ignis-iwa-trust"), "a program that cannot start is not built");
        fs::remove_dir_all(dir.path().join(".ignis")).unwrap();
        fs::write(app.join("ignis-iwa-trust"), "list").unwrap();
        let files = made().unwrap().join("159.0.1.2/windows/files");
        for file in ["chrome.exe", "159.0.1.2/chrome.dll", "ignis-iwa-trust"] {
            assert!(files.join(file).is_file(), "{file}");
        }
    }
}
