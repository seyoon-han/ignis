use ignis_build::advisories::Advisories;
use ignis_build::build::{Options, build};
use ignis_build::{browser, check, dev, engine, explain, folder, scaffold};
use ignis_build::runtime::days;
use ignis_record::game::Game;
use ignis_record::record::{Channel, Platform};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const HELP: &str = "\
ignis new <folder>      a new game to start from: a small 3D scene
ignis run [folder]      play it in the Ignis browser; it loads again on every change, errors show here
                        [--port N] [--browser PATH] [--no-open]
ignis check [folder]    what would not work once the game is a program
ignis build <folder>    a program for this computer, in <folder>/dist/. The folder is a game folder
                        (ignis new) or a finished web export (Unity, Godot, Vite, webpack): then
                        the program, settings and key go into <folder>-ignis/ beside it
                        [--browser PATH | --runtimes DIR] [--launcher FILE] [--out DIR]
                        [--target windows|macos] [--channel direct|steam|epic] [--advisories FILE]
                        [--shop-library FILE]  Steam's or Epic's own library, from your copy of their
                        SDK: with it the game can log in and unlock achievements (`ignis:shop`)
                        [--game FILE]  a web export whose ignis.game.json is kept elsewhere: the
                        key and dist/ then go beside that file
                        --fetch (also run and check): download the scripts that an import map takes
                        from a CDN, once; fetched.json beside the game records their hashes
ignis build --web DIR --game ignis.game.json --runtimes DIR --out DIR
            (--advisories FILE | --skip-advisories)
            [--key FILE]                  default: <game>.secret beside ignis.game.json
            [--target windows|macos|all]  [--channel steam|epic|direct]
            [--launcher-windows FILE]     [--launcher-macos FILE]
            [--shop-library-windows FILE] [--shop-library-macos FILE]
            [--sign-macos IDENTITY]       only for a runtime that you signed: it takes the game's name and is
                                          signed again with this identity
            [--accept-vulnerable-runtime REASON]
            [--allow-finding ID]...
ignis verify FILE [--threads N]   checks a package as the runtime and as a stock browser would, with times

The first build makes the signing key of the game. Keep a backup of it.
";

