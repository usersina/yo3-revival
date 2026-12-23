//! Custom NPCs (`engine/added/npcs/`, carried in the added cards): Dartz in Kaiba Corporation's slot 25 (ids 195-197),
//! on the Yu-Gi-Oh! tab, with a printed deck per level and an anime deck while the server has anime cards on.
mod common;
use std::sync::Arc;
use yo3_proto::Value;
use yo3_server::front::World;

#[test]
fn dartz_joins_the_roster_with_printed_and_anime_decks() {
    let game = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
    let engine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    if !game.join("package/data002.ypk").is_file() || !engine.join("added-cards.json").is_file() { return }
    let added = yo3_data::added::Added::load(&engine).unwrap();
    let mut data = yo3_data::GameData::load(&game).unwrap();
    data.cards.add(&added).unwrap();
    let mut world = World { added: Arc::new(added), ..World::new(vec![]) };
    yo3_server::add_custom_npcs(&mut world, &data);
    assert!(world.npcs.windows(3).any(|w| w == [195, 196, 197]), "{:?}", world.npcs);
    assert_eq!(world.npc_names.get(&195).map(String::as_str), Some("Dartz"));
    for id in [195, 196, 197] {
        assert_eq!(world.npc_decks[&id].main.len(), 40, "every card of level {id}'s deck is one of the server's");
        assert_eq!(world.npc_anime_decks[&id].main.len(), 40);
    }
    let row = |name: &str| data.cards.iter().find(|c| c.name == name).unwrap().row;
    let gigas = row("Orichalcos Gigas");
    world.settings.set("anime-cards", "off").unwrap();
    assert!(!world.npc_deck(195).unwrap().main.contains(&gigas), "printed deck with anime cards off");
    world.settings.set("anime-cards", "on").unwrap();
    assert!(world.npc_deck(195).unwrap().main.contains(&gigas), "anime deck with them on");
    // The roster (0x2711): Dartz's three levels on tab 0.
    let mut c = common::Server::with_world(world).join(1001, "Yugi");
    let roster = c.send(common::req(0x2710)).remove(0);
    let dartz: Vec<_> = roster.items.iter().filter(|i| matches!(i.get("npc_id").and_then(Value::as_u32), Some(195..=197))).collect();
    assert_eq!(dartz.len(), 3);
    assert!(dartz.iter().all(|i| i.get("npc_type").and_then(Value::as_u32) == Some(0)));
}

/// The last custom slot (99, `CUSTOM_NPC_SLOTS`): its three levels are ids 417-419 on the tab it names, as the client's
/// list takes any character on any of its three tabs (0x4BFBA0); a slot past it is refused when the added cards load.
#[test]
fn the_last_custom_slot_joins_the_roster_on_its_tab() {
    let game = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
    let engine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    if !game.join("package/data002.ypk").is_file() || !engine.join("added-cards.json").is_file() { return }
    let mut added = yo3_data::added::Added::load(&engine).unwrap();
    let dartz = added.npcs.iter().find(|n| n.name == "Dartz").unwrap().clone();
    let last = *yo3_data::added::CUSTOM_NPC_SLOTS.end();
    added.npcs.push(yo3_data::added::AddedNpc { slot: last, name: "The Last Slot".into(), series: 2, body: 9, figure: None, ..dartz.clone() });
    assert!(yo3_data::added::check_npcs(&added.npcs).is_ok());
    assert!(yo3_data::added::check_npcs(&[yo3_data::added::AddedNpc { slot: last + 1, ..dartz }]).is_err());
    let mut data = yo3_data::GameData::load(&game).unwrap();
    data.cards.add(&added).unwrap();
    let mut world = World { added: Arc::new(added), ..World::new(vec![]) };
    yo3_server::add_custom_npcs(&mut world, &data);
    let ids = [120 + 3 * last, 121 + 3 * last, 122 + 3 * last];
    assert_eq!(ids, [417, 418, 419]);
    assert!(world.npcs.ends_with(&ids), "{:?}", world.npcs);
    let mut c = common::Server::with_world(world).join(1001, "Yugi");
    let roster = c.send(common::req(0x2710)).remove(0);
    let last_slot: Vec<_> = roster.items.iter().filter(|i| i.get("npc_id").and_then(Value::as_u32).is_some_and(|id| ids.contains(&id))).collect();
    assert_eq!(last_slot.len(), 3);
    assert!(last_slot.iter().all(|i| i.get("npc_type").and_then(Value::as_u32) == Some(2)));
}

