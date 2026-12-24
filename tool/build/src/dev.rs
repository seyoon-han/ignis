//! `ignis run <folder>`: the game in the Ignis browser, served under the rules of a sealed package,
//! loaded again after every change, with its messages in the terminal. For the developer's own computer
//! only: it listens on 127.0.0.1.

use crate::{At, Error, Result, app, browser, engine, importmap};
use ignis_record::game::{Game, Graphics};
use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The same every time: a game keeps its saves per address.
pub const PORT: u16 = 8390;

/// What Chromium gives every isolated app; the game's own policy narrows it, as in a package.
const POLICY: &str = "base-uri 'none'; default-src 'self'; object-src 'none'; frame-src 'self' https: blob: data:; \
    connect-src 'self' https: wss: blob: data:; script-src 'self' 'wasm-unsafe-eval'; img-src 'self' https: blob: data:; \
    media-src 'self' https: blob: data:; font-src 'self' blob: data:; style-src 'self' 'unsafe-inline'; \
    require-trusted-types-for 'script'; frame-ancestors 'self'";

pub struct Options {
    pub dir: PathBuf,
    pub port: u16,
    pub browser: Option<PathBuf>,
    pub open: bool,
    pub fetch: bool,
}

struct Site {
    root: PathBuf,
    /// Set when `root` is a copy fitted from an export: it is written again after a change.
    project: Option<Mutex<engine::Project>>,
    /// The developer's files: a change here loads the game again.
    source: PathBuf,
    start: String,
    servers: Vec<String>,
    port: u16,
    /// How often each message came.
    said: Mutex<HashMap<String, u64>>,
}

pub fn run(o: &Options) -> Result<()> {
    let project = engine::open_with(&o.dir, o.fetch)?;
    if let Some((_, changes)) = &project.fitted {
        changes.iter().for_each(|c| println!("fitted: {c}"));
    }
    let (dir, root, source) = (project.dir.clone(), project.web.clone(), project.source.clone());
    if !project.export && !source.is_dir() {
        let why = format!("{} holds no game: expected web/index.html (`ignis new <folder>` makes a game)", dir.display());
        return Err(Error::Option(why));
    }
    let game = match fs::read(dir.join("ignis.game.json")) {
        Ok(data) => match Game::parse(&data) {
            Ok(g) => Some(g),
            Err(e) => {
                println!("ignis.game.json: {}", crate::explain(&e.to_string()));
                None
            }
        },
        Err(_) => None,
    };
    let start = game.as_ref().map(|g| g.start.page.clone());
    let start = start.or_else(|| engine::page_of(&source)).unwrap_or_else(|| "index.html".into());
    let listener = TcpListener::bind(("127.0.0.1", o.port)).map_err(|e| {
        Error::Option(format!("port {}: {e}. Is `ignis run` open already? Else give --port N (saves are kept per port)", o.port))
    })?;
    let port = listener.local_addr().at(&dir)?.port();
    let url = format!("http://127.0.0.1:{port}/");
    let tier = tier(game.as_ref(), port);
    let servers = game.map_or_else(Vec::new, |g| g.servers);
    let project = project.fitted.is_some().then(|| Mutex::new(project));
    let site = Arc::new(Site { root, project, source, start, servers, port, said: Mutex::default() });
    println!("ignis run: {url}  ({})", site.root.display());
    if o.open {
        match browser::find(o.browser.as_deref()) {
            Err(why) => println!(
                "{why}. Give --browser PATH or set IGNIS_BROWSER. Or open the address in any browser: the game runs \
                 there without ray query and upscaler."
            ),
            Ok(program) => {
                let mut c = Command::new(&program);
                // Another browser gets its own profile: it must not hand the page to a running Ignis.
                let ignis = program.components().any(|p| p.as_os_str() == "Ignis" || p.as_os_str() == "Ignis.app");
                let profile = dir.join(".ignis").join(if ignis { "profile" } else { "profile-other" });
                c.arg(format!("--user-data-dir={}", profile.display()));
                if let Some(switch) = &tier {
                    c.arg(switch);
                } else {
                    println!("\"graphics\" is \"standard\": no ray query, no upscaler, as in the finished game");
                }
                c.args(["--no-first-run", "--no-default-browser-check"]);
                // The profile holds test data only: keep the system's keychain out of it.
                if cfg!(target_os = "macos") {
                    c.arg("--use-mock-keychain");
                }
                c.arg(&url).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
                let child = c.spawn().at(&program)?;
                println!("browser: {} (pid {})", program.display(), child.id());
            }
        }
    }
    println!("Save a file to load the game again. Ctrl+C ends.");
    for stream in listener.incoming().flatten() {
        let site = Arc::clone(&site);
        std::thread::spawn(move || drop(serve(stream, &site)));
    }
    Ok(())
}