type Res<T> = Result<T, Box<dyn std::error::Error>>;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("REFUSED: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Res<()> {
    match args.first().map(String::as_str) {
        Some("verify") => return verify(&args[1..]),
        Some("new") => return new_game(&args[1..]),
        Some("run") => return run_game(&args[1..]),
        Some("check") => return check_game(&args[1..]),
        Some("build") if args.get(1).is_some_and(|a| !a.starts_with("--")) => return build_folder(&args[1], &args[2..]),
        Some("build") => {}
        None | Some("help" | "--help" | "-h") => {
            print!("{HELP}");
            return Ok(());
        }
        Some(other) => return Err(format!("unknown command {other:?}: new, run, check, build or verify (ignis help)").into()),
    }
    let mut o: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut it = args[1..].iter();
    while let Some(a) = it.next() {
        let name = a.strip_prefix("--").ok_or(format!("unexpected {a:?}"))?;
        let value = if name == "skip-advisories" {
            ""
        } else {
            it.next().ok_or(format!("--{name} needs a value"))?
        };
        o.entry(name).or_default().push(value);
    }
    let allowed = o.remove("allow-finding").unwrap_or_default().iter().map(|s| s.to_string()).collect();
    if let Some((name, _)) = o.iter().find(|(_, v)| v.len() > 1) {
        return Err(format!("--{name} was given twice").into());
    }
    let mut take = |name: &str| o.remove(name).map(|v| v[0].to_string());
    let mut need = |name: &str| {
        take(name).ok_or(format!("missing --{name} (to build a game folder with everything filled in: ignis build <folder>)"))
    };

    let (web, game, runtimes, out) = (need("web")?, need("game")?, need("runtimes")?, need("out")?);
    let advisories = match (take("advisories"), take("skip-advisories")) {
        (Some(f), None) => Some(Advisories::parse(&std::fs::read(&f).map_err(|e| format!("{f}: {e}"))?)?),
        (None, Some(_)) => None,
        _ => return Err("give --advisories FILE, or --skip-advisories to build without that check (the file is the list of runtimes with known security holes; it comes with a runtime)".into()),
    };
    let targets = match take("target").as_deref() {
        None if cfg!(windows) => vec![Platform::Windows],
        None | Some("all") => vec![Platform::Windows, Platform::Macos],
        Some("windows") => vec![Platform::Windows],
        Some("macos") => vec![Platform::Macos],
        Some(t) => return Err(format!("unknown target {t:?}").into()),
    };
    let channel = match take("channel").as_deref() {
        None => Channel::Steam,
        Some(c) => Channel::parse(c).ok_or(format!("unknown channel {c:?}"))?,
    };
    let mut files = |what: &str| -> BTreeMap<Platform, PathBuf> {
        let all = [Platform::Windows, Platform::Macos].into_iter();
        all.filter_map(|p| Some((p, PathBuf::from(take(&format!("{what}-{}", p.name()))?)))).collect()
    };
    let (launchers, shop_libraries) = (files("launcher"), files("shop-library"));
    let key = match take("key") {
        Some(k) => PathBuf::from(k),
        None => {
            let data = std::fs::read(&game).map_err(|e| format!("{game}: {e} (`ignis new <folder>` writes one)"))?;
            let g = Game::parse(&data).map_err(|e| explain(&e.to_string()))?;
            Path::new(&game).with_file_name(format!("{}.secret", g.program()))
        }
    };
    let options = Options {
        web: web.into(),
        game: game.into(),
        runtimes: runtimes.into(),
        out: out.into(),
        key,
        targets,
        channel,
        advisories,
        accept_vulnerable: take("accept-vulnerable-runtime"),
        allowed_findings: allowed,
        launchers,
        shop_libraries,
        sign_macos: take("sign-macos"),
    };
    if let Some(name) = o.keys().next() {
        return Err(format!("unknown option --{name}").into());
    }

    report(&options, false)
}

/// Builds, and says what came out. `key_was_new`: the key was made while this build was prepared.
fn report(options: &Options, key_was_new: bool) -> Res<()> {
    let list_made = options.advisories.as_ref().map(|a| a.published.clone());
    let (r, key_is_new) = build(options)?;
    println!("built {} version {} in {}", r.game.id, r.game.version, options.out.display());
    println!("  app id: {}", r.app_id);
    if key_is_new || key_was_new {
        println!(
            "  NEW SIGNING KEY in {}: make a backup now, because without it you can never again update this \
             game, and your players lose their saves.",
            options.key.display()
        );
    }
    // Ages depend on the day, so they are printed but not written into the report.
    for (name, t) in &r.targets {
        println!(
            "  {name}: {} files, {:.1} MB; runtime {} is {} days old",
            t.files.files.len(),
            t.total_bytes as f64 / 1e6,
            r.game.runtime,
            age(&t.runtime_released)
        );
    }
    if let Some(d) = list_made {
        println!("  list of known holes is {} days old", age(&d));
    }
    r.warnings.iter().for_each(|w| println!("  warning: {w}"));
    r.still_to_do.iter().for_each(|w| println!("  to do: {w}"));
    println!("  ready to upload: {}", if r.ready_to_upload { "after signing" } else { "no" });
    Ok(())
}

/// The arguments after the folder: `--name value` pairs and `--no-open`.
fn flags<'a>(args: &'a [String], known: &[&str]) -> Res<BTreeMap<&'a str, &'a str>> {
    let mut all = BTreeMap::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let name = a.strip_prefix("--").filter(|n| known.contains(n));
        let name = name.ok_or(format!("unknown option {a:?} (ignis help)"))?;
        let value = match name {
            "no-open" | "fetch" => "",
            _ => it.next().ok_or(format!("--{name} needs a value"))?,
        };
        all.insert(name, value);
    }
    Ok(all)
}