/// Every custom NPC's decks, as the server builds them from `engine/added/npcs/`: each card name is one the server
/// knows (none left out), and each level's deck passes the server's deck check (`deckcheck::check`: sizes, Extra Deck
/// placement, three copies at most under the Unlimited list: NPCs aren't held to a banlist, players are; cards the engine has) with anime cards off (the printed deck, no anime-only card) and
/// on (the anime deck); and each has a bot style.
#[test]
fn every_custom_npcs_decks_load_and_pass_the_deck_check_in_both_modes() {
    let game = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
    let engine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    if !game.join("package/data002.ypk").is_file() || !engine.join("vendor/cardinfo.json").is_file() { return }
    // nextest runs each test in its own process
    unsafe { std::env::set_var("YO3_ENGINE_DIR", &engine) };
    let root = std::env::temp_dir().join(format!("yo3-custom-npc-decks-{}", std::process::id()));
    let mut cfg = yo3_server::Config::ephemeral(root.clone());
    cfg.game_dir = game;
    let world = yo3_server::game_world(&cfg).unwrap();
    // The decks as written: printed cards on, as on a server from before the card groups (each switch combination:
    // `with_every_switch_combination_every_deck_still_offered_is_in_play`).
    world.settings.set("more-cards", "on").unwrap();
    let npcs = world.added.npcs.clone();
    assert!(!npcs.is_empty());
    let mut problems = vec![];
    for npc in &npcs {
        if yo3_server::npc::style(&npc.name).is_null() {
            problems.push(format!("{}: no bot style (npc_characters.json)", npc.name));
        }
        for (id, level) in npc.ids().into_iter().zip(&npc.levels) {
            let printed = &world.npc_decks[&id];
            if printed.main.len() != level.deck.len() || printed.extra.len() != level.extra.len() {
                problems.push(format!("{} level {id}: a printed card name the server doesn't know", npc.name));
            }
            if let Some(anime) = world.npc_anime_decks.get(&id)
                && (anime.main.len() != level.anime_deck.len() || anime.extra.len() != level.anime_extra.len()) {
                problems.push(format!("{} level {id}: an anime card name the server doesn't know", npc.name));
            }
            for w in &level.anime_waiting {
                if !level.anime_deck.contains(&w.instead) && !level.anime_extra.contains(&w.instead) {
                    problems.push(format!("{} level {id}: {} waits in place of {}, which the anime deck doesn't have", npc.name, w.card, w.instead));
                }
            }
            for anime in ["off", "on"] {
                world.settings.set("anime-cards", anime).unwrap();
                let deck = world.npc_deck(id).unwrap().clone();
                let mut owned = std::collections::BTreeMap::new();
                for row in deck.cards() { *owned.entry(row).or_insert(0) += 1 }
                // NPCs aren't held to a banlist (only players are): any card, three copies each.
                let regulation = yo3_server::front::UNLIMITED_REGULATION;
                if let Err(refused) = yo3_server::deckcheck::check(&world, regulation, &owned, &deck) {
                    let why = yo3_server::deckcheck::explain(&world, regulation, &owned, &deck);
                    problems.push(format!("{} level {id}, anime cards {anime}: {refused:?} {why:?}", npc.name));
                }
            }
        }
    }
    // The game's own NPCs' printed decks of ours (their Boss decks): every name known, legal with anime cards off.
    world.settings.set("anime-cards", "off").unwrap();
    for npc in &world.added.game_npcs {
        for (id, level) in npc.ids().into_iter().zip(&npc.levels) {
            if level.deck.is_empty() { continue }
            let printed = &world.npc_decks[&id];
            if printed.main.len() != level.deck.len() || printed.extra.len() != level.extra.len() {
                let known: std::collections::HashSet<&String> = world.card_names.values().collect();
                let unknown: Vec<&String> = level.deck.iter().chain(&level.extra).filter(|n| !known.contains(n)).collect();
                problems.push(format!("{} level {id}: printed card names the server doesn't know: {unknown:?}", npc.name));
            }
            let deck = world.place_deck(&world.npc_deck(id).unwrap());
            let mut owned = std::collections::BTreeMap::new();
            for row in deck.cards() { *owned.entry(row).or_insert(0) += 1 }
            let regulation = yo3_server::front::UNLIMITED_REGULATION;
            if let Err(refused) = yo3_server::deckcheck::check(&world, regulation, &owned, &deck) {
                let why = yo3_server::deckcheck::explain(&world, regulation, &owned, &deck);
                problems.push(format!("{} level {id}, anime cards off: {refused:?} {why:?}", npc.name));
            }
        }
    }
    // The game's own NPCs' anime decks (`game_npcs`): every name known, legal with anime cards on.
    world.settings.set("anime-cards", "on").unwrap();
    for npc in &world.added.game_npcs {
        for (id, level) in npc.ids().into_iter().zip(&npc.levels) {
            if level.anime_deck.is_empty() { continue }
            let Some(anime) = world.npc_anime_decks.get(&id) else { problems.push(format!("{} level {id}: no anime deck installed", npc.name)); continue };
            if anime.main.len() != level.anime_deck.len() || anime.extra.len() != level.anime_extra.len() {
                problems.push(format!("{} level {id}: an anime card name the server doesn't know", npc.name));
            }
            let deck = world.place_deck(&world.npc_deck(id).unwrap());
            let mut owned = std::collections::BTreeMap::new();
            for row in deck.cards() { *owned.entry(row).or_insert(0) += 1 }
            // NPCs aren't held to a banlist (only players are): any card, three copies each.
                let regulation = yo3_server::front::UNLIMITED_REGULATION;
            if let Err(refused) = yo3_server::deckcheck::check(&world, regulation, &owned, &deck) {
                let why = yo3_server::deckcheck::explain(&world, regulation, &owned, &deck);
                problems.push(format!("{} level {id}, anime cards on: {refused:?} {why:?}", npc.name));
            }
        }
    }
    let _ = std::fs::remove_dir_all(root);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The game's own NPCs keep their printed decks (the client's presets, which their recipes give) unless a level has a
