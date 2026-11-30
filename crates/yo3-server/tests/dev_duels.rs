//! Debug duels (#104, `yo3_server::devduel`): an admin's `!dev` commands run through the player's hidden power in the
//! real core, at a Main Phase choice; both seats' client views are checked after every step (the duel check's model),
//! so a card made from nothing arrives in the client's hand, Graveyard or zones as the engine has it.
use serde_json::Value as Json;
use yo3_server::devduel::{self, Command, Mode, Place, Runner};
use yo3_server::duelcheck::scenario::{Scenario, card, engine_dir};

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

/// A duel where team 0 has the power, at team 0's first Main Phase choice.
fn start() -> Option<Scenario> {
    start_knowing(&["Blue-Eyes White Dragon", "Gaia The Fierce Knight", "Summoned Skull", "Mystic Plasma Zone"])
}

/// `start`, the client's card table knowing `known` (the cards the commands make).
fn start_knowing(known: &[&str]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let kuriboh = card("Kuriboh");
    let decks = [(&[kuriboh; 40][..], &[][..]), (&[kuriboh; 40][..], &[][..])];
    let known: Vec<u16> = known.iter().map(|n| card(n)).collect();
    let mut s = Scenario::start_dev(&dir, 7, 8000, decks, &known).unwrap();
    while !(s.prompt()["type"] == 11 && s.prompt()["player"] == 0) {
        s.pass().unwrap();
    }
    Some(s)
}

/// Runs the commands as the server does: its answers until the power is done, then the player's choice again.
fn run(s: &mut Scenario, commands: Vec<Command>) {
    let mut runner = Runner::new(0);
    runner.push(commands);
    assert!(runner.can_run_at(s.prompt()), "the power among the choices: {}", s.prompt());
    // The server's answers while they come; the rest (a chain chance after a summon) as a player passes them, to the
    // player's next choice.
    loop {
        let prompt = s.prompt().clone();
        s.creating(runner.running());
        match runner.answer(&prompt) {
            Some(answer) => s.respond(answer).unwrap(),
            None if runner.running() || prompt["type"] == 16 => s.pass().unwrap(),
            None => break,
        }
    }
    s.creating(false);
    assert_eq!((s.prompt()["type"].clone(), s.prompt()["player"].clone()), (Json::from(11), Json::from(0)), "{}", s.context());
}

fn put(name: &str, opp: bool, place: Place, position: u64) -> Command {
    Command::Place { cid: card(name), opp, place, position, zone: devduel::ANY_ZONE }
}

