//! Which runtimes have known critical holes. The file is made by the runtime's publisher from Chromium's
//! release notes; this tool only reads it, so a build does not depend on the network.

use crate::{Error, Result};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Advisories {
    pub format: u32,
    /// Day this list was made, YYYY-MM-DD.
    pub published: String,
    pub critical: Vec<Advisory>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Advisory {
    pub id: String,
    /// First fixed version of every release branch that got the fix.
    pub fixed_in: Vec<String>,
}

type Version = [u32; 4];

fn version(s: &str) -> Option<Version> {
    let parts: Vec<u32> = s.split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    parts.try_into().ok()
}

impl Advisories {
    pub fn parse(json: &[u8]) -> Result<Self> {
        let bad = |why: String| Error::Advisories(why);
        let a: Advisories = serde_json::from_slice(json).map_err(|e| bad(e.to_string()))?;
        if a.format != 1 || crate::runtime::days(&a.published).is_none() {
            return Err(bad("unknown format or bad date".into()));
        }
        for c in &a.critical {
            if c.fixed_in.is_empty() || c.fixed_in.iter().any(|v| version(v).is_none()) {
                return Err(bad(format!("{}: \"fixed_in\" needs four-part versions", c.id)));
            }
        }
        Ok(a)
    }

    /// Ids of the holes that `runtime` still has.
    pub fn holes(&self, runtime: &str) -> Vec<&str> {
        let Some(r) = version(runtime) else { return vec!["unreadable version"] };
        let open = |a: &&Advisory| {
            let fixes = || a.fixed_in.iter().filter_map(|v| version(v));
            // Fixed on its own branch, or its branch started after every fix.
            !fixes().any(|f| f[..3] == r[..3] && r >= f) && !fixes().all(|f| r[..3] > f[..3])
        };
        self.critical.iter().filter(open).map(|a| a.id.as_str()).collect()
    }
}