/// printed deck of ours (a Boss deck, under the preset's id), and play an anime deck from `engine/added/npcs/game/` while
/// the server has anime cards on.
#[test]
fn a_game_npc_plays_its_anime_deck_with_anime_cards_on_and_its_preset_otherwise() {
    let game = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
    let engine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    if !game.join("package/data002.ypk").is_file() || !engine.join("added-cards.json").is_file() { return }
    let mut added = yo3_data::added::Added::load(&engine).unwrap();
    let mut data = yo3_data::GameData::load(&game).unwrap();
    data.cards.add(&added).unwrap();
    let level = |deck: Vec<&str>| yo3_data::added::GameNpcLevel { deck: vec![], extra: vec![], anime_deck: deck.into_iter().map(String::from).collect(), anime_extra: vec![], anime_waiting: vec![], classic_deck: vec![], classic_extra: vec![] };
    added.game_npcs = vec![yo3_data::added::GameNpc { slot: 0, name: "Yami Yugi".into(), ace: None, trump: None,
        levels: vec![level(vec!["Orichalcos Gigas"; 40]), level(vec![]), yo3_data::added::GameNpcLevel {
            deck: vec!["Blue-Eyes White Dragon".into(); 40], extra: vec!["Blue-Eyes Ultimate Dragon".into()], ..level(vec!["Dark Magician"; 40]) }] }];
    let preset: Vec<u16> = data.npc_deck(120).unwrap().main.clone();
    let boss_preset = data.npc_deck(122).unwrap().id;
    let mut world = World { npcs: data.npc_ids(), npc_decks: data.npc_ids().into_iter().filter_map(|id| {
        let d = data.npc_deck(id)?;
        Some((id, yo3_server::front::Deck { id: d.id, name: String::new(), main: d.main.clone(), extra: d.extra.clone(), side: d.side.clone(), protector: 0 }))
    }).collect(), added: Arc::new(added), ..World::new(vec![]) };
    yo3_server::add_custom_npcs(&mut world, &data);
    let row = |name: &str| data.cards.iter().find(|c| c.name == name).unwrap().row;
    world.settings.set("anime-cards", "off").unwrap();
    assert_eq!(world.npc_deck(120).unwrap().main, preset, "the printed deck is the client's preset");
    world.settings.set("anime-cards", "on").unwrap();
    assert_eq!(world.npc_deck(120).unwrap().main, vec![row("Orichalcos Gigas"); 40], "the anime deck with anime cards on");
    assert_eq!(world.npc_deck(120).unwrap().id, world.npc_decks[&120].id, "the same deck id: its recipe stays the preset's");
    assert_eq!(world.npc_deck(121).unwrap().main, world.npc_decks[&121].main, "a level with no anime deck plays its preset");
    // A level with a printed deck of ours (a Boss deck) plays it with anime cards off, under the preset's id (its recipe).
    world.settings.set("anime-cards", "off").unwrap();
    let boss = world.npc_deck(122).unwrap();
    assert_eq!((boss.main.clone(), boss.extra.clone()), (vec![row("Blue-Eyes White Dragon"); 40], vec![row("Blue-Eyes Ultimate Dragon")]));
    assert_eq!(boss.id, boss_preset, "the Boss deck keeps the preset's id");
    world.settings.set("anime-cards", "on").unwrap();
    assert_eq!(world.npc_deck(122).unwrap().main, vec![row("Dark Magician"); 40], "its anime deck with anime cards on");
}

