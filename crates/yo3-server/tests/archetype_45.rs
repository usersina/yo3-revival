//! Support cards that name one of the game's cards, batch 45 (rows 7735-7766 of engine/added/cards.tsv): Black Rose Dragon's
//! second half (Vengeful Witch, Twilight Rose Black Knight, Black Rose Garden, Garden Rose Maiden), the Assault Mode cards
//! (Psi-Reflector, Assault Sentinel, Assault Mode Zero, Assault Reboot, Assault Lich, Nightwinged Cleric, Duel Evolution -
//! Assault Zone), Ancient Fairy Dragon's (Regulus, Spore, Kuribon, Ancient Fairy Life Dragon, World of Spirits, Eternal
//! Sunshine), Blackwing's Black-Winged Dragon cards and the single ones (Night's End Administrator, Spell Power Mastery, Deep
//! Sea Repetiteur, Core Overclock, Converging Wills Dragon, Ascator and Supay Dawnwalker/Duskwalker, Form Change, Mask Change
//! II, Red Hypernova Dragon, Pennant of Revolution). Printed cards: the anime versions are off (`Scenario::start_field`), each
//! effect through the real core with both seats' client models checked after every step. Team 1 plays its first turn as turn
//! 2 and may attack in it, team 0 waits for turn 3.
//! Covered: the signature cards (Black Rose Garden, Twilight Rose Black Knight, Assault Mode Zero, Psi-Reflector, Ancient Fairy
//! Life Dragon, World of Spirits, Eternal Sunshine, Blackbird Close, Black-Winged Assault Dragon, whose Extra Deck procedure
//! and 700-damage counter are played) and the seeded sample of the rest (Regulus the Fairy Beast, Core Overclock, Ascator
//! Dawnwalker, Pennant of Revolution, Assault Sentinel, Spore the Fairy Seed, Kuribon the Fairy Spirit) and the cards the fuzz
//! flagged (it never built their boards: Assault Reboot, Vengeful Witch, Garden Rose Maiden, Nightwinged Cleric, Night's End
//! Administrator, Deep Sea Repetiteur, Black Shadow Squall, Form Change, Red Hypernova Dragon, with Black-Winged Assault Dragon,
//! Ancient Fairy Life Dragon, World of Spirits, Regulus, Pennant, Psi-Reflector, Core Overclock above).
//! Not covered: Black-Winged Assault Dragon's Quick Effect with 4 Black Feather Counters (it needs four opponent monster
//! effects in one game), Black Shadow Squall's negation (it needs a Black Feather Counter), Night's End Administrator's
//! destruction clause and Deep Sea Repetiteur's Graveyard clause (a Synchro Summoned card destroyed: not built), Eternal
//! Sunshine's "number of times" beyond one, the Level 7 or higher LIGHT Dragon Synchro clauses of
//! World of Spirits (no such board without a Synchro Summon first) and Ancient Fairy Life Dragon's World of Spirits branch.
//! No override.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const GILASAURUS: u16 = 5256; // Dinosaur, Level 3, 1400/400

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

/// A duel (8000 LP) with team 0's Main Deck being `deck` (then Feral Imps up to 40) and team 1's 40 Feral Imps.
fn duel(seed: u64, deck: &[u16], extra_deck: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let main: Vec<u16> = deck.iter().copied().chain(std::iter::repeat(FILLER)).take(40).collect();
    Some(Scenario::start_field(&dir, seed, 8000, [(&main[..], extra_deck), (&[FILLER; 40][..], &[])], spawns).unwrap())
}

/// `n` copies of a card for a Deck: the opening hand draws some of them, so a test that needs one still in the Deck holds
/// several and counts the change, not the total.
fn copies(cid: u16, n: usize) -> Vec<u16> { vec![cid; n] }

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel(7, &[], &[], spawns) }

fn hand_size(s: &Scenario, team: usize) -> usize { s.state()[team]["hand"].as_array().map_or(0, Vec::len) }

fn deck_size(s: &Scenario, team: usize) -> i64 { s.state()[team]["deck"].as_i64().unwrap() }

