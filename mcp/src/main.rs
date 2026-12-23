//! ignis-mcp: lets an agent use a Chromium browser, and the web games in it, over the Model Context Protocol.
//! It runs outside the browser and does nothing until the person starts it and adds an agent.

mod ask;
mod cdp;
mod config;
mod game;
mod http;
mod keys;
mod mark;
mod mcp;
mod page;
mod picture;
mod space;
mod stdio;
mod tools;
mod trace;

use config::{Agent, Scope, load, origin_of, random, save};
use space::Options;
use std::path::PathBuf;
use std::sync::Arc;

const USAGE: &str = "ignis-mcp: a browser for agents, over MCP

  ignis-mcp agent add NAME [--scopes look,act,debug] [--type-ok SITE]... [--site SITE]... [--files FOLDER]... [--profile] [--ask-os] [--ask-sites]
      Allows an agent and prints its token once. Without --scopes: look,act.
        --type-ok  this site gets typed text without a question
        --site     the agent may be only on these sites
        --files    files in this folder may be offered to sites (you are still asked)
        --profile  it may open tabs in your own profile, with your logins
        --ask-sites  you are asked before it goes to a site for the first time (an address can carry text out)
        --ask-os   you are asked by a dialog on your screen, not through the agent's program (which could answer for you)
  ignis-mcp agent list | ignis-mcp agent remove NAME
  ignis-mcp http  [--port 9321]          for all agents, on http://127.0.0.1:PORT/mcp, with the token
  ignis-mcp stdio --agent NAME           for one agent that starts this program itself
      both: [--browser PROGRAM] [--headless] [--browser-arg ARG]...
  everywhere: [--home FOLDER]            settings, profile, downloads (default: ~/.ignis-mcp)";

struct Args(Vec<String>);
impl Args {
    fn flag(&mut self, name: &str) -> bool {
        let n = self.0.len();
        self.0.retain(|a| a != name);
        self.0.len() < n
    }
    fn all(&mut self, name: &str) -> Result<Vec<String>, String> {
        let mut out = vec![];
        while let Some(i) = self.0.iter().position(|a| a == name) {
            if i + 1 >= self.0.len() {
                return Err(format!("{name} needs a value"));
            }
            out.push(self.0.remove(i + 1));
            self.0.remove(i);
        }
        Ok(out)
    }
    fn one(&mut self, name: &str) -> Result<Option<String>, String> {
        Ok(self.all(name)?.pop())
    }
    fn end(&self) -> Result<(), String> {
        self.0.first().map_or(Ok(()), |a| Err(format!("{a} is not understood here\n\n{USAGE}")))
    }
}

