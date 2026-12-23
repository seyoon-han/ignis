//! Who may connect, and what the person allowed them. Nothing is allowed until the person adds an agent.

use crate::cdp::Res;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scope {
    Look,
    Act,
    Debug,
}

impl Scope {
    pub fn name(self) -> &'static str {
        match self {
            Scope::Look => "look",
            Scope::Act => "act",
            Scope::Debug => "debug",
        }
    }
    pub fn parse(s: &str) -> Res<Scope> {
        [Scope::Look, Scope::Act, Scope::Debug].into_iter().find(|x| x.name() == s).ok_or(format!("unknown scope {s:?}: use look, act, debug"))
    }
}

#[derive(Clone)]
pub struct Agent {
    pub name: String,
    pub token: String,
    pub scopes: Vec<Scope>,
    /// Folders whose files the agent may offer to a site (the person is still asked each time).
    pub files: Vec<PathBuf>,
    /// Sites that may get typed text without a question.
    pub type_ok: Vec<String>,
    /// If not empty: the only sites the agent may be on.
    pub sites: Vec<String>,
    /// May open tabs with the person's own profile.
    pub profile: bool,
    /// The person is asked by a dialog of this program on their screen, not through the agent's MCP client: the program of an agent
    /// can answer an MCP question itself, and cannot press a button of another program.
    pub ask_os: bool,
    /// The person is asked before the agent goes to a site for the first time, not only when it types there: an address can carry
    /// text too (a long path, a name in front of the host), and one call after another carries as much as is wanted.
    pub ask_sites: bool,
}

/// 128 random bits as text; `n` pieces of it.
pub fn random(n: usize) -> String {
    let mut out = String::new();
    for _ in 0..n {
        let mut b = [0u8; 16];
        getrandom::fill(&mut b).expect("the system has no random numbers");
        out.extend(b.iter().map(|x| format!("{x:02x}")));
    }
    out
}

fn file(home: &Path) -> PathBuf {
    home.join("agents.json")
}

/// scheme://host[:port] of an address, or None if it is not a web address.
pub fn origin_of(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let host = rest.split(['/', '?', '#', '\\']).next()?;
    let host = host.rsplit('@').next()?.to_ascii_lowercase();
    let host = host.strip_suffix(if scheme == "http" { ":80" } else { ":443" }).unwrap_or(&host);
    let fine = !host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || ".-:[]_".contains(c));
    fine.then(|| format!("{scheme}://{host}"))
}

pub fn load(home: &Path) -> Res<Vec<Agent>> {
    let Ok(text) = std::fs::read_to_string(file(home)) else { return Ok(vec![]) };
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("{} is damaged: {e}", file(home).display()))?;
    let strings = |v: &Value| -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|x| x.as_str().map(str::to_string)).collect() };
    v["agents"]
        .as_array()
        .ok_or("agents.json has no list of agents")?
        .iter()
        .map(|a| {
            let token = a["token"].as_str().unwrap_or("").to_string();
            if token.len() < 32 {
                return Err(format!("agent {} has no proper token", a["name"]));
            }
            Ok(Agent {
                name: a["name"].as_str().unwrap_or("").to_string(),
                token,
                scopes: strings(&a["scopes"]).iter().map(|s| Scope::parse(s)).collect::<Res<_>>()?,
                files: strings(&a["files"]).into_iter().map(PathBuf::from).collect(),
                type_ok: strings(&a["type_ok"]),
                sites: strings(&a["sites"]),
                profile: a["profile"].as_bool().unwrap_or(false),
                ask_os: a["ask_os"].as_bool().unwrap_or(false),
                ask_sites: a["ask_sites"].as_bool().unwrap_or(false),
            })
        })
        .collect()
}

pub fn save(home: &Path, agents: &[Agent]) -> Res<()> {
    let list: Vec<Value> = agents
        .iter()
        .map(|a| {
            json!({"name": a.name, "token": a.token, "scopes": a.scopes.iter().map(|s| s.name()).collect::<Vec<_>>(),
                   "files": a.files, "type_ok": a.type_ok, "sites": a.sites, "profile": a.profile, "ask_os": a.ask_os, "ask_sites": a.ask_sites})
        })
        .collect();
    let fail = |e: std::io::Error| format!("cannot write {}: {e}", file(home).display());
    private_dir(home)?;
    #[cfg(windows)]
    if !file(home).exists() {
        only_this_user(home); // also when somebody made the folder before
    }
    let new = home.join("agents.json.new");
    // A link planted under this name is removed, not followed: the file is made new, for this user only.
    let _ = std::fs::remove_file(&new);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut f = options.open(&new).map_err(fail)?;
    std::io::Write::write_all(&mut f, format!("{:#}\n", json!({"agents": list})).as_bytes()).map_err(fail)?;
    std::fs::rename(&new, file(home)).map_err(fail)
}