/// Every NPC, the game's 25 and ours, has an ace monster and a trump card (`engine/added/npcs/` `ace`, `trump`) that it
/// plays (in one of its levels' printed or anime decks), and the roster sends them as `ace_monster` and `trump_card` (card
/// rows, the first of the card's Konami id, as the client's duel cards hold them), which the duel's cut-ins compare with the
/// card summoned, attacking or activated
/// (docs/client-internals.md, "Which motion a cut-in plays"). A miss names the character's strongest monsters and its
/// Spells and Traps to choose from.
#[test]
fn every_npc_has_an_ace_and_a_trump_card_it_plays_and_the_roster_sends_them() {
    let game = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
    let engine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    if !game.join("package/data002.ypk").is_file() || !engine.join("added-cards.json").is_file() { return }
    let added = yo3_data::added::Added::load(&engine).unwrap();
    let mut data = yo3_data::GameData::load(&game).unwrap();
    data.cards.add(&added).unwrap();
    let mut world = World { added: Arc::new(added.clone()), npcs: data.npc_ids(), npc_decks: data.npc_ids().into_iter().filter_map(|id| {
        let d = data.npc_deck(id)?;
        Some((id, yo3_server::front::Deck { id: d.id, name: String::new(), main: d.main.clone(), extra: d.extra.clone(), side: d.side.clone(), protector: 0 }))
    }).collect(), ..World::new(vec![]) };
    yo3_server::add_custom_npcs(&mut world, &data);
    let by_row = |row: u16| data.cards.by_row(row);
    let mut misses = vec![];
    type Signature = (String, [u32; 3], Option<String>, Option<String>);
    let who: Vec<Signature> = added.game_npcs.iter().map(|n| (n.name.clone(), n.ids(), n.ace.clone(), n.trump.clone()))
        .chain(added.npcs.iter().map(|n| (n.name.clone(), n.ids(), n.ace.clone(), n.trump.clone()))).collect();
    for (name, ids, ace, trump) in &who {
        let rows: Vec<u16> = ids.iter().flat_map(|id| [world.npc_decks.get(id), world.npc_anime_decks.get(id)]).flatten()
            .flat_map(|d| d.main.iter().chain(&d.extra).copied()).collect();
        let names: std::collections::BTreeSet<String> = rows.iter().filter_map(|r| by_row(*r)).map(|c| c.name.clone()).collect();
        let plays = |card: &Option<String>| card.as_ref().is_some_and(|c| names.contains(c));
        if !plays(ace) || !plays(trump) {
            let mut monsters: Vec<_> = rows.iter().filter_map(|r| by_row(*r)).filter(|c| c.kind != 13 && c.kind != 14).map(|c| (c.atk, c.name.clone())).collect();
            monsters.sort(); monsters.dedup(); monsters.reverse();
            let spells: std::collections::BTreeSet<_> = rows.iter().filter_map(|r| by_row(*r)).filter(|c| c.kind == 13 || c.kind == 14).map(|c| c.name.clone()).collect();
            misses.push(format!("{name} (ace {ace:?} {}, trump {trump:?} {}):\n  monsters {:?}\n  spells/traps {:?}", plays(ace), plays(trump),
                monsters.iter().take(8).map(|(a, n)| format!("{n} {a}")).collect::<Vec<_>>(), spells));
        }
    }
    assert!(misses.is_empty(), "{} NPCs without an ace and a trump card they play:\n{}", misses.len(), misses.join("\n"));
    // The roster: Seto Kaiba's three levels carry Blue-Eyes White Dragon (Konami id 4007) as their ace, by its first row.
    let mut c = common::Server::with_world(world).join(1001, "Yugi");
    let roster = c.send(common::req(0x2710)).remove(0);
    let kaiba: Vec<_> = roster.items.iter().filter(|i| matches!(i.get("npc_id").and_then(Value::as_u32), Some(123..=125))).collect();
    assert_eq!(kaiba.len(), 3);
    let blue_eyes = data.cards.iter().filter(|c| c.cid == 4007).map(|c| c.row as u32).min();
    assert!(kaiba.iter().all(|i| i.get("ace_monster").and_then(Value::as_u32) == blue_eyes), "{kaiba:?}");
    assert!(roster.items.iter().all(|i| i.get("ace_monster").and_then(Value::as_u32).is_some_and(|v| v > 0) && i.get("trump_card").and_then(Value::as_u32).is_some_and(|v| v > 0)));
}