#[test]
fn any_card_goes_anywhere_and_the_client_sees_it_arrive() {
    let Some(mut s) = start() else { return };
    let hand = s.count(0, "hand", card("Blue-Eyes White Dragon"));
    run(&mut s, vec![
        put("Blue-Eyes White Dragon", false, Place::Hand, devduel::FACEUP_ATTACK),
        put("Gaia The Fierce Knight", false, Place::Grave, devduel::FACEUP_ATTACK),
        put("Summoned Skull", true, Place::Monster, devduel::FACEDOWN_DEFENSE),
        put("Mystic Plasma Zone", false, Place::Field, devduel::FACEUP_ATTACK),
    ]);
    clean(&s);
    assert_eq!(s.count(0, "hand", card("Blue-Eyes White Dragon")), hand + 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", card("Gaia The Fierce Knight")), 1, "{}", s.context());
    assert_eq!(s.count(1, "mzone", card("Summoned Skull")), 1, "{}", s.context());
    assert_eq!(s.position_of(1, card("Summoned Skull")), Some(devduel::FACEDOWN_DEFENSE), "{}", s.context());
}

#[test]
fn lp_draws_and_mills_on_either_side() {
    let Some(mut s) = start() else { return };
    let hand = |s: &Scenario, t: usize| s.state()[t]["hand"].as_array().map_or(0, Vec::len);
    let (mine, deck) = (hand(&s, 0), s.state()[1]["deck"].as_array().map_or(0, Vec::len));
    run(&mut s, vec![Command::Lp { opp: false, value: 1234 }, Command::Lp { opp: true, value: devduel::INFINITE_LP },
        Command::Draw { opp: false, count: 2 }, Command::Mill { opp: true, count: 3 }]);
    clean(&s);
    assert_eq!((s.lp(0), s.lp(1)), (1234, devduel::INFINITE_LP as i64), "{}", s.context());
    assert_eq!(hand(&s, 0), mine + 2, "{}", s.context());
    assert_eq!(s.count(1, "grave", card("Kuriboh")), 3, "{}", s.context());
    if deck > 0 { assert_eq!(s.state()[1]["deck"].as_array().map_or(0, Vec::len), deck - 3) }
}

fn summon(name: &str, opp: bool, mode: Mode) -> Command {
    Command::Summon { cid: card(name), opp, mode, position: devduel::FACEUP_ATTACK }
}

/// Summons from nothing: a Synchro Monster Special Summoned properly, a Normal Summon (the card goes to the hand first),
/// and a monster that can't be Special Summoned, refused until `free`.
#[test]
fn summons_special_normal_and_ignoring_conditions() {
    let Some(mut s) = start_knowing(&["Stardust Dragon", "Gene-Warped Warwolf", "Yata-Garasu"]) else { return };
    run(&mut s, vec![summon("Stardust Dragon", false, Mode::Special), summon("Gene-Warped Warwolf", false, Mode::Normal),
        summon("Yata-Garasu", false, Mode::Special)]);
    clean(&s);
    assert_eq!(s.count(0, "mzone", card("Stardust Dragon")), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", card("Gene-Warped Warwolf")), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", card("Yata-Garasu")), 0, "it can't be Special Summoned: {}", s.context());
    run(&mut s, vec![summon("Yata-Garasu", false, Mode::Free)]);
    clean(&s);
    assert_eq!(s.count(0, "mzone", card("Yata-Garasu")), 1, "free ignores that: {}", s.context());
}

/// A Set monster flipped face-up, cards moved between places on either side, and a side's field cleared.
#[test]
fn flips_moves_and_clears() {
    let Some(mut s) = start_knowing(&["Gene-Warped Warwolf", "Summoned Skull", "Mystic Plasma Zone"]) else { return };
    run(&mut s, vec![put("Gene-Warped Warwolf", false, Place::Monster, devduel::FACEDOWN_DEFENSE),
        put("Summoned Skull", true, Place::Monster, devduel::FACEUP_ATTACK), put("Mystic Plasma Zone", true, Place::Field, devduel::FACEUP_ATTACK)]);
    run(&mut s, vec![summon("Gene-Warped Warwolf", false, Mode::Flip)]);
    clean(&s);
    assert_eq!(s.position_of(0, card("Gene-Warped Warwolf")), Some(devduel::FACEUP_ATTACK), "{}", s.context());
    run(&mut s, vec![Command::Move { cid: card("Gene-Warped Warwolf"), opp: false, place: Place::Grave, position: devduel::FACEUP_ATTACK, zone: devduel::ANY_ZONE },
        Command::Move { cid: card("Summoned Skull"), opp: true, place: Place::Hand, position: devduel::FACEUP_ATTACK, zone: devduel::ANY_ZONE }]);
    clean(&s);
    assert_eq!(s.count(0, "grave", card("Gene-Warped Warwolf")), 1, "{}", s.context());
    assert_eq!(s.count(1, "hand", card("Summoned Skull")), 1, "{}", s.context());
    run(&mut s, vec![Command::Clear { opp: true }]);
    clean(&s);
    assert_eq!(s.count(1, "grave", card("Mystic Plasma Zone")), 1, "{}", s.context());
}

