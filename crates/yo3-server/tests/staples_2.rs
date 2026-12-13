//! The printed staples added from EDOPro imports (rows 8129-8137 of engine/added/cards.tsv), second half: Where Arf Thou?, Ash
//! Blossom & Joyous Spring and Forbidden Droplet. Where Arf Thou? is tested with its condition (a face-up Level 1 monster), the
//! search, and its 2000 damage at the End Phase unless a monster of the same name is Normal Summoned; Ash Blossom with a search it
//! negates (Reinforcement of the Army), the same search left alone as a control, and an effect it must not answer (Dark Hole);
//! Forbidden Droplet with its halved ATK, negated effect and chain limit by the sent cards' types. Printed cards, anime off
//! (`Scenario::start_field`); each effect goes through the real core with both seats' client models checked after every step.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::ocg::msg;
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const DARK_HOLE: u16 = 4342;
const SKULL_SERVANT: u16 = 4030; // a Level 1 Zombie, 300/200, no effect
const CELTIC_GUARDIAN: u16 = 4047; // Level 4 EARTH Warrior, 1400/1200
const BOOK_OF_MOON: u16 = 5432; // Quick-Play Spell, targets 1 face-up monster

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

/// `cards` under six Feral Imps on top of each team's Deck: a Deck spawn lies on top, and the opening hand (5) and the first
/// turn's draw (1) would take a card a test means to find in the Deck.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain([deck(1, FILLER); 6]).chain(cards.iter().copied()).collect()
}

