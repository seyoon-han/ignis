//! What the `ignis` tool and the launcher share: signed blocks, hashes, and which file names are safe.
//!
//! No cryptography is defined here. Signature: Ed25519 (`ed25519-dalek`). Hashes: SHA-256 (`sha2`).

pub mod manifest;
pub mod signed;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("i/o: {0}")]
    Io(#[from] std::io::Error),
    #[error("not a file of the expected kind")]
    BadMagic,
    #[error("header is larger than allowed")]
    HeaderTooLarge,
    #[error("file ends too early or has extra bytes")]
    WrongLength,
    #[error("signature does not match the trusted key")]
    BadSignature,
    #[error("signed content is malformed: {0}")]
    Malformed(String),
}

pub type Result<T> = std::result::Result<T, Error>;

pub fn random<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("operating system random source failed");
    b
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    use sha2::Digest;
    sha2::Sha256::digest(data).into()
}

/// Append a length-prefixed field, so that two different field lists never give the same bytes.
pub(crate) fn field(out: &mut Vec<u8>, data: &[u8]) {
    out.extend_from_slice(&(data.len() as u64).to_le_bytes());
    out.extend_from_slice(data);
}

/// Fixed-size byte arrays as hex strings in JSON.
pub(crate) mod hex_array {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};
    pub fn serialize<S: Serializer, const N: usize>(v: &[u8; N], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&hex::encode(v))
    }
    pub fn deserialize<'de, D: Deserializer<'de>, const N: usize>(d: D) -> Result<[u8; N], D::Error> {
        let s = String::deserialize(d)?;
        let mut out = [0u8; N];
        hex::decode_to_slice(&s, &mut out).map_err(D::Error::custom)?;
        Ok(out)
    }
}
