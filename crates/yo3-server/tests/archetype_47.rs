//! Batch 47 (rows 7775-7786 of engine/added/cards.tsv): the DM/GX/5D cards of the three Types the game never had, which the
//! connection DLL teaches the client as its races 25-27 (`tools/mod/new-types.h`): Illusion (Fiend Reflection of the
//! Millennium, Maiden of the Millennium Moon, Nightmare-Eyes Restrict, Chimera the Illusion Beast, Cornfield Coatl, Dark-Eyes
//! Illusionist Faceless Mage, Mirror Swordknight), Creator God (Holactie the Creator of Light) and Wyrm (Metaphys Armed Dragon,
//! Daedalus, Horus and Nephthys).
//! They are printed cards: a plain duel with the anime versions off (`Scenario::start_field`), each effect through the real
//! core with both seats' client models checked after every step (`duelcheck::scenario`), so a monster of a new Type is
//! modelled as the client shows it.
//! Covered: the declare-a-Type dialog's new elements (DNA Surgery declaring Wyrm and Illusion), Metaphys Armed Dragon in
//! battle, Holactie's Summon and win, the Illusion monsters' placing as a Continuous Spell (Fiend Reflection, Maiden), their
//! Summon at an opponent's activation (Fiend Reflection's LP), Cornfield Coatl's search, Mirror Swordknight's Summon from the
//! Deck, Nightmare-Eyes Restrict's Fusion by Types and its equip, Chimera the Illusion Beast's Fusion, Metaphys Daedalus' and
//! Nephthys' returns at the next Standby Phase (banished from the Graveyard by Soul Release).
//! Not coverable: Metaphys Horus (no Tuner of the right Level among the game's and the batch's cards for a scenario Synchro
//! with a Normal Monster: covered by self-play), Metaphys Daedalus' Summon by a Metaphys effect (no such summoner in the game),
//! Dark-Eyes Illusionist Faceless Mage's effects ("Mind Scan" and the Toon World monsters it adds are not in the game, though
//! its battle clause is checked live), Cornfield Coatl's and Mirror Swordknight's negations (they need Chimera on the field
//! during the opponent's targeting effect: self-play).
use yo3_ocg::msg;
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const POLYMERIZATION: u16 = 4837;
/// EDOPro's RACE_ bits of the new Types.
const ILLUSION: u64 = 0x2000000;
const WYRM: u64 = 0x800000;

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn top(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }

fn duel_with(extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], extra[0]), (&[FILLER; 40][..], extra[1])];
    // Cards spawned onto the Deck lie on top and the opening hand and the first draw would take them: seven Feral Imps go
    // on top of them first.
    let mut all: Vec<Spawn> = vec![];
    if spawns.iter().any(|s| s.team == 0 && matches!(s.place, Deck)) {
        all.extend((0..7).map(|_| top(0, FILLER)));
    }
    all.extend_from_slice(spawns);
    Some(Scenario::start_field(&dir, 7, 8000, decks, &all).unwrap())
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel_with([&[], &[]], spawns) }

fn race_of(s: &Scenario, team: usize, cid: u16) -> Option<u64> {
    s.monster(team, cid)?["race"].as_u64()
}

/// The type dialog's (kind 5) mask of elements, as the client gets it.
fn type_dialog(s: &mut Scenario, seat: usize) -> Option<u32> {
    let out = s.windows(seat)?;
    let param = |m: &yo3_proto::Message, k: &str| m.get(k).and_then(|v| v.as_u32());
    out.iter().find(|m| param(m, "id") == Some(0x36) && param(m, "param1") == Some(5)).and_then(|m| param(m, "param3"))
}

/// DNA Surgery: "Declare 1 Monster Type. All face-up monsters on the field become that Type." The type dialog offers the
/// connection DLL's elements 25-27 after the game's 22, and the client's 27 declares Wyrm: both Feral Imps become Wyrm, which
/// the client's model follows (the field label's race, the duel check). Illusion (25) on a second Surgery the same way.
#[test]
fn dna_surgery_declares_the_new_types_in_the_type_dialog() {
    let dna = card("DNA Surgery");
    let asks = |p: &serde_json::Value| p["type"] == msg::ANNOUNCE_RACE && p["player"] == 0;
    for (element, race) in [(27, WYRM), (25, ILLUSION)] {
        let Some(mut s) = field(&[set(0, dna), mon(0, FILLER), mon(1, FILLER)]) else { return };
        s.run_to(&[Activate(dna)], asks).unwrap();
        let mask = type_dialog(&mut s, 0).expect("the type dialog");
        assert_eq!(mask & (1 << 25 | 1 << 26 | 1 << 27), 1 << 25 | 1 << 26 | 1 << 27, "Illusion, Creator God, Wyrm: {mask:#x}");
        assert_eq!(mask & (1 << 23 | 1 << 24), 0, "never the Spells' and Traps' places: {mask:#x}");
        s.answer_in_windows(0, &[], element).unwrap();
        s.run(&[]).unwrap();
        clean(&s);
        assert_eq!((race_of(&s, 0, FILLER), race_of(&s, 1, FILLER)), (Some(race), Some(race)), "{}", s.context());
    }
}

