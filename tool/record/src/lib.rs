//! What `ignis build`, the launcher and the runtime have in common: the studio's manifest, the list
//! of runtime files, and the signed launch record (`app.ignis`) that ties both to one game package.

pub mod bundle;
pub mod files;
pub mod game;
pub mod record;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("i/o: {0}")]
    Io(#[from] std::io::Error),
    #[error("ignis.game.json: {field}: {why}")]
    Manifest { field: &'static str, why: String },
    #[error("launch record: {0}")]
    Record(String),
    #[error("{0}")]
    Signed(#[from] ignis_pack::Error),
    #[error("game package: {0}")]
    Package(String),
    #[error("unsafe path or link: {0}")]
    UnsafePath(String),
    #[error("runtime file is missing: {0}")]
    Missing(String),
    #[error("runtime file was changed: {0}")]
    Changed(String),
    #[error("runtime folder contains a file that is not on the list: {0}")]
    Extra(String),
}

pub type Result<T> = std::result::Result<T, Error>;