fn monsters(s: &Scenario, team: usize) -> usize {
    s.state()[team]["mzone"].as_array().map_or(0, |z| z.iter().filter(|c| c["cid"].as_u64().is_some_and(|c| c != 0)).count())
}

/// "Not offered": the plan's activation never becomes possible.
fn not_offered(s: &mut Scenario, plan: &[yo3_server::duelcheck::scenario::Action]) {
    let err = s.run(plan).expect_err("the effect must not be offered");
    assert!(err.contains("never became possible"), "{err}");
    clean(s);
}



// ---------------------------------------------------------------------------------------------------------------
// Black Rose Dragon
// ---------------------------------------------------------------------------------------------------------------

/// Black Rose Garden (a Continuous Spell): "When this card is activated: you can add 1 'Rose Dragon' monster from your Deck or GY
/// to your hand. All face-up monsters on the field become Plant monsters." White Rose Dragon comes from the Deck and the
/// opponent's Dark Magician (a Spellcaster) is a Plant monster from then on.
#[test]
fn black_rose_garden_adds_a_rose_dragon_and_makes_every_monster_a_plant() {
    let [garden, white] = ["Black Rose Garden", "White Rose Dragon"].map(card);
    let Some(mut s) = duel(7, &copies(white, 10), &[], &[hand(0, garden), mon(1, DARK_MAGICIAN)]) else { return };
    let (before, held) = (deck_size(&s, 0), s.count(0, "hand", white));
    assert_ne!(s.monster(1, DARK_MAGICIAN).unwrap()["race"], 0x400);
    s.run(&[Activate(garden)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", white), held + 1, "{}", s.context());
    assert_eq!(deck_size(&s, 0), before - 1, "{}", s.context());
    assert_eq!(s.monster(1, DARK_MAGICIAN).unwrap()["race"], 0x400, "a Plant now: {}", s.context());
}

/// Twilight Rose Black Knight: "If this card is Normal or Special Summoned: you can Special Summon 1 'Black Rose Dragon' or 1 Level 4
/// or lower Plant monster from your GY, but negate its effects." Ruddy Rose Witch (Level 1 Plant) in the Graveyard comes back.
#[test]
fn twilight_rose_black_knight_summons_a_plant_from_the_graveyard() {
    let [knight, witch] = ["Twilight Rose Black Knight", "Ruddy Rose Witch"].map(card);
    let Some(mut s) = field(&[hand(0, knight), grave(0, witch)]) else { return };
    s.run(&[Summon(knight), Chain(knight)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", witch), s.count(0, "grave", witch)), (1, 0), "{}", s.context());
    assert_eq!(s.count(0, "mzone", knight), 1, "{}", s.context());
    // The control: a Level 7 monster in the Graveyard is no target.
    let Some(mut s) = field(&[hand(0, knight), grave(0, DARK_MAGICIAN)]) else { return };
    s.run(&[Summon(knight)]).unwrap();
    assert_eq!(s.count(0, "grave", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(monsters(&s, 0), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Assault Mode
// ---------------------------------------------------------------------------------------------------------------

/// Assault Mode Zero (a Quick-Play Spell): "Tribute 1 Synchro Monster; Special Summon 1 '/Assault Mode' monster from your hand whose
/// name includes the Tributed monster's name." Junk Warrior is Tributed and Junk Warrior/Assault Mode comes from the hand; with
/// Stardust Dragon as the only Synchro Monster no name fits and the Spell is not offered.
#[test]
fn assault_mode_zero_tributes_a_synchro_monster_for_its_assault_mode() {
    let [zero, warrior, assault, stardust] = ["Assault Mode Zero", "Junk Warrior", "Junk Warrior/Assault Mode", "Stardust Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, zero), hand(0, assault), mon(0, warrior)]) else { return };
    s.run(&[Activate(zero)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", assault), s.count(0, "hand", assault)), (1, 0), "{}", s.context());
    assert_eq!((s.count(0, "mzone", warrior), s.count(0, "grave", warrior)), (0, 1), "the Tribute: {}", s.context());
    let Some(mut s) = field(&[hand(0, zero), hand(0, assault), mon(0, stardust)]) else { return };
    not_offered(&mut s, &[Activate(zero)]);
}

/// Psi-Reflector: "If this card is Normal or Special Summoned: you can add 1 'Assault Mode Activate' or 1 card that mentions it from
/// your Deck to your hand, except 'Psi-Reflector'." Normal Summoned with Assault Mode Activate in the Deck, it adds one.
#[test]
fn psi_reflector_adds_assault_mode_activate() {
    let [reflector, activate] = ["Psi-Reflector", "Assault Mode Activate"].map(card);
    let Some(mut s) = duel(7, &copies(activate, 10), &[], &[hand(0, reflector)]) else { return };
    let (before, held) = (deck_size(&s, 0), s.count(0, "hand", activate));
    s.run(&[Summon(reflector), Chain(reflector)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", activate), held + 1, "{}", s.context());
    assert_eq!(deck_size(&s, 0), before - 1, "{}", s.context());
}

/// Assault Sentinel: "You can Tribute this card; Special Summon 1 monster from your hand or Deck that specifically lists 'Assault Mode
/// Activate' in its text, except 'Assault Sentinel'." Psi-Reflector in the hand is Special Summoned and the Sentinel goes to the
/// Graveyard.
#[test]
fn assault_sentinel_tributes_itself_for_a_monster_that_lists_assault_mode_activate() {
    let [sentinel, reflector] = ["Assault Sentinel", "Psi-Reflector"].map(card);
    let Some(mut s) = field(&[mon(0, sentinel), hand(0, reflector)]) else { return };
    s.run(&[Activate(sentinel)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", reflector), s.count(0, "hand", reflector)), (1, 0), "{}", s.context());
    assert_eq!(s.count(0, "grave", sentinel), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Ancient Fairy Dragon
// ---------------------------------------------------------------------------------------------------------------

/// Ancient Fairy Life Dragon (Synchro, Level 8): "If this card is Synchro Summoned: you can draw 1 card." Ruddy Rose Witch (Level 1
/// Tuner) and Dark Magician (Level 7) make it and the hand is one card larger.
#[test]
fn ancient_fairy_life_dragon_draws_when_synchro_summoned() {
    let [life, witch] = ["Ancient Fairy Life Dragon", "Ruddy Rose Witch"].map(card);
    let Some(mut s) = duel(7, &[], &[life], &[mon(0, witch), mon(0, DARK_MAGICIAN)]) else { return };
    let (held, before) = (hand_size(&s, 0), deck_size(&s, 0));
    s.run(&[SpSummon(life), Chain(life)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", life), 1, "{}", s.context());
    assert_eq!(hand_size(&s, 0), held + 1, "{}", s.context());
    assert_eq!(deck_size(&s, 0), before - 1, "{}", s.context());
}

/// World of Spirits (a Field Spell): "When this card is activated: you can add 1 monster that mentions 'Ancient Fairy Dragon' from
/// your Deck to your hand." Spore the Fairy Seed comes to the hand and the Spell is face-up in the Field Zone.
#[test]
fn world_of_spirits_adds_a_monster_that_mentions_ancient_fairy_dragon() {
    let [world, spore] = ["World of Spirits", "Spore the Fairy Seed"].map(card);
    let Some(mut s) = duel(7, &copies(spore, 10), &[], &[hand(0, world)]) else { return };
    let (before, held) = (deck_size(&s, 0), s.count(0, "hand", spore));
    s.run(&[Activate(world)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", spore), held + 1, "{}", s.context());
    assert_eq!(deck_size(&s, 0), before - 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", world), 1, "{}", s.context());
}

/// Eternal Sunshine (a Continuous Trap): "Monsters you control gain 500 DEF for each 'Ancient Fairy Dragon' and monster that
/// mentions it. Once per Chain: target 1 face-up monster your opponent controls; until the end of this turn its ATK/DEF become
/// halved, also its effects are negated." With Kuribon the Fairy Spirit (mentions it) the player's monsters gain 500 DEF and
/// Dark Magician (2500/2100) drops to 1250/1050.
#[test]
fn eternal_sunshine_gives_def_and_halves_an_opposing_monster() {
    let [sunshine, kuribon] = ["Eternal Sunshine", "Kuribon the Fairy Spirit"].map(card);
    let Some(mut s) = field(&[set(0, sunshine), mon(0, kuribon), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(sunshine)]).unwrap();
    assert_eq!(s.monster(0, kuribon).unwrap()["defense"], 200 + 500, "+500 DEF: {}", s.context());
    s.run(&[Activate(sunshine)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(1, DARK_MAGICIAN), Some(1250), "{}", s.context());
    assert_eq!(s.monster(1, DARK_MAGICIAN).unwrap()["defense"], 1050, "{}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    assert_eq!(s.attack_of(1, DARK_MAGICIAN), Some(2500), "until the end of the turn: {}", s.context());
}

/// Regulus the Fairy Beast: "If this card is Normal or Special Summoned: you can add 1 Spell/Trap that mentions 'Ancient Fairy Dragon'
/// from your Deck to your hand." Eternal Sunshine is added.
#[test]
fn regulus_adds_a_spell_trap_that_mentions_ancient_fairy_dragon() {
    let [regulus, sunshine] = ["Regulus the Fairy Beast", "Eternal Sunshine"].map(card);
    let Some(mut s) = duel(7, &copies(sunshine, 10), &[], &[hand(0, regulus)]) else { return };
    let (before, held) = (deck_size(&s, 0), s.count(0, "hand", sunshine));
    s.run(&[Summon(regulus), Chain(regulus)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", sunshine), held + 1, "{}", s.context());
    assert_eq!(deck_size(&s, 0), before - 1, "{}", s.context());
}

/// Kuribon the Fairy Spirit and Spore the Fairy Seed: each is Special Summoned (Kuribon from the hand, Spore from the Graveyard)
/// while the player controls a LIGHT Beast, Plant or Fairy monster (Regulus the Fairy Beast, LIGHT Beast); with a DARK Fiend
/// (Feral Imp) neither is offered.
#[test]
fn kuribon_and_spore_come_back_beside_a_light_beast_plant_or_fairy() {
    let [kuribon, spore, regulus] = ["Kuribon the Fairy Spirit", "Spore the Fairy Seed", "Regulus the Fairy Beast"].map(card);
    let Some(mut s) = field(&[hand(0, kuribon), grave(0, spore), mon(0, regulus)]) else { return };
    s.run(&[Activate(kuribon)]).unwrap();
    s.run(&[Activate(spore)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", kuribon), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", spore), 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, kuribon), mon(0, FILLER)]) else { return };
    not_offered(&mut s, &[Activate(kuribon)]);
    let Some(mut s) = field(&[grave(0, spore), mon(0, FILLER)]) else { return };
    not_offered(&mut s, &[Activate(spore)]);
}

// ---------------------------------------------------------------------------------------------------------------
// Black-Winged Dragon and the single cards
// ---------------------------------------------------------------------------------------------------------------

/// Blackbird Close (a Counter Trap): "When a monster your opponent controls activates its effect: you can send 1 face-up 'Blackwing'
/// monster you control to the GY; negate the activation, and if you do, destroy it." Team 1's Marauding Captain (Normal Summoned: its trigger) is answered
/// with Blackwing - Gale the Whirlwind sent: Captain is destroyed and Blackbird Close is used up.
#[test]
fn blackbird_close_negates_and_destroys_a_monster_effect() {
    let [close, gale, captain] = ["Blackbird Close", "Blackwing - Gale the Whirlwind", "Marauding Captain"].map(card);
    let Some(mut s) = field(&[set(0, close), mon(0, gale), hand(1, captain)]) else { return };
    s.run_both([&[EndTurn, Chain(close)], &[Summon(captain), Chain(captain)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", captain), 1, "Captain was destroyed: {}", s.context());
    assert_eq!(s.count(0, "grave", gale), 1, "the Blackwing was sent: {}", s.context());
    assert_eq!(s.count(0, "grave", close), 1, "{}", s.context());
    // The control: with no Blackwing monster Blackbird Close has no chance.
    let Some(mut s) = field(&[set(0, close), mon(0, FILLER), hand(1, captain)]) else { return };
    let err = s.run_both([&[EndTurn, Chain(close)], &[Summon(captain), Chain(captain)]]).expect_err("no Blackwing monster");
    assert!(err.contains("never became possible"), "{err}");
    assert_eq!(s.count(1, "grave", captain), 0, "{}", s.context());
}

/// Black-Winged Assault Dragon (Level 10): "Must be either Synchro Summoned, or Special Summoned from your Extra Deck by banishing 1
/// Tuner Synchro Monster and 1 'Black-Winged Dragon' from your face-up Monster Zone and/or GY. Each time your opponent activates
/// a monster effect, place 1 Black Feather Counter on this card when that effect resolves, and if you do, inflict 700 damage to
/// your opponent." Deep Sea Repetiteur (a Tuner Synchro Monster) and Black-Winged Dragon on the field are banished for it; in
/// team 1's turn Marauding Captain's effect puts a counter and costs team 1 700 LP.
#[test]
fn black_winged_assault_dragon_is_summoned_by_banishing_and_punishes_monster_effects() {
    let [assault, repetiteur, bwd, captain] =
        ["Black-Winged Assault Dragon", "Deep Sea Repetiteur", "Black-Winged Dragon", "Marauding Captain"].map(card);
    let Some(mut s) = duel(7, &[], &[assault], &[mon(0, repetiteur), mon(0, bwd), hand(1, captain)]) else { return };
    s.run_both([&[SpSummon(assault), EndTurn], &[Summon(captain), Chain(captain)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", assault), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", repetiteur) + s.count(0, "removed", bwd), 2, "both were banished: {}", s.context());
    assert_eq!(s.lp(1), 8000 - 700, "700 damage for the effect: {}", s.context());
    assert!(s.monster(0, assault).unwrap()["counters"].to_string().contains('1'), "a Black Feather Counter: {}", s.context());
}

/// Core Overclock (a Continuous Spell): "All face-up 'Koa'ki Meiru' monsters you control gain 500 ATK. Once per turn, during your Main
/// Phase, you can discard 1 'Iron Core of Koa'ki Meiru' to have them gain 1000 ATK, until the End Phase." Koa'ki Meiru Drago
/// (1900) is 2400 with the Spell, 3400 after the discard of the Iron Core in the hand; a Feral Imp is not raised.
#[test]
fn core_overclock_raises_koaki_meiru_monsters() {
    let [overclock, drago, core] = ["Core Overclock", "Koa'ki Meiru Drago", "Iron Core of Koa'ki Meiru"].map(card);
    let Some(mut s) = field(&[hand(0, overclock), hand(0, core), mon(0, drago), mon(0, FILLER)]) else { return };
    assert_eq!(s.attack_of(0, drago), Some(1900), "{}", s.context());
    s.run(&[Activate(overclock)]).unwrap();
    assert_eq!(s.attack_of(0, drago), Some(2400), "+500: {}", s.context());
    assert_eq!(s.attack_of(0, FILLER), Some(1300), "{}", s.context());
    s.run(&[Activate(overclock)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, drago), Some(3400), "+1000 more: {}", s.context());
    assert_eq!(s.count(0, "grave", core), 1, "the Iron Core was discarded: {}", s.context());
    assert_eq!(s.attack_of(0, FILLER), Some(1300), "{}", s.context());
}

/// Ascator, Dawnwalker: "You can discard 1 card; Special Summon this card from your hand in Defense Position, then you can Special
/// Summon 1 'Fire Ant Ascator' from your hand or Deck." Both come to the field and a card is discarded.
#[test]
fn ascator_dawnwalker_summons_itself_and_fire_ant_ascator() {
    let [dawnwalker, ant] = ["Ascator, Dawnwalker", "Fire Ant Ascator"].map(card);
    let Some(mut s) = duel(7, &copies(ant, 10), &[], &[hand(0, dawnwalker)]) else { return };
    s.prefer(&[(0, FILLER)]);
    let graves = s.state()[0]["grave"].as_array().unwrap().len();
    s.run(&[Activate(dawnwalker)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dawnwalker), 1, "{}", s.context());
    assert_eq!(s.position_of(0, dawnwalker), Some(4), "Defense Position: {}", s.context());
    assert_eq!(s.count(0, "mzone", ant), 1, "{}", s.context());
    assert_eq!(s.state()[0]["grave"].as_array().unwrap().len(), graves + 1, "the discard: {}", s.context());
}

/// Pennant of Revolution (a Continuous Trap): "At the start of the Damage Step, if a Synchro Monster battles a monster: you can destroy
/// your opponent's battling monster." Team 1's Stardust Dragon (2500) attacks Warwolf (2000): Warwolf is destroyed before damage and
/// no damage is dealt, against 500 damage without the Trap.
#[test]
fn pennant_of_revolution_destroys_the_monster_a_synchro_monster_battles() {
    let [pennant, stardust] = ["Pennant of Revolution", "Stardust Dragon"].map(card);
    let Some(mut s) = field(&[set(1, pennant), mon(1, stardust), mon(0, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[Activate(pennant), Attack(stardust), Chain(pennant)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", WARWOLF), 1, "{}", s.context());
    assert_eq!(s.lp(0), 8000, "destroyed before damage calculation: {}", s.context());
    let Some(mut s) = field(&[mon(1, stardust), mon(0, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[Attack(stardust)]]).unwrap();
    assert_eq!(s.lp(0), 8000 - 500, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The cards the fuzz flagged (it never built their boards)
// ---------------------------------------------------------------------------------------------------------------

/// Assault Reboot (a Trap): "Tribute 1 '/Assault Mode' monster; Special Summon 1 '/Assault Mode' monster from your Deck with a
/// different name in Defense Position, ignoring its Summoning conditions." Black Rose Dragon/Assault Mode is Tributed and Junk
/// Warrior/Assault Mode comes from the Deck in Defense Position.
#[test]
fn assault_reboot_swaps_one_assault_mode_monster_for_another() {
    let [reboot, junk, rose] = ["Assault Reboot", "Junk Warrior/Assault Mode", "Black Rose Dragon/Assault Mode"].map(card);
    let Some(mut s) = duel(7, &copies(junk, 10), &[], &[set(0, reboot), mon(0, rose)]) else { return };
    s.run(&[Activate(reboot)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", junk), 1, "{}", s.context());
    assert_eq!(s.position_of(0, junk), Some(4), "Defense Position: {}", s.context());
    assert_eq!(s.count(0, "grave", rose), 1, "the Tribute: {}", s.context());
}

/// Vengeful Witch: "If you control 'Black Rose Dragon', a monster that mentions it, or a Plant Synchro Monster: you can Special
/// Summon this card from your hand. If this card is sent to the GY and a Synchro Monster is on the field: you can discard 1 card;
/// Special Summon 1 Plant monster with 1500 or less DEF from your Deck." With Black Rose Dragon on the field it comes out of the
/// hand; discarded at the End Phase (the hand is over six cards) it brings Spore the Fairy Seed (Plant, DEF 800) from the Deck.
#[test]
fn vengeful_witch_summons_itself_and_a_plant_when_discarded() {
    let [witch, rose, spore] = ["Vengeful Witch", "Black Rose Dragon", "Spore the Fairy Seed"].map(card);
    let Some(mut s) = field(&[hand(0, witch), mon(0, rose)]) else { return };
    s.run(&[Activate(witch)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", witch), s.count(0, "hand", witch)), (1, 0), "{}", s.context());
    let Some(mut s) = duel(7, &copies(spore, 10), &[], &[hand(0, witch), hand(0, witch), mon(0, rose)]) else { return };
    s.prefer(&[(0, witch), (0, FILLER)]);
    let held = s.count(0, "mzone", spore);
    s.run(&[EndTurn, Chain(witch)]).unwrap();
    clean(&s);
    assert!(s.count(0, "grave", witch) >= 1, "discarded: {}", s.context());
    assert_eq!(s.count(0, "mzone", spore), held + 1, "{}", s.context());
}

/// Garden Rose Maiden (Synchro, Level 5): "If this card is Special Summoned: you can add 1 'Black Garden' from your Deck or GY to
/// your hand. You can banish this card from your GY, then target 1 'Rose Dragon' monster or 1 Dragon Synchro Monster in your GY;
/// Special Summon it." Ruddy Rose Witch (Tuner) and a Feral Imp make it and Black Garden comes to the hand; from the Graveyard it
/// is banished to bring White Rose Dragon back.
#[test]
fn garden_rose_maiden_adds_black_garden_and_revives_a_rose_dragon() {
    let [maiden, witch, garden, white] = ["Garden Rose Maiden", "Ruddy Rose Witch", "Black Garden", "White Rose Dragon"].map(card);
    let Some(mut s) = duel(7, &copies(garden, 10), &[maiden], &[mon(0, witch), mon(0, FILLER)]) else { return };
    let held = s.count(0, "hand", garden);
    s.run(&[SpSummon(maiden), Chain(maiden)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", maiden), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", garden), held + 1, "{}", s.context());
    let Some(mut s) = field(&[grave(0, maiden), grave(0, white)]) else { return };
    s.run(&[Activate(maiden)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", maiden), s.count(0, "mzone", white)), (1, 1), "{}", s.context());
}

/// Nightwinged Cleric (Synchro, Level 8): "If this card is Special Summoned: you can Set 1 'Assault Mode Activate' from your hand,
/// Deck, or GY. You can discard 1 card; add to your hand or Special Summon 1 monster from your Deck that mentions 'Assault Mode
/// Activate'." Ruddy Rose Witch and Dark Magician make it; Assault Mode Activate is Set and Psi-Reflector is brought from the
/// Deck for a discard.
#[test]
fn nightwinged_cleric_sets_assault_mode_activate_and_brings_a_monster_that_mentions_it() {
    let [cleric, witch, activate, reflector] = ["Nightwinged Cleric", "Ruddy Rose Witch", "Assault Mode Activate", "Psi-Reflector"].map(card);
    let deck = [copies(activate, 10), copies(reflector, 10)].concat();
    let Some(mut s) = duel(7, &deck, &[cleric], &[mon(0, witch), mon(0, DARK_MAGICIAN)]) else { return };
    s.prefer(&[(0, FILLER)]);
    let (held, before, graves) = (s.count(0, "hand", reflector), deck_size(&s, 0), s.state()[0]["grave"].as_array().unwrap().len());
    s.run(&[SpSummon(cleric), Chain(cleric), Activate(cleric)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", cleric), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", activate), 1, "Set: {}", s.context());
    assert_eq!(deck_size(&s, 0), before - 2, "one Set, one taken: {}", s.context());
    assert_eq!(s.count(0, "hand", reflector) + s.count(0, "mzone", reflector), held + 1, "{}", s.context());
    assert_eq!(s.state()[0]["grave"].as_array().unwrap().len(), graves + 3, "two materials and the discard: {}", s.context());
}

/// Night's End Administrator (Synchro, Level 6): "If this card is Special Summoned: you can target 1 card in your opponent's GY;
/// banish it." Night's End Sorcerer (Tuner, Level 2) and a Feral Imp make it and the opponent's Graveyard card is banished.
#[test]
fn nights_end_administrator_banishes_a_card_from_the_opponents_graveyard() {
    let [administrator, sorcerer] = ["Night's End Administrator", "Night's End Sorcerer"].map(card);
    let spawns = [mon(0, sorcerer), mon(0, FILLER), Spawn { team: 1, place: Grave, cid: DARK_MAGICIAN }];
    let Some(mut s) = duel(7, &[], &[administrator], &spawns) else { return };
    s.run(&[SpSummon(administrator), Chain(administrator)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", administrator), 1, "{}", s.context());
    assert_eq!((s.count(1, "removed", DARK_MAGICIAN), s.count(1, "grave", DARK_MAGICIAN)), (1, 0), "{}", s.context());
}

/// Deep Sea Repetiteur (Synchro Tuner, Level 5): "Once per turn (Quick Effect): you can discard 1 Level 4 or lower WATER monster;
/// this card gains 800 ATK until the end of this turn." Deep Sea Diva (Tuner, Level 2) and Gilasaurus (Level 3) make it, and
/// Mermaid Knight (WATER) in the hand is discarded for 800 ATK (1800 to 2600).
#[test]
fn deep_sea_repetiteur_gains_800_atk_for_a_water_discard() {
    let [repetiteur, diva, knight] = ["Deep Sea Repetiteur", "Deep Sea Diva", "Mermaid Knight"].map(card);
    let spawns = [mon(0, diva), mon(0, GILASAURUS), hand(0, knight)];
    let Some(mut s) = duel(7, &[], &[repetiteur], &spawns) else { return };
    s.run(&[SpSummon(repetiteur)]).unwrap();
    assert_eq!(s.attack_of(0, repetiteur), Some(1800), "{}", s.context());
    s.run(&[Activate(repetiteur)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, repetiteur), Some(2600), "{}", s.context());
    assert_eq!(s.count(0, "grave", knight), 1, "{}", s.context());
}

/// Black Shadow Squall (a Counter Trap): "If you control 'Black-Winged Dragon': you can Set this card from your GY, but banish it
/// when it leaves the field." With Black-Winged Dragon on the field it is Set from the Graveyard; without one it is not offered.
#[test]
fn black_shadow_squall_sets_itself_from_the_graveyard() {
    let [squall, bwd] = ["Black Shadow Squall", "Black-Winged Dragon"].map(card);
    let Some(mut s) = field(&[grave(0, squall), mon(0, bwd)]) else { return };
    s.run(&[Activate(squall)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "szone", squall), s.count(0, "grave", squall)), (1, 0), "{}", s.context());
    let Some(mut s) = field(&[grave(0, squall), mon(0, FILLER)]) else { return };
    not_offered(&mut s, &[Activate(squall)]);
}

/// Form Change (a Trap): "Target 1 'HERO' Fusion Monster you control; return it to the Extra Deck, then Special Summon from your
/// Extra Deck 1 'Masked HERO' monster with the same Level as that monster's original Level, but with a different name."
/// Elemental HERO Absolute Zero (Level 8) goes back and Masked HERO Divine Wind (Level 8) comes out.
#[test]
fn form_change_swaps_a_hero_fusion_monster_for_a_masked_hero() {
    let [change, zero, wind] = ["Form Change", "Elemental HERO Absolute Zero", "Masked HERO Divine Wind"].map(card);
    let Some(mut s) = duel(7, &[], &[wind], &[set(0, change), mon(0, zero)]) else { return };
    s.run(&[Activate(change)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", wind), s.count(0, "mzone", zero)), (1, 0), "{}", s.context());
    assert_eq!(s.count(0, "grave", change), 1, "{}", s.context());
}

/// Red Hypernova Dragon (Level 12): "4 Tuners + 1+ non-Tuner Synchro Monsters. Gains 500 ATK for each Tuner in your GY." Four
/// Ruddy Rose Witches (Level 1 Tuners) and Red Dragon Archfiend (Level 8) make it; with the four Tuners in the Graveyard it is
/// 4500 + 2000.
#[test]
fn red_hypernova_dragon_gains_500_atk_for_each_tuner_in_the_graveyard() {
    let [hypernova, witch, rda] = ["Red Hypernova Dragon", "Ruddy Rose Witch", "Red Dragon Archfiend"].map(card);
    let spawns = [mon(0, witch), mon(0, witch), mon(0, witch), mon(0, witch), mon(0, rda)];
    let Some(mut s) = duel(7, &[], &[hypernova], &spawns) else { return };
    s.run(&[SpSummon(hypernova)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", hypernova), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", witch), 4, "{}", s.context());
    assert_eq!(s.attack_of(0, hypernova), Some(4500 + 4 * 500), "{}", s.context());
}
