//! Debug duels (#104, `yo3_server::devduel`): an admin's `!dev` commands run through the player's hidden power in the
//! real core, at a Main Phase choice; both seats' client views are checked after every step (the duel check's model),
//! so a card made from nothing arrives in the client's hand, Graveyard or zones as the engine has it.
use serde_json::Value as Json;
use yo3_server::devduel::{self, Command, Place, Runner};
use yo3_server::duelcheck::scenario::{Scenario, card, engine_dir};

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

/// A duel where team 0 has the power, at team 0's first Main Phase choice.
fn start() -> Option<Scenario> {
    let dir = engine_dir()?;
    let kuriboh = card("Kuriboh");
    let decks = [(&[kuriboh; 40][..], &[][..]), (&[kuriboh; 40][..], &[][..])];
    let known = ["Blue-Eyes White Dragon", "Gaia The Fierce Knight", "Summoned Skull", "Mystic Plasma Zone"].map(card);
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
    while let Some(answer) = runner.answer(&s.prompt().clone()) {
        s.creating(runner.running());
        s.respond(answer).unwrap();
    }
    s.creating(false);
    // past the chain chances after the moves, to the player's choice
    while s.prompt()["type"] == 16 {
        s.pass().unwrap();
    }
    assert_eq!((s.prompt()["type"].clone(), s.prompt()["player"].clone()), (Json::from(11), Json::from(0)), "{}", s.context());
}

fn put(name: &str, opp: bool, place: Place, position: u64) -> Command {
    Command::Place { cid: card(name), opp, place, position, zone: 255 }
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
