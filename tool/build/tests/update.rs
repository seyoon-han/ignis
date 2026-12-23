//! What the browser needs to update an installed game by itself: the address in the web manifest, and `update.json`.

mod common;

use common::{Input, manifest};
use ignis_build::bundle::Body;
use ignis_build::{app, emit, web};
use ignis_record::game::Game;
use serde_json::{Value, json};
use std::fs;

/// The web manifest inside the package of a game with this `ignis.game.json`.
fn web_manifest(m: &Value) -> Value {
    let i = Input::new();
    i.set_manifest(m);
    let game = Game::parse(&fs::read(i.path("ignis.game.json")).unwrap()).unwrap();
    let files = web::read(&i.path("web")).unwrap();
    let (resources, _) = app::resources(&game, &files, common::png(64)).unwrap();
    let r = resources.iter().find(|r| r.name == ".well-known/manifest.webmanifest").unwrap();
    let Body::Bytes(b) = &r.body else { panic!("the web manifest is not made here") };
    serde_json::from_slice(b).unwrap()
}

#[test]
fn the_package_names_the_address_only_if_the_game_does() {
    let mut m = manifest();
    assert_eq!(web_manifest(&m).get("update_manifest_url"), None);
    m["update"] = json!("https://games.studio.com/cats/update.json");
    assert_eq!(web_manifest(&m)["update_manifest_url"], "https://games.studio.com/cats/update.json");
}

#[test]
fn update_json_has_version_name_size_and_hash_of_the_package() {
    let game = Game::parse(manifest().to_string().as_bytes()).unwrap();
    let said: Value = serde_json::from_str(&emit::update_file(&game, "My-Game.swbn", 1234, &[0xab; 32])).unwrap();
    // The same version as in the package: the browser compares the two.
    assert_eq!(web_manifest(&manifest())["version"], "7");
    assert_eq!(
        said,
        json!({"versions": [{"version": "7", "src": "My-Game.swbn", "size": 1234, "sha256": "ab".repeat(32)}]})
    );
}
