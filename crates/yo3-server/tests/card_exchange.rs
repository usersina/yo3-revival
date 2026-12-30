//! Decks go between the game and EDOPro card for card: every card of the game and every added one has the passcode EDOPro
//! knows it by, and that passcode names the same card on the way back. Skips without the game or the engine's data.
use std::collections::BTreeSet;
use std::path::Path;

use yo3_server::ydk::SECOND_PRINTS;

/// Konami's prize cards nobody has written effects for (`engine::NOT_IN_THE_ENGINE`): no duel takes them here, so no deck
/// brings or loses one. Armament of the Lethal Lords, Tyr, Lorelei, Aggiba, Skuna.
const PRIZES: [u16; 5] = [6959, 7992, 7993, 8610, 8611];
const TOKEN: u32 = 10;

#[test]
fn every_card_has_the_passcode_edopro_knows_it_by_and_comes_back() {
    let game = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
    let engine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    if !game.join("yo3.exe").is_file() || !engine.join("vendor/cardinfo.json").is_file() { eprintln!("no game or engine; skipping"); return }
    let map = yo3_server::ydk::Passcodes::load(&engine).unwrap();
    let of_game: BTreeSet<u16> = yo3_data::GameData::load(&game).unwrap().cards.iter().filter(|c| c.cid > 0 && c.kind != TOKEN).map(|c| c.cid).collect();
    let added = yo3_data::added::Added::load(&engine).unwrap().cards;
    let of_ours: BTreeSet<u16> = added.iter().filter(|c| !c.token).map(|c| c.cid).collect();
    println!("{} cards of the game, {} added", of_game.len(), of_ours.len());
    let none: Vec<u16> = of_game.union(&of_ours).copied().filter(|&c| map.passcode(c).is_none()).collect();
    let astray: Vec<(u16, u32, Option<u16>)> = of_game.union(&of_ours).filter_map(|&c| Some((c, map.passcode(c)?)))
        .map(|(c, code)| (c, code, map.cid(code))).filter(|&(c, _, back)| back != Some(SECOND_PRINTS.iter().find(|p| p.0 == c).map_or(c, |p| p.1))).collect();
    assert_eq!(astray, [], "(card, its passcode, what that names)");
    assert_eq!(none, PRIZES);
}
