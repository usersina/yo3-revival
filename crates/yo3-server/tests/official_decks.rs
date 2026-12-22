//! Our official decks (`engine/added/decks/`, Load Deck's Official tab): each one is a deck a player may duel with, so it
//! passes the server's deck check under the login banlist, Revival Season (sizes, the Extra Deck's placement, the banlist's limits, cards
//! the engine has), and no two share a name; an anime list is checked with anime cards on. Skipped without the game or the engine.
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;

#[test]
fn every_official_deck_passes_the_deck_check_under_the_login_banlist() {
    let game = std::env::var_os("YO3_GAME_DIR").map(PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
    let engine = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    if !game.join("package/data002.ypk").is_file() || !engine.join("vendor/cardinfo.json").is_file() {
        eprintln!("game not installed or engine not fetched; skipping");
        return;
    }
    // nextest runs each test in its own process
    unsafe { std::env::set_var("YO3_ENGINE_DIR", &engine) };
    let root = std::env::temp_dir().join(format!("yo3-official-decks-{}", std::process::id()));
    let mut cfg = yo3_server::Config::ephemeral(root.clone());
    cfg.game_dir = game;
    let world = yo3_server::game_world(&cfg).unwrap();
    // The decks as written: printed cards on, as on a server from before the card groups (each switch combination:
    // `with_every_switch_combination_every_deck_still_offered_is_in_play`).
    world.settings.set("more-cards", "on").unwrap();
    // The login banlist is the server's default, Revival Season (banlists::BUILT_IN), not the game's Season 16.
    let regulation = world.settings.now().login_regulation;
    assert_eq!(world.banlists.iter().find(|(id, _)| *id == regulation).map(|(_, n)| n.as_str()), Some(yo3_server::banlists::BUILT_IN_NAME));
    let decks = world.added.official_decks.clone();
    yo3_data::added::check_official_decks(&decks).unwrap();
    let mut problems = vec![];
    let mut names = HashSet::new();
    for d in &decks {
        world.settings.set("anime-cards", if d.anime_of.is_some() { "on" } else { "off" }).unwrap();
        if !names.insert((d.name.clone(), d.anime_of.is_some())) {
            problems.push(format!("{}: a second deck of that name", d.name));
        }
        let deck = world.place_deck(&yo3_server::front::Deck { id: d.recipe_id(), name: d.name.clone(), main: d.main.clone(), extra: d.extra.clone(), ..Default::default() });
        let mut owned = BTreeMap::new();
        for row in deck.cards() {
            *owned.entry(row).or_insert(0) += 1;
        }
        if let Err(refused) = yo3_server::deckcheck::check(&world, regulation, &owned, &deck) {
            let why = yo3_server::deckcheck::explain(&world, regulation, &owned, &deck);
            problems.push(format!("{} (slot {}): {refused:?} {why:?}", d.name, d.slot));
        }
    }
    let _ = std::fs::remove_dir_all(root);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