/// The folder that a command names, else the one we are in, and what follows.
fn folder_of(args: &[String]) -> (&Path, &[String]) {
    match args.first().filter(|a| !a.starts_with("--")) {
        Some(f) => (Path::new(f), &args[1..]),
        None => (Path::new("."), args),
    }
}

fn new_game(args: &[String]) -> Res<()> {
    let [folder] = args else { return Err("ignis new <folder>".into()) };
    let folder = Path::new(folder);
    // The game asks for the Chromium of the browser that is installed here.
    let runtime = browser::find(None).ok().and_then(|p| browser::version(&p)).unwrap_or_else(|| "159.0.8154.113".into());
    scaffold::new_game(folder, &runtime)?;
    let f = folder.display();
    println!("a new game in {f}\n  ignis run {f}      play it and change web/game.js\n  ignis check {f}    what would not work as a program\n  ignis build {f}    a program for this computer");
    Ok(())
}

fn run_game(args: &[String]) -> Res<()> {
    let (dir, rest) = folder_of(args);
    let f = flags(rest, &["port", "browser", "no-open", "fetch"])?;
    let port = match f.get("port") {
        Some(p) => p.parse().map_err(|_| format!("--port {p:?} is not a port"))?,
        None => dev::PORT,
    };
    dev::run(&dev::Options {
        dir: dir.into(),
        port,
        browser: f.get("browser").map(PathBuf::from),
        open: !f.contains_key("no-open"),
        fetch: f.contains_key("fetch"),
    })?;
    Ok(())
}

fn check_game(args: &[String]) -> Res<()> {
    let (dir, rest) = folder_of(args);
    let f = flags(rest, &["fetch"])?;
    let project = engine::open_with(dir, f.contains_key("fetch"))?;
    if let Some((_, changes)) = &project.fitted {
        changes.iter().for_each(|c| println!("fitted: {c}"));
    }
    let shown = if project.export { "" } else { "web/" };
    // An export gets its ignis.game.json at its first build.
    let found = check::check_web(&project.dir, &project.web, shown, !project.export);
    for f in &found {
        println!("{}  {}: {}", if f.error { "error  " } else { "warning" }, f.at, f.what);
    }
    let errors = found.iter().filter(|f| f.error).count();
    if errors > 0 {
        return Err(format!("{errors} thing(s) would not work in a sealed package (listed above)").into());
    }
    println!("ok: nothing found that would fail in a sealed package (the files were read, not run)");
    Ok(())
}

fn build_folder(dir: &str, args: &[String]) -> Res<()> {
    let names = [
        "browser", "runtimes", "launcher", "out", "target", "channel", "advisories", "fetch", "game", "sign-macos",
        "shop-library",
    ];
    let f = flags(args, &names)?;
    let target = match f.get("target").copied() {
        None => None,
        Some("windows") => Some(Platform::Windows),
        Some("macos") => Some(Platform::Macos),
        Some(t) => return Err(format!("--target {t:?}: windows or macos, one at a time").into()),
    };
    let channel = match f.get("channel").copied() {
        None => None,
        Some(c) => Some(Channel::parse(c).ok_or(format!("unknown channel {c:?}"))?),
    };
    let path = |name: &str| f.get(name).map(PathBuf::from);
    let given = folder::Given {
        runtimes: path("runtimes"),
        browser: path("browser"),
        out: path("out"),
        target,
        channel,
        launcher: path("launcher"),
        shop_library: path("shop-library"),
        fetch: f.contains_key("fetch"),
        game: path("game"),
        sign_macos: f.get("sign-macos").map(|s| s.to_string()),
    };
    let mut ready = folder::prepare(Path::new(dir), given)?;
    if let Some(file) = f.get("advisories") {
        let data = std::fs::read(file).map_err(|e| format!("{file}: {e}"))?;
        ready.options.advisories = Some(Advisories::parse(&data)?);
    }
    report(&ready.options, ready.key_is_new)?;
    if ready.options.advisories.is_none() {
        println!("  to do: before you give it to others, check the runtime for known security holes (--advisories FILE)");
    }
    // The same package on its own, under the game's name, for players who install it in the browser.
    let name = ready.program.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let single = ready.options.out.join(format!("{name}.swbn"));
    std::fs::copy(&ready.package, &single).map_err(|e| format!("{}: {e}", single.display()))?;
    println!("your program: {}", ready.program.display());
    println!("to install in the Ignis browser: {}", single.display());
    let game = ignis_record::game::Game::parse(&std::fs::read(&ready.options.game)?)?;
    if ready.export {
        println!(
            "for the next release: export again, raise \"version\" in {}, run this command again",
            ready.project.join("ignis.game.json").display()
        );
    }
    if let Some(url) = &game.update {
        let (bytes, sha256) = ignis_record::files::hash_file(&single)?;
        let file = ready.options.out.join("update.json");
        std::fs::write(&file, ignis_build::emit::update_file(&game, &format!("{name}.swbn"), bytes, &sha256))
            .map_err(|e| format!("{}: {e}", file.display()))?;
        println!("for players who have it installed: put {name}.swbn beside {url}, then update.json there");
    }
    Ok(())
}

