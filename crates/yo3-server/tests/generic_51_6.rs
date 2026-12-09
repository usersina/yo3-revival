//! Batch 51, group 6: the anime versions (`Scenario::start_anime_field`, anime cards on) of the printed cards of batch 51 that the
//! per-card fuzz (anime cards on) found with effects it never activated: Arms Regeneration, Dark Alligator, Ghost Fusion, Rose Bell
//! of Revelation, Rose Lover, The Ice-Bound God, The Suppression Pluto and Viper's Grudge. Each test asserts the outcome of the
//! ANIME text (the script in engine/vendor/CardScripts/unofficial is the source of truth) through the real core, with both seats'
//! client models checked after every step. The anime versions the client can't show are Kept (engine/anime/cards.tsv) and play
//! their printed effects with anime cards on, as the tests here show: Born from Draconis, Reptia Egg and Promotion (monsters the
//! client has no card of, or none an effect may summon) and the anime's Yokai family (Haunted Shrine, Onmoraki: no Yokai type).
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const DARK_HOLE: u16 = 4342;
const BATTLE_WARRIOR: u16 = 4106; // Level 3 EARTH Warrior, 700/1000
const ARMORED_LIZARD: u16 = 4057; // a Level 4 Reptile
const KROKODILUS: u16 = 4082; // a Level 4 Reptile with another name
const GREAT_WHITE: u16 = 4066; // a Level 4 WATER Fish

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn up(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

/// `cards` with six Feral Imps on top of team 0's Deck first: a Deck spawn lies on top, and the opening hand (5) and turn 1's
/// draw (1) would take a card a test means to find in the Deck.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

/// An anime-cards duel, 8000 LP, both Decks of Feral Imps (team 0's `extra` is its Extra Deck).
fn anime_field_extra(extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], extra), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_anime_field(&dir, 7, 8000, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard at the end of turn 1 takes Feral Imps
    Some(s)
}

fn anime_field(spawns: &[Spawn]) -> Option<Scenario> { anime_field_extra(&[], spawns) }

// ---------------------------------------------------------------------------------------------------------------
// Arms Regeneration
// ---------------------------------------------------------------------------------------------------------------

