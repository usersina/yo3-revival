//! ∞ is one value (`crates/yo3-engine/src/guards.lua`): any LP, ATK or DEF of 9,999,999 or more is exactly 19,999,998,
//! which a finite cost, damage, gain or ATK change leaves as it is, and an amount that is itself ∞ moves as is. The cards
//! of the game that set, pay, give or take LP, and those that change an ∞ ATK, through the real core (anime cards on),
//! with both seats' client views checked against the engine after every step.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};
use yo3_server::ocg::msg;

const INFINITE: i64 = 19_999_998;
const KURIBOH: u16 = 4064;
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf, 2000 ATK
const GEH: u16 = 12671; // the anime Divine Serpent Geh: a printed ∞ ATK
const WOK: u16 = 5978; // Mystik Wok: Tribute a monster, gain LP equal to its ATK
const RA: u16 = 5000; // the manga Ra: revived from the Graveyard, pay all but 1 LP and gain it as ATK
const REBORN: u16 = 4842;
const DE_FUSION: u16 = 5118; // on that Ra: its ATK back as LP
const PREMATURE_BURIAL: u16 = 4966; // pay 800
const DIAN_KETO: u16 = 4348; // gain 1000
const SOLEMN: u16 = 4861; // pay half your LP
const YU_JO: u16 = 5754; // both players' LP become half of their total
const REVERSAL_QUIZ: u16 = 5541; // swap LP
const SELF_DESTRUCT: u16 = 5916; // both LP become 0
const LIFE_EQUALIZER: u16 = 6708; // both LP become 3000
const WALL: u16 = 5990; // Wall of Revealing Light: pay a multiple of 1000
const HOPE: u16 = 9354; // Hope for Escape: draw 1 per 2000 LP behind
const RIRYOKU: u16 = 5009; // the anime one: halve the opponent's LP, a monster gains that much
const RASCA: u16 = 8461; // the anime Earthbound Immortal Wiraqocha Rasca: the opponent's LP become 1
const YAMI: u16 = 4341;
const GRANEL: u16 = 9265; // the anime Meklord Emperor Granel ∞: its original ATK is its controller's LP
const SHADOW_SPELL: u16 = 4675; // -700 ATK
const AXE_OF_DESPAIR: u16 = 4310; // +1000 ATK
const MEGAMORPH: u16 = 4663; // with more LP than the opponent: half the original ATK
// Added cards (engine/added) that pay, set or compare LP:
const CYBERNETIC_FUSION_SUPPORT: u16 = 10982; // pay half your LP
const DARK_ELEMENT: u16 = 5049; // pay half your LP: a Gate Guardian from the hand
const GATE_GUARDIAN: u16 = 4380;
const SOUL_CHARGE: u16 = 11159; // lose 1000 LP per monster revived
const MULTIPLE_DESTRUCTION: u16 = 5481; // lose 300 LP per card returned
const MICHION: u16 = 13815; // Michion, the Timelord: after battling, halve the opponent's LP
const HAILON: u16 = 13816; // Hailon, the Timelord: after battling, with less LP, inflict the difference
const LIFE_STREAM: u16 = 9509; // Life Stream Dragon: when Synchro Summoned, your LP can become 4000
const POWER_TOOL: u16 = 8137;
const TURBO_SYNCHRON: u16 = 7870; // a Level 1 Tuner
const JURASSIC_IMPACT: u16 = 13156; // with less LP: destroy every monster, 1000 damage each to both players
const SABERSAURUS: u16 = 6796;
const MIRAGE_RULER: u16 = 5864; // the anime Trap: LP back to the Battle Phase's start, then pay 1000
const THUNDER_KID: u16 = 4217; // 700 ATK
const SANGAN: u16 = 4054; // an Effect Monster
const RECKLESS_GREED: u16 = 5448; // a Normal Trap: draw 2
const OOKAZI: u16 = 4352; // 800 damage

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }

/// Team 0 at ∞ LP (Mystik Wok on the anime Geh: 8000 and ∞ is ∞), with `spawns` in place; team 1 at 8000.
fn infinite(spawns: &[Spawn]) -> Option<Scenario> {
    infinite_extra(&[], spawns)
}

/// [`infinite`] with team 0's Extra Deck.
fn infinite_extra(extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let mut field = vec![hand(0, WOK), mon(0, GEH)];
    field.extend_from_slice(spawns);
    let decks = [(&[KURIBOH; 40][..], extra), (&[KURIBOH; 40][..], &[][..])];
    let mut s = Scenario::start_anime_field(&dir, 7, 8000, decks, &field).expect("the duel starts");
    s.prefer(&[(0, GEH)]);
    s.run(&[Activate(WOK)]).unwrap();
    assert_eq!(s.lp(0), INFINITE, "Mystik Wok on ∞ ATK: {}", s.context());
    s.prefer(&[]);
    Some(s)
}

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:?}", s.problems);
}

#[test]
fn finite_costs_and_gains_leave_infinite_lp_as_it_is() {
    let Some(mut s) = infinite(&[hand(0, DIAN_KETO), hand(0, PREMATURE_BURIAL), Spawn { team: 0, place: Grave, cid: WARWOLF }]) else { return };
    s.run(&[Activate(DIAN_KETO), Activate(PREMATURE_BURIAL)]).unwrap();
    assert_eq!(s.lp(0), INFINITE, "{}", s.context());
    assert_eq!(s.count(0, "mzone", WARWOLF), 1, "Premature Burial still revived Warwolf: {}", s.context());
    clean(&s);
}

