//! Batch 50, group 4 (rows 7794-7894 of engine/added/cards.tsv): printed cards that work with the Meklord, Power Tool, Gem-Knight,
//! Laval, Ice Barrier, Evolution Pill, Six Samurai and Magnet Warrior archetypes without being in them. Printed cards, anime off
//! (`Scenario::start_field`), each effect through the real core with both seats' client models checked after every step.
//! The Six Shinobi was left out of the batch: it needs 6 "Six Samurai" monsters with different Attributes, more than the client's
//! 5 Monster Zones hold. Covered, signature cards: Ultimaya Tzolkin (Set a Spell/Trap: a Power Tool Synchro from the Extra Deck), Crystal Rose (both
//! effects), Brilliant Fusion (the Deck Fusion and the discard that restores its ATK), Terror of Trishula (banishes by the number of
//! Ice Barrier Synchros). Sampled (seeded 30%, `random.Random(50)`): Reboot, Mektimed Blast,
//! Lancea, Animadorned Archosaur, Six Strike - Double Assault, Gathering Light, Conduction Warrior Plasma Magnum.
//! Fuzz-flagged: Life Extreme (the position trigger and the Life Stream Dragon summon, never activated), Crystal Rose's Graveyard
//! revival, Fragment Fusion, Burgeoning Whirlflame (its Graveyard effect returning it to the hand), Terror of Trishula, Lancea (both
//! effects), Animadorned Archosaur, Six Strike - Sextuple Barrage (the destruction and the Set-card trigger), Ultimaya Tzolkin.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const DARK_HOLE: u16 = 4342;
const LAVAL_CANNON: u16 = 9374; // the client names it otherwise: a Level 4 FIRE Warrior, 1600/900
const LAVAL_BLASTER: u16 = 9587; // Laval Blaster: a Level 4 FIRE Warrior, 1200/800
const POLYMERIZATION: u16 = 4837; // 4867 is another card of that name

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn up(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }
fn banished(team: u32, cid: u16) -> Spawn { Spawn { team, place: Banished, cid } }

/// `cards` with six Feral Imps on top of team 0's Deck first: the opening hand (5) and turn 1's draw (1) take those.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