/// A program that stands in for the person at the dialog: it gets the text as its only argument, exit status 0 is yes. Only in a build
/// for the proof (feature `test-ask`). Whoever starts this program sets its environment, and over stdio that is the agent's side.
fn stand_in() -> Option<std::ffi::OsString> {
    #[cfg(feature = "test-ask")]
    return std::env::var_os("IGNIS_MCP_OS_ASK");
    #[cfg(not(feature = "test-ask"))]
    None
}

/// Asks the person with a dialog of the operating system. The text is passed as an argument or in the environment, never inside a
/// script, so that nothing in it can be taken for code.
pub fn os_ask(text: &str) -> crate::page::Asked {
    use crate::page::Asked;
    use std::process::{Command, Stdio};
    let mut cmd = if let Some(p) = stand_in() {
        let mut c = Command::new(p);
        c.arg(text);
        c
    } else if cfg!(target_os = "macos") {
        let mut c = Command::new("/usr/bin/osascript");
        c.args([
            "-e",
            "on run argv",
            "-e",
            "display dialog (item 1 of argv) with title \"ignis-mcp\" buttons {\"No\", \"Allow\"} default button \"No\" cancel button \"No\" giving up after 120",
            "-e",
            "end run",
            "--",
        ])
        .arg(text);
        c
    } else if cfg!(windows) {
        let mut c = Command::new("powershell");
        c.args([
            "-NoProfile",
            "-Command",
            "Add-Type -AssemblyName PresentationFramework; if ([System.Windows.MessageBox]::Show($env:IGNIS_TEXT, 'ignis-mcp', 'YesNo', 'Question', 'No') -eq 'Yes') { exit 0 } else { exit 1 }",
        ])
        .env("IGNIS_TEXT", text);
        c
    } else {
        let mut c = Command::new("zenity");
        c.args(["--question", "--title=ignis-mcp", "--timeout=120", "--text"]).arg(text);
        c
    };
    match cmd.stdin(Stdio::null()).stderr(Stdio::null()).output() {
        Ok(o) if o.status.success() && !String::from_utf8_lossy(&o.stdout).contains("gave up:true") => Asked::Yes,
        Ok(o) if String::from_utf8_lossy(&o.stdout).contains("gave up:true") => Asked::Nobody,
        Ok(_) => Asked::No,
        Err(_) => Asked::Nobody,
    }
}

/// Opens a file for this user only, for appending. `read`: Windows locks no file that was opened for appending alone.
pub fn private_file(path: &Path) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.create(true).append(true).read(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}

/// Takes everybody else's rights to a folder away, and what they would inherit.
#[cfg(windows)]
fn only_this_user(dir: &Path) {
    let who = |n: &str| std::env::var(n).unwrap_or_default();
    let mut c = std::process::Command::new("icacls");
    c.arg(dir).args(["/inheritance:r", "/grant:r", &format!("{}\\{}:(OI)(CI)F", who("USERDOMAIN"), who("USERNAME")), "*S-1-5-18:(OI)(CI)F", "*S-1-5-32-544:(OI)(CI)F"]);
    if !c.output().is_ok_and(|o| o.status.success()) {
        eprintln!("ignis-mcp: other users of this computer may be able to read {}", dir.display());
    }
}

/// A folder only this user can open; on Windows also the system and administrators, as with the user's own folder.
pub fn private_dir(dir: &Path) -> Res<()> {
    #[cfg(windows)]
    let new = !dir.exists();
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
    #[cfg(windows)]
    if new {
        only_this_user(dir);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Compares without telling by its time how much of a guess was right.
pub fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |d, (x, y)| d | (x ^ y)) == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn origins() {
        assert_eq!(origin_of("https://A.example:443/x?y").as_deref(), Some("https://a.example"));
        assert_eq!(origin_of("http://good.example@evil.example/").as_deref(), Some("http://evil.example"));
        assert_eq!(origin_of("http://localhost:20041").as_deref(), Some("http://localhost:20041"));
        assert_eq!(origin_of("https://evil.example\\@good.example/").as_deref(), Some("https://evil.example"));
        for bad in ["file:///etc/passwd", "javascript:alert(1)", "isolated-app://abc/", "data:text/html,x", "about:blank", "https://"] {
            assert_eq!(origin_of(bad), None, "{bad}");
        }
    }
    #[test]
    fn nobody_stands_in_for_the_person() {
        // Sound here: no other test of this program reads or writes the environment.
        unsafe { std::env::set_var("IGNIS_MCP_OS_ASK", "/usr/bin/true") };
        assert_eq!(stand_in().is_some(), cfg!(feature = "test-ask"));
    }
    #[test]
    fn compare() {
        assert!(same("abc", "abc") && !same("abc", "abd") && !same("abc", "ab"));
    }
}
