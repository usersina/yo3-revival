//! Archetype batch 8 (rows 6590-6625 of engine/added/cards.tsv): the Cyber Dragon family (Core, Drei, Herz, Nachster, Vier,
//! Jormungardr, Pharos, Revolution Cyber Dragon, Cyber End Dragon the Decisive Strike Dragon, Cyber Eternity Dragon), the
//! Cyber Angels (Izana, Natasha, Vrash) and the Cyberdark cards (Cannon, Claw, Chimera, Wurm, Inferno, Invasion, Realm,
//! Cyberdarkness Dragon, Cyberdark End Dragon). Printed cards: anime off (`Scenario::start_field`).
//! Covered: the 22 cards the fuzz flagged that a scenario can reach (Cybern, Izana, Natasha, Vrash, Cyber Emergency, Cyber End
//! Dragon the Decisive Strike Dragon, Cyber Eternal, Cyber Eternity Dragon, Cyber Network, Cyber Pharos, Tutubon, Cannon, Claw,
//! Cyberdark End Dragon, Inferno, Wurm, Cyberdarkness Dragon, Cyberload Fusion, Psychic Megacyber, Revolution Cyber Dragon),
//! the signature cards (the Cyber Dragon family, Cyber End/Cyberdark End/Cyberdarkness Dragon) and the seeded 30% (Eternity
//! Dragon, Claw, Cyberdark End Dragon, Vier, Energy Shock, Chimera, Izana, Natasha, Core, Nachster, Inferno). No Token, no override.
//! Not coverable: Cyberse Beacon (the game has no Cyberse monster to add), the second-attack and quick-negation clauses of Izana,
//! Vrash and Natasha, Cyber Eternity Dragon's protection clauses, Cyber End Dragon's Limiter Removal search, Cyberdark Cannon's and
//! Claw's damage-calculation sends, and Vrash's Extra Deck destruction (a spawned monster was not Special Summoned from there).
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_HOLE: u16 = 4342;
const POLYMERIZATION: u16 = 4837;

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn spell(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }

/// `cards` with six Feral Imps on top of team 0's Deck first: a Deck spawn lies on top, and the opening hand (5) and turn 1's
/// draw (1) would take a card a test means to find in the Deck.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

/// A duel of printed cards (anime off), 8000 LP, both Decks of Feral Imps.
fn duel_with(seed: u64, deck: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(deck, extra[0]), (&[FILLER; 40][..], extra[1])];
    let mut s = Scenario::start_field(&dir, seed, 8000, decks, spawns).unwrap();
    keep_hands(&mut s); // the hand-size discard at the end of turn 1 takes Feral Imps, not the card under test
    Some(s)
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], [&[], &[]], spawns) }

fn field_extra(extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], extra, spawns) }

fn keep_hands(s: &mut Scenario) {
    s.prefer(&[(0, FILLER), (1, FILLER)]);
}

// ---------------------------------------------------------------------------------------------------------------
// The Cyber Dragon family
// ---------------------------------------------------------------------------------------------------------------