/// Metaphys Armed Dragon: a Level 7 Wyrm Normal Monster, 2800/1000. Tribute Summoned with two Feral Imps, it attacks the
/// opponent's Feral Imp: 1500 damage.
#[test]
fn metaphys_armed_dragon_is_a_wyrm_in_battle() {
    let dragon = card("Metaphys Armed Dragon");
    let Some(mut s) = field(&[hand(0, dragon), mon(0, FILLER), mon(0, FILLER), mon(1, FILLER)]) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run(&[Summon(dragon), Attack(dragon)]).unwrap();
    clean(&s);
    assert_eq!(race_of(&s, 0, dragon), Some(WYRM), "{}", s.context());
    assert_eq!((s.lp(1), s.count(1, "grave", FILLER)), (8000 - 1500, 1), "{}", s.context());
}

/// Holactie the Creator of Light: "Must be Special Summoned (from your hand) by Tributing 3 monsters whose original names are
/// "Slifer the Sky Dragon", "Obelisk the Tormentor", and "The Winged Dragon of Ra". ... The player that Special Summons this
/// card wins the Duel." The three Egyptian Gods on the field make it and the duel ends; without Ra it is not offered.
#[test]
fn holactie_the_creator_of_light_wins_the_duel() {
    let [holactie, slifer, obelisk, ra] =
        ["Holactie the Creator of Light", "Slifer the Sky Dragon", "Obelisk the Tormentor", "The Winged Dragon of Ra"].map(card);
    let Some(mut s) = field(&[hand(0, holactie), mon(0, slifer), mon(0, obelisk), mon(0, ra)]) else { return };
    let r = s.run(&[SpSummon(holactie)]);
    let win = s.messages().iter().find(|m| m["type"] == msg::WIN).unwrap_or_else(|| panic!("a win: {r:?} {}", s.context()));
    assert_eq!(win["player"], 0, "{win}");
    clean(&s);
    let Some(mut s) = field(&[hand(0, holactie), mon(0, slifer), mon(0, obelisk), mon(0, FILLER)]) else { return };
    let err = s.run(&[SpSummon(holactie)]).expect_err("not without Ra");
    assert!(err.contains("never became possible"), "{err}");
}

