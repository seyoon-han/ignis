//! `ignis build`: web build + `ignis.game.json` + runtime folder in, folders for Windows and macOS out.
//!
//! The same input, with the same key, gives the same bytes. There is no clock, no random source and no
//! absolute path in anything that is written.

pub mod advisories;
pub mod app;
pub mod blocks;
pub mod brand;
pub mod browser;
pub mod build;
pub mod bundle;
pub mod check;
pub mod dev;
pub mod emit;
pub mod engine;
pub mod fetch;
pub mod epic;
pub mod importmap;
pub mod loaders;
pub mod folder;
pub mod icon;
pub mod key;
pub mod library;
pub mod runtime;
pub mod scaffold;
pub mod secrets;
pub mod verify;
pub mod web;
pub mod web_bundle;

/// The game template and the game kit, put in by `build.rs`.
pub mod embedded {
    include!(concat!(env!("OUT_DIR"), "/embedded.rs"));
}

/// A message about `ignis.game.json`, with what to do about it.
pub fn explain(message: &str) -> String {
    let message = message.replace("file: ", "");
    let named = |start: &str| message.split_once(start).and_then(|(_, rest)| rest.split_once('`')).map(|(n, _)| n.to_string());
    let hint = if message.contains("trailing comma") {
        "remove the comma before the closing } or ]".to_string()
    } else if let Some(field) = named("missing field `") {
        let like = match field.as_str() {
            "format" | "version" => "1",
            "id" => "\"com.yourstudio.game\"",
            "name" => "\"My Game\"",
            "display_version" => "\"1.0.0\"",
            "icon" => "\"icon.png\"",
            "runtime" => "\"159.0.8154.113\" (the version of the browser you build with)",
            "guard" => "\"signed\"",
            "servers" => "[]",
            _ => "...",
        };
        format!("add \"{field}\": {like}")
    } else if let Some(field) = named("unknown field `") {
        format!("remove \"{field}\" or mend its spelling")
    } else {
        return message;
    };
    format!("{message}: {hint}")
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("i/o: {path}: {source}")]
    Io { path: String, source: std::io::Error },
    #[error("{0}")]
    Record(#[from] ignis_record::Error),
    #[error("{0}")]
    Package(#[from] ignis_pack::Error),
    #[error("key: {0}")]
    Key(String),
    #[error("web build: {0}")]
    Web(String),
    #[error("web build contains what looks like secrets:\n{}", list(.0))]
    Secrets(Vec<secrets::Finding>),
    #[error("icon: {0}")]
    Icon(String),
    #[error("runtime: {0}")]
    Runtime(String),
    #[error(
        "runtime {version} has known critical holes: {holes}. Take a newer runtime, or say why this one is acceptable with --accept-vulnerable-runtime REASON"
    )]
    Vulnerable { version: String, holes: String },
    #[error("advisories: {0}")]
    Advisories(String),
    #[error("{0}")]
    Option(String),
    #[error("self-check failed, nothing was written: {0}")]
    SelfCheck(String),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Say which file an i/o error is about.
pub(crate) trait At<T> {
    fn at(self, path: &std::path::Path) -> Result<T>;
}

impl<T> At<T> for std::io::Result<T> {
    fn at(self, path: &std::path::Path) -> Result<T> {
        self.map_err(|source| Error::Io { path: path.display().to_string(), source })
    }
}

fn list(found: &[secrets::Finding]) -> String {
    let lines: Vec<String> = found
        .iter()
        .map(|f| format!("  {} at byte {}: {} (finding {})", f.file, f.offset, f.rule, f.fingerprint))
        .collect();
    format!("{}\nRemove them. If one is harmless: --allow-finding ID", lines.join("\n"))
}