fn main() {
    if let Err(e) = run(Args(std::env::args().skip(1).collect())) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(mut a: Args) -> Result<(), String> {
    if a.0.is_empty() || a.flag("--help") || a.flag("-h") {
        println!("{USAGE}");
        return Ok(());
    }
    let user = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
    let home = match a.one("--home")? {
        Some(h) => std::path::absolute(h).map_err(|e| e.to_string())?,
        None => user.ok_or("no home folder: give --home")?.join(".ignis-mcp"),
    };
    let command = a.0.remove(0);
    if command == "agent" {
        return agents(a, &home);
    }
    if command != "http" && command != "stdio" {
        return Err(format!("{command} is not a command\n\n{USAGE}"));
    }
    let list = load(&home)?;
    if list.is_empty() {
        return Err("No agent is allowed yet, so there is nobody to serve. Allow one with: ignis-mcp agent add NAME".into());
    }
    let options = Options {
        browser: a.one("--browser")?.map(PathBuf::from).or_else(space::default_browser).ok_or("no browser found: give --browser")?,
        headless: a.flag("--headless"),
        args: a.all("--browser-arg")?,
        home: home.clone(),
    };
    if command == "stdio" {
        let name = a.one("--agent")?.ok_or("stdio needs --agent NAME")?;
        let agent = list.iter().find(|x| x.name == name).cloned().ok_or(format!("there is no agent {name}: ignis-mcp agent add {name}"))?;
        a.end()?;
        stdio::serve(Arc::new(mcp::Server::new(options, vec![])), agent);
        return Ok(());
    }
    let port = a.one("--port")?.map_or(Ok(9321), |p| p.parse::<u16>().map_err(|_| "--port must be a number"))?;
    a.end()?;
    http::serve(Arc::new(mcp::Server::new(options, list)), port)
}

fn agents(mut a: Args, home: &std::path::Path) -> Result<(), String> {
    let what = if a.0.is_empty() { String::new() } else { a.0.remove(0) };
    let mut list = load(home)?;
    if what == "list" {
        a.end()?;
        for x in &list {
            let scopes = x.scopes.iter().map(|s| s.name()).collect::<Vec<_>>().join(",");
            println!(
                "{}: {scopes}{}{}{}{}{}{}",
                x.name,
                if x.profile { "; your profile" } else { "" },
                if x.ask_os { "; asks you by a dialog" } else { "" },
                if x.ask_sites { "; asks before a new site" } else { "" },
                words("; only on ", &x.sites),
                words("; may type on ", &x.type_ok),
                words("; files from ", &x.files.iter().map(|f| f.display().to_string()).collect::<Vec<_>>())
            );
        }
        return Ok(());
    }
    let (scopes, profile, ask_os, ask_sites) = (a.one("--scopes")?, a.flag("--profile"), a.flag("--ask-os"), a.flag("--ask-sites"));
    let site = |s: String| origin_of(&s).ok_or(format!("{s} is not a site: write it as https://example.com"));
    let type_ok = a.all("--type-ok")?.into_iter().map(site).collect::<Result<Vec<_>, _>>()?;
    let sites = a.all("--site")?.into_iter().map(site).collect::<Result<Vec<_>, _>>()?;
    let files = a.all("--files")?.into_iter().map(|f| std::fs::canonicalize(&f).map_err(|e| format!("{f}: {e}"))).collect::<Result<Vec<_>, _>>()?;
    let name = if a.0.is_empty() { return Err(format!("a name is missing\n\n{USAGE}")) } else { a.0.remove(0) };
    a.end()?;
    // The name is shown in questions to the person and used as a folder name.
    if name.len() > 40 || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') || name.is_empty() {
        return Err("a name has 1 to 40 letters, digits, - or _".into());
    }
    // On macOS and Windows "Ann" and "ann" are one folder name: two agents must not share downloads.
    if what == "add" && list.iter().any(|x| x.name != name && x.name.eq_ignore_ascii_case(&name)) {
        return Err(format!("another agent has the name {name} in other letters: the name is also a folder name, and on this system capital and small letters are the same there"));
    }
    let before = list.len();
    list.retain(|x| x.name != name);
    match what.as_str() {
        "remove" if list.len() < before => {
            save(home, &list)?;
            eprintln!("{name} is removed. A running server stops accepting its token at once; a call that is already running is not cut off.");
        }
        "remove" => return Err(format!("there is no agent {name}")),
        "add" => {
            let scopes = scopes.as_deref().unwrap_or("look,act").split(',').map(|s| Scope::parse(s.trim())).collect::<Result<Vec<_>, _>>()?;
            let token = random(2);
            list.push(Agent { name: name.clone(), token: token.clone(), scopes, files, type_ok, sites, profile, ask_os, ask_sites });
            save(home, &list)?;
            if before == list.len() {
                eprintln!("{name} was there already: its settings and token are replaced.");
            }
            eprintln!("Token of {name}, for the Authorization header (Bearer). A running server knows it at once.");
            println!("{token}");
        }
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

fn words(before: &str, list: &[String]) -> String {
    if list.is_empty() { String::new() } else { format!("{before}{}", list.join(", ")) }
}