/// The switch that makes the page a game for the browser. As in the finished program: "standard", also when the line
/// is missing, is what any website gets. A folder without settings has not decided yet and gets everything.
fn tier(game: Option<&Game>, port: u16) -> Option<String> {
    let all = game.is_none_or(|g| g.graphics == Graphics::Game);
    all.then(|| format!("--ignis-game-origins=http://127.0.0.1:{port}"))
}

fn serve(mut stream: TcpStream, site: &Site) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(20)))?;
    let mut input = BufReader::new(stream.try_clone()?).take(64 << 10);
    let mut first = String::new();
    input.read_line(&mut first)?;
    let mut headers = HashMap::new();
    loop {
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 || line.trim_end().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            headers.insert(name.to_ascii_lowercase(), value.trim().to_string());
        }
    }
    let mut words = first.split_whitespace();
    let (method, target) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
    let path = target.split(['?', '#']).next().unwrap_or("");
    // A page on the internet cannot reach this server through a name that points here.
    let host = headers.get("host").cloned().unwrap_or_default();
    if host != format!("127.0.0.1:{}", site.port) && host != format!("localhost:{}", site.port) {
        return answer(&mut stream, site, "403 Forbidden", "text/plain", b"wrong host");
    }
    match (method, path) {
        ("GET", "/.ignis/dev.js") => answer(&mut stream, site, "200 OK", "text/javascript", include_bytes!("dev.js")),
        ("GET", SHOP_FILE) => answer(&mut stream, site, "200 OK", "text/javascript", shop_file().unwrap_or(b"")),
        ("GET", "/.ignis/events") => events(&mut stream, site),
        ("POST", "/.ignis/log") => {
            if headers.get("origin") != Some(&format!("http://{host}")) {
                return answer(&mut stream, site, "403 Forbidden", "text/plain", b"wrong origin");
            }
            let length = headers.get("content-length").and_then(|n| n.parse().ok()).unwrap_or(0usize);
            let mut body = vec![0; length.min(16 << 10)];
            input.read_exact(&mut body)?;
            report(site, &String::from_utf8_lossy(&body));
            answer(&mut stream, site, "204 No Content", "text/plain", b"")
        }
        ("GET" | "HEAD", _) => match file(site, path) {
            Some((name, mut data)) => {
                if name.ends_with(".html") || name.ends_with(".htm") {
                    data = with_helper(&data);
                } else if name.ends_with(".js") || name.ends_with(".mjs") {
                    data = without_shop(data);
                }
                let kind = app::content_type(&name);
                answer(&mut stream, site, "200 OK", kind, if method == "HEAD" { &[] } else { &data })
            }
            None => {
                if path != "/favicon.ico" {
                    report(site, &format!("missing\n{path} is not in the game (capital letters count)"));
                }
                answer(&mut stream, site, "404 Not Found", "text/plain", b"not found")
            }
        },
        _ => answer(&mut stream, site, "405 Method Not Allowed", "text/plain", b"not here"),
    }
}

fn answer(stream: &mut TcpStream, site: &Site, status: &str, kind: &str, body: &[u8]) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\
         Content-Security-Policy: {POLICY}\r\nContent-Security-Policy: {}\r\n\
         Cross-Origin-Opener-Policy: same-origin\r\nCross-Origin-Embedder-Policy: require-corp\r\n\
         Cross-Origin-Resource-Policy: same-origin\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        body.len(),
        app::policy(&site.servers),
    )?;
    stream.write_all(body)
}

/// The file of a request, by its exact name, as in a package.
fn file(site: &Site, path: &str) -> Option<(String, Vec<u8>)> {
    let decoded = app::unescape(path.strip_prefix('/')?);
    let wanted = if decoded.is_empty() { site.start.as_str() } else { decoded.as_str() };
    let mut at = site.root.clone();
    for part in wanted.split('/') {
        if part == ".." || part.contains('\\') {
            return None;
        }
        let entry = fs::read_dir(&at).ok()?.flatten().find(|e| e.file_name().to_str() == Some(part))?;
        if entry.file_type().ok()?.is_symlink() {
            return None;
        }
        at = entry.path();
    }
    Some((wanted.to_string(), fs::read(at).ok()?))
}

/// The page, with the helper as its first script.
fn with_helper(page: &[u8]) -> Vec<u8> {
    let head = page.len().min(512);
    let lower = page[..head].to_ascii_lowercase();
    let after = lower.windows(9).position(|w| w == b"<!doctype").and_then(|at| {
        lower[at..].iter().position(|c| *c == b'>').map(|end| at + end + 1)
    });
    let at = after.unwrap_or(0);
    [&page[..at], b"<script src=\"/.ignis/dev.js\"></script>", &page[at..]].concat()
}

