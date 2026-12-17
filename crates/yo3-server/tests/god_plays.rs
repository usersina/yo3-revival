//! The plays the God decks are built on, with anime cards on (each from the player's hand, against a set-up field): what
//! wins a duel in one turn and with which cards. Both seats' views are checked after every step.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Revival, Spawn, SpawnPlace::*};

fn field(hand: &[&str], theirs: &[&str]) -> Option<Scenario> {
    let dir = engine_dir()?;
    if !dir.join("vendor/BabelCDB/cards-unofficial.cdb").is_file() { return None }
    let filler = card("Feral Imp");
    let mut deck = vec![filler; 36];
    deck.extend(["Kuriboh", "Monster Reborn", "Obelisk the Tormentor", "The Winged Dragon of Ra"].map(card));
    let spawns: Vec<Spawn> = hand.iter().map(|n| Spawn { team: 0, place: Hand, cid: card(n) })
        .chain(theirs.iter().map(|n| Spawn { team: 1, place: Monster, cid: card(n) })).collect();
    Some(Scenario::start_rule(&dir, Revival::GraveyardIsGraveyard, true, 7, 8000, [(&deck, &[]), (&[filler; 40], &[])], &spawns).unwrap())
}

/// The duel's first turn has no Battle Phase: past it, the hand's extra cards thrown away being the filler ones.
fn to_my_second_turn(s: &mut Scenario) {
    s.prefer(&[(0, card("Feral Imp"))]);
    s.run(&[EndTurn]).unwrap();
}

/// Runs a plan to its end or the duel's.
fn play(s: &mut Scenario, plan: &[yo3_server::duelcheck::scenario::Action]) {
    if let Err(e) = s.run(plan) { assert!(e.contains("the duel is over"), "{e}\n{}", s.context()) }
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

/// The Flute brings Kuriboh, the anime Multiply four more: three Tributes for Obelisk, and the last two for his effect (the
/// opponent's monsters gone, 4000 damage), then his attack for 4000.
#[test]
fn flute_multiply_and_obelisk_win_in_one_turn() {
    let Some(mut s) = field(&["The Flute of Summoning Kuriboh", "Multiply", "Obelisk the Tormentor"], &["Blue-Eyes White Dragon", "Summoned Skull"]) else { return };
    let [kuriboh, obelisk] = ["Kuriboh", "Obelisk the Tormentor"].map(card);
    to_my_second_turn(&mut s);
    s.choose_options(&[1]); // Special Summon it
    s.prefer(&[(0, kuriboh)]);
    s.declare_number(Some(4));
    s.run(&[Activate(card("The Flute of Summoning Kuriboh")), Activate(card("Multiply"))]).unwrap();
    assert_eq!(s.count(0, "mzone", kuriboh), 5, "{}", s.context());
    s.run(&[Summon(obelisk)]).unwrap();
    assert_eq!(s.count(0, "mzone", kuriboh), 2, "{}", s.context());
    play(&mut s, &[Activate(obelisk)]);
    assert_eq!(s.lp(1), 4000, "{}", s.context());
    play(&mut s, &[Attack(obelisk)]);
    assert_eq!(s.lp(1), 0, "{}", s.context());
}

/// Millennium Revelation sends Ra to the Graveyard for Monster Reborn, then itself so that Reborn brings Ra back, who takes
/// all LP but 1 as ATK.
#[test]
fn millennium_revelation_and_ra_make_7999_atk() {
    let Some(mut s) = field(&["Millennium Revelation", "The Winged Dragon of Ra"], &["Summoned Skull"]) else { return };
    let [ra, revelation, reborn] = ["The Winged Dragon of Ra", "Millennium Revelation", "Monster Reborn"].map(card);
    to_my_second_turn(&mut s);
    s.prefer(&[(0, ra)]);
    s.run(&[Activate(revelation)]).unwrap();
    if s.count(0, "hand", reborn) == 0 { s.run(&[Activate(revelation)]).unwrap() }
    assert_eq!(s.count(0, "hand", reborn), 1, "{}", s.context());
    play(&mut s, &[Activate(revelation), Activate(reborn)]);
    assert_eq!((s.attack_of(0, ra), s.lp(0)), (Some(7999), 1), "{}", s.context());
    play(&mut s, &[Attack(ra)]);
    eprintln!("after Ra's attack: {} {}", s.lp(0), s.lp(1));
    play(&mut s, &[Attack(ra)]);
    assert_eq!(s.lp(1), 0, "{}", s.context());
}
