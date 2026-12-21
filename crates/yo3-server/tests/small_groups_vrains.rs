//! Post-5D's batch 10 (engine/added/cards.tsv, "Post-5D's batch 10: VRAINS' printed cards in no deck of their own"): the
//! printed cards VRAINS' duelists played outside a deck of their own, the Fairy Tails and cards in no archetype. Printed
//! cards: anime off (`Scenario::start_field`). Each scenario runs the real core and compares both clients' boards after
//! each step. Covered: summon triggers (Fairy Tail - Snow and Luna, Motivating Captain, Sniffer Dragon, Poki Draco),
//! summons by their own conditions (Evilswarm Mandragora, Hack Worm, Defrag Dragon, Gameciel, Checksum Dragon at an
//! attack) and Traps (Heavy Storm Duster, Pulse Mines). The rest is played by the self-play and fuzz of
//! `task check:added`.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 DARK Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4 EARTH Beast-Warrior, 2000/100, no effect

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}\n{}", s.problems, s.context());
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

/// Six filler cards on top of the Deck, so the opening and turn draws leave these cards in it.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

fn field(spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], &[][..]), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_field(&dir, 7, 8000, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard takes Feral Imps, not the card under test
    Some(s)
}

/// Fairy Tail - Snow: "If this card is Normal or Special Summoned: You can target 1 face-up monster your opponent
/// controls; change it to face-down Defense Position."
#[test]
fn fairy_tail_snow_sets_an_opponents_monster_face_down() {
    let snow = card("Fairy Tail - Snow");
    let Some(mut s) = field(&buried(&[hand(0, snow), mon(1, WARWOLF)])) else { return };
    s.run(&[Summon(snow), Chain(snow)]).unwrap();
    assert_eq!(s.position_of(1, WARWOLF), Some(8), "{}", s.context());
    clean(&s);
}

/// Fairy Tail - Luna: "When this card is Normal Summoned: You can add 1 Spellcaster monster with 1850 ATK from your Deck
/// to your hand." Fairy Tail - Rella is one.
#[test]
fn fairy_tail_luna_searches_a_spellcaster_with_1850_atk() {
    let [luna, rella] = ["Fairy Tail - Luna", "Fairy Tail - Rella"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, luna), deck(0, rella)])) else { return };
    s.run(&[Summon(luna), Chain(luna)]).unwrap();
    assert_eq!(s.count(0, "hand", rella), 1, "{}", s.context());
    clean(&s);
}

/// Motivating Captain: "When this card is Normal Summoned: You can target 1 Level 4 or lower monster in your GY; Special
/// Summon it in Defense Position".
#[test]
fn motivating_captain_revives_a_level_4_in_defense() {
    let captain = card("Motivating Captain");
    let Some(mut s) = field(&buried(&[hand(0, captain), grave(0, WARWOLF)])) else { return };
    s.run(&[Summon(captain), Chain(captain)]).unwrap();
    assert_eq!(s.position_of(0, WARWOLF), Some(4), "{}", s.context());
    clean(&s);
}

/// Sniffer Dragon: "If this card is Normal or Special Summoned: You can add 1 "Sniffer Dragon" from your Deck to your
/// hand." Poki Draco: "When this card is Normal Summoned: You can add 1 "Poki Draco" from your Deck to your hand."
#[test]
fn sniffer_dragon_and_poki_draco_find_their_own_copies() {
    for name in ["Sniffer Dragon", "Poki Draco"] {
        let dragon = card(name);
        let Some(mut s) = field(&buried(&[hand(0, dragon), deck(0, dragon)])) else { return };
        s.run(&[Summon(dragon), Chain(dragon)]).unwrap();
        assert_eq!((s.count(0, "mzone", dragon), s.count(0, "hand", dragon)), (1, 1), "{name}: {}", s.context());
        clean(&s);
    }
}

