//! The build itself.

use crate::advisories::Advisories;
use crate::key::GameKey;
use crate::{app, brand, bundle, emit, epic, icon, library, runtime, secrets, web, At, Error, Result};
use ignis_pack::manifest::Hash;
use ignis_record::bundle::PACKAGE_FILE;
use ignis_record::files::FileList;
use ignis_record::game::{Epic, Game, Steam};
use ignis_record::record::{Channel, Platform, RECORD_FILE, Record, shop_library};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Options {
    pub web: PathBuf,
    pub game: PathBuf,
    pub runtimes: PathBuf,
    pub out: PathBuf,
    /// The signing key of this game. It is made if the game has none yet.
    pub key: PathBuf,
    pub targets: Vec<Platform>,
    pub channel: Channel,
    /// `None` only when the user said so.
    pub advisories: Option<Advisories>,
    pub accept_vulnerable: Option<String>,
    pub allowed_findings: Vec<String>,
    /// Compiled launchers, if there are any yet.
    pub launchers: BTreeMap<Platform, PathBuf>,
    /// The shop's own library, from the studio's copy of the shop's SDK. Without it the game has no shop to talk to.
    pub shop_libraries: BTreeMap<Platform, PathBuf>,
    /// The identity that signs the runtime's app again after it took the game's name, when somebody signed it.
    pub sign_macos: Option<String>,
}

/// `build-report.json`. Nothing in it depends on the day or the machine.
#[derive(Debug, Serialize)]
pub struct Report {
    pub tool: String,
    pub game: Game,
    pub channel: Channel,
    pub publisher: String,
    /// The game runs as `isolated-app://<app_id>`, and its saves belong to this address.
    pub app_id: String,
    pub ready_to_upload: bool,
    pub still_to_do: Vec<String>,
    pub warnings: Vec<String>,
    pub package: PackageReport,
    pub targets: BTreeMap<&'static str, TargetReport>,
}

#[derive(Debug, Serialize)]
pub struct PackageReport {
    pub files: usize,
    pub content_bytes: u64,
    pub bytes: u64,
    pub sha256: Hash,
}

#[derive(Debug, Serialize)]
pub struct TargetReport {
    pub runtime_released: String,
    pub runtime_bytes: u64,
    pub total_bytes: u64,
    /// Every file below the upload folder.
    pub files: FileList,
}