fn field(spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let spawns = &buried(spawns)[..];
    let decks = [(&[FILLER; 40][..], &[][..]), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_field(&dir, 7, 8000, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard at the end of turn 1 takes Feral Imps
    Some(s)
}

/// Whether the idle prompt offers this card among its activations (the duel starts at an empty chain window: passed first).
fn offers(s: &mut Scenario, cid: u16) -> bool {
    while s.prompt()["type"] == msg::SELECT_CHAIN {
        s.pass().unwrap();
    }
    s.prompt()["activates"].as_array().is_some_and(|v| v.iter().any(|c| c["cid"] == cid))
}

// ---------------------------------------------------------------------------------------------------------------
// Where Arf Thou?
// ---------------------------------------------------------------------------------------------------------------

/// Where Arf Thou?: "If you control a face-up Level 1 monster: Add 1 Level 1 monster from your Deck to your hand. If you do not
/// Normal Summon/Set a monster with the same name this turn, take 2000 damage during the End Phase." Without a Level 1 monster
/// the card is not offered; with Skull Servant out it is, and a Level 4 monster is not enough.
#[test]
fn where_arf_thou_needs_a_face_up_level_1_monster() {
    let arf = card("Where Arf Thou?");
    let Some(mut s) = field(&[hand(0, arf), deck(0, SKULL_SERVANT)]) else { return };
    assert!(!offers(&mut s, arf), "no monster: {}", s.context());
    let Some(mut s) = field(&[hand(0, arf), mon(0, CELTIC_GUARDIAN), deck(0, SKULL_SERVANT)]) else { return };
    assert!(!offers(&mut s, arf), "a Level 4 monster is not Level 1: {}", s.context());
    let Some(mut s) = field(&[hand(0, arf), mon(0, SKULL_SERVANT), deck(0, SKULL_SERVANT)]) else { return };
    assert!(offers(&mut s, arf), "a Level 1 monster: {}", s.context());
    clean(&s);
}

/// Where Arf Thou?: the Level 1 monster comes from the Deck to the hand (not the Level 4 one beside it) and Normal Summoning
/// the same name the same turn spares the 2000 damage.
#[test]
fn where_arf_thou_searches_and_summoning_the_same_name_avoids_the_damage() {
    let arf = card("Where Arf Thou?");
    let Some(mut s) = field(&[hand(0, arf), mon(0, SKULL_SERVANT), deck(0, SKULL_SERVANT), deck(0, CELTIC_GUARDIAN)]) else { return };
    s.run(&[Activate(arf)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", SKULL_SERVANT), 1, "added from the Deck: {}", s.context());
    assert_eq!(s.count(0, "hand", CELTIC_GUARDIAN), 0, "{}", s.context());
    assert_eq!(s.count(0, "grave", arf), 1, "{}", s.context());
    s.run_both([&[Summon(SKULL_SERVANT), EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 8000, "no damage after the same name was summoned: {}", s.context());
}

/// Where Arf Thou?: without a Normal Summon of the same name, 2000 damage is taken during the End Phase.
#[test]
fn where_arf_thou_hurts_at_the_end_phase_when_the_name_is_not_summoned() {
    let arf = card("Where Arf Thou?");
    let Some(mut s) = field(&[hand(0, arf), mon(0, SKULL_SERVANT), deck(0, SKULL_SERVANT)]) else { return };
    s.run_both([&[Activate(arf), EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", SKULL_SERVANT) + s.count(0, "grave", SKULL_SERVANT), 1, "{}", s.context());
    assert_eq!(s.lp(0), 6000, "2000 damage at the End Phase: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Ash Blossom & Joyous Spring
// ---------------------------------------------------------------------------------------------------------------

/// Ash Blossom & Joyous Spring: "When a card or effect is activated that includes any of these effects (Quick Effect): You can
/// discard this card; negate that effect: add a card from the Deck to the hand." Control first: team 1's Reinforcement of the Army
/// adds Celtic Guardian when nothing answers it.
#[test]
fn reinforcement_of_the_army_searches_without_ash_blossom() {
    let reinforcement = card("Reinforcement of the Army");
    let Some(mut s) = field(&[hand(1, reinforcement), deck(1, CELTIC_GUARDIAN)]) else { return };
    s.run_both([&[EndTurn], &[Activate(reinforcement)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "hand", CELTIC_GUARDIAN), 1, "the search worked: {}", s.context());
}

/// Ash Blossom & Joyous Spring: team 1's Reinforcement of the Army (a search) is chained to by team 0's Ash Blossom: Ash is
/// discarded, the Spell's effect is negated and Celtic Guardian stays in the Deck.
#[test]
fn ash_blossom_negates_a_search() {
    let (ash, reinforcement) = (card("Ash Blossom & Joyous Spring"), card("Reinforcement of the Army"));
    let Some(mut s) = field(&[hand(0, ash), hand(1, reinforcement), deck(1, CELTIC_GUARDIAN)]) else { return };
    s.run_both([&[Chain(ash)], &[Activate(reinforcement)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", ash), 1, "Ash was discarded: {}", s.context());
    assert_eq!(s.count(1, "hand", CELTIC_GUARDIAN), 0, "the search failed: {}", s.context());
    assert_eq!(s.count(1, "grave", reinforcement), 1, "the Spell itself resolved to the Graveyard: {}", s.context());
}

/// Ash Blossom & Joyous Spring: Dark Hole destroys monsters, which none of Ash Blossom's categories cover: team 1's Ash is never
/// offered the chain, stays in the hand, and Dark Hole resolves (team 1's Feral Imp is destroyed).
#[test]
fn ash_blossom_does_not_answer_dark_hole() {
    let ash = card("Ash Blossom & Joyous Spring");
    let Some(mut s) = field(&[hand(0, DARK_HOLE), hand(1, ash), mon(1, FILLER)]) else { return };
    assert!(!offered_to_team_1(&mut s, &[Activate(DARK_HOLE)], ash, DARK_HOLE), "{}", s.context());
    clean(&s);
    assert_eq!(s.count(1, "hand", ash), 1, "Ash stayed in the hand: {}", s.context());
    assert_eq!((s.count(1, "mzone", FILLER), s.count(0, "grave", DARK_HOLE)), (0, 1), "Dark Hole resolved: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Forbidden Droplet
// ---------------------------------------------------------------------------------------------------------------

/// Forbidden Droplet: "Send any number of other cards from your hand and/or field to the GY; choose that many face-up Effect
/// Monsters your opponent controls; their ATK is halved and their effects negated until the end of the turn." One card is sent
/// (a Feral Imp), Marauding Captain loses half its ATK and its effect.
#[test]
fn forbidden_droplet_halves_the_attack_and_negates_the_effect() {
    let (droplet, captain) = (card("Forbidden Droplet"), card("Marauding Captain"));
    let Some(mut s) = field(&[hand(0, droplet), hand(0, FILLER), mon(1, captain)]) else { return };
    let before = s.attack_of(1, captain).unwrap();
    s.run(&[Activate(droplet)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", FILLER), 1, "the cost: {}", s.context());
    assert_eq!(s.count(0, "grave", droplet), 1, "{}", s.context());
    assert_eq!(s.attack_of(1, captain), Some((before + 1) / 2), "ATK halved: {}", s.context());
}

/// Forbidden Droplet: it needs an Effect Monster of the opponent's to choose: a vanilla monster is no target, so the card is not
/// offered.
#[test]
fn forbidden_droplet_is_not_offered_against_a_vanilla_monster() {
    let droplet = card("Forbidden Droplet");
    let Some(mut s) = field(&[hand(0, droplet), hand(0, FILLER), mon(1, SKULL_SERVANT)]) else { return };
    assert!(!offers(&mut s, droplet), "{}", s.context());
}

/// Plays `plan` until team 1 is offered `cid` as a chain (true), or the plan is done and the turn idles (false). `spent` is a card
/// of team 0's that sits in its Graveyard once the chain has resolved: an offer after that is not an answer to the chain.
fn offered_to_team_1(s: &mut Scenario, plan: &[yo3_server::duelcheck::scenario::Action], cid: u16, spent: u16) -> bool {
    let offered = |p: &serde_json::Value| {
        p["type"] == msg::SELECT_CHAIN && p["player"] == 1 && p["selects"].as_array().is_some_and(|v| v.iter().any(|c| c["cid"] == cid))
    };
    while s.prompt()["type"] == msg::SELECT_CHAIN {
        s.pass().unwrap(); // the duel starts at an empty chain window: not an answer to the plan
    }
    s.run_to(plan, offered).unwrap();
    offered(s.prompt()) && s.count(0, "grave", spent) == 0
}

/// Forbidden Droplet: "your opponent cannot activate cards or effects in response to this effect's activation with the same
/// original type as the cards sent". Sending a monster (Feral Imp) stops monster effects only, so team 1's set Quick-Play Book of
/// Moon in hand is still offered the chain (it is asked and may answer); sending a Spell (team 0's own set Book of Moon) stops it,
/// so team 1 is never asked.
#[test]
fn forbidden_droplet_stops_chains_of_the_sent_cards_type() {
    let (droplet, captain) = (card("Forbidden Droplet"), card("Marauding Captain"));
    let Some(mut s) = field(&[hand(0, droplet), hand(0, FILLER), mon(1, captain), set(1, BOOK_OF_MOON)]) else { return };
    assert!(offered_to_team_1(&mut s, &[Activate(droplet)], BOOK_OF_MOON, droplet), "a Spell may answer a monster's cost: {}", s.context());
    clean(&s);
    let Some(mut s) = field(&[hand(0, droplet), set(0, BOOK_OF_MOON), mon(1, captain), set(1, BOOK_OF_MOON)]) else { return };
    s.prefer(&[(0, BOOK_OF_MOON)]);
    assert!(!offered_to_team_1(&mut s, &[Activate(droplet)], BOOK_OF_MOON, droplet), "no Spell chained to it: {}", s.context());
    clean(&s);
    assert_eq!(s.count(0, "grave", BOOK_OF_MOON), 1, "the Spell was sent: {}", s.context());
    assert_eq!(s.count(0, "grave", droplet), 1, "{}", s.context());
}