fn age(date: &str) -> i64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("clock after 1970");
    now.as_secs() as i64 / 86400 - days(date).expect("checked when it was read")
}

fn verify(args: &[String]) -> Res<()> {
    use ignis_build::verify::{self, TableUse};
    use std::time::Instant;
    let (file, threads) = match args {
        [f] => (Path::new(f), 8),
        [f, t, n] if t == "--threads" => (Path::new(f), n.parse()?),
        _ => return Err("ignis verify FILE [--threads N]".into()),
    };
    let size = std::fs::metadata(file)?.len();
    let t = Instant::now();
    let start = verify::fast(file);
    let start_ms = t.elapsed().as_secs_f64() * 1e3;
    let c = verify::check(file, threads)?;
    match &c.table {
        TableUse::None => println!("no block table: the runtime checks this package the stock way"),
        TableUse::Unknown(why) => println!(
            "the block table has a form this runtime does not know ({why}): the browser takes today's full pass"
        ),
        TableUse::Usable(table) => {
            let how = if start.is_ok() { "signature over the table" } else { "refused" };
            println!(
                "start: {how} in {start_ms:.2} ms, read {} KB ({} groups of {} KiB)",
                c.ib.size / 1024,
                table.groups.len(),
                table.group_size() >> 10
            );
        }
    }
    let what = if matches!(c.table, TableUse::Usable(_)) && c.wrong_length.is_none() {
        format!("SHA-512 and every group on {} threads", c.threads)
    } else {
        "SHA-512".into()
    };
    println!(
        "one read of all {} MB in {:.2} s ({:.0} MB/s): {what}",
        size / 1_000_000,
        c.seconds,
        size as f64 / 1e6 / c.seconds.max(1e-9)
    );
    if let Ok(b) = &c.bundle {
        println!(
            "web bundle: {} addresses, list of files {} KB, every response head readable",
            b.entries.len(),
            b.index_size / 1024
        );
        if let TableUse::Usable(t) = &c.table {
            let mut big: Vec<_> =
                b.entries.iter().filter(|e| e.payload_length > t.group_size()).map(|e| e.payload).collect();
            big.dedup();
            let aligned = big.iter().filter(|p| *p % t.group_size() == 0).count();
            println!(
                "layout: files bigger than a group at a group border: {aligned} of {}; padding {} bytes",
                big.len(),
                b.padding
            );
        }
    }
    let problems = c.problems();
    if problems.is_empty() {
        println!("signature: valid over the SHA-512 of the content");
        return Ok(());
    }
    if problems.len() > 1 {
        problems.iter().for_each(|p| println!("wrong: {p}"));
    }
    Err(match problems.len() {
        1 => problems[0].clone(),
        n => format!("{n} things are wrong (listed above)"),
    }
    .into())
}