/// Arms Regeneration (anime): "Target 1 Equip Spell in a Graveyard and 1 face-up monster it can equip to; equip it." Axe of Despair
/// in team 0's Graveyard is equipped to Battle Warrior (700 + 1000).
#[test]
fn arms_regeneration_equips_an_equip_spell_from_the_graveyard() {
    let (arms, axe) = (card("Arms Regeneration"), card("Axe of Despair"));
    let Some(mut s) = anime_field(&[hand(0, arms), grave(0, axe), mon(0, BATTLE_WARRIOR)]) else { return };
    s.prefer(&[(0, axe), (0, BATTLE_WARRIOR)]);
    s.run(&[Activate(arms)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "szone", axe), s.count(0, "grave", axe)), (1, 0), "{}", s.context());
    assert_eq!(s.attack_of(0, BATTLE_WARRIOR), Some(1700), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Born from Draconis
// ---------------------------------------------------------------------------------------------------------------

/// Born from Draconis with anime cards on plays its printed effect (engine/anime/cards.tsv, Kept): its anime version Special
/// Summons a Level 10 "Cyber" monster from the hand, and the client's Level 10 "Cyber" monsters are Fusion Monsters or Main Deck
/// monsters an effect can't Special Summon (Malefic Cyber End Dragon, Cyber Eltanin), so it could never be activated (why the
/// fuzz never did). The printed effect: Reflect Bounder and Cyber Dragon Nachster are banished, UFOroid comes out 1000/1000.
#[test]
fn born_from_draconis_plays_its_printed_effect_with_anime_cards_on() {
    let (born, ufo, bounder, nachster) =
        (card("Born from Draconis"), card("UFOroid"), card("Reflect Bounder"), card("Cyber Dragon Nachster"));
    let Some(mut s) = anime_field(&[set(0, born), hand(0, ufo), mon(0, bounder), grave(0, nachster)]) else { return };
    s.run_both([&[EndTurn, Activate(born)], &[EndTurn]]).unwrap(); // a Trap: Set, activated from the next own turn on
    clean(&s);
    assert_eq!((s.count(0, "removed", bounder), s.count(0, "removed", nachster)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, ufo), Some(1000), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Dark Alligator
// ---------------------------------------------------------------------------------------------------------------

/// Dark Alligator (anime): "You can Tribute 4 monsters to Tribute Summon this card. When Summoned that way: Special Summon 2
/// "Alligator Tokens" (Reptile/DARK/Level 1/ATK 2000/DEF 0)." Four Feral Imps are Tributed: Alligator and two Tokens on the field.
#[test]
fn dark_alligator_makes_two_alligator_tokens_when_it_tributes_four_monsters() {
    let (alligator, token) = (card("Dark Alligator"), card("Alligator Token"));
    let Some(mut s) = anime_field(&[hand(0, alligator), mon(0, FILLER), mon(0, FILLER), mon(0, FILLER), mon(0, FILLER)]) else { return };
    s.choose_options(&[1]); // the summon's procedures: the normal Tribute Summon first, then the 4 Tributes
    s.run(&[Summon(alligator)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", alligator), s.count(0, "grave", FILLER)), (1, 4), "{}", s.context());
    assert_eq!(s.count(0, "mzone", token), 2, "{}", s.context());
    assert_eq!((s.attack_of(0, token), s.level_of(0, token)), (Some(2000), Some(1)), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Ghost Fusion
// ---------------------------------------------------------------------------------------------------------------

/// Ghost Fusion (anime, Manga): "Fusion Summon 1 Fusion Monster from your Extra Deck, using exactly 2 Zombie monsters from your
/// field, Deck or GY as material, exactly 1 of them from the field" (the script's check). The anime Dragonecro Nethersoul Dragon
/// is made of Ghost Sleeper and Ghost Wyvern by name: Ghost Sleeper on the field and Ghost Wyvern in the Deck are sent to the
/// Graveyard and it comes out.
#[test]
fn ghost_fusion_uses_one_zombie_from_the_field_and_one_from_the_deck() {
    let (fusion, dragonecro) = (card("Ghost Fusion"), card("Dragonecro Nethersoul Dragon"));
    let (sleeper, wyvern) = (card("Ghost Sleeper, the Underworld Princess"), card("Ghost Wyvern, the Underworld Dragon"));
    let Some(mut s) = anime_field_extra(&[dragonecro], &buried(&[hand(0, fusion), mon(0, sleeper), deck(0, wyvern)])) else { return };
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragonecro), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", sleeper), s.count(0, "grave", wyvern)), (1, 1), "{}", s.context());
}

/// Ghost Fusion (anime): the second material may be in the Graveyard too (it is not even sent anywhere).
#[test]
fn ghost_fusion_uses_one_zombie_from_the_field_and_one_from_the_graveyard() {
    let (fusion, dragonecro) = (card("Ghost Fusion"), card("Dragonecro Nethersoul Dragon"));
    let (sleeper, wyvern) = (card("Ghost Sleeper, the Underworld Princess"), card("Ghost Wyvern, the Underworld Dragon"));
    let Some(mut s) = anime_field_extra(&[dragonecro], &[hand(0, fusion), mon(0, wyvern), grave(0, sleeper)]) else { return };
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragonecro), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", sleeper), s.count(0, "grave", wyvern)), (1, 1), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Haunted Shrine
// ---------------------------------------------------------------------------------------------------------------

/// Haunted Shrine with anime cards on plays its printed effect (engine/anime/cards.tsv, Kept, with the rest of the anime's Yokai
/// family: Onmoraki, Long-Tailed Black Horse, Daidara-Bocchi, Nurikabe, Enma's Judgment): its anime version summons a monster of
/// the anime's Yokai race (RACE_YOKAI), a type of monster the client has no card of. Printed (a Trap Card, Set): "If you control
/// no monsters: Special Summon 1 Zombie monster from your GY". Onmoraki, a Zombie as printed, comes back.
#[test]
fn haunted_shrine_plays_its_printed_effect_with_anime_cards_on() {
    let (shrine, onmoraki) = (card("Haunted Shrine"), card("Onmoraki"));
    let Some(mut s) = anime_field(&[set(0, shrine), grave(0, onmoraki), grave(0, FILLER)]) else { return };
    s.prefer(&[(0, onmoraki)]);
    s.run(&[Activate(shrine)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", onmoraki), s.count(0, "grave", onmoraki)), (1, 0), "{}", s.context());
    assert_eq!(s.monster(0, onmoraki).and_then(|m| m["race"].as_u64()), Some(16), "a Zombie, not a Yokai: {}", s.context());
}

/// Onmoraki with anime cards on plays its printed effect (Kept: its anime version is a Yokai). "If this card is Special Summoned
/// from the GY: You can draw 1 card." Monster Reborn brings it back and it draws.
#[test]
fn onmoraki_plays_its_printed_effect_with_anime_cards_on() {
    let (onmoraki, reborn) = (card("Onmoraki"), card("Monster Reborn"));
    let Some(mut s) = anime_field(&[hand(0, reborn), grave(0, onmoraki)]) else { return };
    s.prefer(&[(0, onmoraki)]);
    s.run(&[Activate(reborn), Chain(onmoraki)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", onmoraki), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", FILLER), 7, "5 + 1 drawn in turn 1, and the card Onmoraki draws (Reborn left the hand): {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Reptia Egg
// ---------------------------------------------------------------------------------------------------------------

/// Reptia Egg with anime cards on plays its printed effect (engine/anime/cards.tsv, Kept): its anime version summons Reptiles of
/// an archetype (0x508) the client has no card of, so it was Tributed for nothing (why the fuzz saw its SPECIAL_SUMMON promised
/// and never done). The printed effect: in the next Standby Phase it summons three Giant Soldiers of Stone from the Deck.
#[test]
fn reptia_egg_plays_its_printed_effect_with_anime_cards_on() {
    let (egg, soldier) = (card("Reptia Egg"), card("Giant Soldier of Stone"));
    let Some(mut s) = anime_field(&buried(&[deck(0, FILLER), hand(0, egg), deck(0, soldier), deck(0, soldier), deck(0, soldier)])) else {
        return;
    };
    s.prefer(&[(0, soldier), (0, FILLER)]);
    s.prefer_most(true);
    s.run_both([&[Summon(egg), EndTurn, Chain(egg)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", egg), s.count(0, "mzone", soldier)), (1, 3), "{}", s.context());
}

/// Promotion with anime cards on plays its printed effect (engine/anime/cards.tsv, Kept): its anime version Tributes "Puppet Pawn"
/// to summon Puppet Rook, Queen, Bishop or Knight, and none of them is a card of the client. The printed effect: Battle Warrior
/// goes to the Graveyard and Celtic Guardian comes from the Deck.
#[test]
fn promotion_plays_its_printed_effect_with_anime_cards_on() {
    let (promotion, celtic) = (card("Promotion"), card("Celtic Guardian"));
    let Some(mut s) = anime_field(&buried(&[hand(0, promotion), mon(0, BATTLE_WARRIOR), deck(0, celtic)])) else { return };
    s.run(&[Activate(promotion)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", BATTLE_WARRIOR), s.count(0, "mzone", celtic)), (1, 1), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Rose Bell of Revelation
// ---------------------------------------------------------------------------------------------------------------

/// Rose Bell of Revelation (anime): "Add 1 "Queen Angel of Roses" or "Fallen Angel of Roses" from your Deck to your hand."
#[test]
fn rose_bell_of_revelation_adds_a_rose_angel_from_the_deck() {
    let (bell, queen) = (card("Rose Bell of Revelation"), card("Queen Angel of Roses"));
    let Some(mut s) = anime_field(&buried(&[hand(0, bell), deck(0, queen)])) else { return };
    s.run(&[Activate(bell)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", queen), s.count(0, "deck", queen)), (1, 0), "{}", s.context());
    assert_eq!(s.count(1, "hand", queen), 0, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Rose Lover
// ---------------------------------------------------------------------------------------------------------------

/// Rose Lover (anime): "Banish this card from your GY: Special Summon 1 "Rose" monster from your hand." Rose Witch comes out.
#[test]
fn rose_lover_banishes_itself_to_summon_a_rose_monster_from_the_hand() {
    let (lover, tentacles) = (card("Rose Lover"), card("Rose Witch"));
    let Some(mut s) = anime_field(&[grave(0, lover), hand(0, tentacles)]) else { return };
    s.run(&[Activate(lover)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", lover), s.count(0, "grave", lover)), (1, 0), "{}", s.context());
    assert_eq!((s.count(0, "mzone", tentacles), s.count(0, "hand", tentacles)), (1, 0), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The Ice-Bound God
// ---------------------------------------------------------------------------------------------------------------

/// The Ice-Bound God (anime, Manga): "When your opponent activates a monster effect, if 2 or more face-up WATER monsters are on
/// the field: Negate the effect." Team 1 Normal Summons Marauding Captain, whose effect would Special Summon a Feral Imp from
/// its hand; with two Great Whites (WATER) on team 0's field, God negates it.
#[test]
fn the_ice_bound_god_negates_a_monster_effect_with_two_water_monsters_on_the_field() {
    let (god, captain) = (card("The Ice-Bound God"), card("Marauding Captain"));
    let Some(mut s) = anime_field(&[set(0, god), mon(0, GREAT_WHITE), mon(0, GREAT_WHITE), hand(1, captain), hand(1, FILLER)]) else { return };
    s.run_both([&[Chain(god)], &[Summon(captain), Chain(captain)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", god), 1, "God was used: {}", s.context());
    assert_eq!(s.count(1, "mzone", captain), 1, "{}", s.context());
    assert_eq!(s.count(1, "mzone", FILLER), 0, "the effect was negated: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The Suppression Pluto
// ---------------------------------------------------------------------------------------------------------------

/// The Suppression Pluto (anime): "Once per turn: Declare 1 card name; if your opponent has it in their hand, (show it and) take
/// control of 1 card your opponent controls (a monster's control changes, a Spell/Trap moves to your side)." Team 1 holds Battle
/// Warrior and the declared name is right, so Pluto takes control of Armored Lizard. The fuzz's CONTROL (never done in 22
/// resolutions) needs the declared name to be a card of the opponent's hand: its declarations are the first name allowed or a
/// random one, and a hand of Feral Imps doesn't hold it. Here the declaration is made on purpose and the control changes.
#[test]
fn the_suppression_pluto_takes_a_monster_when_the_declared_card_is_in_the_opponents_hand() {
    let pluto = card("The Suppression Pluto");
    let Some(mut s) = anime_field(&[mon(0, pluto), hand(1, BATTLE_WARRIOR), mon(1, ARMORED_LIZARD)]) else { return };
    s.declare_card(Some(BATTLE_WARRIOR));
    s.prefer(&[(1, ARMORED_LIZARD)]);
    s.run(&[Activate(pluto)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", ARMORED_LIZARD), s.count(1, "mzone", ARMORED_LIZARD)), (1, 0), "{}", s.context());
}

/// The Suppression Pluto (anime): a wrong name (Krokodilus, which the opponent doesn't hold): nothing is taken.
#[test]
fn the_suppression_pluto_takes_nothing_when_the_declared_card_is_not_in_the_opponents_hand() {
    let pluto = card("The Suppression Pluto");
    let Some(mut s) = anime_field(&[mon(0, pluto), hand(1, BATTLE_WARRIOR), mon(1, ARMORED_LIZARD)]) else { return };
    s.declare_card(Some(KROKODILUS));
    s.run(&[Activate(pluto)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", ARMORED_LIZARD), s.count(1, "mzone", ARMORED_LIZARD)), (0, 1), "{}", s.context());
}

/// The Suppression Pluto (anime): a Spell/Trap is taken too: team 1's Set Dark Hole moves to team 0's Spell & Trap Zone.
#[test]
fn the_suppression_pluto_takes_a_spell_or_trap_card_too() {
    let pluto = card("The Suppression Pluto");
    let Some(mut s) = anime_field(&[mon(0, pluto), hand(1, BATTLE_WARRIOR), set(1, DARK_HOLE)]) else { return };
    s.declare_card(Some(BATTLE_WARRIOR));
    s.prefer(&[(1, DARK_HOLE)]);
    s.run(&[Activate(pluto)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "szone", DARK_HOLE), s.count(1, "szone", DARK_HOLE)), (1, 0), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Viper's Grudge
// ---------------------------------------------------------------------------------------------------------------

/// Viper's Grudge (anime): "When a Reptile monster you control is sent from the field to the GY: Special Summon 1 Level 4 or
/// lower Reptile monster from your Deck." Face-up on the field, Dark Hole destroys Armored Lizard and Krokodilus comes from the Deck.
/// The fuzz's SPECIAL_SUMMON (promised, never done): the forced trigger needs a Reptile of the Grudge's controller sent from the
/// field to the Graveyard and a Level 4 or lower Reptile in its Deck, which random Decks of the fuzz seldom hold together.
#[test]
fn vipers_grudge_summons_a_reptile_from_the_deck_when_one_of_yours_is_destroyed() {
    let grudge = card("Viper's Grudge");
    let Some(mut s) = anime_field(&buried(&[up(0, grudge), mon(0, ARMORED_LIZARD), deck(0, KROKODILUS), hand(0, DARK_HOLE)])) else {
        return;
    };
    s.run(&[Activate(DARK_HOLE)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", ARMORED_LIZARD), 1, "{}", s.context());
    assert_eq!((s.count(0, "mzone", KROKODILUS), s.count(0, "deck", KROKODILUS)), (1, 0), "{}", s.context());
}

/// Viper's Grudge (anime): the trigger is for the Grudge's controller's Reptiles only; the opponent's Reptile destroyed brings
/// nothing from team 0's Deck.
#[test]
fn vipers_grudge_ignores_the_opponents_reptiles() {
    let grudge = card("Viper's Grudge");
    let Some(mut s) = anime_field(&buried(&[up(0, grudge), mon(1, ARMORED_LIZARD), deck(0, KROKODILUS), hand(0, DARK_HOLE)])) else {
        return;
    };
    s.run(&[Activate(DARK_HOLE)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", ARMORED_LIZARD), s.count(0, "mzone", KROKODILUS)), (1, 0), "{}", s.context());
}