/// The report, and whether this build made the key of the game.
pub fn build(o: &Options) -> Result<(Report, bool)> {
    if fs::symlink_metadata(&o.out).is_ok() {
        return Err(Error::Option(format!("{} exists already: delete it or give another --out", o.out.display())));
    }
    let game = Game::parse(&fs::read(&o.game).at(&o.game)?)?;
    let shop = Shop::of(o, &game)?;
    for p in &o.targets {
        check_library(o, &game, *p)?;
    }
    // Neither the runtime's files nor the finished folder can carry the mark on a Windows disk, and macOS
    // then starts nothing.
    if cfg!(windows) && o.targets.contains(&Platform::Macos) {
        return Err(Error::Option(
            "a game for macOS must be built on a Mac: a Windows disk cannot mark a file as a program (use --target windows)".into(),
        ));
    }
    if absolute(&o.out)?.starts_with(absolute(&o.web)?) {
        return Err(Error::Option("the output folder must not be inside the web build".into()));
    }
    for folder in [&o.web, &o.out] {
        if absolute(&o.key)?.starts_with(absolute(folder)?) {
            return Err(Error::Option(format!("the key must not be inside {}", folder.display())));
        }
    }
    let game_folder = o.game.parent().unwrap_or(Path::new(""));
    let key = GameKey::load(&o.key, &game, game_folder)?;

    let mut warnings = vec![];
    let web = web::read(&o.web)?;
    if !web.files.iter().any(|f| f.name == game.start.page) {
        return Err(Error::Web(format!("the start page {:?} is missing: add it, or change \"start\" in ignis.game.json", game.start.page)));
    }
    if let Some(f) = game.start.files.iter().find(|n| !web.files.iter().any(|f| &f.name == *n)) {
        return Err(Error::Web(format!("the start file {f:?} is missing")));
    }
    warnings.extend(web.skipped.iter().map(|f| format!("left out: {f}")));
    let policy_missing = web::trusted_types_warning(&web.files)?;
    warnings.extend(policy_missing.clone());
    let scan = secrets::scan(&web.files, &[key.key.as_bytes()], &o.allowed_findings)?;
    if !scan.refused.is_empty() {
        return Err(Error::Secrets(scan.refused));
    }
    warnings.extend(scan.warnings.iter().map(|f| format!("{} at byte {}: {}", f.file, f.offset, f.rule)));
    warnings.extend(scan.not_searched.iter().map(|f| format!("compressed, not searched for secrets: {f}")));
    warnings.extend(o.allowed_findings.iter().map(|f| format!("finding {f} was allowed by hand")));

    let icon_file = game_folder.join(&game.icon);
    let no_icon = |_| Error::Icon(format!("{} not found: put a square PNG of 256, 512 or 1024 pixels there", icon_file.display()));
    if !fs::symlink_metadata(&icon_file).map_err(no_icon)?.is_file() {
        return Err(Error::Icon("is not a plain file".into()));
    }
    let icons = icon::convert(&fs::read(&icon_file).at(&icon_file)?)?;

    match &o.advisories {
        None => warnings.push("the runtime was not checked for known holes".into()),
        Some(a) => {
            let holes = a.holes(&game.runtime).join(", ");
            match &o.accept_vulnerable {
                _ if holes.is_empty() => {}
                None => return Err(Error::Vulnerable { version: game.runtime.clone(), holes }),
                Some(why) => warnings.push(format!("runtime with known holes ({holes}) accepted: {why}")),
            }
        }
    }
    let mut runtimes = vec![];
    for p in &o.targets {
        runtimes.push((*p, runtime::load(&o.runtimes, &game.runtime, *p)?));
    }

    // Everything is written next to the final place and moved there in one step at the end.
    let part = PathBuf::from(format!("{}.partial", o.out.display()));
    fs::create_dir(&part).at(&part)?;
    let result = write(o, &game, &key, shop, &web, icons, &runtimes, warnings, &part);
    let result = result.map(|mut report| {
        if policy_missing.is_some() {
            report.ready_to_upload = false;
            report.still_to_do.push("add the Trusted Types policy (see the warning): without it the game does not start".into());
        }
        report
    });
    let result = result.and_then(|report| {
        // Last, so that a refused build leaves no key behind.
        key.save(&game)?;
        fs::rename(&part, &o.out).at(&o.out)?;
        let mut report = report;
        if report.ready_to_upload {
            let builds = game_folder.join(BUILDS_FILE);
            report.warnings.extend(note_build(&builds, game.version, &report.package.sha256)?);
        }
        Ok((report, key.is_new))
    });
    if result.is_err() {
        let _ = fs::remove_dir_all(&part);
    }
    result
}

/// Which contents each version had when it was first ready to upload. Beside `ignis.app-id`.
pub const BUILDS_FILE: &str = "ignis.builds";