/// Every NPC's deck at every level, the game's presets included, in both modes, under the login banlist (Revival Season):
/// NPCs play by the players' banlist.
#[test]
fn every_npc_deck_respects_the_banlist_in_both_modes() {
    let game = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
    let engine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    if !game.join("package/data002.ypk").is_file() || !engine.join("vendor/cardinfo.json").is_file() { return }
    // nextest runs each test in its own process
    unsafe { std::env::set_var("YO3_ENGINE_DIR", &engine) };
    let root = std::env::temp_dir().join(format!("yo3-npc-banlist-{}", std::process::id()));
    let mut cfg = yo3_server::Config::ephemeral(root.clone());
    cfg.game_dir = game;
    let world = yo3_server::game_world(&cfg).unwrap();
    // The decks as written: printed cards on, as on a server from before the card groups (each switch combination:
    // `with_every_switch_combination_every_deck_still_offered_is_in_play`).
    world.settings.set("more-cards", "on").unwrap();
    let regulation = world.settings.now().login_regulation;
    let mut ids: Vec<u32> = world.npc_decks.keys().chain(world.npc_anime_decks.keys()).copied().collect();
    ids.sort_unstable();
    ids.dedup();
    let mut problems = vec![];
    for id in ids {
        for anime in ["off", "on"] {
            world.settings.set("anime-cards", anime).unwrap();
            let Some(deck) = world.npc_deck(id) else { continue };
            let deck = world.place_deck(&deck);
            let mut owned = std::collections::BTreeMap::new();
            for row in deck.cards() { *owned.entry(row).or_insert(0) += 1 }
            if yo3_server::deckcheck::check(&world, regulation, &owned, &deck).is_err() {
                let why = yo3_server::deckcheck::explain(&world, regulation, &owned, &deck);
                problems.push(format!("NPC {id} ({}, level {}), anime cards {anime}: {why:?}", world.npc_names.get(&id).cloned().unwrap_or_default(), (id - 120) % 3 + 1));
            }
        }
    }
    let _ = std::fs::remove_dir_all(root);
    assert!(problems.is_empty(), "{} decks break the banlist:\n{}", problems.len(), problems.join("\n"));
}