#[test]
fn half_of_infinite_lp_is_infinite() {
    // Solemn Judgment's cost is half the LP: from ∞, ∞ is left; the summon is still negated.
    let Some(mut s) = infinite(&[set(0, SOLEMN), hand(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(SOLEMN)], &[Summon(WARWOLF)]]).unwrap();
    assert_eq!(s.lp(0), INFINITE, "{}", s.context());
    assert_eq!((s.count(1, "mzone", WARWOLF), s.count(1, "grave", WARWOLF)), (0, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn riryoku_on_infinite_lp_gives_a_true_infinity() {
    // The anime Riryoku halves the opponent's LP and gives a monster that much: half of ∞ is ∞, so the LP stay ∞ and
    // Warwolf's ATK is ∞, not a finite 5 million shown as ∞.
    let Some(mut s) = infinite(&[set(1, RIRYOKU), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[Activate(RIRYOKU)]]).unwrap();
    assert_eq!((s.lp(0), s.attack_of(1, WARWOLF)), (INFINITE, Some(INFINITE)), "{}", s.context());
    clean(&s);
}

#[test]
fn yu_jo_friendship_gives_both_players_infinity() {
    let Some(mut s) = infinite(&[hand(0, YU_JO)]) else { return };
    s.run(&[Activate(YU_JO)]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (INFINITE, INFINITE), "{}", s.context());
    clean(&s);
}

#[test]
fn ra_takes_infinite_lp_but_1_and_de_fusion_gives_it_back() {
    let Some(mut s) = infinite(&[Spawn { team: 0, place: Grave, cid: RA }, hand(0, REBORN), hand(0, DE_FUSION)]) else { return };
    s.prefer(&[(0, RA)]);
    s.run(&[Activate(REBORN)]).unwrap();
    assert_eq!((s.lp(0), s.attack_of(0, RA)), (1, Some(INFINITE)), "Ra pays all but 1: {}", s.context());
    s.run(&[Activate(DE_FUSION)]).unwrap();
    assert_eq!(s.lp(0), INFINITE, "De-Fusion: {}", s.context());
    clean(&s);
}

#[test]
fn an_atk_that_is_infinite_lp_is_infinite() {
    let Some(mut s) = infinite(&[mon(0, GRANEL)]) else { return };
    s.run(&[EndTurn]).unwrap();
    assert_eq!(s.attack_of(0, GRANEL), Some(INFINITE), "{}", s.context());
    clean(&s);
}

#[test]
fn finite_atk_changes_leave_an_infinite_atk_as_it_is() {
    // Granel's ATK is ∞ (its controller's ∞ LP): Axe of Despair's +1000, Megamorph's half of the original ATK and Shadow
    // Spell's -700 all leave it ∞.
    let Some(mut s) = infinite(&[mon(0, GRANEL), hand(0, AXE_OF_DESPAIR), hand(0, MEGAMORPH), set(1, SHADOW_SPELL)]) else { return };
    s.prefer(&[(0, GRANEL)]);
    s.run(&[Activate(AXE_OF_DESPAIR)]).unwrap();
    assert_eq!(s.attack_of(0, GRANEL), Some(INFINITE), "Axe of Despair: {}", s.context());
    s.run(&[Activate(MEGAMORPH)]).unwrap();
    assert_eq!(s.attack_of(0, GRANEL), Some(INFINITE), "Megamorph: {}", s.context());
    s.run_both([&[EndTurn], &[Activate(SHADOW_SPELL)]]).unwrap();
    assert_eq!(s.attack_of(0, GRANEL), Some(INFINITE), "Shadow Spell: {}", s.context());
    clean(&s);
}

#[test]
fn infinity_against_infinity_is_a_tie() {
    // Granel (∞, its controller's LP) attacks the Warwolf Riryoku made ∞: equal ATK, both destroyed, no damage.
    let Some(mut s) = infinite(&[mon(0, GRANEL), set(1, RIRYOKU), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Attack(GRANEL)], &[Activate(RIRYOKU)]]).unwrap();
    assert_eq!((s.count(0, "grave", GRANEL), s.count(1, "grave", WARWOLF)), (1, 1), "{}", s.context());
    assert_eq!((s.lp(0), s.lp(1)), (INFINITE, 8000), "{}", s.context());
    clean(&s);
}

#[test]
fn lp_that_becomes_a_number_is_that_number() {
    let Some(mut s) = infinite(&[set(0, LIFE_EQUALIZER)]) else { return };
    s.run(&[Activate(LIFE_EQUALIZER)]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (3000, 3000), "Life Equalizer: {}", s.context());
    clean(&s);
    let Some(mut s) = infinite(&[hand(0, REVERSAL_QUIZ)]) else { return };
    s.run(&[Activate(REVERSAL_QUIZ)]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (8000, INFINITE), "Reversal Quiz swaps: {}", s.context());
    clean(&s);
    let Some(mut s) = infinite(&[set(1, SELF_DESTRUCT)]) else { return };
    let r = s.run_both([&[EndTurn], &[Activate(SELF_DESTRUCT)]]);
    assert!(r.is_err_and(|e| e.contains("the duel is over")), "{}", s.context());
    assert_eq!((s.lp(0), s.lp(1)), (0, 0), "Self-Destruct Button: {}", s.context());
    clean(&s);
}

#[test]
fn rasca_takes_infinite_lp_to_1() {
    // Summoned on its owner's turn with a Field Spell up (without one, an Earthbound Immortal is destroyed in the End Phase).
    let Some(mut s) = infinite(&[hand(1, YAMI), hand(1, RASCA), mon(1, WARWOLF), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[Activate(YAMI), Summon(RASCA), Activate(RASCA)]]).unwrap();
    assert_eq!(s.lp(0), 1, "{}", s.context());
    clean(&s);
}

#[test]
fn hope_for_escape_against_infinity_draws_the_deck_out() {
    // 1 card per 2000 LP behind ∞: more than the Deck holds, so its player loses at once.
    let Some(mut s) = infinite(&[set(1, HOPE)]) else { return };
    let r = s.run_both([&[EndTurn], &[Activate(HOPE)]]);
    assert!(r.is_err_and(|e| e.contains("the duel is over")), "{}", s.context());
    assert_eq!(s.lp(0), INFINITE, "{}", s.context());
    clean(&s);
}

#[test]
fn a_long_number_declaration_keeps_255_choices_and_the_largest() {
    // Wall of Revealing Light at ∞ LP lists every multiple of 1000 up to the LP: 19,999 choices, which the core sends
    // with a one-byte count. 255 reach the player: the first 200 and 55 more up to the largest. The finite amount paid
    // leaves ∞ LP as it is.
    let Some(mut s) = infinite(&[set(0, WALL)]) else { return };
    s.run_to(&[Activate(WALL)], |p| p["type"] == 143).unwrap();
    let options: Vec<i64> = s.prompt()["options"].as_array().unwrap().iter().filter_map(|o| o.as_i64()).collect();
    assert_eq!((options.len(), options.first(), options.get(199), options.last()), (255, Some(&1000), Some(&200_000), Some(&19_999_000)));
    assert!(options.windows(2).all(|w| w[0] < w[1]), "in order: {options:?}");
    s.run(&[]).unwrap();
    assert_eq!(s.lp(0), INFINITE, "{}", s.context());
    clean(&s);
}

/// Both players at ∞ from the start, anime versions off: the added printed cards as printed (with anime cards on,
/// several play their anime versions, tested below where they differ).
fn both_infinite(extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[KURIBOH; 40][..], extra), (&[KURIBOH; 40][..], &[][..])];
    let s = Scenario::start_field(&dir, 7, 20_000_000, decks, spawns).expect("the duel starts");
    assert_eq!((s.lp(0), s.lp(1)), (INFINITE, INFINITE), "{}", s.context());
    Some(s)
}

