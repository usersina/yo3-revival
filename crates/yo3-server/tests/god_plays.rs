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

// ---------------------------------------------------------------------------------------------------------------------
// The Wicked Gods (their manga versions).

const AVATAR: &str = "The Wicked Avatar";
const DREADROOT: &str = "The Wicked Dreadroot";
const ERASER: &str = "The Wicked Eraser";

/// [`field`] with more of the player's side set up.
fn wicked(hand: &[&str], mine: &[(&str, yo3_server::engine::SpawnPlace)], theirs: &[&str]) -> Option<Scenario> {
    let dir = engine_dir()?;
    if !dir.join("vendor/BabelCDB/cards-unofficial.cdb").is_file() { return None }
    let filler = card("Feral Imp");
    let spawns: Vec<Spawn> = hand.iter().map(|n| Spawn { team: 0, place: Hand, cid: card(n) })
        .chain(mine.iter().map(|(n, place)| Spawn { team: 0, place: *place, cid: card(n) }))
        .chain(theirs.iter().map(|n| Spawn { team: 1, place: Monster, cid: card(n) })).collect();
    let mut s = Scenario::start_rule(&dir, Revival::GraveyardIsGraveyard, true, 7, 8000, [(&[filler; 40], &[]), (&[filler; 40], &[])], &spawns).unwrap();
    to_my_second_turn(&mut s);
    Some(s)
}

/// "When this card is sent to the Graveyard, Send all cards on the field to the Graveyard": from the hand too.
#[test]
fn eraser_discarded_from_the_hand_clears_the_field() {
    let Some(mut s) = wicked(&["Hand Destruction", ERASER], &[], &["Blue-Eyes White Dragon", "Summoned Skull"]) else { return };
    s.prefer(&[(0, card(ERASER))]);
    s.run(&[Activate(card("Hand Destruction"))]).unwrap();
    assert_eq!(s.count(0, "grave", card(ERASER)), 1, "{}", s.context());
    assert_eq!((s.count(1, "mzone", card("Blue-Eyes White Dragon")), s.count(1, "mzone", card("Summoned Skull"))), (0, 0), "{}", s.context());
    play(&mut s, &[]);
}

/// Eraser's fall clears the field and the anime Call of the Haunted brings all three back: 4000 + 4001 + 0 damage, to an
/// empty field.
#[test]
fn eraser_then_call_of_the_haunted_win_with_the_three_wicked_gods() {
    let Some(mut s) = wicked(&["Hand Destruction", "Call of the Haunted", ERASER], &[(AVATAR, Grave), (DREADROOT, Grave)], &["Blue-Eyes White Dragon"]) else { return };
    s.prefer(&[(0, card(ERASER)), (0, card("Feral Imp"))]);
    s.run(&[Activate(card("Hand Destruction"))]).unwrap();
    eprintln!("after the discard: {}", s.context());
    s.prefer(&[(0, card(AVATAR)), (0, card(DREADROOT)), (0, card(ERASER))]);
    s.prefer_most(true);
    s.run(&[Activate(card("Call of the Haunted"))]).unwrap();
    assert_eq!((s.attack_of(0, card(AVATAR)), s.attack_of(0, card(DREADROOT))), (Some(4001), Some(4000)), "{}", s.context());
    play(&mut s, &[Attack(card(DREADROOT)), Attack(card(AVATAR))]);
    assert_eq!(s.lp(1), 0, "{}", s.context());
}

/// Fiend's Sanctuary's Token has the opponent's LP as ATK, and Avatar 1 more: its attack is the duel.
#[test]
fn avatar_and_fiends_sanctuary_win_in_one_attack() {
    let Some(mut s) = wicked(&["Fiend's Sanctuary"], &[(AVATAR, Monster)], &[]) else { return };
    s.run(&[Activate(card("Fiend's Sanctuary"))]).unwrap();
    assert_eq!(s.attack_of(0, card(AVATAR)), Some(8001), "{}", s.context());
    play(&mut s, &[Attack(card(AVATAR))]);
    assert_eq!(s.lp(1), 0, "{}", s.context());
}

/// Chameleon Colors: "While there is a Field Spell on the field, the equipped monster can attack directly"; Divine Relic
/// Mjollnir: it attacks twice. Dreadroot's 4000, twice, past any monster.
#[test]
fn dreadroot_attacks_directly_twice_with_chameleon_colors_and_mjollnir() {
    let Some(mut s) = wicked(&["Chameleon Colors", "Kabuki Stage - The Rough Seas"], &[(DREADROOT, Monster), ("Divine Relic Mjollnir", SpellSet)], &["Blue-Eyes White Dragon"]) else { return };
    let dreadroot = card(DREADROOT);
    s.prefer(&[(0, dreadroot)]);
    s.run(&[Activate(card("Kabuki Stage - The Rough Seas")), Activate(card("Chameleon Colors")), Activate(card("Divine Relic Mjollnir"))]).unwrap();
    play(&mut s, &[Attack(dreadroot)]);
    eprintln!("after one attack: {}", s.context());
    play(&mut s, &[Attack(dreadroot)]);
    assert_eq!(s.lp(1), 0, "{}", s.context());
}

/// Soul Barter sends Eraser away for another monster of the Graveyard: the field is cleared, then Dreadroot comes.
#[test]
fn soul_barter_trades_eraser_for_dreadroot_on_a_cleared_field() {
    let Some(mut s) = wicked(&["Soul Barter"], &[(ERASER, Monster), (DREADROOT, Grave)], &["Blue-Eyes White Dragon", "Summoned Skull"]) else { return };
    s.prefer(&[(0, card(ERASER)), (0, card(DREADROOT))]);
    s.run(&[Activate(card("Soul Barter"))]).unwrap();
    eprintln!("after Soul Barter: {}", s.context());
    assert_eq!(s.count(1, "mzone", card("Blue-Eyes White Dragon")), 0, "{}", s.context());
    assert_eq!(s.count(0, "mzone", card(DREADROOT)), 1, "{}", s.context());
    play(&mut s, &[]);
}

/// Fiend's Sanctuary alone, on an empty field: the Token may attack the turn it comes, with the opponent's LP as ATK. Why
/// Revival Season limits it to 1.
#[test]
fn fiends_sanctuary_alone_wins_on_an_empty_field() {
    let Some(mut s) = wicked(&["Fiend's Sanctuary"], &[], &[]) else { return };
    s.run(&[Activate(card("Fiend's Sanctuary"))]).unwrap();
    let token = s.state()[0]["mzone"].as_array().unwrap().iter().find(|m| m["attack"] == 8000).unwrap_or_else(|| panic!("{}", s.state()))["cid"].as_u64().unwrap() as u16;
    play(&mut s, &[Attack(token)]);
    assert_eq!(s.lp(1), 0, "{}", s.context());
}