/// The browser starts a game whose package changed only if the version grew too: with the old number it
/// could be an old build whose faults are known.
fn note_build(file: &Path, version: u64, package: &Hash) -> Result<Option<String>> {
    let mut builds: BTreeMap<u64, Hash> = match fs::read(file) {
        Ok(data) => {
            serde_json::from_slice(&data).map_err(|e| Error::Option(format!("{}: {e}", file.display())))?
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
        Err(e) => return Err(e).at(file),
    };
    if builds.entry(version).or_insert_with(|| package.clone()) != package {
        return Ok(Some(format!(
            "version {version} was built before with other contents. Players who have that one cannot start \
             this one: raise \"version\". If nobody has it, delete version {version} from {BUILDS_FILE}"
        )));
    }
    fs::write(file, serde_json::to_vec_pretty(&builds).expect("numbers and hashes serialise")).at(file)?;
    Ok(None)
}

/// Every shop gives its library one name per system, so the name shows a file of another shop or system.
fn check_library(o: &Options, game: &Game, p: Platform) -> Result<()> {
    let Some(file) = o.shop_libraries.get(&p) else { return Ok(()) };
    let refuse = |why: String| Err(Error::Option(format!("the shop's library for {}: {why}", p.name())));
    let Some(name) = shop_library(o.channel, p) else {
        return refuse("--channel direct has no shop".into());
    };
    if file.file_name() != Some(name.as_ref()) || !file.is_file() {
        return refuse(format!("{} is not {name}", file.display()));
    }
    if let Err(why) = library::check(&fs::read(file).at(file)?, o.channel, p) {
        return refuse(format!("{} {why}", file.display()));
    }
    if o.channel == Channel::Epic && game.epic.as_ref().is_none_or(|e| e.login.is_none()) {
        return refuse("it needs \"login\" in \"epic\" of ignis.game.json: client and sandboxes".into());
    }
    Ok(())
}

/// What the build is for, with an id for every system it is built for.
enum Shop<'a> {
    None,
    Steam(&'a Steam, Vec<(Platform, u32)>),
    Epic(&'a Epic, Vec<(Platform, &'a str)>),
}

impl<'a> Shop<'a> {
    fn of(o: &Options, game: &'a Game) -> Result<Self> {
        fn each<T: Copy>(o: &Options, field: &str, windows: Option<T>, macos: Option<T>) -> Result<Vec<(Platform, T)>> {
            let one = |p: &Platform| {
                let id = if *p == Platform::Windows { windows } else { macos };
                id.map(|id| (*p, id)).ok_or_else(|| Error::Option(format!("{field}.{} is not set", p.name())))
            };
            o.targets.iter().map(one).collect()
        }
        let missing = |name: &str| {
            Error::Option(format!("--channel {name} needs \"{name}\" in ignis.game.json (or build with --channel direct)"))
        };
        Ok(match o.channel {
            Channel::Direct => Self::None,
            Channel::Steam => {
                let s = game.steam.as_ref().ok_or_else(|| missing("steam"))?;
                Self::Steam(s, each(o, "steam.depots", s.depots.windows, s.depots.macos)?)
            }
            Channel::Epic => {
                let e = game.epic.as_ref().ok_or_else(|| missing("epic"))?;
                let (windows, macos) = (e.artifacts.windows.as_deref(), e.artifacts.macos.as_deref());
                Self::Epic(e, each(o, "epic.artifacts", windows, macos)?)
            }
        })
    }

    /// The scripts of the shop's own upload tool. None of them uploads anything at its first run.
    fn write_scripts(&self, game: &Game, report: &Report, out: &Path) -> Result<()> {
        match self {
            Self::None => {}
            Self::Steam(s, depots) => {
                put(&out.join("steam/app_build.vdf"), emit::app_build(game, s, depots).as_bytes())?;
                for (p, depot) in depots {
                    let file = out.join(format!("steam/depot_{}.vdf", p.name()));
                    put(&file, emit::depot_build(*depot, *p).as_bytes())?;
                }
            }
            Self::Epic(e, artifacts) => {
                let dir = out.join("epic");
                put(&dir.join("leave-out.txt"), epic::LEAVE_OUT.as_bytes())?;
                for (p, artifact) in artifacts {
                    let programs = epic::programs(game, *p, &report.targets[p.name()].files);
                    if !programs.is_empty() {
                        put(&dir.join(format!("programs-{}.txt", p.name())), programs.as_bytes())?;
                    }
                    for (name, text) in epic::scripts(game, e, *p, artifact) {
                        put(&dir.join(name), text.as_bytes())?;
                    }
                }
            }
        }
        Ok(())
    }
}