/// A monster placed beside one already there takes the next free zone (live: after Stardust Dragon's summon, a placed
/// Giant Orc never arrived).
#[test]
fn a_placed_monster_takes_the_next_free_zone() {
    let Some(mut s) = start_knowing(&["Stardust Dragon", "Giant Orc"]) else { return };
    run(&mut s, vec![summon("Stardust Dragon", false, Mode::Special)]);
    run(&mut s, vec![put("Giant Orc", false, Place::Monster, devduel::FACEUP_ATTACK)]);
    clean(&s);
    assert_eq!(s.count(0, "mzone", card("Giant Orc")), 1, "{}", s.context());
}

/// A duel where debug commands were used counts for nothing unless the host's `debug-duels-count` says so: no record
/// (`Hub::finish_duel_unless`, as a duel between linked accounts), and the player is told why.
#[test]
fn a_debug_duel_counts_for_nothing() {
    use yo3_server::front::{DEBUG_DUEL, Ended, Hub};
    let mut hub = Hub::default();
    let ended = Ended { player_id: 1001, opponent: 125, npc: true, duel_id: 1, match_type: 1, result: 1, replay: None, stats: None, start_lp: 8000 };
    hub.finish_duel_unless(&ended, Some(DEBUG_DUEL));
    assert_eq!(hub.record_result(1001, 125, 1), [1, 0, 0], "only this call's win: the debug duel added none");
    hub.finish_duel(&ended);
    assert_eq!(hub.record_result(1001, 125, 1), [3, 0, 0], "a plain duel counts");
}

#[test]
fn the_board_line_keeps_both_decks_in_order_and_the_extra_decks() {
    // `!dev field` writes the Decks from the top and the Extra Decks into its --duel-field line, and that line starts a
    // duel with them: `deck` cards go on top in the order given (the opening hand is drawn from them), `extra` ones join
    // the Extra Deck.
    use yo3_server::engine::{Spawn, SpawnPlace};
    let Some(dir) = engine_dir() else { return };
    let kuriboh = card("Kuriboh");
    let names = ["Blue-Eyes White Dragon", "Gaia The Fierce Knight", "Summoned Skull", "Dark Magician Girl", "Celtic Guardian",
        "Mystical Elf", "Feral Imp"];
    let order: Vec<u16> = names.iter().map(|n| card(n)).collect();
    let gaia_knight = card("Gaia Knight, the Force of Earth");
    let mut field: Vec<Spawn> = order.iter().map(|&cid| Spawn { team: 0, place: SpawnPlace::Deck, cid }).collect();
    field.push(Spawn { team: 0, place: SpawnPlace::Extra, cid: gaia_knight });
    let decks = [(&[kuriboh; 33][..], &[][..]), (&[kuriboh; 40][..], &[][..])];
    let mut s = Scenario::start_field(&dir, 7, 8000, decks, &field).unwrap();
    while !(s.prompt()["type"] == 11 && s.prompt()["player"] == 0) {
        s.pass().unwrap();
    }
    clean(&s);
    let cids = |key: &str| -> Vec<u16> {
        s.state()[0][key].as_array().unwrap().iter().filter_map(|c| c["cid"].as_u64()).map(|c| c as u16).collect()
    };
    let mut hand = cids("hand");
    hand.sort();
    // The opening five and the first turn's draw (this duel's rules draw on the first turn).
    let mut first_six = order[..6].to_vec();
    first_six.sort();
    assert_eq!(hand, first_six, "the hand is the top six, as given");
    assert_eq!(cids("deck_cards")[..1], order[6..], "the last of them still on top");
    assert_eq!(cids("extra"), [gaia_knight]);
    let (_, whole) = devduel::field_lines(s.state(), 0);
    let ids = |c: &[u16]| c.iter().map(|c| format!("0:deck:{c}")).collect::<Vec<_>>().join(",");
    assert!(whole.contains(&format!("0:extra:{gaia_knight},{}", ids(&order[6..]))), "{whole}");
    assert!(Spawn::parse_list(whole.trim_start_matches("--duel-field ")).is_ok());
}