const SHOP: &str = "ignis:shop";
const SHOP_FILE: &str = "/.ignis/shop.js";

/// The file of the kit that says "there is no shop".
fn shop_file() -> Option<&'static [u8]> {
    crate::embedded::KIT.iter().find(|(name, _)| *name == "shop.js").map(|(_, data)| *data)
}

/// Only a finished game has the module `ignis:shop`. Here a script that imports it gets the file that says so, whatever the page's
/// import map had for it: the map is not there any more, as in the finished game.
fn without_shop(script: Vec<u8>) -> Vec<u8> {
    let Ok(text) = std::str::from_utf8(&script) else { return script };
    if !text.contains(SHOP) || shop_file().is_none() {
        return script;
    }
    let mut new = text.to_string();
    for import in importmap::imports(text).unwrap_or_default().iter().rev() {
        if import.name.as_deref() == Some(SHOP) {
            new.replace_range(import.at.start as usize..import.at.end as usize, &format!("\"{SHOP_FILE}\""));
        }
    }
    new.into_bytes()
}

fn report(site: &Site, message: &str) {
    let (kind, text) = message.split_once('\n').unwrap_or(("log", message));
    // Nothing a page says may steer the terminal.
    let clean = |s: &str| s.chars().filter(|c| *c == '\n' || !c.is_control()).collect::<String>();
    let line = format!("{:<8} {}", clean(kind), clean(text).replace('\n', "\n         "));
    let mut said = site.said.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if said.len() > 4096 {
        said.clear();
    }
    let n = said.entry(line.clone()).or_insert(0);
    *n += 1;
    match *n {
        1 => println!("{line}"),
        10 | 100 | 1000 | 10000 => println!("         ... {n} times: {}", line.lines().next().unwrap_or("")),
        _ => {}
    }
}

/// Changes when a file of the game is added, removed or written.
fn stamp(dir: &Path, hash: &mut DefaultHasher) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = entries.flatten().filter(|e| e.file_name() != "node_modules").collect();
    entries.sort_by_key(fs::DirEntry::file_name);
    for e in entries {
        let Ok(meta) = e.metadata() else { continue };
        e.file_name().hash(hash);
        if meta.is_dir() {
            stamp(&e.path(), hash);
        } else {
            (meta.len(), meta.modified().ok()).hash(hash);
        }
    }
}

fn events(stream: &mut TcpStream, site: &Site) -> std::io::Result<()> {
    write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n")?;
    let now = || {
        let mut h = DefaultHasher::new();
        stamp(&site.source, &mut h);
        h.finish()
    };
    let before = now();
    for turn in 1u64.. {
        std::thread::sleep(Duration::from_millis(300));
        if now() != before {
            // A moment for an editor that writes a file in steps.
            std::thread::sleep(Duration::from_millis(100));
            if let Some(project) = &site.project {
                // An export folder may be half written while the engine exports: the next change tries again.
                if let Err(e) = engine::refit(&mut project.lock().unwrap_or_else(std::sync::PoisonError::into_inner)) {
                    println!("not loaded yet: {e}");
                    return Ok(());
                }
            }
            println!("reload");
            site.said.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clear();
            return stream.write_all(b"data: reload\n\n");
        }
        if turn % 10 == 0 {
            stream.write_all(b": here\n\n")?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_gets_here_what_it_gets_when_it_is_finished() {
        let game = |line: &str| {
            let text = format!(
                r#"{{"format":1,"id":"com.example.g","name":"G","version":1,"display_version":"1","icon":"i.png",
                "runtime":"159.0.1.2",{line}"guard":"signed"}}"#
            );
            Game::parse(text.as_bytes()).unwrap()
        };
        let all = Some("--ignis-game-origins=http://127.0.0.1:81".to_string());
        assert_eq!(tier(Some(&game(r#""graphics":"game","#)), 81), all);
        assert_eq!(tier(Some(&game(r#""graphics":"standard","#)), 81), None);
        assert_eq!(tier(Some(&game("")), 81), None);
        assert_eq!(tier(None, 81), all);
    }

    #[test]
    fn a_script_gets_no_shop_here() {
        let new = |text: &str| String::from_utf8(without_shop(text.as_bytes().to_vec())).unwrap();
        assert_eq!(
            new("import { shop } from 'ignis:shop';\nawait import(\"ignis:shop\"); // ignis:shop\n"),
            "import { shop } from \"/.ignis/shop.js\";\nawait import(\"/.ignis/shop.js\"); // ignis:shop\n"
        );
        for same in ["import './a.js'; const name = 'ignis:shop';", "no script: ignis:shop {"] {
            assert_eq!(new(same), same);
        }
        assert!(std::str::from_utf8(shop_file().unwrap()).unwrap().contains("export const { shop, ShopError }"));
    }
}