/// Fiend Reflection of the Millennium: "If this card is in your hand: You can place it in your Spell & Trap Zone as a face-up
/// Continuous Spell. If your opponent activates a card or effect, while this card is a Continuous Spell: You can Special Summon
/// this card, then you can gain LP equal to half the ATK of 1 monster on the field." Placed in turn 1, it answers the
/// opponent's Pot of Greed in turn 2: an Illusion in the Monster Zone, and 650 LP
/// (half a Feral Imp's 1300).
#[test]
fn fiend_reflection_is_placed_then_summoned_at_an_opponents_activation() {
    let [reflection, pot] = ["Fiend Reflection of the Millennium", "Pot of Greed"].map(card);
    let Some(mut s) = field(&[hand(0, reflection), mon(0, FILLER), hand(1, pot)]) else { return };
    s.run(&[Activate(reflection)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", reflection), 1, "a Continuous Spell: {}", s.context());
    s.choose_options(&[0]);
    s.run_both([&[Chain(reflection)], &[Activate(pot)]]).unwrap();
    clean(&s);
    assert_eq!(race_of(&s, 0, reflection), Some(ILLUSION), "{}", s.context());
    assert_eq!(s.lp(0), 8000 + 650, "{}", s.context());
}

/// Maiden of the Millennium Moon: placed from the hand as a face-up Continuous Spell, like Fiend Reflection.
#[test]
fn maiden_of_the_millennium_moon_is_placed_as_a_continuous_spell() {
    let maiden = card("Maiden of the Millennium Moon");
    let Some(mut s) = field(&[hand(0, maiden)]) else { return };
    s.run(&[Activate(maiden)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "szone", maiden), s.count(0, "hand", maiden)), (1, 0), "{}", s.context());
}

/// Cornfield Coatl: "You can discard this card; add 1 monster that mentions "Chimera Fusion" from your Deck to your hand,
/// except "Cornfield Coatl"." Mirror Swordknight comes from the Deck.
#[test]
fn cornfield_coatl_searches_a_chimera_fusion_monster() {
    let [coatl, knight] = ["Cornfield Coatl", "Mirror Swordknight"].map(card);
    let Some(mut s) = field(&[hand(0, coatl), top(0, knight)]) else { return };
    s.run(&[Activate(coatl)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", knight), s.count(0, "grave", coatl)), (1, 1), "{}", s.context());
}

/// Mirror Swordknight: "(Quick Effect): You can Tribute this card; Special Summon 1 monster from your Deck that mentions
/// "Chimera Fusion", except "Mirror Swordknight"." Cornfield Coatl comes from the Deck.
#[test]
fn mirror_swordknight_tributes_itself_for_a_chimera_fusion_monster() {
    let [knight, coatl] = ["Mirror Swordknight", "Cornfield Coatl"].map(card);
    let Some(mut s) = field(&[mon(0, knight), top(0, coatl)]) else { return };
    s.run(&[Activate(knight)]).unwrap();
    clean(&s);
    assert_eq!((race_of(&s, 0, coatl), s.count(0, "grave", knight)), (Some(ILLUSION), 1), "{}", s.context());
}

/// Nightmare-Eyes Restrict: "2 monsters with different Types (Fiend, Illusion, or Spellcaster). If this card is Special
/// Summoned ...: You can equip 1 monster your opponent controls to this card as an Equip Spell. Gains ATK equal to the combined
/// ATK of those equipped monsters." Polymerization with a Feral Imp (Fiend) and Maiden of the Millennium Moon (Illusion); the
/// opponent's Feral Imp is equipped: 0 + 1300. Two Feral Imps (one Type) are no material.
#[test]
fn nightmare_eyes_restrict_fuses_by_types_and_equips_a_monster() {
    let [restrict, maiden] = ["Nightmare-Eyes Restrict", "Maiden of the Millennium Moon"].map(card);
    let spawns = [hand(0, POLYMERIZATION), hand(0, FILLER), hand(0, maiden), mon(1, FILLER)];
    let Some(mut s) = duel_with([&[restrict], &[]], &spawns) else { return };
    s.prefer(&[(0, FILLER), (0, maiden), (1, FILLER)]);
    s.run(&[Activate(POLYMERIZATION), Chain(restrict)]).unwrap();
    clean(&s);
    assert_eq!(race_of(&s, 0, restrict), Some(ILLUSION), "{}", s.context());
    assert_eq!((s.attack_of(0, restrict), s.count(1, "mzone", FILLER)), (Some(1300), 0), "{}", s.context());
    let Some(mut s) = duel_with([&[restrict], &[]], &[hand(0, POLYMERIZATION), hand(0, FILLER), hand(0, FILLER)]) else { return };
    let err = s.run(&[Activate(POLYMERIZATION)]).expect_err("one Type is no material");
    assert!(err.contains("never became possible"), "{err}");
}

/// Chimera the Illusion Beast: ""Chimera the Flying Mythical Beast" + 1+ Illusion monsters. This card's name becomes "Chimera
/// the Flying Mythical Beast" while on the field". Polymerization with Chimera (on the field: a Fusion Monster in the hand goes back to the Extra Deck) and Cornfield
/// Coatl from the hand.
#[test]
fn chimera_the_illusion_beast_fuses_from_chimera_and_an_illusion() {
    let [beast, chimera, coatl] = ["Chimera the Illusion Beast", "Chimera the Flying Mythical Beast", "Cornfield Coatl"].map(card);
    let spawns = [hand(0, POLYMERIZATION), mon(0, chimera), hand(0, coatl)];
    let Some(mut s) = duel_with([&[beast], &[]], &spawns) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!((race_of(&s, 0, beast), s.attack_of(0, beast)), (Some(ILLUSION), Some(3100)), "{}", s.context());
    assert_eq!((s.count(0, "grave", chimera), s.count(0, "grave", coatl)), (1, 1), "the materials: {}", s.context());
}

/// Metaphys Nephthys: "If this card is banished, during the Standby Phase of the next turn: You can shuffle this banished card
/// into the Deck; add 1 "Metaphys" card from your Deck to your hand, except "Metaphys Nephthys"." Soul Release banishes it from
/// the Graveyard in turn 1; at turn 2's Standby Phase it goes back into the Deck and Metaphys Armed Dragon comes to the hand.
#[test]
fn metaphys_nephthys_returns_from_banishment_for_a_metaphys_card() {
    let [nephthys, dragon, release] = ["Metaphys Nephthys", "Metaphys Armed Dragon", "Soul Release"].map(card);
    let Some(mut s) = field(&[grave(0, nephthys), hand(0, release), top(0, dragon)]) else { return };
    s.prefer(&[(0, nephthys)]);
    s.run(&[Activate(release)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", nephthys), 1, "banished: {}", s.context());
    s.prefer(&[(0, dragon)]);
    s.run(&[EndTurn, Chain(nephthys)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", nephthys), s.count(0, "hand", dragon)), (0, 1), "{}", s.context());
}

/// Metaphys Daedalus: "If this card is banished, during the Standby Phase of the next turn: You can shuffle this banished card
/// into the Deck; banish 1 "Metaphys" card from your Deck, except "Metaphys Daedalus"." Banished by Soul Release, it goes back
/// at turn 2's Standby Phase and banishes Metaphys Armed Dragon from the Deck.
#[test]
fn metaphys_daedalus_returns_from_banishment_and_banishes_a_metaphys_card() {
    let [daedalus, dragon, release] = ["Metaphys Daedalus", "Metaphys Armed Dragon", "Soul Release"].map(card);
    let Some(mut s) = field(&[grave(0, daedalus), hand(0, release), top(0, dragon)]) else { return };
    s.prefer(&[(0, daedalus)]);
    s.run(&[Activate(release)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", daedalus), 1, "banished: {}", s.context());
    s.prefer(&[(0, dragon)]);
    s.run(&[EndTurn, Chain(daedalus)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", daedalus), s.count(0, "removed", dragon)), (0, 1), "{}", s.context());
}
