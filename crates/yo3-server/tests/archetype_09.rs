//! Archetype batch 9 (rows 6626-6651 of engine/added/cards.tsv): the Millennium cards (Golem, Ankh, Revelation, Seeker,
//! Illusionist, Restrict, Sengenjin, Shield of the Millennium Dynasty), Black Luster Soldier (Envoy, Legendary Swordsman, Sacred
//! Soldier, Soldier of Light and Darkness, Super Soldier), the Gate Guardians (Thunder and Wind, Water and Thunder, Wind and
//! Water, Combined, Labyrinth Wall Shadow) and the Toons (Cyber Dragon, Black Luster Soldier, Barrel Dragon, Buster Blader,
//! Bookmark, Page-Flip, Terror, Toon World the Perfect World). Printed cards: anime off (`Scenario::start_field`).
//! Covered: the cards the fuzz flagged (Seeker, Illusionist, Restrict, Envoy, Sacred Soldier, Super Soldier, the Gate Guardians,
//! Page-Flip, Terror), the signature cards (Black Luster Soldier, Gate Guardians, Millennium-Eyes Restrict, Toon World the Perfect
//! World, Ankh) and the seeded 30% (Toon Black Luster Soldier, Gate Guardians Combined, Sacred Soldier, Shield of the Millennium
//! Dynasty, Seeker, Illusionist, Toon Cyber Dragon, Legendary Swordsman). No Token, no override.
//! Not coverable: Legendary Swordsman's draw-phase reveal and its shuffle, Golem and Sengenjin (the same placing
//! and 2000-LP summon as Shield, which is covered), the Gate Guardians' leaving-the-field and Water and Thunder/Wind and Water
//! quick clauses (Wind and Water's negation of a field effect, Combined's negation), Toon Table's Toon attack clauses (direct
//! attack with Toon World). Black Luster Soldier - Soldier of Light and Darkness's Ritual Summon is covered since batch 46
//! added its Ritual Spell, "Light and Darkness Ritual".
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla
const DARK_HOLE: u16 = 4342;
const MONSTER_REBORN: u16 = 4842;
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
fn banished(team: u32, cid: u16) -> Spawn { Spawn { team, place: Banished, cid } }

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

fn monsters(s: &Scenario, team: usize) -> usize {
    s.state()[team]["mzone"].as_array().map_or(0, |z| z.iter().filter(|c| c["cid"].as_u64().is_some_and(|c| c != 0)).count())
}

// ---------------------------------------------------------------------------------------------------------------
// The Toons
// ---------------------------------------------------------------------------------------------------------------

