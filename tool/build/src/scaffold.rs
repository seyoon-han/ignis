//! `ignis new <folder>`: a small 3D game to start from.

use crate::{At, Error, Result, embedded};
use ignis_record::game::Game;
use std::fs;
use std::path::Path;

/// Writes the game. `runtime` is the Chromium version of the browser the developer uses.
pub fn new_game(dir: &Path, runtime: &str) -> Result<()> {
    if embedded::KIT.is_empty() {
        let why = "this `ignis` was built without the graphics library: build it again from the whole repository";
        return Err(Error::Option(why.into()));
    }
    if fs::read_dir(dir).is_ok_and(|mut entries| entries.next().is_some()) {
        let why = format!("{} is not empty: give a folder that does not exist yet", dir.display());
        return Err(Error::Option(why));
    }
    let folder = std::path::absolute(dir).at(dir)?;
    let called = folder.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let (game, name) = manifest(&called, &called, "index.html", runtime)?;

    let put = |to: &str, data: &[u8]| {
        let path = dir.join(to);
        fs::create_dir_all(path.parent().expect("inside the game folder")).at(&path)?;
        fs::write(&path, data).at(&path)
    };
    for (file, data) in embedded::TEMPLATE {
        let data = match std::str::from_utf8(data) {
            Ok(text) => text.replace("__NAME__", &name).into_bytes(),
            Err(_) => data.to_vec(),
        };
        put(if *file == "gitignore" { ".gitignore" } else { file }, &data)?;
    }
    for (file, data) in embedded::KIT {
        put(&format!("web/kit/{file}"), data)?;
    }
    put("ignis.game.json", game.as_bytes())?;
    put("icon.png", &icon()?)
}

/// `ignis.game.json` for a new game, and the name it got. The id comes from `id_from`, the name from
/// `name_from`; `page` is the first page.
pub fn manifest(id_from: &str, name_from: &str, page: &str, runtime: &str) -> Result<(String, String)> {
    let words: Vec<String> = id_from
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    let mut slug: String = words.join("-").chars().take(30).collect();
    slug = slug.trim_end_matches('-').to_string();
    // "my-game" is "My Game", "Zoe's game" is "Zoe's Game".
    let title = |w: &str| {
        let mut c = w.chars();
        c.next().map_or_else(String::new, |first| first.to_uppercase().chain(c).collect())
    };
    let parts = name_from.split(|c: char| c == '-' || c == '_' || c.is_whitespace()).filter(|w| !w.is_empty());
    let mut name: String = parts.map(title).collect::<Vec<_>>().join(" ").chars().take(60).collect();
    name = name.trim_end().to_string();

    let start = match page {
        "index.html" => String::new(),
        page => format!("\n  \"start\": {},", serde_json::Value::from(page)),
    };
    let manifest = |slug: &str, name: &str| {
        let name = serde_json::Value::from(name);
        format!(
            r#"{{
  "format": 1,
  "id": "com.example.{slug}",
  "name": {name},
  "version": 1,
  "display_version": "1.0.0",
  "icon": "icon.png",{start}
  "runtime": "{runtime}",
  "window": {{ "width": 1280, "height": 720 }},
  "graphics": "game",
  "servers": [],
  "guard": "signed"
}}
"#
        )
    };
    // The id takes small Latin letters and digits only; the name keeps the folder's own letters.
    if slug.is_empty() {
        slug = "my-game".into();
    }
    let mut game = manifest(&slug, &name);
    // A folder name that a system reserves ("con", "nul") or that a name cannot hold still makes a game.
    if Game::parse(game.as_bytes()).is_err() {
        slug = "my-game".into();
        game = manifest(&slug, &name);
    }
    if Game::parse(game.as_bytes()).is_err() {
        name = "My Game".into();
        game = manifest(&slug, &name);
    }
    Game::parse(game.as_bytes())?;
    Ok((game, name))
}

/// A square to replace with the game's own picture.
pub fn icon() -> Result<Vec<u8>> {
    const SIZE: i32 = 512;
    let mut pixels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let diamond = (x - SIZE / 2).abs() + (y - SIZE / 2).abs() < SIZE * 5 / 16;
            let shade = (y * 90 / SIZE) as u8;
            pixels.extend(if diamond { [255, 190 - shade, 70, 255] } else { [30, 40 + shade / 3, 80 + shade, 255] });
        }
    }
    let mut out = vec![];
    let mut e = png::Encoder::new(&mut out, SIZE as u32, SIZE as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let done = e.write_header().and_then(|mut w| w.write_image_data(&pixels));
    done.map_err(|e| Error::Icon(e.to_string()))?;
    Ok(out)
}
