//! A hash as text, and the file names that a package may have.

use crate::{Error, Result, hex_array};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Hash(#[serde(with = "hex_array")] pub [u8; 32]);

/// Allow only plain relative paths that mean the same on Windows and macOS.
pub fn check_path(p: &str) -> Result<()> {
    let bad = || Err(Error::Malformed(format!("unsafe path {p:?}")));
    if p.is_empty() || p.len() > 1000 {
        return bad();
    }
    for part in p.split('/') {
        if part.is_empty() || part == "." || part == ".." || part.ends_with(['.', ' ']) {
            return bad();
        }
        if part.chars().any(|c| c.is_control() || r#"\:*?"<>|"#.contains(c)) {
            return bad();
        }
        let stem = part.split('.').next().unwrap().trim_end().to_ascii_uppercase();
        let numbered = |p: &str| {
            stem.strip_prefix(p).is_some_and(|n| n.chars().count() == 1 && "0123456789¹²³".contains(n))
        };
        if matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
            || numbered("COM")
            || numbered("LPT")
        {
            return bad();
        }
    }
    Ok(())
}
