//! `app.ignis`: one signed file that says which game package, which runtime files and which settings
//! belong together. The launcher program carries only the studio's public key and the game's id, so it
//! does not have to be rebuilt and signed again for every update.
//!
//! It has the same key as the package, so it also names the id that the runtime has to insist on.

use crate::bundle::Seal;
use crate::files::FileList;
use crate::game::Game;
use crate::{Error, Result};
use ed25519_dalek::{SigningKey, VerifyingKey};
use ignis_pack::signed;
use serde::{Deserialize, Serialize};

/// Part of the signed message, so another signed block can never pass as a launch record.
pub const RECORD_MAGIC: &[u8; 8] = b"IGNAPP01";
pub const RECORD_FILE: &str = "app.ignis";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Platform {
    Windows,
    Macos,
}

impl Platform {
    pub fn name(self) -> &'static str {
        match self {
            Platform::Windows => "windows",
            Platform::Macos => "macos",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Channel {
    Steam,
    Direct,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub format: u32,
    pub platform: Platform,
    pub channel: Channel,
    pub game: Game,
    pub package: Seal,
    /// Path of the program inside the runtime folder.
    pub program: String,
    pub runtime: FileList,
}

impl Record {
    pub fn seal(&self, key: &SigningKey) -> Result<Vec<u8>> {
        self.validate()?;
        let body = serde_json::to_vec(self).expect("record serialises");
        if body.len() > signed::MAX_HEADER as usize {
            return Err(Error::Record("too large".into()));
        }
        Ok(signed::seal(RECORD_MAGIC, &body, key))
    }

    pub fn open(bytes: &[u8], key: &VerifyingKey) -> Result<Self> {
        let mut rest = bytes;
        let body = signed::open(RECORD_MAGIC, &mut rest, key)?;
        if !rest.is_empty() {
            return Err(Error::Record("extra bytes at the end".into()));
        }
        let r: Record = serde_json::from_slice(&body).map_err(|e| Error::Record(e.to_string()))?;
        r.validate()?;
        Ok(r)
    }

    /// A valid signature shows who wrote the record, not that it is sane.
    pub fn validate(&self) -> Result<()> {
        if self.format != 2 {
            return Err(Error::Record(format!("unknown format {}", self.format)));
        }
        self.game.validate()?;
        self.runtime.validate()?;
        if !self.package.is_sane() {
            return Err(Error::Record("impossible sizes of the game package".into()));
        }
        if self.channel == Channel::Steam && self.game.steam.is_none() {
            return Err(Error::Record("Steam build without a Steam app id".into()));
        }
        if self.platform == Platform::Windows && !self.runtime.links.is_empty() {
            return Err(Error::Record("links in a Windows runtime".into()));
        }
        if !self.runtime.files.iter().any(|f| f.path == self.program) {
            return Err(Error::Record(format!("program {:?} is not a runtime file", self.program)));
        }
        Ok(())
    }
}
