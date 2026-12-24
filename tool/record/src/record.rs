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
    Epic,
    Direct,
}

impl Channel {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "steam" => Self::Steam,
            "epic" => Self::Epic,
            "direct" => Self::Direct,
            _ => return None,
        })
    }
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
    /// The shop's own library, for the launcher. A build without it has no shop to talk to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shop: Option<FileList>,
}

/// The one name under which a launcher looks for the library of a shop.
pub fn shop_library(channel: Channel, platform: Platform) -> Option<&'static str> {
    Some(match (channel, platform) {
        (Channel::Steam, Platform::Windows) => "steam_api64.dll",
        (Channel::Steam, Platform::Macos) => "libsteam_api.dylib",
        (Channel::Epic, Platform::Windows) => "EOSSDK-Win64-Shipping.dll",
        (Channel::Epic, Platform::Macos) => "libEOSSDK-Mac-Shipping.dylib",
        (Channel::Direct, _) => return None,
    })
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
        if self.channel == Channel::Epic && self.game.epic.is_none() {
            return Err(Error::Record("Epic build without the ids of the game at Epic".into()));
        }
        if let Some(shop) = &self.shop {
            let name = shop_library(self.channel, self.platform);
            if shop.files.len() != 1 || !shop.links.is_empty() || name != Some(&shop.files[0].path) {
                return Err(Error::Record("the shop's folder holds one file, the library of the shop".into()));
            }
            if self.channel == Channel::Epic && self.game.epic.as_ref().is_none_or(|e| e.login.is_none()) {
                return Err(Error::Record("Epic's library without \"epic.login\"".into()));
            }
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