/// Evilswarm Mandragora: "If your opponent controls more monsters than you do, you can Special Summon this card (from
/// your hand)." Hack Worm: "If your opponent controls no monsters, you can Special Summon this card (from your hand)."
#[test]
fn mandragora_and_hack_worm_summon_themselves_by_their_conditions() {
    let [mandragora, worm] = ["Evilswarm Mandragora", "Hack Worm"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, mandragora), mon(1, WARWOLF)])) else { return };
    s.run(&[SpSummon(mandragora)]).unwrap();
    assert_eq!(s.count(0, "mzone", mandragora), 1, "{}", s.context());
    clean(&s);
    let Some(mut s) = field(&buried(&[hand(0, worm)])) else { return };
    s.run(&[SpSummon(worm)]).unwrap();
    assert_eq!(s.count(0, "mzone", worm), 1, "{}", s.context());
    clean(&s);
}

/// Defrag Dragon: "You can Special Summon this card (from your hand) by sending 1 other monster from your hand to the GY."
#[test]
fn defrag_dragon_sends_another_monster_from_the_hand() {
    let defrag = card("Defrag Dragon");
    let Some(mut s) = field(&buried(&[hand(0, defrag), hand(0, WARWOLF)])) else { return };
    s.prefer(&[(0, WARWOLF)]);
    s.run(&[SpSummon(defrag)]).unwrap();
    assert_eq!((s.count(0, "mzone", defrag), s.count(0, "grave", WARWOLF)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Gameciel, the Sea Turtle Kaiju: "You can Special Summon this card (from your hand) to your opponent's field in Attack
/// Position, by Tributing 1 monster they control."
#[test]
fn gameciel_goes_to_the_opponents_field_for_their_monster() {
    let gameciel = card("Gameciel, the Sea Turtle Kaiju");
    let Some(mut s) = field(&buried(&[hand(0, gameciel), mon(1, WARWOLF)])) else { return };
    s.run(&[SpSummon(gameciel)]).unwrap();
    assert_eq!((s.count(1, "mzone", gameciel), s.count(1, "grave", WARWOLF)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Checksum Dragon: "When an opponent's monster declares an attack: You can Special Summon this card from your hand, then,
/// gain LP equal to half this card's DEF. This Attack Position card cannot be destroyed by battle." DEF 2400: 1200 LP;
/// Warwolf's attack goes on into its 400 ATK, 1600 damage, and it stays.
#[test]
fn checksum_dragon_answers_an_attack_and_gains_half_its_defense() {
    let checksum = card("Checksum Dragon");
    let Some(mut s) = field(&buried(&[hand(0, checksum), mon(1, WARWOLF)])) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run_both([&[EndTurn, ChainOnAttack(checksum)], &[Attack(WARWOLF)]]).unwrap();
    assert_eq!((s.count(0, "mzone", checksum), s.lp(0)), (1, 8000 + 1200 - 1600), "{}", s.context());
    clean(&s);
}

/// Heavy Storm Duster (a Normal Trap, Set the turn before): "Target up to 2 Spells/Traps on the field; destroy them."
#[test]
fn heavy_storm_duster_destroys_two_set_cards() {
    let [duster, jar] = ["Heavy Storm Duster", "Jar of Greed"].map(card);
    let Some(mut s) = field(&buried(&[set(0, duster), set(1, jar), set(1, jar)])) else { return };
    s.run(&[EndTurn]).unwrap();
    s.run_both([&[], &[EndTurn]]).unwrap();
    s.prefer(&[(1, jar)]);
    s.prefer_most(true);
    s.run(&[Activate(duster)]).unwrap();
    assert_eq!((s.count(1, "szone", jar), s.count(1, "grave", jar)), (0, 2), "{}", s.context());
    clean(&s);
}

/// Pulse Mines: "If you control a Machine monster: Change your opponent's Attack Position monsters (if any) to Defense
/// Position". Cyber Dragon is the Machine.
#[test]
fn pulse_mines_turns_the_attackers_to_defense() {
    let [mines, cyber] = ["Pulse Mines", "Cyber Dragon"].map(card);
    let Some(mut s) = field(&buried(&[set(0, mines), mon(0, cyber), mon(1, WARWOLF)])) else { return };
    s.run_both([&[EndTurn, ChainOnAttack(mines)], &[Attack(WARWOLF)]]).unwrap();
    assert_eq!(s.position_of(1, WARWOLF), Some(4), "{}", s.context());
    clean(&s);
}