#[allow(clippy::too_many_arguments)]
fn write(
    o: &Options,
    game: &Game,
    key: &GameKey,
    shop: Shop,
    web: &web::WebBuild,
    icons: icon::Icons,
    runtimes: &[(Platform, runtime::Runtime)],
    mut warnings: Vec<String>,
    out: &Path,
) -> Result<Report> {
    let publisher = key.key.verifying_key();
    let publisher_hex = hex::encode(publisher.as_bytes());
    let tmp = out.join("tmp");
    fs::create_dir(&tmp).at(&tmp)?;
    let package = tmp.join(PACKAGE_FILE);
    let (resources, start) = app::resources(game, web, icons.png)?;
    let seal = bundle::write_game(&package, &key.key, &resources, start)?;
    seal.verify(&package)?;
    let (bytes, sha) = ignis_record::files::hash_file(&package).at(&package)?;

    let mut report = Report {
        tool: format!("ignis {}", env!("CARGO_PKG_VERSION")),
        game: game.clone(),
        channel: o.channel,
        publisher: publisher_hex.clone(),
        app_id: key.app_id.clone(),
        ready_to_upload: false,
        still_to_do: vec![],
        warnings: vec![],
        package: PackageReport {
            files: web.files.len(),
            content_bytes: web.files.iter().map(|f| f.size).sum(),
            bytes,
            sha256: Hash(sha),
        },
        targets: BTreeMap::new(),
    };

    for (p, rt) in runtimes {
        let top = out.join(p.name());
        let (game_dir, runtime_dir, shop_dir, launcher) = match p {
            Platform::Windows => (
                top.join("game"),
                top.join("runtime"),
                top.join("shop"),
                top.join(format!("{}.exe", game.program())),
            ),
            Platform::Macos => {
                let contents = top.join(format!("{}.app/Contents", game.program()));
                put(&contents.join("Info.plist"), emit::info_plist(game, &rt.info.min_os).as_bytes())?;
                put(&contents.join("PkgInfo"), b"APPL????")?;
                put(&contents.join("Resources/icon.icns"), &icons.icns)?;
                let program = contents.join("MacOS").join(game.program());
                (contents.join("Resources/game"), contents.join("Frameworks"), contents.join("PlugIns/shop"), program)
            }
        };
        copy_runtime(rt, &runtime_dir)?;
        // The copy takes the game's name and icon; then it is listed again, or the launcher would refuse it. Only what
        // naming writes may have changed.
        let named = brand::apply(*p, &runtime_dir, &rt.info.program, &game.name, &icons.ico, &icons.icns, o.sign_macos.as_deref())?;
        let list = match named {
            brand::Named::Yes(may) => {
                let list = FileList::scan(&runtime_dir)?;
                brand::only_named(&may, &rt.list, &list)?;
                list
            }
            brand::Named::Kept(why) => {
                if !rt.info.placeholder {
                    warnings.push(format!("{}: the runtime keeps the name \"Ignis\": {why}", p.name()));
                }
                rt.list.clone()
            }
        };
        let library = match o.shop_libraries.get(p) {
            Some(from) => {
                let to = shop_dir.join(from.file_name().expect("checked"));
                copy(from, &to, false)?;
                if let (Platform::Macos, Some(identity)) = (p, &o.sign_macos) {
                    brand::sign_library(&to, identity)?;
                }
                Some(FileList::scan(&shop_dir)?)
            }
            None => {
                if o.channel != Channel::Direct {
                    warnings.push(format!(
                        "{}: no library of the shop (--shop-library): the game runs, but `ignis:shop` answers \"none\"",
                        p.name()
                    ));
                }
                None
            }
        };
        let record = Record {
            format: 2,
            platform: *p,
            channel: o.channel,
            game: game.clone(),
            package: seal.clone(),
            program: rt.info.program.clone(),
            runtime: list.clone(),
            shop: library,
        };
        put(&game_dir.join(RECORD_FILE), &record.seal(&key.key)?)?;
        copy(&package, &game_dir.join(PACKAGE_FILE), false)?;
        match o.launchers.get(p) {
            Some(from) => copy(from, &launcher, true)?,
            None => report
                .still_to_do
                .push(format!("{}: compile the launcher, see launcher-src/NEXT-STEPS.txt", p.name())),
        }
        if rt.info.placeholder {
            report.still_to_do.push(format!("{}: the runtime is a placeholder", p.name()));
        }
        // Read back what was written, the way the launcher will.
        let back = fs::read(game_dir.join(RECORD_FILE)).at(&game_dir)?;
        let back = Record::open(&back, &publisher)?;
        back.runtime.verify(&runtime_dir)?;
        if let Some(list) = &back.shop {
            list.verify(&shop_dir)?;
        }
        let files = FileList::scan(&top)?;
        report.targets.insert(
            p.name(),
            TargetReport {
                runtime_released: rt.info.released.clone(),
                runtime_bytes: list.total_size(),
                total_bytes: files.total_size(),
                files,
            },
        );
    }
    fs::remove_dir_all(&tmp).at(&tmp)?;

    shop.write_scripts(game, &report, out)?;
    let src = out.join("launcher-src");
    for (name, text) in emit::launcher_source(game, &publisher_hex) {
        put(&src.join(name), text.as_bytes())?;
    }
    put(&src.join("icon.ico"), &icons.ico)?;
    put(&src.join("NEXT-STEPS.txt"), emit::NEXT_STEPS.as_bytes())?;

    warnings.push("the files are protected against changes, not against reading".into());
    report.ready_to_upload = report.still_to_do.is_empty();
    report.still_to_do.push("sign the launcher; on macOS sign and notarize the finished app".into());
    report.warnings = warnings;
    let json = serde_json::to_vec_pretty(&report).expect("report serialises");
    put(&out.join("build-report.json"), &json)?;
    Ok(report)
}