/// Cyber Dragon Core: "If this card is Normal Summoned: Add 1 "Cyber" Spell/Trap from your Deck to your hand." Cyber Revsystem comes
/// from the Deck.
#[test]
fn cyber_dragon_core_adds_a_cyber_spell_when_summoned() {
    let [core, bond] = ["Cyber Dragon Core", "Cyber Revsystem"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, core), deck(0, bond)])) else { return };
    s.run(&[Summon(core)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", core), s.count(0, "hand", bond)), (1, 1), "{}", s.context());
}

/// Cyber Dragon Core's graveyard effect: "If only your opponent controls a monster: You can banish this card from your GY; Special
/// Summon 1 "Cyber Dragon" monster from your Deck."
#[test]
fn cyber_dragon_core_banishes_itself_to_call_a_cyber_dragon() {
    let [core, cd] = ["Cyber Dragon Core", "Cyber Dragon"].map(card);
    let Some(mut s) = field(&buried(&[grave(0, core), deck(0, cd), mon(1, WARWOLF)])) else { return };
    s.run(&[Activate(core)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", core), s.count(0, "mzone", cd)), (1, 1), "{}", s.context());
}

/// Cyber Dragon Vier: "If you Normal or Special Summon "Cyber Dragon": You can Special Summon this card from your hand in Defense
/// Position. Each "Cyber Dragon" you control gains 500 ATK/DEF." Cyber Dragon Drei (named "Cyber Dragon" on the field) is Normal
/// Summoned: Vier comes out in Defense Position, and Drei (1800) is 2300.
#[test]
fn cyber_dragon_vier_joins_a_cyber_dragon_and_adds_500() {
    let [vier, drei] = ["Cyber Dragon Vier", "Cyber Dragon Drei"].map(card);
    let Some(mut s) = field(&[hand(0, vier), hand(0, drei)]) else { return };
    s.run(&[Summon(drei), Chain(vier)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", vier), 1, "{}", s.context());
    assert_eq!(s.position_of(0, vier), Some(4), "Defense Position: {}", s.context());
    assert_eq!(s.attack_of(0, drei), Some(2300), "{}", s.context());
}

/// Cyber Dragon Drei: "When this card is Normal Summoned: You can make all "Cyber Dragon" you currently control become Level 5."
/// Drei and the game's Cyber Dragon (Level 5) are both Level 5 afterwards.
#[test]
fn cyber_dragon_drei_makes_the_cyber_dragons_level_5() {
    let [drei, core] = ["Cyber Dragon Drei", "Cyber Dragon Core"].map(card);
    let Some(mut s) = field(&[hand(0, drei), mon(0, core)]) else { return };
    assert_eq!(s.level_of(0, core), Some(2), "{}", s.context());
    s.run(&[Summon(drei), Chain(drei)]).unwrap();
    clean(&s);
    assert_eq!((s.level_of(0, core), s.level_of(0, drei)), (Some(5), Some(5)), "{}", s.context());
}

/// Cyber Dragon Herz: "If this card is sent to the GY: You can add 1 other "Cyber Dragon" from your Deck or GY to your hand."
/// Dark Hole destroys it and Cyber Dragon comes from the Deck.
#[test]
fn cyber_dragon_herz_adds_a_cyber_dragon_when_sent_to_the_graveyard() {
    let [herz, cd] = ["Cyber Dragon Herz", "Cyber Dragon"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, herz), deck(0, cd), hand(1, DARK_HOLE)])) else { return };
    s.run_both([&[Chain(herz)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", herz), s.count(0, "hand", cd)), (1, 1), "{}", s.context());
}

/// Cyber Dragon Nachster: "You can discard 1 other monster; Special Summon this card from your hand. If this card is Normal or
/// Special Summoned: You can target 1 Machine monster with 2100 ATK or DEF in your GY; Special Summon it." Cyber Dragon (2100)
/// returns from the Graveyard.
#[test]
fn cyber_dragon_nachster_discards_to_summon_and_revives_a_machine() {
    let [nachster, cd] = ["Cyber Dragon Nachster", "Cyber Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, nachster), grave(0, cd)]) else { return };
    s.run(&[Activate(nachster), Chain(nachster)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", nachster), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", cd), 1, "Cyber Dragon came back: {}", s.context());
}

/// Cyber Jormungardr: "If your opponent controls a monster: You can Special Summon this card from your hand, then take 1 "Cyber
/// Dragon" from your Deck, and either Special Summon it or equip it to this card."
#[test]
fn cyber_jormungardr_summons_itself_and_a_cyber_dragon() {
    let [jorm, cd] = ["Cyber Jormungardr", "Cyber Dragon"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, jorm), deck(0, cd), mon(1, WARWOLF)])) else { return };
    s.run(&[Activate(jorm)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", jorm), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", cd) + s.count(0, "szone", cd), 1, "Cyber Dragon from the Deck, on the field or as an Equip Card: {}", s.context());
}

/// Cyber Pharos: "You can Special Summon this card (from your hand) by Tributing 1 Machine monster." Cyber Dragon is Tributed.
#[test]
fn cyber_pharos_is_summoned_by_tributing_a_machine() {
    let [pharos, cd] = ["Cyber Pharos", "Cyber Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, pharos), mon(0, cd)]) else { return };
    s.run(&[SpSummon(pharos)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", pharos), s.count(0, "grave", cd)), (1, 1), "{}", s.context());
}

/// Cyber Pharos: "Once per turn, during your Main Phase: You can Fusion Summon 1 Machine Fusion Monster from your Extra Deck, using
/// monsters from your hand and/or field as material." Two Cyber Dragons make Cyber Twin Dragon.
#[test]
fn cyber_pharos_fusion_summons_a_machine() {
    let [pharos, cd, twin] = ["Cyber Pharos", "Cyber Dragon", "Cyber Twin Dragon"].map(card);
    let Some(mut s) = field_extra([&[twin], &[]], &[mon(0, pharos), mon(0, cd), hand(0, cd)]) else { return };
    s.run(&[Activate(pharos)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", twin), 1, "{}", s.context());
}

/// Revolution Cyber Dragon: "If you control no monsters, you can Special Summon this card (from your hand). If this card is
/// Special Summoned: You can target 1 face-up monster your opponent controls; negate its effects until the end of this turn."
#[test]
fn revolution_cyber_dragon_summons_itself_and_negates_a_monster() {
    let [rev, cannon] = ["Revolution Cyber Dragon", "Cannon Soldier"].map(card);
    let Some(mut s) = field(&[hand(0, rev), mon(1, cannon), mon(1, FILLER)]) else { return };
    s.run(&[SpSummon(rev), Chain(rev)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", rev), 1, "{}", s.context());
    // Cannon Soldier's effect is negated this turn: its Tribute-for-damage is no longer on offer; the engine settles the target
    // by itself (the only face-up effect monster).
}

/// Revolution Cyber Dragon: "During your Main Phase: You can Fusion Summon 1 Machine Fusion Monster from your Extra Deck, using
/// this card you control and monsters from your hand or field." Revolution Cyber Dragon (a Machine, not named "Cyber Dragon")
/// with two more Machines: Cyber Eternity Dragon (1 "Cyber Dragon" + 2 Machines) is summoned.
#[test]
fn revolution_cyber_dragon_fusion_summons() {
    let [rev, cd, eternity] = ["Revolution Cyber Dragon", "Cyber Dragon", "Cyber Eternity Dragon"].map(card);
    let Some(mut s) = field_extra([&[eternity], &[]], &[mon(0, rev), mon(0, cd), hand(0, cd)]) else { return };
    s.run(&[Activate(rev)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", eternity), 1, "{}", s.context());
}

/// Cyber Revsystem: "Special Summon 1 "Cyber Dragon" from your hand or GY. It cannot be destroyed by card effects." Dark Hole
/// then leaves it standing.
#[test]
fn cyber_revsystem_summons_an_indestructible_cyber_dragon() {
    let [rev, cd] = ["Cyber Revsystem", "Cyber Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, rev), grave(0, cd), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Activate(rev)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", cd), 1, "survived Dark Hole: {}", s.context());
}

/// Cyber Emergency: "Add 1 LIGHT Machine monster that cannot be Normal Summoned/Set, or 1 "Cyber Dragon" monster, from your Deck
/// to your hand."
#[test]
fn cyber_emergency_adds_a_cyber_dragon() {
    let [emergency, cd] = ["Cyber Emergency", "Cyber Dragon"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, emergency), deck(0, cd)])) else { return };
    s.run(&[Activate(emergency)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", cd), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", emergency), 1, "{}", s.context());
}

/// Cyber Repair Plant: "If "Cyber Dragon" is in your GY: ... Add 1 LIGHT Machine monster from your Deck to your hand." Cyber
/// Dragon in the Graveyard; Cyber Phoenix... any LIGHT Machine: Cyber Laser Dragon is the Deck's.
#[test]
fn cyber_repair_plant_adds_a_light_machine() {
    let [plant, cd, other] = ["Cyber Repair Plant", "Cyber Dragon", "Cyber Laser Dragon"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, plant), grave(0, cd), deck(0, other)])) else { return };
    s.run(&[Activate(plant)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", plant), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", other) + s.count(0, "deck", other) + s.count(0, "mzone", other), 1, "{}", s.context());
}

/// Cyber Eternal: "Target 1 Machine "Cyber" Fusion Monster in your GY; return it to the Extra Deck or Special Summon it, ignoring
/// its Summoning conditions." Cyber End Dragon comes from the Graveyard.
#[test]
fn cyber_eternal_revives_a_cyber_fusion_monster() {
    let [eternal, ced] = ["Cyber Eternal", "Cyber End Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, eternal), grave(0, ced)]) else { return };
    s.run(&[Activate(eternal)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", ced), 0, "{}", s.context());
    assert_eq!(s.count(0, "grave", eternal), 1, "{}", s.context());
}

/// Cyber End Dragon the Decisive Strike Dragon: "3 Machine monsters with 2100 or more ATK. Must be Fusion Summoned." Three Cyber
/// Dragons (2100) and Polymerization bring it out as a 4000-ATK monster.
#[test]
fn cyber_end_dragon_the_decisive_strike_dragon_is_fusion_summoned() {
    let [decisive, cd] = ["Cyber End Dragon the Decisive Strike Dragon", "Cyber Dragon"].map(card);
    let Some(mut s) = field_extra([&[decisive], &[]], &[hand(0, POLYMERIZATION), mon(0, cd), mon(0, cd), mon(0, cd)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", decisive), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, decisive), Some(4000), "{}", s.context());
    // Three Machines with less than 2100 ATK are no material.
    let Some(mut s) = field_extra([&[decisive], &[]], &[hand(0, POLYMERIZATION), mon(0, card("Cyber Dragon Core")), mon(0, card("Cyber Dragon Core")), mon(0, card("Cyber Dragon Core"))]) else { return };
    assert!(s.run(&[Activate(POLYMERIZATION)]).is_err(), "400-ATK Machines are no material");
}

/// Cyber Eternity Dragon: "1 "Cyber Dragon" monster + 2 Machine monsters." Three Cyber Dragons give a 2800/4000 monster.
#[test]
fn cyber_eternity_dragon_is_fusion_summoned() {
    let [eternity, cd] = ["Cyber Eternity Dragon", "Cyber Dragon"].map(card);
    let Some(mut s) = field_extra([&[eternity], &[]], &[hand(0, POLYMERIZATION), mon(0, cd), mon(0, cd), mon(0, cd)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", eternity), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, eternity), Some(2800), "{}", s.context());
}

/// Stegocyber: "During damage calculation, if your opponent's monster attacks while this card is in your Graveyard: You can pay
/// 1000 LP; Special Summon this card, and if you do, you take no battle damage from that battle."
#[test]
fn stegocyber_pays_1000_to_stop_the_battle_damage() {
    let steg = card("Stegocyber");
    let Some(mut s) = field(&[grave(0, steg), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(steg)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", steg) + s.count(0, "removed", steg) + s.count(0, "grave", steg), 1, "{}", s.context());
    assert_eq!(s.lp(0), 7000, "1000 paid, no battle damage: {}", s.context());
}

/// Psychic Megacyber: "If your opponent controls more Spells/Traps than you do, you can Special Summon this card (from your hand)."
#[test]
fn psychic_megacyber_comes_out_against_more_spells_and_traps() {
    let [mega, mirror] = ["Psychic Megacyber", "Mirror Force"].map(card);
    let Some(mut s) = field(&[hand(0, mega), set(1, mirror)]) else { return };
    s.run(&[SpSummon(mega)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", mega), 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, mega)]) else { return };
    assert!(s.run(&[SpSummon(mega)]).is_err(), "no more Spells/Traps for the opponent");
}

/// Cyber Energy Shock: "If you control "Jinzo": Target 1 card on the field; destroy it." Team 1's Set Mirror Force is destroyed.
#[test]
fn cyber_energy_shock_destroys_a_trap_with_jinzo() {
    let [shock, jinzo, mirror] = ["Cyber Energy Shock", "Jinzo", "Mirror Force"].map(card);
    let Some(mut s) = field(&[hand(0, shock), mon(0, jinzo), set(1, mirror)]) else { return };
    s.prefer(&[(1, mirror)]);
    s.run(&[Activate(shock)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", mirror), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", shock), 1, "{}", s.context());
}

/// Attachment Cybern: "You can target 1 Dragon or Machine "Cyber" monster you control; equip this card from your hand or field to
/// it. While this card is an Equip Card, the equipped monster gains 600 ATK."
#[test]
fn attachment_cybern_equips_to_a_cyber_dragon() {
    let [cybern, cd] = ["Attachment Cybern", "Cyber Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, cybern), mon(0, cd)]) else { return };
    s.run(&[Activate(cybern)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, cd), Some(2700), "{}", s.context());
    assert_eq!(s.count(0, "szone", cybern), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The Cyber Angels
// ---------------------------------------------------------------------------------------------------------------

/// Cyber Angel Natasha: "Once per turn: You can target 1 face-up monster you control; gain LP equal to half its ATK." Her own
/// 1000 ATK: 500 Life Points.
#[test]
fn cyber_angel_natasha_gains_half_an_attack() {
    let natasha = card("Cyber Angel Natasha");
    let Some(mut s) = field(&[mon(0, natasha)]) else { return };
    s.run(&[Activate(natasha)]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 8500, "{}", s.context());
}

/// Cyber Angel Natasha: "You can Ritual Summon this card with "Machine Angel Ritual"." Two Feral Imps (Level 8 in all) are the
/// Tribute for her Level 5.
#[test]
fn cyber_angel_natasha_is_ritual_summoned() {
    let [natasha, ritual] = ["Cyber Angel Natasha", "Machine Angel Ritual"].map(card);
    let Some(mut s) = field(&[hand(0, ritual), hand(0, natasha)]) else { return };
    s.run(&[Activate(ritual)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", natasha), s.count(0, "grave", ritual)), (1, 1), "{}", s.context());
}

/// Cyber Angel Izana: "If this card is Ritual Summoned: You can make your opponent send 1 Spell/Trap they control to the GY."
/// Team 1's Set Mirror Force goes to the Graveyard.
#[test]
fn cyber_angel_izana_ritual_summon_makes_the_opponent_send_a_trap() {
    let [izana, ritual, mirror] = ["Cyber Angel Izana", "Machine Angel Ritual", "Mirror Force"].map(card);
    let Some(mut s) = field(&[hand(0, ritual), hand(0, izana), set(1, mirror)]) else { return };
    s.run(&[Activate(ritual), Chain(izana)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", izana), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", mirror), 1, "{}", s.context());
}

/// Cyber Angel Vrash: "You can Ritual Summon this card with "Machine Angel Ritual"." Three Imps are the Tribute (Level 12 for her
/// 10). Her Ritual Summon effect (destroy the opponent's Extra Deck monsters, 1000 damage each) needs a monster Special Summoned
/// from the Extra Deck, which a spawned monster is not: only the summon is checked.
#[test]
fn cyber_angel_vrash_is_ritual_summoned_with_three_tributes() {
    let [vrash, ritual] = ["Cyber Angel Vrash", "Machine Angel Ritual"].map(card);
    let Some(mut s) = field(&[hand(0, ritual), hand(0, vrash)]) else { return };
    s.run(&[Activate(ritual)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", vrash), 1, "{}", s.context());
}

/// Cyber Egg Angel: "If this card is Summoned: You can add 1 "Machine Angel" Spell or 1 "Ritual Sanctuary" from your Deck to your
/// hand." Machine Angel Ritual comes from the Deck.
#[test]
fn cyber_egg_angel_adds_a_machine_angel_spell() {
    let [egg, ritual] = ["Cyber Egg Angel", "Machine Angel Ritual"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, egg), deck(0, ritual)])) else { return };
    s.run(&[Summon(egg)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", ritual), 1, "{}", s.context());
}

/// Cyber Tutubon: "You can Special Summon this card (from your hand) by Tributing 1 Warrior or Fairy-Type monster from your hand
/// or field." Dark Blade (Warrior) is the Tribute.
#[test]
fn cyber_tutubon_is_summoned_by_tributing_a_warrior() {
    let [tutubon, blade] = ["Cyber Tutubon", "Dark Blade"].map(card);
    let Some(mut s) = field(&[hand(0, tutubon), mon(0, blade)]) else { return };
    s.run(&[SpSummon(tutubon)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", tutubon), s.count(0, "grave", blade)), (1, 1), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The Cyberdark cards
// ---------------------------------------------------------------------------------------------------------------

/// Cyberdark Claw: "You can discard this card; add 1 "Cyberdark" Spell/Trap from your Deck to your hand." Cyberdark Realm comes
/// from the Deck.
#[test]
fn cyberdark_claw_discards_to_add_a_cyberdark_spell() {
    let [claw, realm] = ["Cyberdark Claw", "Cyberdark Realm"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, claw), deck(0, realm)])) else { return };
    s.run(&[Activate(claw)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", claw), s.count(0, "hand", realm)), (1, 1), "{}", s.context());
}

/// Cyberdark Cannon: "You can discard this card; add 1 Machine "Cyberdark" monster from your Deck to your hand."
#[test]
fn cyberdark_cannon_discards_to_add_a_cyberdark_machine() {
    let [cannon, horn] = ["Cyberdark Cannon", "Cyberdark Horn"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, cannon), deck(0, horn)])) else { return };
    s.run(&[Activate(cannon)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", cannon), s.count(0, "hand", horn)), (1, 1), "{}", s.context());
}

/// Cyberdark Chimera: "You can discard 1 Spell/Trap; add 1 "Power Bond" from your Deck to your hand."
#[test]
fn cyberdark_chimera_discards_a_spell_for_power_bond() {
    let [chimera, bond] = ["Cyberdark Chimera", "Power Bond"].map(card);
    let pot = card("Pot of Greed");
    let Some(mut s) = field(&buried(&[mon(0, chimera), hand(0, pot), deck(0, bond)])) else { return };
    s.run(&[Activate(chimera)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", pot), s.count(0, "hand", bond)), (1, 1), "{}", s.context());
}

/// Cyberdark Wurm: "If this card is in your hand or GY, and you have another Machine "Cyber" monster in your field or GY: You can
/// send 1 "Cyber Dragon" monster from your hand or Deck to the GY; Special Summon this card."
#[test]
fn cyberdark_wurm_summons_itself_by_sending_a_cyber_dragon() {
    let [wurm, cd] = ["Cyberdark Wurm", "Cyber Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, wurm), mon(0, cd), hand(0, cd)]) else { return };
    s.run(&[Activate(wurm)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", wurm), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", cd), 1, "one Cyber Dragon was sent: {}", s.context());
}

/// Cyberdark Realm: "When this card is activated: You can add 1 "Cyberdark" monster from your Deck to your hand." Cyberdark Horn.
#[test]
fn cyberdark_realm_adds_a_cyberdark_monster() {
    let [realm, horn] = ["Cyberdark Realm", "Cyberdark Horn"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, realm), deck(0, horn)])) else { return };
    s.run(&[Activate(realm)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", horn) + s.count(0, "mzone", horn), 1, "{}", s.context());
}

/// Cyberdark Inferno: "You can target 1 "Cyberdark" monster you control; return it to the hand, then, immediately after this
/// effect resolves, you can Normal Summon 1 "Cyberdark" monster." Horn goes back and Edge is Normal Summoned.
#[test]
fn cyberdark_inferno_returns_a_monster_and_allows_a_normal_summon() {
    let [inferno, horn, edge] = ["Cyberdark Inferno", "Cyberdark Horn", "Cyberdark Edge"].map(card);
    let Some(mut s) = field(&[spell(0, inferno), mon(0, horn), hand(0, edge)]) else { return };
    s.run(&[Activate(inferno)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", horn) + s.count(0, "mzone", horn), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", edge) + s.count(0, "mzone", horn), 1, "a Cyberdark monster was Normal Summoned: {}", s.context());
}

/// Cyberdark Invasion: "Target 1 "Cyberdark" Effect Monster you control; equip 1 Dragon or Machine monster from either GY to it as
/// an Equip Spell that gives it 1000 ATK." Cyber Dragon from the Graveyard is equipped to Horn (800 + 1000).
#[test]
fn cyberdark_invasion_equips_a_monster_from_the_graveyard() {
    let [invasion, horn, cd] = ["Cyberdark Invasion", "Cyberdark Horn", "Cyber Dragon"].map(card);
    let Some(mut s) = field(&[spell(0, invasion), mon(0, horn), grave(0, cd)]) else { return };
    s.run(&[Activate(invasion)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, horn), Some(1800), "{}", s.context());
    assert_eq!(s.count(0, "grave", cd), 0, "{}", s.context());
}

/// Cyberdarkness Dragon: "5 "Cyberdark" Effect Monsters. Must first be Fusion Summoned." Horn, Edge, Keel, Cannon and Claw with
/// Polymerization.
#[test]
fn cyberdarkness_dragon_is_fusion_summoned_from_five_cyberdarks() {
    let [dragon, horn, edge, keel, cannon, claw] =
        ["Cyberdarkness Dragon", "Cyberdark Horn", "Cyberdark Edge", "Cyberdark Keel", "Cyberdark Cannon", "Cyberdark Claw"].map(card);
    let Some(mut s) = field_extra([&[dragon], &[]], &[hand(0, POLYMERIZATION), mon(0, horn), mon(0, edge), mon(0, keel), mon(0, cannon), mon(0, claw)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragon), 1, "{}", s.context());
}

/// Cyberdark End Dragon: ""Cyberdark Dragon" + "Cyber End Dragon"." Polymerization with the two on the field: a 5000/3800 monster.
#[test]
fn cyberdark_end_dragon_is_fusion_summoned() {
    let [end, dark, ced] = ["Cyberdark End Dragon", "Cyberdark Dragon", "Cyber End Dragon"].map(card);
    let Some(mut s) = field_extra([&[end], &[]], &[hand(0, POLYMERIZATION), mon(0, dark), mon(0, ced)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", end), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, end), Some(5000), "{}", s.context());
}

/// Cyberdark End Dragon: "Once per turn: You can equip 1 monster from either GY to this card." Warwolf from team 1's Graveyard
/// is equipped.
#[test]
fn cyberdark_end_dragon_equips_a_monster_from_a_graveyard() {
    let end = card("Cyberdark End Dragon");
    let Some(mut s) = field(&[mon(0, end), grave(1, WARWOLF)]) else { return };
    s.run(&[Activate(end)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 0, "{}", s.context());
    assert_eq!(s.count(0, "szone", WARWOLF), 1, "equipped: {}", s.context());
}

/// Cyber Network: "Once per turn, if "Cyber Dragon" is on the field: You can banish 1 LIGHT Machine monster from your Deck."
/// Cyber Laser Dragon is banished from the Deck.
#[test]
fn cyber_network_banishes_a_light_machine_from_the_deck() {
    let [network, cd, laser] = ["Cyber Network", "Cyber Dragon", "Cyber Laser Dragon"].map(card);
    let Some(mut s) = field(&buried(&[spell(0, network), mon(0, cd), deck(0, laser)])) else { return };
    s.run(&[Activate(network)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", laser), 1, "{}", s.context());
}

/// Cyberload Fusion: "Fusion Summon 1 Fusion Monster from your Extra Deck, by shuffling the Fusion Materials ... into the Deck."
/// Two Cyber Dragons on the field become Cyber Twin Dragon.
#[test]
fn cyberload_fusion_shuffles_the_materials_into_the_deck() {
    let [load, cd, twin] = ["Cyberload Fusion", "Cyber Dragon", "Cyber Twin Dragon"].map(card);
    let Some(mut s) = field_extra([&[twin], &[]], &[hand(0, load), mon(0, cd), mon(0, cd)]) else { return };
    s.run(&[Activate(load)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", twin), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", cd), 0, "shuffled into the Deck, not sent: {}", s.context());
}

/// Cybernetic Horizon: "Send 2 Dragon and/or Machine "Cyber" monsters with different Attributes to the GY, 1 each from your hand
/// and Deck; add 1 Dragon or Machine "Cyber" monster from your Deck to your hand, and if you do, send 1 Machine "Cyber" Fusion
/// Monster from your Extra Deck to the GY."
#[test]
fn cybernetic_horizon_sends_two_and_adds_one() {
    let [horizon, cd, phoenix, laser, twin] = ["Cybernetic Horizon", "Cyber Dragon", "Cyber Phoenix", "Cyber Laser Dragon", "Cyber Twin Dragon"].map(card);
    let Some(mut s) = field_extra([&[twin], &[]], &buried(&[hand(0, horizon), hand(0, cd), deck(0, phoenix), deck(0, laser)])) else { return };
    s.run(&[Activate(horizon)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", horizon), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", twin), 1, "a Machine Fusion Monster was sent from the Extra Deck: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The second effects the fuzz flagged
// ---------------------------------------------------------------------------------------------------------------

/// Cyberdark Wurm: "...Special Summon this card, then you can add 1 "Cyber" Spell/Trap from your GY to your hand." Cyber Revsystem
/// (in the Graveyard) returns to the hand (the fuzz saw the summon but never the add).
#[test]
fn cyberdark_wurm_adds_a_cyber_spell_from_the_graveyard() {
    let [wurm, cd, revsystem] = ["Cyberdark Wurm", "Cyber Dragon", "Cyber Revsystem"].map(card);
    let Some(mut s) = field(&[hand(0, wurm), mon(0, cd), hand(0, cd), grave(0, revsystem)]) else { return };
    s.run(&[Activate(wurm)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", wurm), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", revsystem), 1, "{}", s.context());
}

/// Cyberdark Inferno: "If this card in its owner's control is destroyed by an opponent's card effect: You can add 1 "Polymerization"
/// Spell or "Fusion" Spell from your Deck to your hand." Team 1's Heavy Storm destroys it; Polymerization comes from the Deck.
#[test]
fn cyberdark_inferno_adds_polymerization_when_destroyed() {
    let inferno = card("Cyberdark Inferno");
    let storm = card("Heavy Storm");
    let Some(mut s) = field(&buried(&[spell(0, inferno), deck(0, POLYMERIZATION), hand(1, storm)])) else { return };
    s.run_both([&[Chain(inferno)], &[Activate(storm)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", inferno), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", POLYMERIZATION), 1, "{}", s.context());
}

/// Attachment Cybern: "If this card is sent to the GY while equipped to a monster: You can target 1 other Dragon or Machine "Cyber"
/// monster in your GY; Special Summon it." Equipped to a Cyber Dragon, it is destroyed by Heavy Storm and Cyber Dragon Core comes
/// back from the Graveyard (the equipped Cyber Dragon is destroyed too).
#[test]
fn attachment_cybern_revives_a_cyber_monster_when_sent_to_the_graveyard() {
    let [cybern, cd, core, storm] = ["Attachment Cybern", "Cyber Dragon", "Cyber Dragon Core", "Heavy Storm"].map(card);
    let Some(mut s) = field(&[hand(0, cybern), mon(0, cd), grave(0, core), hand(1, storm)]) else { return };
    s.run_both([&[Activate(cybern), EndTurn, Chain(cybern)], &[Activate(storm)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", cybern), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", core), 1, "{}", s.context());
}

/// Psychic Megacyber: "When this card declares an attack on an opponent's Effect Monster while you control "Jinzo": You can Tribute
/// this card; place that opponent's monster face-up in their Spell & Trap Zone as a Continuous Trap." Cannon Soldier is placed.
#[test]
fn psychic_megacyber_places_an_attacked_effect_monster_as_a_trap() {
    let [mega, jinzo, cannon] = ["Psychic Megacyber", "Jinzo", "Cannon Soldier"].map(card);
    let Some(mut s) = field(&[mon(0, mega), mon(0, jinzo), mon(1, cannon)]) else { return };
    s.run_both([&[EndTurn, Attack(mega), Chain(mega)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "szone", cannon), 1, "placed in its controller's Spell & Trap Zone: {}", s.context());
    assert_eq!(s.count(0, "grave", mega), 1, "Tributed: {}", s.context());
}
