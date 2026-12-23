//! Looks for secrets that were built into the web files by mistake. Every player can read the
//! package, or gets the key to it, so anything in it has to be considered public.
//!
//! Refused: formats that are secret by design. Warned about: things that are often harmless. This finds
//! accidents, not somebody who hides a secret on purpose, and it does not look inside compressed files.
//! A PEM header alone is not a key: programs that read keys hold those words (Godot's engine does).

use crate::web::WebFile;
use crate::{At, Result};
use regex::bytes::Regex;
use std::fs;

#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub rule: &'static str,
    pub file: String,
    pub offset: usize,
    /// Names this finding on the command line without showing the secret.
    pub fingerprint: String,
}

#[derive(Default)]
pub struct Scan {
    pub refused: Vec<Finding>,
    pub warnings: Vec<Finding>,
    /// Files whose content is compressed.
    pub not_searched: Vec<String>,
}

/// A name alone is enough to refuse these.
const FILES: &[(&str, &str)] = &[
    ("environment file", r"(^|/)\.env(\.[^/]*)?$"),
    ("version control data", r"(^|/)\.(git|hg|svn)/"),
    ("package manager login", r"(^|/)(\.npmrc|\.yarnrc(\.yml)?|\.netrc|\.pypirc)$"),
    ("key store", r"(?i)\.(p12|pfx|jks|keystore|ppk|kdbx)$"),
    ("SSH key", r"(^|/)id_(rsa|dsa|ecdsa|ed25519)$"),
    ("Ignis secret file", r"\.secret$"),
];

const PRIVATE_KEY: &str = "private key";

