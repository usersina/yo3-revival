//! The added cards built without starting the server (`added_cards_offline`): Desktop makes the game's card files from them
//! before Play, so they must be the ones the server would serve its launcher (`World::added_render`): the anime setting
//! and the players' own banlists in its data folder included.
use serde_json::{Value, json};

#[test]
fn the_added_cards_built_offline_follow_the_servers_data_folder() {
    let game = yo3_data::default_game_dir();
    if std::env::var_os("YO3_ENGINE_DIR").is_none() {
        // SAFETY: this test binary's only test, before any thread reads the environment.
        unsafe { std::env::set_var("YO3_ENGINE_DIR", concat!(env!("CARGO_MANIFEST_DIR"), "/../../engine")) }
    }
    let Some(engine) = yo3_server::engine::Engine::dir() else { eprintln!("no rules engine; skipping"); return };
    if !game.join("yo3.exe").is_file() || !engine.join("added-cards.json").is_file() { eprintln!("no game or added cards; skipping"); return }
    let fresh = yo3_server::added_cards_offline(&game, None).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&fresh).unwrap()["anime_only_banned"], true);

    let dir = std::env::temp_dir().join(format!("yo3-added-offline-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    yo3_server::store::initialize(&dir).unwrap();
    // A new install (v0.1.74 on Windows): Desktop prepared a list without Revival Season, the server it then made handed one
    // with it, and the helper made all the files again while the player waited.
    assert!(serde_json::from_str::<Value>(&fresh).unwrap()["banlists"].as_array().unwrap().iter().any(|b| b["name"] == "Revival Season"), "the built-in banlist");
    assert_eq!(fresh, yo3_server::added_cards_offline(&game, Some(&dir)).unwrap(), "a server not made yet and one just made hand out the same list");
    yo3_server::settings::Live::open(Some(&dir.join("settings.json")), vec![]).unwrap().set("anime-cards", "on").unwrap();
    // Blue-Eyes White Dragon's passcode, Forbidden.
    let request = json!({"op": "banlist_import", "name": "Goat", "conf": "!Goat\n89631139 0 --Blue-Eyes\n"});
    yo3_server::player_banlists::offline(&dir, &game, 1, "Yugi", &request).unwrap();
    let kept: Value = serde_json::from_str(&yo3_server::added_cards_offline(&game, Some(&dir)).unwrap()).unwrap();
    assert_ne!(kept["anime_only_banned"], true, "anime cards on: the anime-only cards are not Forbidden");
    assert!(kept["banlists"].as_array().unwrap().iter().any(|b| b["name"] == "Goat"), "the player's banlist: {}", kept["banlists"]);
    let _ = std::fs::remove_dir_all(&dir);
}
