//! The signing key of one game. Its public half is the app's id, and the id names the folder with the
//! player's saves, so a new key by accident is the worst thing that can happen here. A second file,
//! `ignis.app-id`, stays with the source code and remembers which key belongs to the game.

use crate::{At, Error, Result};
use ed25519_dalek::SigningKey;
use ignis_record::bundle::app_id;
use ignis_record::game::Game;
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

pub const ID_FILE: &str = "ignis.app-id";
const MAGIC: &str = "ignis-game-key-1";

pub struct GameKey {
    pub key: SigningKey,
    pub app_id: String,
    /// Not on disk yet.
    pub is_new: bool,
    file: PathBuf,
    id_file: PathBuf,
}

impl GameKey {
    /// Reads the key, or makes one if this game never had one. Nothing is written before
    /// [`GameKey::save`].
    pub fn load(file: &Path, game: &Game, game_folder: &Path) -> Result<Self> {
        let id_file = game_folder.join(ID_FILE);
        let known = read(&id_file)?;
        let known = known.as_ref().map(|s| s.trim());
        let bad = |why: String| Error::Key(format!("{}: {why}", file.display()));
        let (key, is_new) = match (read(file)?, known) {
            (Some(text), _) => (parse(&text, &game.id).map_err(bad)?, false),
            (None, None) => {
                let secret: Zeroizing<[u8; 32]> = Zeroizing::new(ignis_pack::random());
                (SigningKey::from_bytes(&secret), true)
            }
            (None, Some(id)) => {
                return Err(bad(format!(
                    "the key of this game is missing. Its app id is {id}; bring the key back from your backup. \
                     Only if no player has the game yet: delete {}, and a new key is made",
                    id_file.display()
                )));
            }
        };
        let app_id = app_id(key.verifying_key().as_bytes());
        if known.is_some_and(|id| id != app_id) {
            return Err(bad(format!("this is not the key that {} names", id_file.display())));
        }
        Ok(Self { key, app_id, is_new, file: file.into(), id_file })
    }

    pub fn save(&self, game: &Game) -> Result<()> {
        if self.is_new {
            let text = Zeroizing::new(format!(
                "{MAGIC} {} {}\n",
                game.id,
                *Zeroizing::new(hex::encode(self.key.as_bytes()))
            ));
            create_secret(&self.file, &text)?;
        }
        match create(&self.id_file, false) {
            Ok(mut f) => f.write_all(format!("{}\n", self.app_id).as_bytes()).at(&self.id_file),
            // It was compared when the key was read.
            Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(()),
            Err(e) => Err(e).at(&self.id_file),
        }
    }
}

fn read(file: &Path) -> Result<Option<Zeroizing<String>>> {
    match fs::read_to_string(file) {
        Ok(s) => Ok(Some(Zeroizing::new(s))),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).at(file),
    }
}

/// The messages must not repeat the text: it may be a key.
fn parse(text: &str, game: &str) -> std::result::Result<SigningKey, String> {
    let [magic, owner, secret] = text.split_whitespace().collect::<Vec<_>>()[..] else {
        return Err("is not a key file of `ignis build`".into());
    };
    let mut key = Zeroizing::new([0; 32]);
    if magic != MAGIC || hex::decode_to_slice(secret, &mut *key).is_err() {
        return Err("is not a key file of `ignis build`".into());
    }
    if owner != game {
        return Err(format!(
            "belongs to {owner:?}. Two games with one key would share one app and its saves"
        ));
    }
    Ok(SigningKey::from_bytes(&key))
}

/// Never overwrites, and only the user can read the file (on Windows: whoever can read the folder).
pub fn create_secret(file: &Path, text: &str) -> Result<()> {
    let mut f = create(file, true).at(file)?;
    f.write_all(text.as_bytes()).at(file)?;
    f.sync_all().at(file)
}

fn create(file: &Path, secret: bool) -> std::io::Result<File> {
    let mut o = File::options();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, if secret { 0o600 } else { 0o644 });
    #[cfg(not(unix))]
    let _ = secret;
    o.open(file)
}