/// The card switches: with every combination of the four groups and the anime effects, every NPC level still offered
/// and every official deck still held plays no card out of play, keeps its deck's size, and passes the deck check under the
/// login banlist (Revival Season, stricter with both Boosters groups off); with every group on each plays as written; the
/// levels too far out of play play their 2011 deck or the client's preset, so every level stays offered.
#[test]
fn with_every_switch_combination_every_deck_still_offered_is_in_play() {
    let game = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
    let engine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    if !game.join("package/data002.ypk").is_file() || !engine.join("vendor/cardinfo.json").is_file() { return }
    unsafe { std::env::set_var("YO3_ENGINE_DIR", &engine) };
    let root = std::env::temp_dir().join(format!("yo3-native-decks-{}", std::process::id()));
    let mut cfg = yo3_server::Config::ephemeral(root.clone());
    cfg.game_dir = game;
    let world = yo3_server::game_world(&cfg).unwrap();
    let regulation = world.settings.now().login_regulation;
    let mut problems = vec![];
    let (mut retired, mut held) = (0, 0);
    for switches in yo3_data::added::Switches::every() {
        for g in yo3_data::added::Group::ALL {
            world.settings.set(g.name(), if switches.on(g) { "on" } else { "off" }).unwrap();
        }
        world.settings.set("anime-effects", if switches.anime_effects { "on" } else { "off" }).unwrap();
        assert_eq!(world.settings.now().cards, switches);
        let out = |row: &u16| yo3_server::deckcheck::out_of_play(&world, *row).is_some();
        for &id in &world.npcs {
            let Some(deck) = world.npc_deck(id) else {
                assert!(world.npc_retired(id), "level {id}: no deck but not retired");
                retired += 1;
                continue;
            };
            let deck = world.place_deck(&deck);
            if let Some(row) = deck.cards().find(out) {
                problems.push(format!("NPC level {id}, {switches:?}: plays row {row}, which is out of play"));
            }
            if !(40..=60).contains(&deck.main.len()) {
                problems.push(format!("NPC level {id}, {switches:?}: {} main deck cards", deck.main.len()));
            }
            let mut owned = std::collections::BTreeMap::new();
            for row in deck.cards() { *owned.entry(row).or_insert(0) += 1 }
            if let Err(refused) = yo3_server::deckcheck::check(&world, regulation, &owned, &deck) {
                problems.push(format!("NPC level {id}, {switches:?}: {refused:?} {:?}", yo3_server::deckcheck::explain(&world, regulation, &owned, &deck)));
            }
            if switches == yo3_data::added::Switches::ALL {
                let written = world.npc_anime_decks.get(&id).or(world.npc_decks.get(&id)).unwrap();
                assert_eq!(deck, world.place_deck(written), "level {id}: every card in play, the deck as written");
            }
        }
        let served = yo3_data::added::Added::parse(&world.added.render_for(&switches)).unwrap();
        let decks = world.added.official_decks_for(&switches);
        held += decks.len();
        for d in &decks {
            if let Some(row) = d.main.iter().chain(&d.extra).find(|r| out(r)) {
                problems.push(format!("official deck {}, {switches:?}: row {row} is out of play", d.name));
            }
            if d.main.len() != 40 { problems.push(format!("official deck {}, {switches:?}: {} cards", d.name, d.main.len())) }
            let deck = world.place_deck(&yo3_server::front::Deck { main: d.main.clone(), extra: d.extra.clone(), ..Default::default() });
            let mut owned = std::collections::BTreeMap::new();
            for row in deck.cards() { *owned.entry(row).or_insert(0) += 1 }
            if yo3_server::deckcheck::check(&world, regulation, &owned, &deck).is_err() {
                problems.push(format!("official deck {}, {switches:?}: {:?}", d.name, yo3_server::deckcheck::explain(&world, regulation, &owned, &deck)));
            }
            // The recipe the launcher writes holds the deck as it plays now.
            let recipe = served.official_decks.iter().find(|s| s.slot == d.slot).expect("served");
            if (&recipe.main, &recipe.extra) != (&d.main, &d.extra) { problems.push(format!("official deck {}, {switches:?}: its recipe differs", d.name)) }
        }
    }
    assert_eq!(retired, 0, "every level has a deck to play: its own, a 2011 one or the client's preset");
    // The 2011 decks (`classic_deck`): the game's own cards only, whole, and what the 2011 game plays.
    assert!(!world.npc_classic_decks.is_empty());
    for npc in world.added.npcs.iter().map(|n| (n.ids(), n.levels.iter().map(|l| &l.classic_deck).collect::<Vec<_>>()))
        .chain(world.added.game_npcs.iter().map(|n| (n.ids(), n.levels.iter().map(|l| &l.classic_deck).collect()))) {
        for (id, written) in npc.0.into_iter().zip(npc.1).filter(|(_, d)| !d.is_empty()) {
            let deck = &world.npc_classic_decks[&id];
            assert_eq!(deck.main.len(), written.len(), "level {id}: every card is one of the game's");
            assert!(deck.cards().all(|r| world.added.card(r).is_none()), "level {id}: the game's own cards only");
            assert_eq!(world.npc_deck_for(id, &yo3_data::added::Switches::NONE).as_ref(), Some(deck), "level {id}: as written in the 2011 game");
        }
    }
    assert!(held > 0);
    let _ = std::fs::remove_dir_all(root);
    assert!(problems.is_empty(), "{}\n{}", problems.len(), problems.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}