/// Copies what is on the list and nothing else.
fn copy_runtime(rt: &runtime::Runtime, to: &Path) -> Result<()> {
    for f in &rt.list.files {
        copy(&rt.files.join(&f.path), &to.join(&f.path), f.executable)?;
    }
    for l in &rt.list.links {
        let at = to.join(&l.path);
        fs::create_dir_all(at.parent().expect("has parent")).at(&at)?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(&l.target, &at).at(&at)?;
        #[cfg(not(unix))]
        return Err(Error::Runtime("a macOS build with links has to be made on macOS or Linux".into()));
    }
    Ok(())
}

fn copy(from: &Path, to: &Path, executable: bool) -> Result<()> {
    fs::create_dir_all(to.parent().expect("has parent")).at(to)?;
    fs::copy(from, to).at(from)?;
    mode(to, if executable { 0o755 } else { 0o644 })
}

fn put(to: &Path, data: &[u8]) -> Result<()> {
    fs::create_dir_all(to.parent().expect("has parent")).at(to)?;
    fs::write(to, data).at(to)?;
    mode(to, 0o644)
}

#[cfg(unix)]
fn mode(p: &Path, mode: u32) -> Result<()> {
    fs::set_permissions(p, std::os::unix::fs::PermissionsExt::from_mode(mode)).at(p)
}

#[cfg(not(unix))]
fn mode(_: &Path, _: u32) -> Result<()> {
    Ok(())
}

/// The real path of something that may not exist yet: links in the existing part are followed.
fn absolute(p: &Path) -> Result<PathBuf> {
    let full = std::path::absolute(p).at(p)?;
    let mut rest = vec![];
    let mut at = full.as_path();
    loop {
        if let Ok(real) = at.canonicalize() {
            return Ok(rest.iter().rev().fold(real, |a, b| a.join(b)));
        }
        // Without a name the last part is "..", behind a folder that does not exist.
        let name = at.file_name().ok_or_else(|| Error::Option(format!("{}: unclear path", p.display())))?;
        rest.push(name.to_owned());
        at = at.parent().expect("a path with a file name has a parent");
    }
}
