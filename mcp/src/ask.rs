//! The browser asks the person itself. A browser with the Ignis patch has the DevTools command `Ignis.ask`: it shows a window of
//! its own (not a page, not this program, not the agent's program), makes the sentence from the fields below, and returns the
//! person's answer. No agent program, gateway or auto-approve can press its buttons. Stock Chrome has no such command, and a
//! headless browser says that nobody can be asked: the question then goes the old way (the client's MCP elicitation, or `--ask-os`).

use crate::space::Browser;
use serde_json::{Value, json};
use std::time::Duration;

/// What is asked, in fields. The words of the question are made by the browser from `kind`, `site`, `files` and `name`; `text` is
/// the sentence for the old ways, where this program has to write it.
#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    /// `type`, `visit`, `upload`, `download` or `tool`.
    pub kind: &'static str,
    /// scheme://host[:port], or "null" for a page without a site of its own.
    pub site: String,
    /// Upload: the names of the files, not their folders.
    pub files: Vec<String>,
    /// Download: the name of the file, if it is known before the download begins.
    pub name: Option<String>,
    pub text: String,
}

impl Question {
    pub fn new(kind: &'static str, site: &str, text: String) -> Question {
        Question { kind, site: site.into(), files: vec![], name: None, text }
    }
}

/// What the browser said.
#[derive(Debug, PartialEq)]
pub enum Said {
    /// Yes, this time.
    Once,
    /// Yes for this agent, site and kind until the browser closes. The browser keeps this itself.
    Site,
    No,
    /// The window went away without an answer.
    Closed,
    /// Not now, with the reason to give the agent.
    Try(String),
    /// Nobody can be asked there (headless, no window, an old browser): use the old way.
    Nobody,
}

/// The parameters of `Ignis.ask`.
pub fn params(agent: &str, q: &Question, target: &str) -> Value {
    let mut p = json!({"agent": agent, "site": q.site, "kind": q.kind, "tab": target});
    if !q.files.is_empty() {
        p["files"] = json!(q.files);
    }
    if let Some(name) = &q.name {
        p["name"] = json!(name);
    }
    p
}

/// The browser's answer to `Ignis.ask`, or its error.
pub fn said(answer: Result<Value, String>) -> Said {
    let v = match answer {
        Ok(v) => v,
        // A browser without the command is a browser without the window.
        Err(e) if e.contains("wasn't found") => return Said::Nobody,
        Err(e) => return Said::Try(format!("the browser could not ask the person: {e}")),
    };
    match v["result"].as_str().unwrap_or("") {
        "once" => Said::Once,
        "site" => Said::Site,
        "no" => Said::No,
        "closed" => Said::Closed,
        "busy" => Said::Try("the person is being asked something else: try again in a moment".into()),
        "limited" => Said::Try(format!("the browser asks the person at most six questions a minute: try again in {} s", v["retryAfterSeconds"].as_u64().unwrap_or(60))),
        "nobody" => Said::Nobody,
        // An answer that this program does not know is not a yes.
        other => Said::Try(format!("the browser gave an answer this program does not know ({})", crate::mark::line(other, 30))),
    }
}

impl Browser {
    /// Asks the person in the browser's own window, on the window of `target` (the tab's id). Blocks until the person has answered, the
    /// window went away, or the browser's two minutes are over.
    pub fn ask_person(&self, agent: &str, q: &Question, target: &str) -> Said {
        said(self.cdp.call_for("", "Ignis.ask", params(agent, q, target), Duration::from_secs(135)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_go_to_the_browser_and_text_does_not() {
        let mut q = Question::new("upload", "https://files.example", "SENTENCE".into());
        q.files = vec!["a.txt".into(), "b.txt".into()];
        let p = params("ann", &q, "TARGET");
        assert_eq!(p, json!({"agent": "ann", "site": "https://files.example", "kind": "upload", "tab": "TARGET", "files": ["a.txt", "b.txt"]}));
        assert!(!p.to_string().contains("SENTENCE"), "the browser makes the sentence; no free text goes to it");
        let mut d = Question::new("download", "https://x.example", String::new());
        d.name = Some("setup.exe".into());
        assert_eq!(params("ann", &d, "T")["name"], "setup.exe");
        assert!(params("ann", &Question::new("type", "null", String::new()), "T").get("files").is_none());
    }

    #[test]
    fn answers() {
        let r = |s: &str| said(Ok(json!({"result": s, "retryAfterSeconds": 12})));
        assert_eq!(r("once"), Said::Once);
        assert_eq!(r("site"), Said::Site);
        assert_eq!(r("no"), Said::No);
        assert_eq!(r("closed"), Said::Closed);
        assert_eq!(r("nobody"), Said::Nobody);
        assert!(matches!(r("busy"), Said::Try(t) if t.contains("something else")));
        assert!(matches!(r("limited"), Said::Try(t) if t.contains("12 s")));
    }

    #[test]
    fn nothing_unknown_is_a_yes() {
        for odd in ["", "yes", "Once", "allow"] {
            assert!(matches!(said(Ok(json!({"result": odd}))), Said::Try(_)), "{odd}");
        }
        assert!(matches!(said(Ok(json!({}))), Said::Try(_)));
        assert!(matches!(said(Ok(Value::Null)), Said::Try(_)));
    }

    #[test]
    fn a_browser_without_the_command_means_the_old_way() {
        assert_eq!(said(Err("'Ignis.ask' wasn't found".into())), Said::Nobody);
        // Any other failure is not a yes and not the old way: the person is not asked behind the browser's back.
        assert!(matches!(said(Err("No target with given id".into())), Said::Try(_)));
        assert!(matches!(said(Err("the browser is closed".into())), Said::Try(_)));
    }
}
