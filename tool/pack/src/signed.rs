//! `magic (8) | length (u32 LE) | JSON | Ed25519 signature (64)`.
//!
//! The signature covers the exact bytes in the file. JSON is parsed only after it checks out.

use crate::{Error, Result};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use std::io::Read;

pub const MAX_HEADER: u32 = 16 << 20;
pub const OVERHEAD: u64 = 8 + 4 + 64;

/// The magic is part of the signed message, so a block of one kind can never pass as another.
fn message(magic: &[u8; 8], body: &[u8]) -> Vec<u8> {
    let mut m = Vec::with_capacity(body.len() + 48);
    m.extend_from_slice(b"ignis signed header v1\0");
    m.extend_from_slice(magic);
    crate::field(&mut m, body);
    m
}

pub fn seal(magic: &[u8; 8], body: &[u8], key: &SigningKey) -> Vec<u8> {
    let sig = key.sign(&message(magic, body));
    let mut out = Vec::with_capacity(body.len() + OVERHEAD as usize);
    out.extend_from_slice(magic);
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(body);
    out.extend_from_slice(&sig.to_bytes());
    out
}

pub fn open(magic: &[u8; 8], r: &mut impl Read, key: &VerifyingKey) -> Result<Vec<u8>> {
    let mut head = [0u8; 12];
    read_all(r, &mut head)?;
    if &head[..8] != magic {
        return Err(Error::BadMagic);
    }
    let len = u32::from_le_bytes(head[8..].try_into().unwrap());
    if len > MAX_HEADER {
        return Err(Error::HeaderTooLarge);
    }
    let mut body = vec![0u8; len as usize];
    read_all(r, &mut body)?;
    let mut sig = [0u8; 64];
    read_all(r, &mut sig)?;
    key.verify_strict(&message(magic, &body), &Signature::from_bytes(&sig))
        .map_err(|_| Error::BadSignature)?;
    Ok(body)
}

fn read_all(r: &mut impl Read, buf: &mut [u8]) -> Result<()> {
    r.read_exact(buf).map_err(|e| match e.kind() {
        std::io::ErrorKind::UnexpectedEof => Error::WrongLength,
        _ => Error::Io(e),
    })
}