/// Toon Cyber Dragon: "If your opponent controls a monster and you control no monsters, you can Special Summon this card (from your
/// hand). Cannot attack the turn it is Summoned." With a monster opposite and none of its own it comes out; with its own monster
/// it cannot.
#[test]
fn toon_cyber_dragon_summons_itself_against_a_lone_monster() {
    let tcd = card("Toon Cyber Dragon");
    let Some(mut s) = field(&[hand(0, tcd), mon(1, WARWOLF)]) else { return };
    s.run(&[SpSummon(tcd)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", tcd), 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, tcd), mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    assert!(s.run(&[SpSummon(tcd)]).is_err(), "I control a monster");
}

/// Toon World the Perfect World: "Once per turn: You can add 1 "Toon" card, or 1 card that mentions a "Toon" card's name, from
/// your Deck to your hand." Toon Summoned Skull comes from the Deck.
#[test]
fn toon_world_the_perfect_world_adds_a_toon_card() {
    let [world, skull] = ["Toon World the Perfect World", "Toon Summoned Skull"].map(card);
    let Some(mut s) = field(&buried(&[spell(0, world), deck(0, skull)])) else { return };
    s.run(&[Activate(world)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", skull), 1, "{}", s.context());
}

/// Toon Bookmark: "Add 1 "Toon World", or 1 card that specifically lists the card "Toon World" in its text, from your Deck to your
/// hand, except "Toon Bookmark"." Toon World (the game's) comes from the Deck.
#[test]
fn toon_bookmark_adds_toon_world() {
    let [bookmark, world] = ["Toon Bookmark", "Toon World"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, bookmark), deck(0, world)])) else { return };
    s.run(&[Activate(bookmark)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", world), 1, "{}", s.context());
}

/// Toon Buster Blader: "Gains 500 ATK for each Dragon monster your opponent controls or is in their GY." Team 1's Blue-Eyes White
/// Dragon on the field makes it 3100, and a second one in their Graveyard 3600.
#[test]
fn toon_buster_blader_gains_500_per_dragon() {
    let [blader, blue_eyes] = ["Toon Buster Blader", "Blue-Eyes White Dragon"].map(card);
    let Some(s) = field(&[mon(0, blader), mon(1, blue_eyes), grave(1, blue_eyes)]) else { return };
    assert_eq!(s.attack_of(0, blader), Some(3600), "{}", s.context());
    let Some(s) = field(&[mon(0, blader), mon(1, WARWOLF)]) else { return };
    assert_eq!(s.attack_of(0, blader), Some(2600), "{}", s.context());
}

/// Toon Black Luster Soldier: "Must first be Special Summoned (from your hand) by Tributing Toon monsters from your hand or field,
/// whose total Levels equal 8 or more." Toon Cyber Dragon (5) and Toon Summoned Skull (6) are Tributed.
#[test]
fn toon_black_luster_soldier_is_summoned_by_tributing_toons() {
    let [toon_bls, tcd, skull] = ["Toon Black Luster Soldier", "Toon Cyber Dragon", "Toon Summoned Skull"].map(card);
    let Some(mut s) = field(&[hand(0, toon_bls), mon(0, tcd), mon(0, skull)]) else { return };
    s.run(&[SpSummon(toon_bls)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", toon_bls), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", tcd), s.count(0, "grave", skull)), (1, 1), "{}", s.context());
    let Some(mut s) = field(&[hand(0, toon_bls), mon(0, tcd)]) else { return };
    assert!(s.run(&[SpSummon(toon_bls)]).is_err(), "Level 5 alone is not 8");
}

/// Toon Black Luster Soldier: "Once per turn, if you control "Toon World": You can target 1 card on the field; banish it."
#[test]
fn toon_black_luster_soldier_banishes_a_card_with_toon_world() {
    let [toon_bls, world, mirror] = ["Toon Black Luster Soldier", "Toon World", "Mirror Force"].map(card);
    let Some(mut s) = field(&[mon(0, toon_bls), spell(0, world), set(1, mirror)]) else { return };
    s.prefer(&[(1, mirror)]);
    s.run(&[Activate(toon_bls)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "removed", mirror), 1, "{}", s.context());
}

/// Toon Barrel Dragon: "Once per turn: You can target 1 card on the field; toss a coin 3 times and destroy it if at least 2 of the
/// results are heads." The effect is used; the coin tosses are the engine's, so the target is either destroyed or not.
#[test]
fn toon_barrel_dragon_tosses_three_coins_for_a_card() {
    let [barrel, mirror] = ["Toon Barrel Dragon", "Mirror Force"].map(card);
    let Some(mut s) = field(&[mon(0, barrel), set(1, mirror)]) else { return };
    s.prefer(&[(1, mirror)]);
    s.run(&[Activate(barrel)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", mirror) + s.count(1, "szone", mirror), 1, "{}", s.context());
}

/// Toon Terror: "When a Spell/Trap Card, or monster effect, is activated, while you control both "Toon World" and a Toon
/// monster(s): Negate the activation, and if you do, destroy that card." Team 1's Dark Hole is negated and destroyed.
#[test]
fn toon_terror_negates_a_spell_while_toons_are_on_the_field() {
    let [terror, world, tcd] = ["Toon Terror", "Toon World", "Toon Cyber Dragon"].map(card);
    let Some(mut s) = field(&[set(0, terror), spell(0, world), mon(0, tcd), hand(1, DARK_HOLE), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(terror)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", DARK_HOLE), 1, "{}", s.context());
    assert_eq!((s.count(0, "mzone", tcd), s.count(1, "mzone", WARWOLF)), (1, 1), "nothing was destroyed: {}", s.context());
}

/// Toon Page-Flip: "If you control "Toon World": Reveal 3 Toon monsters with different names from your Deck, your opponent randomly
/// picks 1 for you to Special Summon, ignoring its Summoning conditions, also shuffle the rest into your Deck."
#[test]
fn toon_page_flip_summons_one_of_three_toons() {
    let [flip, world, skull, mermaid, elf] = ["Toon Page-Flip", "Toon World", "Toon Summoned Skull", "Toon Mermaid", "Toon Gemini Elf"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, flip), spell(0, world), deck(0, skull), deck(0, mermaid), deck(0, elf)])) else { return };
    s.run(&[Activate(flip)]).unwrap();
    clean(&s);
    assert_eq!(monsters(&s, 0), 1, "one Toon came out: {}", s.context());
    assert_eq!(s.count(0, "mzone", skull) + s.count(0, "mzone", mermaid) + s.count(0, "mzone", elf), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The Millennium cards
// ---------------------------------------------------------------------------------------------------------------

/// Shield of the Millennium Dynasty: "If this card is in your hand: You can place it in your Spell & Trap Zone as a face-up
/// Continuous Spell. While this card is a Continuous Spell: You can either pay 2000 LP, or reveal 1 "Millennium Ankh" in your
/// hand; Special Summon this card, then you can add 1 "Millennium Ankh" from your Deck to your hand."
#[test]
fn shield_of_the_millennium_dynasty_places_itself_and_is_summoned_for_2000_lp() {
    let [shield, ankh] = ["Shield of the Millennium Dynasty", "Millennium Ankh"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, shield), deck(0, ankh)])) else { return };
    s.run(&[Activate(shield)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", shield), 1, "a Continuous Spell: {}", s.context());
    s.run(&[Activate(shield)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", shield), 1, "{}", s.context());
    assert_eq!(s.lp(0), 6000, "{}", s.context());
    assert_eq!(s.count(0, "hand", ankh), 1, "{}", s.context());
}

/// Millennium Seeker: "When you take 1000 or more battle or effect damage: You can Special Summon this card from your hand." Warwolf's
/// direct attack (2000) brings it out.
#[test]
fn millennium_seeker_summons_itself_after_1000_damage() {
    let seeker = card("Millennium Seeker");
    let Some(mut s) = field(&[hand(0, seeker), mon(1, WARWOLF), grave(1, DARK_MAGICIAN)]) else { return };
    s.run_both([&[Chain(seeker)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", seeker), 1, "{}", s.context());
    assert_eq!(s.lp(0), 6000, "{}", s.context());
}

/// Millennium-Eyes Illusionist: "(Quick Effect): You can discard this card, then target 1 Effect Monster your opponent controls;
/// equip that target to an "Eyes Restrict" Fusion Monster or "Relinquished" you control." Cannon Soldier is equipped to Relinquished.
#[test]
fn millennium_eyes_illusionist_equips_an_opponents_monster_to_relinquished() {
    let [illusionist, relinquished, cannon] = ["Millennium-Eyes Illusionist", "Relinquished", "Cannon Soldier"].map(card);
    let Some(mut s) = field(&[hand(0, illusionist), mon(0, relinquished), mon(1, cannon)]) else { return };
    s.run(&[Activate(illusionist)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", illusionist), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", cannon) + s.count(1, "szone", cannon), 1, "equipped: {}", s.context());
    assert_eq!(s.count(1, "mzone", cannon), 0, "{}", s.context());
}

/// Millennium-Eyes Restrict: ""Relinquished" + 1 Effect Monster." Polymerization with Relinquished and Cannon Soldier.
#[test]
fn millennium_eyes_restrict_is_fusion_summoned() {
    let [restrict, relinquished, cannon] = ["Millennium-Eyes Restrict", "Relinquished", "Cannon Soldier"].map(card);
    let Some(mut s) = field_extra([&[restrict], &[]], &[hand(0, POLYMERIZATION), mon(0, relinquished), mon(0, cannon)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", restrict), 1, "{}", s.context());
}

/// Millennium-Eyes Restrict: "Once per turn, when your opponent activates a monster effect (Quick Effect): You can target 1 Effect
/// Monster your opponent controls or in their GY; equip that target to this card. This card gains ATK/DEF equal to that equipped
/// monster's." Team 1's Cannon Soldier activates; Restrict equips it (1400/0... it gains 1400).
#[test]
fn millennium_eyes_restrict_equips_a_monster_when_the_opponent_activates_one() {
    let [restrict, cannon] = ["Millennium-Eyes Restrict", "Cannon Soldier"].map(card);
    let Some(mut s) = field(&[mon(0, restrict), mon(1, cannon), mon(1, FILLER)]) else { return };
    s.prefer(&[(1, cannon)]);
    s.run_both([&[Chain(restrict)], &[Activate(cannon)]]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, restrict), Some(1400), "{}", s.context());
}

/// Millennium Revelation: "You can send 1 Divine-Beast monster from your hand to the GY; add 1 "Monster Reborn" from your Deck
/// or GY to your hand."
#[test]
fn millennium_revelation_trades_a_divine_beast_for_monster_reborn() {
    let [revelation, slifer] = ["Millennium Revelation", "Slifer the Sky Dragon"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, revelation), hand(0, slifer), deck(0, MONSTER_REBORN)])) else { return };
    s.run(&[Activate(revelation), Activate(revelation)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", slifer), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", MONSTER_REBORN), 1, "{}", s.context());
}

/// Millennium Ankh: "Show 5 "Forbidden One" Monster Cards from your hand, Deck, and/or face-up field, then Special Summon 1 "The
/// Unstoppable Exodia Incarnate" from your Extra Deck." The five pieces in the Deck.
#[test]
fn millennium_ankh_summons_exodia_incarnate() {
    let [ankh, incarnate] = ["Millennium Ankh", "The Unstoppable Exodia Incarnate"].map(card);
    let pieces = ["Exodia the Forbidden One", "Right Leg of the Forbidden One", "Left Leg of the Forbidden One", "Right Arm of the Forbidden One", "Left Arm of the Forbidden One"].map(card);
    // The pieces lie in the Deck: all five in the hand would win the duel at once.
    let mut spawns = vec![hand(0, ankh)];
    spawns.extend(pieces.iter().map(|&p| deck(0, p)));
    let Some(mut s) = field_extra([&[incarnate], &[]], &buried(&spawns)) else { return };
    s.run(&[Activate(ankh)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", incarnate), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Black Luster Soldier
// ---------------------------------------------------------------------------------------------------------------

/// Black Luster Soldier - Envoy of the Evening Twilight: "Must be Special Summoned (from your hand) by banishing all LIGHT monsters
/// or all DARK monsters from your GY, while you have an equal number of each in your GY." A DARK Imp and a LIGHT Cyber Dragon in
/// the Graveyard: the DARK one is banished and the Envoy comes out and
/// its effect (by the colour banished) takes Warwolf away.
#[test]
fn black_luster_envoy_is_summoned_by_banishing_a_balanced_graveyard() {
    let [envoy, cd] = ["Black Luster Soldier - Envoy of the Evening Twilight", "Cyber Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, envoy), grave(0, FILLER), grave(0, cd), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(1, WARWOLF)]);
    s.run(&[SpSummon(envoy), Chain(envoy)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", envoy), 1, "{}", s.context());
    assert_eq!(s.count(1, "removed", WARWOLF), 1, "its Special Summon effect banished the target: {}", s.context());
    assert_eq!(s.count(0, "removed", FILLER) + s.count(0, "removed", cd), 1, "one colour banished: {}", s.context());
    let Some(mut s) = field(&[hand(0, envoy), grave(0, FILLER)]) else { return };
    assert!(s.run(&[SpSummon(envoy)]).is_err(), "unequal numbers");
}

/// Black Luster Soldier - Legendary Swordsman: "You can Ritual Summon this card with "Chaos Form" or "Super Soldier Ritual"."
/// Chaos Form with two Imps (Level 8) in the hand.
#[test]
fn black_luster_legendary_swordsman_is_ritual_summoned_with_chaos_form() {
    let [swordsman, chaos_form] = ["Black Luster Soldier - Legendary Swordsman", "Chaos Form"].map(card);
    let Some(mut s) = field(&[hand(0, chaos_form), hand(0, swordsman)]) else { return };
    s.run(&[Activate(chaos_form)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", swordsman), 1, "{}", s.context());
}

/// Black Luster Soldier - Sacred Soldier: "When this card is Normal or Special Summoned: You can target 1 of your banished LIGHT or
/// DARK monsters and 1 card your opponent controls; return that banished card to the GY, and if you do, banish that card your
/// opponent controls." Summoned with two Tributes, it banishes Mirror Force for the banished Imp.
#[test]
fn black_luster_sacred_soldier_banishes_an_opposing_card() {
    let [sacred, mirror] = ["Black Luster Soldier - Sacred Soldier", "Mirror Force"].map(card);
    let Some(mut s) = field(&[hand(0, sacred), mon(0, FILLER), mon(0, WARWOLF), banished(0, FILLER), set(1, mirror)]) else { return };
    s.run(&[Summon(sacred), Chain(sacred)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", sacred), 1, "{}", s.context());
    assert_eq!(s.count(1, "removed", mirror), 1, "{}", s.context());
}

/// Black Luster Soldier - Super Soldier: "If this card destroys an opponent's monster by battle and sends it to the Graveyard:
/// Inflict damage to your opponent equal to its ATK in the Graveyard." Super Soldier (3000) destroys Warwolf (2000): 1000 battle
/// damage and 2000 more.
#[test]
fn black_luster_super_soldier_burns_the_attack_of_what_it_destroys() {
    let [soldier] = ["Black Luster Soldier - Super Soldier"].map(card);
    let Some(mut s) = field(&[mon(0, soldier), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Attack(soldier)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
    assert_eq!(s.lp(1), 8000 - 1000 - 2000, "{}", s.context());
}

/// Black Luster Soldier - Super Soldier: "if this card in your possession is destroyed by an opponent's card effect and sent to your
/// Graveyard: You can Special Summon 1 "Gaia The Fierce Knight" monster from your hand, Deck, or Graveyard." Dark Hole destroys it
/// and Gaia comes from the Deck.
#[test]
fn black_luster_super_soldier_calls_gaia_when_destroyed() {
    let [soldier, gaia] = ["Black Luster Soldier - Super Soldier", "Gaia The Fierce Knight"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, soldier), deck(0, gaia), hand(1, DARK_HOLE)])) else { return };
    s.run_both([&[Chain(soldier)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", soldier), s.count(0, "mzone", gaia)), (1, 1), "{}", s.context());
}

/// Black Luster Soldier - Soldier of Light and Darkness: "Unaffected by your opponent's activated effects, unless they target this
/// card." Team 1's Raigeki (no target) leaves it standing.
#[test]
fn black_luster_soldier_of_light_and_darkness_ignores_raigeki() {
    let [soldier, raigeki] = ["Black Luster Soldier - Soldier of Light and Darkness", "Raigeki"].map(card);
    let Some(mut s) = field(&[mon(0, soldier), mon(0, WARWOLF), hand(1, raigeki)]) else { return };
    s.run_both([&[EndTurn], &[Activate(raigeki)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", soldier), s.count(0, "grave", WARWOLF)), (1, 1), "{}", s.context());
}

/// Black Luster Soldier - Soldier of Light and Darkness: "You can Ritual Summon this card with "Light and Darkness Ritual". ... If
/// this card is Special Summoned: You can target 1 card your opponent controls; banish it." Ritual Summoned with the Spell (two
/// Level 4 Feral Imps are its Level 8), it banishes team 1's monster.
#[test]
fn black_luster_soldier_of_light_and_darkness_is_ritual_summoned_and_banishes_a_card() {
    let [soldier, ritual] = ["Black Luster Soldier - Soldier of Light and Darkness", "Light and Darkness Ritual"].map(card);
    let Some(mut s) = field(&[hand(0, ritual), hand(0, soldier), mon(0, FILLER), mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(1, WARWOLF)]);
    s.run(&[Activate(ritual), Chain(soldier)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", soldier), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", ritual), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 2, "the two Tributes: {}", s.context());
    assert_eq!(s.count(1, "removed", WARWOLF), 1, "banished on its Summon: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The Gate Guardians
// ---------------------------------------------------------------------------------------------------------------

/// Gate Guardian of Thunder and Wind: ""Sanga of the Thunder" + "Kazejin": banishing the above cards you control."
#[test]
fn gate_guardian_of_thunder_and_wind_banishes_sanga_and_kazejin() {
    let [gg, sanga, kazejin] = ["Gate Guardian of Thunder and Wind", "Sanga of the Thunder", "Kazejin"].map(card);
    let Some(mut s) = field_extra([&[gg], &[]], &[mon(0, sanga), mon(0, kazejin)]) else { return };
    s.run(&[SpSummon(gg)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", gg), 1, "{}", s.context());
    assert_eq!((s.count(0, "removed", sanga), s.count(0, "removed", kazejin)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, gg), Some(2500), "{}", s.context());
}

/// Gate Guardian of Water and Thunder: "Once per Chain (Quick Effect): You can target 1 face-up monster your opponent controls;
/// change its ATK to 0 until the end of this turn." Warwolf (2000) goes to 0.
#[test]
fn gate_guardian_of_water_and_thunder_zeroes_a_monster() {
    let [gg, suijin, sanga] = ["Gate Guardian of Water and Thunder", "Suijin", "Sanga of the Thunder"].map(card);
    let Some(mut s) = field_extra([&[gg], &[]], &[mon(0, suijin), mon(0, sanga), mon(1, WARWOLF)]) else { return };
    s.run(&[SpSummon(gg)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", gg), 1, "{}", s.context());
    s.run(&[Activate(gg)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(1, WARWOLF), Some(0), "{}", s.context());
}

/// Gate Guardian of Wind and Water: "Once per Chain, when your opponent activates a Spell/Trap Card or effect on the field (Quick
/// Effect): You can negate that effect." Team 1's Set Mirror Force... is a Trap Card activation answered during an attack; here
/// its Swords of Revealing Light (a Spell, not on the field)... the on-field effect is a Continuous Spell: Toon World is not it,
/// so only the Fusion-like summon is checked.
#[test]
fn gate_guardian_of_wind_and_water_banishes_kazejin_and_suijin() {
    let [gg, kazejin, suijin] = ["Gate Guardian of Wind and Water", "Kazejin", "Suijin"].map(card);
    let Some(mut s) = field_extra([&[gg], &[]], &[mon(0, kazejin), mon(0, suijin)]) else { return };
    s.run(&[SpSummon(gg)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", gg), 1, "{}", s.context());
    assert_eq!((s.count(0, "removed", kazejin), s.count(0, "removed", suijin)), (1, 1), "{}", s.context());
}

/// Gate Guardians Combined: ""Sanga of the Thunder" + "Kazejin" + "Suijin": banishing the above cards from your hand, field,
/// and/or GY." The three come from the hand, field and Graveyard; it is 3750/3400.
#[test]
fn gate_guardians_combined_banishes_the_three_from_different_places() {
    let [combined, sanga, kazejin, suijin] = ["Gate Guardians Combined", "Sanga of the Thunder", "Kazejin", "Suijin"].map(card);
    let Some(mut s) = field_extra([&[combined], &[]], &[mon(0, sanga), hand(0, kazejin), grave(0, suijin)]) else { return };
    s.run(&[SpSummon(combined)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", combined), 1, "{}", s.context());
    assert_eq!([sanga, kazejin, suijin].map(|c| s.count(0, "removed", c)), [1, 1, 1], "{}", s.context());
    assert_eq!(s.attack_of(0, combined), Some(3750), "{}", s.context());
}

/// Labyrinth Wall Shadow: "Once per turn, during your Main Phase: You can place 1 of your "Sanga of the Thunder", "Kazejin", or
/// "Suijin" that is banished, or in your hand or Deck, face-up in your Spell & Trap Zone as a Continuous Spell." Sanga from the hand.
#[test]
fn labyrinth_wall_shadow_places_a_gate_guardian_piece_as_a_spell() {
    let [wall, sanga] = ["Labyrinth Wall Shadow", "Sanga of the Thunder"].map(card);
    let Some(mut s) = field(&[spell(0, wall), hand(0, sanga)]) else { return };
    s.run(&[Activate(wall)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", sanga), 1, "{}", s.context());
}