#[test]
fn half_of_infinite_lp_as_a_cost_leaves_it() {
    // Cybernetic Fusion Support and Dark Element pay half the LP: half of ∞ is ∞.
    let Some(mut s) = both_infinite(&[], &[hand(0, CYBERNETIC_FUSION_SUPPORT)]) else { return };
    s.run(&[Activate(CYBERNETIC_FUSION_SUPPORT)]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "grave", CYBERNETIC_FUSION_SUPPORT)), (INFINITE, 1), "{}", s.context());
    clean(&s);
    let Some(mut s) = both_infinite(&[], &[hand(0, DARK_ELEMENT), hand(0, GATE_GUARDIAN), Spawn { team: 0, place: Grave, cid: GATE_GUARDIAN }]) else { return };
    s.prefer(&[(0, GATE_GUARDIAN)]);
    s.run(&[Activate(DARK_ELEMENT)]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "mzone", GATE_GUARDIAN)), (INFINITE, 1), "Gate Guardian summoned: {}", s.context());
    clean(&s);
}

#[test]
fn lp_lost_per_card_leaves_infinite_lp() {
    // Soul Charge: 1000 per monster revived; Multiple Destruction: 300 per card returned. Both finite: ∞ stays.
    let Some(mut s) = both_infinite(&[], &[hand(0, SOUL_CHARGE), Spawn { team: 0, place: Grave, cid: WARWOLF }]) else { return };
    s.run(&[Activate(SOUL_CHARGE)]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "mzone", WARWOLF)), (INFINITE, 1), "{}", s.context());
    clean(&s);
    let Some(mut s) = both_infinite(&[], &[set(0, MULTIPLE_DESTRUCTION)]) else { return };
    s.run_both([&[EndTurn, Activate(MULTIPLE_DESTRUCTION)], &[EndTurn]]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "grave", MULTIPLE_DESTRUCTION)), (INFINITE, 1), "{}", s.context());
    clean(&s);
}