/// A duel with team 0's Extra Deck of `extra` and `spawns` in place; both Main Decks are Feral Imps.
fn field_x(extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let decks = [(&[FILLER; 40][..], extra), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_field(&engine_dir()?, 7, 8000, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    Some(s)
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { field_x(&[], spawns) }

/// Reboot: "Shuffle 1 "Meklord" monster from your hand into the Deck, then target 1 "Meklord" card in your GY; add that target to
/// your hand." Meklord Astro Mekanikle goes from the hand into the Deck and Meklord Army of Granel returns from the Graveyard.
#[test]
fn reboot_shuffles_a_meklord_into_the_deck_and_adds_one_from_the_graveyard() {
    let [reboot, mekanikle, granel] = ["Reboot", "Meklord Astro Mekanikle", "Meklord Army of Granel"].map(card);
    let Some(mut s) = field(&[hand(0, reboot), hand(0, mekanikle), grave(0, granel)]) else { return };
    s.prefer(&[(0, mekanikle), (0, granel)]);
    s.run(&[Activate(reboot)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", granel), s.count(0, "grave", granel)), (1, 0), "{}", s.context());
    assert_eq!((s.count(0, "deck_cards", mekanikle), s.count(0, "hand", mekanikle)), (1, 0), "{}", s.context());
    assert_eq!(s.count(0, "grave", reboot), 1, "{}", s.context());
}

/// Mektimed Blast (a Trap, Set): "Target 1 "Meklord" monster you control and 1 card your opponent controls; destroy them." Meklord Army of Granel
/// and team 1's Feral Imp are destroyed.
#[test]
fn mektimed_blast_destroys_a_meklord_and_an_opponents_card() {
    let [blast, granel] = ["Mektimed Blast", "Meklord Army of Granel"].map(card);
    let Some(mut s) = field(&[set(0, blast), mon(0, granel), mon(1, FILLER)]) else { return };
    s.prefer(&[(0, granel), (1, FILLER)]);
    s.run(&[Activate(blast)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", granel), s.count(1, "grave", FILLER)), (1, 1), "{}", s.context());
    assert_eq!((s.count(0, "mzone", granel), s.count(1, "mzone", FILLER)), (0, 0), "{}", s.context());
}

/// Ultimaya Tzolkin: "Must be Special Summoned (from your Extra Deck) by sending 2 Level 5 or higher monsters you control with the
/// same Level to the GY (1 Tuner and 1 non-Tuner). Once per turn, when a Spell/Trap(s) is Set on your field: You can Special Summon 1
/// "Power Tool" Synchro Monster or 1 Level 7 or 8 Dragon Synchro Monster from your Extra Deck." Ally Mind (Level 5 Tuner) and Leo
/// Wizard (Level 5) make Tzolkin; Setting Dark Hole then Summons Power Tool Dragon from the Extra Deck.
#[test]
fn ultimaya_tzolkin_summons_a_power_tool_synchro_when_a_spell_is_set() {
    let [tzolkin, ally, leo, tool] = ["Ultimaya Tzolkin", "Ally Mind", "Leo Wizard", "Power Tool Dragon"].map(card);
    let Some(mut s) = field_x(&[tzolkin, tool], &[mon(0, ally), mon(0, leo), hand(0, DARK_HOLE)]) else { return };
    s.run(&[SpSummon(tzolkin), SetSpell(DARK_HOLE), Chain(tzolkin)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", tzolkin), s.count(0, "grave", ally), s.count(0, "grave", leo)), (1, 1, 1), "{}", s.context());
    assert_eq!(s.count(0, "mzone", tool), 1, "Power Tool Dragon from the Extra Deck: {}", s.context());
    assert_eq!(s.count(0, "extra", tool), 0, "{}", s.context());
}

/// Life Extreme: "Equip only to an EARTH Synchro Monster. ... Once per turn, if a monster's battle position is changed (except
/// during the Damage Step): You can target 1 card on the field; destroy it." Power Tool Dragon (EARTH) carries it and changes
/// position; the trigger destroys team 1's Feral Imp.
#[test]
fn life_extreme_destroys_a_card_when_a_battle_position_changes() {
    let [life, tool] = ["Life Extreme", "Power Tool Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, life), mon(0, tool), mon(1, FILLER)]) else { return };
    s.prefer(&[(1, FILLER)]);
    s.run(&[Activate(life), Reposition(tool), Chain(life)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", FILLER), 1, "the Imp was destroyed: {}", s.context());
    assert_eq!((s.count(0, "szone", life), s.count(0, "mzone", tool)), (1, 1), "{}", s.context());
}

/// Life Extreme: "If this card is sent from the Spell & Trap Zone to the GY: You can Tribute 1 "Power Tool" Synchro Monster; Special
/// Summon 1 "Life Stream Dragon" from your Extra Deck. (This is treated as a Synchro Summon.)" The position trigger destroys Life
/// Extreme itself; Power Tool Dragon is Tributed and Life Stream Dragon comes from the Extra Deck.
#[test]
fn life_extreme_leaving_the_field_summons_life_stream_dragon() {
    let [life, tool, stream] = ["Life Extreme", "Power Tool Dragon", "Life Stream Dragon"].map(card);
    let Some(mut s) = field_x(&[stream], &[hand(0, life), mon(0, tool)]) else { return };
    s.prefer(&[(0, life), (0, tool)]);
    s.run(&[Activate(life), Reposition(tool), Chain(life), Chain(life)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", life), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", tool), s.count(0, "mzone", tool)), (1, 0), "Tributed: {}", s.context());
    assert_eq!(s.count(0, "mzone", stream), 1, "{}", s.context());
}

/// Crystal Rose: "Once per turn: You can send 1 "Gem-Knight" or "Melodious" monster from your hand or Deck to the Graveyard, and if
/// you do, this card's name becomes the sent monster's name, until the End Phase." Gem-Knight Garnet is sent from the hand.
#[test]
fn crystal_rose_sends_a_gem_knight_from_the_hand() {
    let [rose, garnet] = ["Crystal Rose", "Gem-Knight Garnet"].map(card);
    let Some(mut s) = field(&[mon(0, rose), hand(0, garnet)]) else { return };
    s.run(&[Activate(rose)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", garnet), s.count(0, "hand", garnet)), (1, 0), "{}", s.context());
    assert_eq!(s.count(0, "mzone", rose), 1, "{}", s.context());
}

/// Crystal Rose: "If this card is in your Graveyard: You can banish 1 Fusion Monster from your Graveyard; Special Summon this card in
/// Defense Position." Gem-Knight Zirconia is banished and Crystal Rose returns in Defense Position (4).
#[test]
fn crystal_rose_revives_itself_from_the_graveyard_for_a_fusion_monster() {
    let [rose, zirconia] = ["Crystal Rose", "Gem-Knight Zirconia"].map(card);
    let Some(mut s) = field(&[grave(0, rose), grave(0, zirconia)]) else { return };
    s.run(&[Activate(rose)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", rose), s.count(0, "grave", rose)), (1, 0), "{}", s.context());
    assert_eq!((s.count(0, "removed", zirconia), s.count(0, "grave", zirconia)), (1, 0), "{}", s.context());
    assert_eq!(s.position_of(0, rose), Some(4), "Defense Position: {}", s.context());
}

/// Brilliant Fusion: "When this card is activated: Fusion Summon 1 "Gem-Knight" Fusion Monster from your Extra Deck, using monsters
/// from your Deck as Fusion Material, but change its ATK/DEF to 0. ... Once per turn: You can discard 1 Spell; the monster Special
/// Summoned by this card's effect gains ATK/DEF equal to its original ATK/DEF, until the end of your opponent's turn." Gem-Knight
/// Garnet and Giant Soldier of Stone in the Deck make Zirconia with 0 ATK; discarding Dark Hole gives it 2900.
#[test]
fn brilliant_fusion_summons_from_the_deck_and_a_discard_restores_the_attack() {
    let [fusion, zirconia, garnet, soldier] = ["Brilliant Fusion", "Gem-Knight Zirconia", "Gem-Knight Garnet", "Giant Soldier of Stone"].map(card);
    let spawns = buried(&[hand(0, fusion), hand(0, DARK_HOLE), deck(0, garnet), deck(0, soldier)]);
    let Some(mut s) = field_x(&[zirconia], &spawns) else { return };
    s.prefer(&[(0, garnet), (0, soldier), (0, DARK_HOLE)]);
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", zirconia), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", garnet), s.count(0, "grave", soldier)), (1, 1), "the Deck's materials: {}", s.context());
    assert_eq!(s.attack_of(0, zirconia), Some(0), "{}", s.context());
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", DARK_HOLE), 1, "the discarded Spell: {}", s.context());
    assert_eq!(s.attack_of(0, zirconia), Some(2900), "{}", s.context());
}

/// Fragment Fusion (a Trap, Set): "Banish from your Graveyard the Fusion Material Monsters that are listed on a "Gem-Knight" Fusion Monster Card,
/// then Special Summon that Fusion Monster from your Extra Deck. (This Special Summon is treated as a Fusion Summon.) Destroy it
/// during the End Phase." Garnet and Giant Soldier of Stone are banished from the Graveyard for Zirconia; it is destroyed at the end.
#[test]
fn fragment_fusion_summons_from_the_graveyard_and_destroys_it_in_the_end_phase() {
    let [fusion, zirconia, garnet, soldier] = ["Fragment Fusion", "Gem-Knight Zirconia", "Gem-Knight Garnet", "Giant Soldier of Stone"].map(card);
    let Some(mut s) = field_x(&[zirconia], &[set(0, fusion), grave(0, garnet), grave(0, soldier)]) else { return };
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", zirconia), 1, "{}", s.context());
    assert_eq!((s.count(0, "removed", garnet), s.count(0, "removed", soldier)), (1, 1), "banished materials: {}", s.context());
    assert_eq!(s.attack_of(0, zirconia), Some(2900), "{}", s.context());
    s.run(&[EndTurn]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", zirconia), s.count(0, "grave", zirconia)), (0, 1), "destroyed in the End Phase: {}", s.context());
}

/// Burgeoning Whirlflame: "When a Trap Card is activated: Send 1 "Laval" monster from your hand to the Graveyard; negate the
/// activation and destroy it." Team 1's Call of the Haunted is negated and destroyed, Laval Cannon is sent and the Imp stays in the GY.
#[test]
fn burgeoning_whirlflame_negates_a_trap_for_a_laval_in_the_hand() {
    let [whirlflame, call] = ["Burgeoning Whirlflame", "Call of the Haunted"].map(card);
    let cannon = LAVAL_CANNON;
    let Some(mut s) = field(&[set(0, whirlflame), hand(0, cannon), set(1, call), grave(1, FILLER)]) else { return };
    s.run_both([&[Chain(whirlflame)], &[Activate(call)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", whirlflame), s.count(0, "grave", cannon)), (1, 1), "{}", s.context());
    assert_eq!(s.count(1, "grave", call), 1, "negated and destroyed: {}", s.context());
    assert_eq!((s.count(1, "mzone", FILLER), s.count(1, "grave", FILLER)), (0, 1), "nothing was revived: {}", s.context());
}

/// Burgeoning Whirlflame: "If this card is in the Graveyard: You can banish 2 FIRE monsters from your Graveyard; add this card to
/// your hand." Laval Blaster and Laval Cannon are banished and the Whirlflame returns to the hand.
#[test]
fn burgeoning_whirlflame_returns_to_the_hand_for_two_fire_monsters() {
    let whirlflame = card("Burgeoning Whirlflame");
    let (blaster, cannon) = (LAVAL_BLASTER, LAVAL_CANNON);
    let Some(mut s) = field(&[grave(0, whirlflame), grave(0, blaster), grave(0, cannon)]) else { return };
    s.run(&[Activate(whirlflame)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", whirlflame), s.count(0, "grave", whirlflame)), (1, 0), "{}", s.context());
    assert_eq!((s.count(0, "removed", blaster), s.count(0, "removed", cannon)), (1, 1), "{}", s.context());
}

/// Terror of Trishula: "Apply these effects, in sequence, depending on the number of "Ice Barrier" Synchro Monsters you control with
/// different names: 1+: Banish 1 card your opponent controls. 2+: Banish 1 card from your opponent's GY. 3+: Banish 1 random card
/// from your opponent's hand." Brionac, Gungnir and Trishula banish team 1's monster, its Graveyard card and a card from its hand.
#[test]
fn terror_of_trishula_banishes_from_the_field_the_graveyard_and_the_hand() {
    let [terror, brionac, gungnir, trishula] = ["Terror of Trishula", "Brionac, Dragon of the Ice Barrier", "Gungnir, Dragon of the Ice Barrier",
        "Trishula, Dragon of the Ice barrier"].map(card);
    let spawns = [set(0, terror), mon(0, brionac), mon(0, gungnir), mon(0, trishula), mon(1, FILLER), grave(1, FILLER)];
    let Some(mut s) = field(&spawns) else { return };
    let hand_before = s.count(1, "hand", FILLER);
    s.run(&[Activate(terror)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "mzone", FILLER), s.count(1, "grave", FILLER)), (0, 0), "{}", s.context());
    assert_eq!(s.count(1, "removed", FILLER), 3, "field, Graveyard and hand: {}", s.context());
    assert_eq!(s.count(1, "hand", FILLER), hand_before - 1, "{}", s.context());

    // With one Ice Barrier Synchro only the field card goes.
    let Some(mut s) = field(&[set(0, terror), mon(0, brionac), mon(1, FILLER), grave(1, FILLER)]) else { return };
    s.run(&[Activate(terror)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "removed", FILLER), s.count(1, "grave", FILLER)), (1, 1), "{}", s.context());
}

/// Lancea, Ancestral Dragon of the Ice Mountain: "Once per Chain, if your opponent Special Summons a monster(s) (except during the
/// Damage Step): You can Special Summon 1 "Ice Barrier" monster from your hand, Deck, Extra Deck, or GY, then you can change 1
/// Attack Position monster your opponent controls to Defense Position." Team 1's Monster Reborn revives its Imp; Blizzed comes from
/// the hand and the Imp is turned to Defense Position (4).
#[test]
fn lancea_summons_an_ice_barrier_when_the_opponent_special_summons() {
    let [lancea, blizzed, reborn] = ["Lancea, Ancestral Dragon of the Ice Mountain", "Blizzed, Defender of the Ice Barrier", "Monster Reborn"].map(card);
    let Some(mut s) = field(&[mon(0, lancea), hand(0, blizzed), hand(1, reborn), grave(1, FILLER)]) else { return };
    s.run_both([&[Chain(lancea)], &[Activate(reborn)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", blizzed), s.count(0, "hand", blizzed)), (1, 0), "{}", s.context());
    assert_eq!(s.count(1, "mzone", FILLER), 1, "{}", s.context());
    assert_eq!(s.position_of(1, FILLER), Some(4), "changed to Defense Position: {}", s.context());
}

/// Lancea: "If this face-up Synchro Summoned card in its owner's control leaves the field because of an opponent's card: You can
/// Special Summon 1 "Ice Barrier" Synchro Monster from your Extra Deck. (This is treated as a Synchro Summon.)" Georgius (WATER
/// Level 6 Tuner) and a Feral Imp Synchro Summon Lancea (Level 10); team 1's Dark Hole destroys it and Brionac comes out.
#[test]
fn lancea_leaving_the_field_summons_an_ice_barrier_synchro() {
    let [lancea, brionac, georgius] = ["Lancea, Ancestral Dragon of the Ice Mountain", "Brionac, Dragon of the Ice Barrier",
        "Georgius, Swordman of the Ice Barrier"].map(card);
    let Some(mut s) = field_x(&[lancea, brionac], &[mon(0, georgius), mon(0, FILLER), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[SpSummon(lancea), Chain(lancea)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", lancea), s.count(0, "mzone", lancea)), (1, 0), "{}", s.context());
    assert_eq!(s.count(0, "mzone", brionac), 1, "{}", s.context());
}

/// Animadorned Archosaur: "If this card is Normal or Special Summoned: You can destroy 1 Dinosaur monster in your hand or face-up
/// field, except "Animadorned Archosaur", then add 1 Reptile, Sea Serpent, or Winged Beast monster with the same original Level as
/// that destroyed monster, OR 1 "Evolution Pill" Spell, from your Deck to your hand." Babycerasaurus (Level 2) is destroyed and
/// Harpie Girl (Level 2 Winged Beast) is added; Flying Kamakiri #2 (Level 4) is not.
#[test]
fn animadorned_archosaur_destroys_a_dinosaur_and_adds_a_monster_of_its_level() {
    let [archosaur, baby, harpie, kamakiri] = ["Animadorned Archosaur", "Babycerasaurus", "Harpie Girl", "Flying Kamakiri #2"].map(card);
    let spawns = buried(&[hand(0, archosaur), hand(0, baby), deck(0, harpie), deck(0, kamakiri)]);
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, baby), (0, harpie), (0, kamakiri)]);
    s.run(&[Summon(archosaur), Chain(archosaur)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", baby), s.count(0, "hand", baby)), (1, 0), "{}", s.context());
    assert_eq!((s.count(0, "hand", harpie), s.count(0, "hand", kamakiri)), (1, 0), "{}", s.context());
}

/// Animadorned Archosaur: the same effect adds 1 "Evolution Pill" Spell instead. The Dinosaur on the field (Babycerasaurus) is
/// destroyed and Ultra Evolution Pill comes from the Deck.
#[test]
fn animadorned_archosaur_adds_an_evolution_pill_spell() {
    let [archosaur, baby, pill] = ["Animadorned Archosaur", "Babycerasaurus", "Ultra Evolution Pill"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, archosaur), mon(0, baby), deck(0, pill)])) else { return };
    s.prefer(&[(0, baby), (0, pill)]);
    s.run(&[Summon(archosaur), Chain(archosaur)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", baby), s.count(0, "mzone", baby)), (1, 0), "{}", s.context());
    assert_eq!((s.count(0, "hand", pill), s.count(0, "deck_cards", pill)), (1, 0), "{}", s.context());
}

/// Six Strike - Double Assault: "Apply 1 of these effects, or if you control 2 or more "Six Samurai" monsters, you can apply both
/// effects in sequence. Special Summon 1 "Six Samurai" monster with 2000 or less ATK from your hand or GY. Change 1 monster your
/// opponent controls with 2000 or less ATK to face-down Defense Position." With Yariza and Kamon both effects are chosen: Yaichi
/// comes from the Graveyard and team 1's Feral Imp is turned face-down (position 8).
#[test]
fn six_strike_double_assault_applies_both_effects() {
    let [strike, yariza, kamon, yaichi] = ["Six Strike - Double Assault", "The Six Samurai - Yariza", "The Six Samurai - Kamon",
        "The Six Samurai - Yaichi"].map(card);
    let Some(mut s) = field(&[hand(0, strike), mon(0, yariza), mon(0, kamon), grave(0, yaichi), mon(1, FILLER)]) else { return };
    s.choose_options(&[2]);
    s.prefer(&[(0, yaichi), (1, FILLER)]);
    s.run(&[Activate(strike)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", yaichi), s.count(0, "grave", yaichi)), (1, 0), "{}", s.context());
    assert_eq!(s.position_of(1, FILLER), Some(8), "face-down Defense Position: {}", s.context());
}

/// Six Strike - Double Assault: "During your Main Phase: You can banish this card from your GY, then target 1 "Six Samurai" monster
/// in your GY; add it to your hand." Yaichi returns to the hand and the Spell is banished.
#[test]
fn six_strike_double_assault_banishes_itself_to_add_a_six_samurai() {
    let [strike, yaichi] = ["Six Strike - Double Assault", "The Six Samurai - Yaichi"].map(card);
    let Some(mut s) = field(&[grave(0, strike), grave(0, yaichi)]) else { return };
    s.run(&[Activate(strike)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", strike), s.count(0, "hand", yaichi), s.count(0, "grave", yaichi)), (1, 1, 0), "{}", s.context());
}

/// The three Legendary Lord Six Samurai Synchro Monsters: Shi En, Kizan and Enishi.
fn lords() -> [u16; 3] {
    ["Legendary Lord Six Samurai - Shi En", "Legendary Lord Six Samurai - Kizan", "Legendary Lord Six Samurai - Enishi"].map(card)
}

/// Six Strike - Sextuple Barrage: "If you control 3 or more "Six Samurai" Synchro Monsters with different names ...: Destroy all
/// cards your opponent controls." Three Legendary Lord Synchros are in play; team 1's Imp and its Set Trap are destroyed. With only
/// two the Spell can't be activated.
#[test]
fn six_strike_sextuple_barrage_destroys_all_the_opponents_cards() {
    let barrage = card("Six Strike - Sextuple Barrage");
    let [a, b, c] = lords();
    let Some(mut s) = field(&[set(0, barrage), mon(0, a), mon(0, b), mon(0, c), mon(1, FILLER), set(1, DARK_HOLE)]) else { return };
    s.run(&[Activate(barrage)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", FILLER), s.count(1, "grave", DARK_HOLE)), (1, 1), "{}", s.context());
    assert_eq!((s.count(1, "mzone", FILLER), s.count(1, "szone", DARK_HOLE)), (0, 0), "{}", s.context());
    assert_eq!(s.count(0, "mzone", a) + s.count(0, "mzone", b) + s.count(0, "mzone", c), 3, "{}", s.context());

    let Some(mut s) = field(&[set(0, barrage), mon(0, a), mon(0, b), mon(1, FILLER)]) else { return };
    assert!(s.run(&[Activate(barrage)]).is_err(), "two Synchros are not enough: {}", s.context());
    assert_eq!(s.count(1, "mzone", FILLER), 1, "{}", s.context());
}

/// Six Strike - Sextuple Barrage: "If this Set card in its owner's control is destroyed or banished by an opponent's activated effect:
/// You can Special Summon 1 "Six Samurai" monster or 1 "Shien" Effect Monster from your Deck/Extra Deck." Team 1's Mystical Space
/// Typhoon destroys the Set Barrage and Yariza is Summoned from the Deck.
#[test]
fn six_strike_sextuple_barrage_summons_a_six_samurai_when_destroyed_while_set() {
    let [barrage, yariza] = ["Six Strike - Sextuple Barrage", "The Six Samurai - Yariza"].map(card);
    let typhoon = card("Mystical Space Typhoon");
    let Some(mut s) = field(&buried(&[set(0, barrage), deck(0, yariza), hand(1, typhoon)])) else { return };
    s.prefer(&[(0, barrage), (0, yariza)]);
    s.run_both([&[Chain(barrage)], &[Activate(typhoon)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", barrage), 1, "destroyed: {}", s.context());
    assert_eq!((s.count(0, "mzone", yariza), s.count(0, "deck_cards", yariza)), (1, 0), "{}", s.context());
}

/// Gathering Light: "You can banish 1 monster you control, and 1 Synchro Monster in your GY that is a "Power Tool" monster or Level
/// 7 or 8 Dragon monster, then target 1 card your opponent controls; destroy it." A Feral Imp and Power Tool Dragon are banished and
/// team 1's Imp is destroyed.
#[test]
fn gathering_light_banishes_two_monsters_to_destroy_a_card() {
    let [light, tool] = ["Gathering Light", "Power Tool Dragon"].map(card);
    let Some(mut s) = field(&[up(0, light), mon(0, FILLER), grave(0, tool), mon(1, FILLER)]) else { return };
    s.prefer(&[(1, FILLER)]);
    s.run(&[Activate(light)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", FILLER), s.count(0, "removed", tool)), (1, 1), "the cost: {}", s.context());
    assert_eq!((s.count(1, "grave", FILLER), s.count(1, "mzone", FILLER)), (1, 0), "{}", s.context());
}

/// Gathering Light: "Level 7 or higher Synchro Monsters you control gain 400 ATK for each of your banished Level 7 or higher Synchro
/// Monsters." Power Tool Dragon (2300) with one Power Tool Dragon banished attacks as 2700, and as 3100 with two.
#[test]
fn gathering_light_adds_400_attack_per_banished_synchro() {
    let [light, tool] = ["Gathering Light", "Power Tool Dragon"].map(card);
    let Some(s) = field(&[up(0, light), mon(0, tool), banished(0, tool)]) else { return };
    assert_eq!(s.attack_of(0, tool), Some(2700), "{}", s.context());
    let Some(s) = field(&[up(0, light), mon(0, tool), banished(0, tool), banished(0, tool)]) else { return };
    assert_eq!(s.attack_of(0, tool), Some(3100), "{}", s.context());
    let Some(s) = field(&[mon(0, tool), banished(0, tool)]) else { return };
    assert_eq!(s.attack_of(0, tool), Some(2300), "without the Spell: {}", s.context());
}

/// Conduction Warrior Plasma Magnum: "2 EARTH Rock monsters. ... If this card is Fusion Summoned: You can add 1 "Magnet" Normal,
/// Quick-Play, or Field Spell from your Deck to your hand." Alpha and Beta the Magnet Warriors are fused with Polymerization and
/// Magnet Induction is searched.
#[test]
fn conduction_warrior_plasma_magnum_searches_a_magnet_spell_when_fusion_summoned() {
    let [magnum, alpha, beta, induction] = ["Conduction Warrior Plasma Magnum", "Alpha The Magnet Warrior", "Beta The Magnet Warrior",
        "Magnet Induction"].map(card);
    let spawns = buried(&[hand(0, POLYMERIZATION), mon(0, alpha), mon(0, beta), deck(0, induction)]);
    let Some(mut s) = field_x(&[magnum], &spawns) else { return };
    s.prefer(&[(0, alpha), (0, beta), (0, induction)]);
    s.run(&[Activate(POLYMERIZATION), Chain(magnum)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", magnum), 1, "{}", s.context());
    assert_eq!((s.count(0, "hand", induction), s.count(0, "deck_cards", induction)), (1, 0), "{}", s.context());
}

/// Conduction Warrior Plasma Magnum: "You can send 1 Level 8 "Magna Warrior" monster from your Deck to the GY; immediately after this
/// effect resolves, Normal Summon 1 Level 4 or lower "Magnet Warrior" monster." Valkyrion goes from the Deck to the Graveyard and
/// Gamma the Magnet Warrior is Normal Summoned from the hand.
#[test]
fn conduction_warrior_plasma_magnum_sends_a_magna_warrior_and_normal_summons_a_magnet_warrior() {
    let [magnum, valkyrion, gamma] = ["Conduction Warrior Plasma Magnum", "Valkyrion the Magna Warrior", "Gamma The Magnet Warrior"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, magnum), hand(0, gamma), deck(0, valkyrion)])) else { return };
    s.prefer(&[(0, valkyrion), (0, gamma)]);
    s.run(&[Activate(magnum)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", valkyrion), s.count(0, "deck_cards", valkyrion)), (1, 0), "{}", s.context());
    assert_eq!((s.count(0, "mzone", gamma), s.count(0, "hand", gamma)), (1, 0), "{}", s.context());
}