const SECRETS: &[(&str, &str)] = &[
    (PRIVATE_KEY, r"-----BEGIN (?:[A-Z]+ ){0,2}PRIVATE KEY(?: BLOCK)?-----"),
    ("AWS access key", r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b"),
    ("GitHub token", r"\b(?:gh[pousr]_[A-Za-z0-9]{36,}|github_pat_[A-Za-z0-9_]{60,})"),
    ("GitLab token", r"\bglpat-[A-Za-z0-9_-]{20,}"),
    ("Slack token", r"\bxox[abeoprs]-[A-Za-z0-9-]{20,}"),
    ("payment secret key", r"\b(?:sk|rk)_live_[A-Za-z0-9]{20,}"),
    ("AI service key", r"\bsk-(?:ant|proj|svcacct)-[A-Za-z0-9_-]{20,}"),
    ("npm token", r"\bnpm_[A-Za-z0-9]{36}\b"),
    ("service account", r#""type"\s*:\s*"service_account""#),
    (
        "database address with password",
        r"\b(?:postgres(?:ql)?|mysql|mongodb(?:\+srv)?|redis|amqp)s?://[^\s:/@]+:[^\s:/@]+@",
    ),
    // Valve's Web API keys are 32 hex digits, so only the text around them tells what they are.
    ("Steam Web API key", r"(?i)(?:steam|publisher)[a-z_. -]{0,24}key[^0-9a-z]{1,8}[0-9a-f]{32}\b"),
];

const SUSPICIOUS: &[(&str, &str)] = &[
    ("Google API key (fine for some services)", r"\bAIza[0-9A-Za-z_-]{35}"),
    ("signed token (JWT)", r"\beyJ[A-Za-z0-9_-]{10,}\.eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}"),
    (
        "password or secret in code",
        r#"(?i)\b(?:password|passwd|client_?secret|api_?secret|private_?key)["']?\s*[:=]\s*["'][^"'\s]{12,}["']"#,
    ),
];

/// `own`: secrets of this build itself. They must not be in the web build in any spelling.
pub fn scan(files: &[WebFile], own: &[&[u8; 32]], allowed: &[String]) -> Result<Scan> {
    let compile = |rules: &[(&'static str, &str)]| -> Vec<(&'static str, Regex)> {
        rules.iter().map(|(n, r)| (*n, Regex::new(r).expect("rule is a valid pattern"))).collect()
    };
    let (names, secrets, suspicious) = (compile(FILES), compile(SECRETS), compile(SUSPICIOUS));
    let mut out = Scan::default();
    for f in files {
        for (rule, r) in &names {
            if r.is_match(f.name.as_bytes()) {
                out.refused.push(finding(rule, &f.name, 0, f.name.as_bytes()));
            }
        }
        if f.name.ends_with(".map") {
            out.warnings.push(finding(
                "source map (shows the readable source)",
                &f.name,
                0,
                f.name.as_bytes(),
            ));
        }
        // In pieces, so that a game file of many GB does not have to fit into memory. Each piece is searched
        // with a little of the bytes before it (for `\b` and `^`) and up to 1 MiB after it, and keeps only
        // the matches that start inside it: a match shorter than 1 MiB is found once and whole.
        let mut file = fs::File::open(&f.path).at(&f.path)?;
        let mut data = vec![];
        let mut key_found = [false; 3];
        let mut piece = 0u64;
        loop {
            let from = (piece * PIECE).saturating_sub(BEFORE);
            data.resize((piece * PIECE + PIECE + AFTER - from).min(f.size.saturating_sub(from)) as usize, 0);
            crate::blocks::read_at(&mut file, from, &mut data).at(&f.path)?;
            let own_range = piece * PIECE..(piece + 1) * PIECE;
            let mine = |start: usize| own_range.contains(&(from + start as u64));
            let at = |start: usize| (from + start as u64) as usize;
            if piece == 0
                && (data.starts_with(&[0x1f, 0x8b])
                    || data.starts_with(b"PK\x03\x04")
                    || f.name.ends_with(".br"))
            {
                out.not_searched.push(f.name.clone());
            }
            for (rules, to) in [(&secrets, &mut out.refused), (&suspicious, &mut out.warnings)] {
                for (rule, r) in rules {
                    let found = r.find_iter(&data).filter(|m| mine(m.start()));
                    let found = found.filter(|m| *rule != PRIVATE_KEY || holds_key(&data[m.end()..]));
                    to.extend(found.map(|m| finding(rule, &f.name, at(m.start()), m.as_bytes())));
                }
            }
            for key in own {
                let (small, large) = (hex::encode(key), hex::encode_upper(key));
                for (n, spelling) in
                    [key.as_slice(), small.as_bytes(), large.as_bytes()].into_iter().enumerate()
                {
                    let hit =
                        data.windows(spelling.len()).enumerate().find(|(i, w)| *w == spelling && mine(*i));
                    if let (Some((i, _)), false) = (hit, key_found[n]) {
                        key_found[n] = true;
                        out.refused.push(finding(
                            "the signing key of this very build",
                            &f.name,
                            at(i),
                            spelling,
                        ));
                    }
                }
            }
            piece += 1;
            if piece * PIECE >= f.size {
                break;
            }
        }
    }
    out.refused.retain(|f| !allowed.contains(&f.fingerprint));
    Ok(out)
}

/// The shortest key there is (Ed25519, PKCS#8) has 64 letters of data.
const KEY_DATA: usize = 40;

/// True when key data follows a PEM header, as it is written in a key file, in a string of JSON or JavaScript
/// (`\n`, pieces joined with `+` or in a list) and in the data of a program. It counts as a key when the data
/// is followed by the footer, or when a line ends between the header and the data. A program's table of
/// strings can set the next string right after a header without either.
fn holds_key(after: &[u8]) -> bool {
    let after = &after[..after.len().min(8192)];
    let letter = |c: &u8| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'/' | b'=');
    let (mut i, mut data, mut new_line) = (0, 0, false);
    while i < after.len() {
        let rest = &after[i..];
        match rest[0] {
            b'\n' | b'\r' => {
                new_line = true;
                i += 1;
            }
            // `\n` in a string, also written twice over, and a string continued on the next line.
            b'\\' => {
                let slashes = rest.iter().take_while(|c| **c == b'\\').count();
                new_line |= matches!(rest.get(slashes), Some(b'n' | b'r'));
                i += slashes + usize::from(matches!(rest.get(slashes), Some(b'n' | b'r' | b't' | b'/')));
            }
            b' ' | b'\t' | b'"' | b'\'' | b'`' | b',' => i += 1,
            // Two strings joined; inside the data `+` has letters after it.
            b'+' if !rest.get(1).is_some_and(letter) => i += 1,
            b'-' => return rest.starts_with(b"-----END ") && data >= KEY_DATA,
            _ => {
                // "Proc-Type: 4,ENCRYPTED", "DEK-Info: ...", "Version: ..." before the data.
                let name = rest.iter().take_while(|c| c.is_ascii_alphabetic() || **c == b'-').count();
                if data == 0 && name > 0 && rest[name..].starts_with(b": ") {
                    i += rest.iter().take_while(|c| !matches!(c, b'\n' | b'\r' | b'\\' | b'"' | b'\'')).count();
                    continue;
                }
                let run = rest.iter().take_while(|c| letter(c)).count();
                if run == 0 {
                    break;
                }
                data += run;
                i += run;
                if new_line && data >= KEY_DATA {
                    return true;
                }
            }
        }
    }
    false
}

const PIECE: u64 = 64 << 20;
const BEFORE: u64 = 64;
const AFTER: u64 = 1 << 20;

fn finding(rule: &'static str, file: &str, offset: usize, what: &[u8]) -> Finding {
    let mut id = Vec::new();
    for part in [rule.as_bytes(), file.as_bytes(), what] {
        id.extend((part.len() as u64).to_le_bytes());
        id.extend(part);
    }
    Finding { rule, file: file.into(), offset, fingerprint: hex::encode(&ignis_pack::sha256(&id)[..8]) }
}

#[cfg(test)]
mod tests;