/// Speedroid Wheel: "If you do not Special Summon, you lose LP equal to the result x 500", by Duel.SetLP(LP - result x 500):
/// no Speedroid in the hand or Deck, so a finite loss, and ∞ stays.
#[test]
fn speedroid_wheel_losing_its_roll_leaves_infinite_lp() {
    let wheel = card("Speedroid Wheel");
    let Some(mut s) = infinite(&[hand(0, wheel), hand(0, KURIBOH)]) else { return };
    s.run(&[Activate(wheel)]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "grave", wheel)), (INFINITE, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn michion_halves_infinite_lp_to_infinity() {
    // The printed Michion halves the opponent's LP: half of ∞ is ∞.
    let Some(mut s) = both_infinite(&[], &[hand(1, MICHION), mon(0, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[Summon(MICHION), Attack(MICHION), EndTurn]]).unwrap();
    assert_eq!((s.lp(0), s.count(1, "mzone", MICHION)), (INFINITE, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn the_anime_timelords_against_infinite_lp_inflict_infinity() {
    // The anime Michion inflicts damage equal to half the opponent's LP, the anime Hailon the difference between the LP
    // (8000 against ∞): each amount is itself ∞, which takes every LP.
    for timelord in [MICHION, HAILON] {
        // Summoned with two Tributes (the anime ones have no procedure of their own; a spawned one shuffles itself back
        // into the Deck at its controller's first Standby Phase).
        let Some(mut s) = infinite(&[hand(1, timelord), mon(1, WARWOLF), mon(1, WARWOLF)]) else { return };
        let r = s.run_both([&[EndTurn], &[Summon(timelord), Attack(timelord), EndTurn]]);
        assert!(r.is_err_and(|e| e.contains("the duel is over")), "{timelord}: {}", s.context());
        assert_eq!(s.lp(0), 0, "{timelord}: {}", s.context());
        clean(&s);
    }
}

#[test]
fn hailon_against_infinite_lp_inflicts_infinity() {
    // The printed Hailon: with less LP than the opponent, the difference as damage. Both at ∞: no difference, nothing.
    let Some(mut s) = both_infinite(&[], &[hand(1, HAILON), mon(0, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[Summon(HAILON), Attack(HAILON), EndTurn]]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (INFINITE, INFINITE), "{}", s.context());
    clean(&s);
}

#[test]
fn life_stream_dragon_makes_infinite_lp_4000() {
    // "You can make your LP become 4000": LP that becomes a number is that number, from ∞ too.
    let Some(mut s) = both_infinite(&[LIFE_STREAM, POWER_TOOL], &[mon(0, POWER_TOOL), mon(0, TURBO_SYNCHRON)]) else { return };
    s.run(&[SpSummon(LIFE_STREAM), Chain(LIFE_STREAM)]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "mzone", LIFE_STREAM)), (4000, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn jurassic_impact_against_infinite_lp_leaves_it() {
    // Team 1 (8000, less than ∞) destroys every monster and each player takes 1000 per monster it had: finite, so ∞
    // stays (anime cards on: the anime version).
    let Some(mut s) = infinite(&[set(1, JURASSIC_IMPACT), mon(1, SABERSAURUS), mon(1, SABERSAURUS)]) else { return };
    assert_eq!(s.count(1, "szone", JURASSIC_IMPACT), 1, "{}", s.context());
    s.run_both([&[EndTurn], &[Activate(JURASSIC_IMPACT)]]).unwrap();
    assert_eq!((s.lp(0), s.lp(1), s.count(1, "grave", SABERSAURUS)), (INFINITE, 6000, 2), "{}", s.context());
    clean(&s);
}

#[test]
fn mirage_ruler_at_infinite_lp_leaves_it_infinite() {
    // Mirage Ruler (the anime Trap): Warwolf destroys Thunder Kid, my only monster, and the Ruler is Tributed from the
    // field: the Kid returns and the LP become what they were when the Battle Phase began, then 1000 are paid. Both are
    // ∞ here (the finite 1300 of battle damage and the 1000 paid leave ∞ as it is): ∞ stays, in the engine and in the client.
    let Some(mut s) = infinite(&[set(0, MIRAGE_RULER), mon(0, THUNDER_KID), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, THUNDER_KID)]);
    s.run_both([&[ChainOnAttack(MIRAGE_RULER), Chain(MIRAGE_RULER)], &[Attack(WARWOLF)]]).unwrap();
    assert_eq!(s.count(0, "grave", MIRAGE_RULER), 1, "the Ruler was Tributed: {}", s.context());
    assert_eq!(s.count(0, "mzone", THUNDER_KID), 1, "Thunder Kid is back: {}", s.context());
    assert_eq!(s.lp(0), INFINITE, "{}", s.context());
    clean(&s);
}

#[test]
fn deepest_impact_halves_infinite_lp_to_infinity_and_the_other_side_to_4000() {
    // The anime Trap-like Spell: "Destroy all monsters on the field, also, halve both players' LP." Half of ∞ is ∞, the
    // opponent's 8000 is 4000, and every monster on the field is destroyed.
    let impact = card("Deepest Impact");
    let Some(mut s) = infinite(&[hand(0, impact), mon(1, WARWOLF), mon(0, THUNDER_KID)]) else { return };
    s.run(&[Activate(impact)]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (INFINITE, 4000), "Deepest Impact: {}", s.context());
    assert_eq!((s.count(1, "grave", WARWOLF), s.count(0, "grave", THUNDER_KID)), (1, 1), "monsters destroyed: {}", s.context());
    assert_eq!(s.count(1, "mzone", WARWOLF) + s.count(0, "mzone", THUNDER_KID) + s.count(0, "mzone", GEH), 0, "{}", s.context());
    clean(&s);
}

#[test]
fn soul_shield_pays_half_of_infinite_lp_and_still_saves_the_monster() {
    // The anime Soul Shield: "If a monster you control would be destroyed by battle: Pay half your LP; it is not destroyed,
    // and end the Battle Phase." Warwolf (2000) attacks Thunder Kid in Defense Position (600 DEF), my only monster (Mystik
    // Wok took the Geh). Half of ∞ is ∞, so the LP stay ∞ and the Kid lives, and the Battle Phase ends (team 1's second Warwolf
    // cannot attack either). The same Soul Shield at 8000 LP costs 4000.
    let shield = card("Soul Shield");
    let kid = Spawn { team: 0, place: MonsterDefense, cid: THUNDER_KID };
    let Some(mut s) = infinite(&[set(0, shield), kid, mon(1, WARWOLF), mon(1, WARWOLF)]) else { return };
    s.run_both([&[ChainOnAttack(shield)], &[Attack(WARWOLF)]]).unwrap();
    assert_eq!(s.count(0, "grave", shield), 1, "Soul Shield was activated: {}", s.context());
    assert_eq!(s.count(0, "mzone", THUNDER_KID), 1, "Thunder Kid was not destroyed: {}", s.context());
    assert_eq!(s.lp(0), INFINITE, "half of ∞ is paid and ∞ is left: {}", s.context());
    assert_eq!((s.prompt()["type"].as_u64(), s.prompt()["player"].as_u64()), (Some(msg::SELECT_IDLECMD), Some(1)), "{}", s.context());
    assert_eq!(s.prompt()["to_bp"], false, "the Battle Phase is over: {}", s.context());
    clean(&s);
    // At 8000 LP: 4000 are paid.
    let dir = engine_dir().unwrap();
    let decks = [(&[KURIBOH; 40][..], &[][..]), (&[KURIBOH; 40][..], &[][..])];
    let field = [set(0, shield), kid, mon(1, WARWOLF)];
    let mut s = Scenario::start_anime_field(&dir, 7, 8000, decks, &field).expect("the duel starts");
    s.run_both([&[ChainOnAttack(shield)], &[Attack(WARWOLF)]]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "mzone", THUNDER_KID)), (4000, 1), "{}", s.context());
    clean(&s);
}

// ∞ attacks and the opponent's answers (a player's report, 2026-12-06: "my opponent had some effect, but it couldn't
// activate"). Anime cards on, both players at 8000 unless said.
const OBELISK: u16 = 4998; // the anime one: Soul Energy Max, Tribute two monsters in the Battle Phase for ∞ ATK

fn answers(spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[KURIBOH; 40][..], &[][..]), (&[KURIBOH; 40][..], &[][..])];
    Some(Scenario::start_anime_field(&dir, 7, 8000, decks, spawns).expect("the duel starts"))
}

#[test]
fn magic_cylinder_turns_an_infinite_attack_back() {
    // Geh's printed ∞ ATK attacks directly; Magic Cylinder negates it and inflicts the ∞ ATK to Geh's controller.
    let cylinder = card("Magic Cylinder");
    let Some(mut s) = answers(&[mon(1, GEH), set(0, cylinder)]) else { return };
    s.run_both([&[ChainOnAttack(cylinder)], &[Attack(GEH)]]).unwrap();
    // The anime Geh: its controller does not lose at 0 LP while it is on the field.
    assert_eq!((s.lp(0), s.lp(1), s.count(0, "grave", cylinder)), (8000, 0, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn an_infinite_attack_can_be_answered_at_its_declaration() {
    // Waboku: no battle damage from Geh's ∞ attack. Mirror Force: chained at the declaration, it destroys Geh.
    let waboku = card("Waboku");
    let Some(mut s) = answers(&[mon(1, GEH), set(0, waboku)]) else { return };
    s.run_both([&[ChainOnAttack(waboku)], &[Attack(GEH), EndTurn]]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "grave", waboku)), (8000, 1), "{}", s.context());
    clean(&s);
    let mirror = card("Mirror Force");
    let Some(mut s) = answers(&[mon(1, GEH), set(0, mirror)]) else { return };
    s.run_both([&[ChainOnAttack(mirror)], &[Attack(GEH), EndTurn]]).unwrap();
    assert_eq!((s.count(0, "grave", mirror), s.count(1, "grave", GEH), s.lp(0)), (1, 1, 8000), "{}", s.context());
    clean(&s);
}

#[test]
fn magic_cylinder_on_an_atk_of_infinite_lp_takes_that_lp() {
    // Granel's ATK is its controller's ∞ LP; Magic Cylinder inflicts that ∞ to the same ∞ LP: it falls to 0.
    let cylinder = card("Magic Cylinder");
    let Some(mut s) = infinite(&[mon(0, GRANEL), set(1, cylinder)]) else { return };
    let r = s.run_both([&[EndTurn, Attack(GRANEL)], &[ChainOnAttack(cylinder)]]);
    assert!(r.is_err_and(|e| e.contains("the duel is over")), "{}", s.context());
    assert_eq!((s.lp(0), s.lp(1)), (0, 8000), "{}", s.context());
    clean(&s);
}

#[test]
fn soul_energy_max_has_no_attack_to_answer_but_its_activation_can_be() {
    // Soul Energy Max calculates damage inside its own resolution: there is no attack declaration, so Magic Cylinder
    // never gets a chance, but Waboku chained to the activation itself takes the ∞ damage away.
    let cylinder = card("Magic Cylinder");
    let field = [mon(1, OBELISK), mon(1, WARWOLF), mon(1, WARWOLF), set(0, cylinder)];
    let Some(mut s) = answers(&field) else { return };
    s.prefer(&[(1, WARWOLF)]);
    let r = s.run_both([&[ChainOnAttack(cylinder)], &[BattleActivate(OBELISK, "Soul Energy Max")]]);
    assert!(matches!(&r, Err(e) if e.contains("the duel is over")), "{r:?} {}", s.context());
    assert_eq!((s.lp(0), s.count(0, "szone", cylinder)), (0, 1), "Magic Cylinder never activated: {}", s.context());
    clean(&s);
    let waboku = card("Waboku");
    let field = [mon(1, OBELISK), mon(1, WARWOLF), mon(1, WARWOLF), set(0, waboku)];
    let Some(mut s) = answers(&field) else { return };
    s.prefer(&[(1, WARWOLF)]);
    s.run_both([&[ChainTo(waboku, OBELISK)], &[BattleActivate(OBELISK, "Soul Energy Max"), EndTurn]]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "grave", waboku), s.count(1, "grave", WARWOLF)), (8000, 1, 2), "{}", s.context());
    clean(&s);
}


/// The DM/GX/5D's archetypes' newer cards that read an LP difference, halve LP, pay LP down to a number or deal damage equal
/// to an ATK (rows 6394-7766).
#[test]
fn generation_next_against_infinite_lp_brings_a_monster() {
    // Team 1 (8000) is behind ∞: the difference is ∞, so a Kuriboh (300 ATK) qualifies; ∞ stays ∞.
    let next = card("Generation Next");
    let Some(mut s) = infinite(&[hand(1, next)]) else { return };
    let before = s.count(1, "hand", KURIBOH) + s.count(1, "mzone", KURIBOH);
    s.run_both([&[EndTurn], &[Activate(next)]]).unwrap();
    // its turn's draw adds one Kuriboh to the hand besides the one Generation Next brings
    assert_eq!(s.count(1, "hand", KURIBOH) + s.count(1, "mzone", KURIBOH), before + 2, "{}", s.context());
    assert_eq!((s.lp(0), s.lp(1)), (INFINITE, 8000), "{}", s.context());
    clean(&s);
}

#[test]
fn riryoku_guardian_halves_infinite_lp_to_infinity_and_gives_it() {
    // Team 1 (8000, behind) halves team 0's ∞ (∞ stays) and its Gate Guardian gains ATK equal to those LP: ∞.
    let guardian = card("Riryoku Guardian");
    let Some(mut s) = infinite(&[hand(1, guardian), mon(1, GATE_GUARDIAN)]) else { return };
    s.run_both([&[EndTurn], &[Activate(guardian)]]).unwrap();
    assert_eq!((s.lp(0), s.attack_of(1, GATE_GUARDIAN)), (INFINITE, Some(INFINITE)), "{}", s.context());
    clean(&s);
}

#[test]
fn gandora_x_destroying_an_infinite_atk_inflicts_infinity() {
    // Gandora-X destroys team 1's anime Divine Serpent Geh (a printed ∞ ATK): the damage, the highest original ATK, is ∞
    // and takes every LP.
    let gandora = card("Gandora-X the Dragon of Demolition");
    let Some(mut s) = infinite(&[hand(0, gandora), mon(0, WARWOLF), mon(0, WARWOLF), mon(1, GEH)]) else { return };
    let r = s.run(&[Summon(gandora), Activate(gandora)]);
    assert!(r.is_err_and(|e| e.contains("the duel is over")), "{}", s.context());
    assert_eq!(s.lp(1), 0, "{}", s.context());
    clean(&s);
}

// Sun God Unification (pay LP down to 100, Ra gains the amount: ∞ from ∞) is left out: it needs a Ra that was Special
// Summoned, and a Ra placed in the Graveyard by a scenario was never properly Summoned, so nothing can revive it.

#[test]
fn obliterate_blaze_pays_half_of_infinite_lp_and_the_equips_are_finite() {
    // Obliterate!!! Blaze gives Exodia, the Legendary Defender "pay half your LP": half of ∞ is ∞, so the LP stay ∞ and the
    // effect still destroys team 1's Set card and equips five Forbidden Ones (+2000 ATK each: a finite 10000, as the finite
    // change it is).
    let [blaze, defender] = ["Obliterate!!! Blaze", "Exodia, the Legendary Defender"].map(card);
    let (head, left_arm, right_arm, left_leg, right_leg) = (4027, 4026, 4025, 4024, 4023); // the Forbidden One's five cards
    let deck = |cid| Spawn { team: 0, place: Deck, cid };
    let mut field: Vec<Spawn> = vec![deck(KURIBOH); 6]; // the opening hand and the first draw, not the equips
    field.extend([deck(left_leg), deck(right_leg), hand(0, blaze), hand(0, head), hand(0, left_arm), hand(0, right_arm), mon(0, defender), set(1, SHADOW_SPELL)]);
    let Some(mut s) = infinite(&field) else { return };
    s.run(&[Activate(blaze), Activate(defender)]).unwrap();
    assert_eq!(s.lp(0), INFINITE, "half of ∞ is ∞: {}", s.context());
    assert_eq!(s.count(1, "grave", SHADOW_SPELL), 1, "the Spell & Trap Zones were cleared: {}", s.context());
    for forbidden in [head, left_arm, right_arm, left_leg, right_leg] {
        assert_eq!(s.count(0, "szone", forbidden), 1, "{forbidden} equipped: {}", s.context());
    }
    assert_eq!(s.attack_of(0, defender), Some(10000), "five equips of 2000: {}", s.context());
    clean(&s);
}

/// Contract with Don Thousand, with anime cards on its anime version: "Activate this card by paying 2000 of your opponent's
/// LP; each player draws 1 card": from ∞, the opponent pays 2000 and both draw. The printed one (both players lose 1000)
/// is below, at ∞ on both sides.
#[test]
fn contract_with_don_thousand_at_infinite_lp_leaves_it() {
    let contract = card("Contract with Don Thousand");
    let Some(mut s) = infinite(&[hand(0, contract)]) else { return };
    let hands = (s.count(0, "hand", KURIBOH), s.count(1, "hand", KURIBOH));
    s.run(&[Activate(contract)]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (INFINITE, 6000), "{}", s.context());
    assert_eq!((s.count(0, "hand", KURIBOH), s.count(1, "hand", KURIBOH)), (hands.0 + 1, hands.1 + 1), "{}", s.context());
    clean(&s);
}

/// The printed Contract with Don Thousand sets each LP to LP - 1000 (Duel.SetLP): at ∞ on both sides, ∞ stays.
#[test]
fn printed_contract_with_don_thousand_at_infinite_lp_leaves_it() {
    let contract = card("Contract with Don Thousand");
    let Some(mut s) = both_infinite(&[], &[hand(0, contract)]) else { return };
    s.run(&[Activate(contract)]).unwrap();
    assert_eq!((s.lp(0), s.lp(1), s.count(0, "grave", contract)), (INFINITE, INFINITE, 0), "{}", s.context()); // a Continuous Spell: it stays
    clean(&s);
}

/// Draw of Fate: "If your LP are lower than your opponent's and your opponent controls a monster with the highest ATK":
/// against ∞ LP and team 0's Warwolf, team 1 can use it (three Deck cards of different names) and ∞ stays.
#[test]
fn draw_of_fate_against_infinite_lp_resolves() {
    let fate = card("Draw of Fate");
    let deck = |cid| Spawn { team: 1, place: Deck, cid };
    // under six Kuriboh, so the opening hand and the turn's draw leave them in the Deck
    let mut field = vec![hand(1, fate), mon(0, WARWOLF)];
    field.extend([deck(KURIBOH); 6].into_iter().chain([deck(WARWOLF), deck(THUNDER_KID), deck(SHADOW_SPELL)]));
    let Some(mut s) = infinite(&field) else { return };
    s.run_both([&[EndTurn], &[Activate(fate)]]).unwrap();
    assert_eq!((s.lp(0), s.count(1, "grave", fate)), (INFINITE, 1), "{}", s.context());
    clean(&s);
}

/// Soul Strike: "If your LP is 4000 or less": at ∞ it is never offered, so no ATK is worked out from ∞.
#[test]
fn soul_strike_is_not_offered_at_infinite_lp() {
    let strike = card("Soul Strike");
    let Some(mut s) = infinite(&[set(0, strike), mon(0, WARWOLF), mon(1, WARWOLF)]) else { return };
    let err = s.run_both([&[EndTurn, ChainOnAttack(strike)], &[Attack(WARWOLF)]]).expect_err("∞ LP is above 4000");
    assert!(err.contains("never"), "{err}");
}

#[test]
fn blazing_mirror_force_on_an_infinite_attacker_takes_no_damage() {
    // Blazing Mirror Force: "take damage equal to half the combined original ATK of those destroyed monsters, then
    // inflict damage to your opponent equal to the damage you took". The anime Geh's original ATK is 0 in the card data
    // (its ∞ comes from its own effect): Geh is destroyed and neither player takes damage.
    let blazing = card("Blazing Mirror Force");
    let Some(mut s) = answers(&[mon(1, GEH), set(0, blazing)]) else { return };
    s.run_both([&[ChainOnAttack(blazing)], &[Attack(GEH), EndTurn]]).unwrap();
    assert_eq!((s.lp(0), s.lp(1), s.count(1, "grave", GEH)), (8000, 8000, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn blazing_mirror_force_at_infinite_lp_takes_no_damage_to_pass_on() {
    // Team 0 at ∞ destroys Warwolf: its 1000 damage leaves ∞ LP as it is (no change, no damage taken: the guards'
    // finite damage at ∞), so there is no damage to inflict on team 1.
    let blazing = card("Blazing Mirror Force");
    let Some(mut s) = infinite(&[set(0, blazing), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, ChainOnAttack(blazing)], &[Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!((s.lp(0), s.lp(1), s.count(1, "grave", WARWOLF)), (INFINITE, 8000, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn red_reboot_from_the_hand_at_infinite_lp_pays_half_and_keeps_infinity() {
    // Red Reboot: "You can activate this card from your hand by paying half your LP". Half of ∞ is ∞ paid from ∞, which
    // the guards leave as ∞ (Solemn Judgment's half too). Team 1's Jar of Greed is negated and Set again.
    let [reboot, jar] = ["Red Reboot", "Jar of Greed"].map(card);
    let Some(mut s) = infinite(&[hand(0, reboot), set(1, jar)]) else { return };
    s.prefer(&[(0, KURIBOH)]); // the End Phase's hand-size discard keeps Red Reboot
    s.run_both([&[EndTurn, ChainTo(reboot, jar)], &[Activate(jar)]]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "grave", reboot), s.count(1, "szone", jar)), (INFINITE, 1, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn transaction_rollback_at_infinite_lp_pays_half_and_keeps_infinity() {
    // Transaction Rollback: "Pay half your LP, then target 1 Normal Trap in your opponent's GY; this effect becomes that
    // card's activation effect." From ∞, half is ∞ and ∞ is left; Jar of Greed's effect draws a card.
    let [rollback, jar] = ["Transaction Rollback", "Jar of Greed"].map(card);
    let Some(mut s) = infinite(&[set(0, rollback), Spawn { team: 1, place: Grave, cid: jar }]) else { return };
    s.run(&[EndTurn]).unwrap();
    s.run_both([&[], &[EndTurn]]).unwrap();
    let before = s.count(0, "hand", KURIBOH);
    s.run(&[Activate(rollback)]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "hand", KURIBOH)), (INFINITE, before + 1), "{}", s.context());
    clean(&s);
}


#[test]
fn super_koi_koi_at_infinite_lp_loses_a_finite_amount_and_keeps_infinity() {
    // The anime Super Koi Koi (anime cards on): "Draw 3 cards ... Cards other than "Flower Cardian" monsters: Send them to
    // the Graveyard, and if you do, take 1000 damage for each card." Three Kuribohs: 3000 finite damage leaves ∞.
    let koi = card("Super Koi Koi");
    let Some(mut s) = infinite(&[hand(0, koi)]) else { return };
    let before = s.count(0, "grave", KURIBOH);
    s.run(&[Activate(koi)]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "grave", KURIBOH)), (INFINITE, before + 3), "{}", s.context());
    clean(&s);
}

#[test]
fn printed_super_koi_koi_at_infinite_lp_keeps_infinity() {
    // The printed Super Koi Koi: "Excavate the top 3 cards of your Deck ... Banish the remaining cards, face-down, and if
    // you do, lose 1000 LP for each." Its script sets the LP to ∞ - 3000, which is still ∞. It needs a Flower Cardian in
    // the Deck: Pine under eight Kuribohs (five drawn at the start, three revealed).
    let [koi, pine] = ["Super Koi Koi", "Flower Cardian Pine"].map(card);
    let deck = |cid| Spawn { team: 0, place: Deck, cid };
    let mut field = vec![hand(0, koi)];
    field.extend([deck(KURIBOH); 8]);
    field.push(deck(pine));
    let Some(mut s) = both_infinite(&[], &field) else { return };
    s.run(&[Activate(koi)]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "grave", koi)), (INFINITE, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn super_all_in_at_infinite_lp_halves_to_infinity() {
    // Super All In!: Lightshower back to the Extra Deck, four Flower Cardians from the Graveyard, then a draw that is no
    // Flower Cardian (a Kuriboh): "destroy as many monsters you control as possible, and if you destroyed at least 1,
    // halve your LP". Half of ∞ is ∞.
    let [all_in, lightshower, pine, cherry, willow, paulownia] = ["Super All In!", "Flower Cardian Lightshower",
        "Flower Cardian Pine", "Flower Cardian Cherry Blossom", "Flower Cardian Willow", "Flower Cardian Paulownia"].map(card);
    let grave = |cid| Spawn { team: 0, place: Grave, cid };
    let Some(mut s) = infinite(&[hand(0, all_in), mon(0, lightshower), grave(pine), grave(cherry), grave(willow), grave(paulownia)]) else { return };
    s.run(&[Activate(all_in)]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "grave", pine), s.count(0, "grave", paulownia)), (INFINITE, 1, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn giant_hunter_at_infinite_lp_halves_nothing() {
    // The anime Giant Hunter: "If your LP are lower than your opponent's, the ATK of the equipped monster's attack target is
    // halved until the end of the Battle Phase." ∞ is not lower than 8000: Thunder Kid (700), equipped, attacks Warwolf,
    // which keeps its 2000 and destroys it.
    let hunter = card("Giant Hunter");
    let Some(mut s) = infinite(&[hand(0, hunter), mon(0, THUNDER_KID), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, THUNDER_KID)]);
    s.run(&[Activate(hunter), Attack(THUNDER_KID)]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "grave", THUNDER_KID), s.count(1, "mzone", WARWOLF)), (INFINITE, 1, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn courageous_heart_at_infinite_lp_pays_nothing() {
    // The anime Courageous Heart: "Pay half your LP, then target 1 Effect Monster your opponent controls; this turn, negate
    // that monster's effects." Half of ∞ is ∞.
    let heart = card("Courageous Heart");
    let Some(mut s) = infinite(&[set(0, heart), mon(1, SANGAN)]) else { return };
    s.run(&[EndTurn, Activate(heart)]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "grave", heart)), (INFINITE, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn trap_reborn_at_infinite_lp_pays_nothing() {
    // The anime Trap Reborn: "Pay half your LP, then target 1 Normal Trap Card in your opponent's Graveyard; banish that
    // target, and if you do, follow the target's card text as if you had used it yourself." Reckless Greed's, at ∞.
    let reborn = card("Trap Reborn");
    let spawns = [set(0, reborn), Spawn { team: 1, place: Grave, cid: RECKLESS_GREED }];
    let Some(mut s) = infinite(&spawns) else { return };
    s.run(&[EndTurn, Activate(reborn)]).unwrap();
    assert_eq!((s.lp(0), s.count(1, "removed", RECKLESS_GREED)), (INFINITE, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn desperate_guard_at_infinite_lp_pays_nothing() {
    // The anime Desperate Guard: "When a player would take damage from a card effect, if you control no monsters: Pay half
    // your LP; that damage becomes 0." Team 1's Ookazi on ∞: half of it paid is still ∞. (Hide and Shark, which also pays
    // half, asks for 2000 or less LP: never at ∞.)
    let guard = card("Desperate Guard");
    let Some(mut s) = infinite(&[set(0, guard), hand(1, OOKAZI)]) else { return };
    s.run_both([&[Chain(guard)], &[Activate(OOKAZI)]]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "grave", guard)), (INFINITE, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn mirror_shade_at_infinite_lp_pays_nothing() {
    // The anime Mirror Shade: "Pay half your LP; you take no battle damage this turn." Half of ∞ is ∞.
    let shade = card("Mirror Shade");
    let Some(mut s) = infinite(&[set(0, shade)]) else { return };
    s.run(&[EndTurn, Activate(shade)]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "grave", shade)), (INFINITE, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn evil_1_at_infinite_lp_leaves_infinite() {
    // The anime Evil 1: "... monsters cannot be destroyed by this battle, also the battle damage taken becomes equal to the
    // Life Points of the player who would take that damage -1." Thunder Kid (700) attacks Warwolf: the damage is ∞ - 1, itself
    // ∞, and ∞ LP stay ∞ (as every amount taken from ∞); both monsters stay.
    let evil = card("Evil 1");
    let Some(mut s) = infinite(&[set(0, evil), mon(0, THUNDER_KID), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, THUNDER_KID)]);
    s.run(&[EndTurn, Attack(THUNDER_KID), Chain(evil)]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "mzone", THUNDER_KID), s.count(1, "mzone", WARWOLF)), (INFINITE, 1, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn take_a_chance_at_infinite_lp_leaves_infinite() {
    // Take a Chance: "You can roll a six-sided die, and if the result is 6, multiply your LP by 5. Otherwise, your LP become
    // the same amount you had when this card was activated … also you take 1000 damage during each of your Standby Phases."
    // Five times ∞ is ∞, and so is ∞ put back or hit for 1000.
    let chance = card("Take a Chance");
    let Some(mut s) = infinite(&[hand(0, chance)]) else { return };
    s.run(&[Activate(chance), Activate(chance), EndTurn]).unwrap();
    assert_eq!(s.lp(0), INFINITE, "{}", s.context());
    clean(&s);
}

#[test]
fn hyper_burning_at_infinite_lp_stops_infinite_damage() {
    // Hyper Burning: "If your LP would become 0 by battle damage …: Pay half your LP; that damage becomes 0." Geh's direct
    // attack takes ∞ of ∞; half of ∞ paid is ∞.
    let burning = card("Hyper Burning");
    let Some(mut s) = infinite(&[set(0, burning), mon(1, GEH)]) else { return };
    s.run_both([&[EndTurn, Chain(burning)], &[Attack(GEH), EndTurn]]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "grave", burning)), (INFINITE, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn direct_magnet_at_infinite_lp_halves_nothing() {
    // Direct Magnet: "Halve your LP, then target 1 "Electromagnetic Magnedragon" you control; halve its ATK, also it can attack
    // directly this turn." Half of ∞ is ∞; the dragon's 3500 is 1750.
    let [direct, dragon] = ["Direct Magnet", "Electromagnetic Magnedragon"].map(card);
    let Some(mut s) = infinite(&[hand(0, direct), mon(0, dragon)]) else { return };
    s.run(&[Activate(direct)]).unwrap();
    assert_eq!((s.lp(0), s.attack_of(0, dragon)), (INFINITE, Some(1750)), "{}", s.context());
    clean(&s);
}
