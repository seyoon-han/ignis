//! `game.swbn`, the signed web bundle that the runtime opens: its id, and what ties a launch record to
//! one exact bundle. `ignis build` writes the file, see `build/src/bundle.rs`.

use crate::{Error, Result};
use ignis_pack::manifest::Hash;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Read;
use std::path::Path;

pub const PACKAGE_FILE: &str = "game.swbn";

/// Chromium's limit for the integrity block.
const MAX_BLOCK: u64 = 1 << 20;

/// Host name of the app, `isolated-app://<id>`: base32 of the public key and the key type 0, 1, 2.
pub fn app_id(key: &[u8; 32]) -> String {
    let bytes: Vec<u8> = key.iter().copied().chain([0, 1, 2]).collect();
    let bits = |i: usize| u16::from_be_bytes([bytes[i / 8], *bytes.get(i / 8 + 1).unwrap_or(&0)]);
    (0..bytes.len() * 8)
        .step_by(5)
        .map(|i| char::from(b"abcdefghijklmnopqrstuvwxyz234567"[usize::from(bits(i) >> (11 - i % 8) & 31)]))
        .collect()
}

/// A bundle starts with its integrity block, which holds the signature over everything that follows.
/// So the hash of this block fixes every byte of the file, and the launcher does not have to read all
/// of it: the runtime does that in every session, before it uses the first byte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seal {
    pub size: u64,
    pub block_size: u64,
    pub block_sha256: Hash,
}

impl Seal {
    pub(crate) fn is_sane(&self) -> bool {
        (1..=MAX_BLOCK).contains(&self.block_size) && self.block_size < self.size
    }

    pub fn verify(&self, file: &Path) -> Result<()> {
        let f = File::open(file).map_err(|e| Error::Package(format!("{PACKAGE_FILE}: {e}")))?;
        let size = f.metadata()?.len();
        let mut block = vec![];
        f.take(self.block_size).read_to_end(&mut block)?;
        if size != self.size || ignis_pack::sha256(&block) != self.block_sha256.0 {
            return Err(Error::Package("is not the one this build was made with, or was changed".into()));
        }
        Ok(())
    }
}
