//! Batch 51, group 5 (rows of engine/added/cards.tsv: the printed cards of the DM/GX/5D's era that are in no archetype): the cards
//! batch 51's per-card fuzz flagged, anime off. It listed effects it never activated and effects that resolved without doing what
//! their category promised (a search that found nothing, a Special Summon that never came). A fuzz duel plays a Deck of the card
//! and the cards its text names in quotes, so an effect that needs a card the Deck lacks (Crystal Girl's Level 5 WATER monster,
//! Votis' second copy, Enma's Judgment's five Zombies) is a legal no-op there; each test here sets the board the effect asks for
//! and checks what it really does, and the doc comment of a flagged "promised, never done" says which it was. Printed cards, anime
//! off (`Scenario::start_field`); each effect goes through the real core with both seats' client models checked after every step.
//! Later additions: Red Lotus King answering the opponent's real Special Summon (Monster Reborn), Burgundy's 400 for each card of a
//! simultaneous discard (Card Destruction) and Votis' End Phase effect putting the three cards back in the order given.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};
use yo3_server::ocg::msg;

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_HOLE: u16 = 4342;
const MST: u16 = 4909; // Mystical Space Typhoon
const MONSTER_REBORN: u16 = 4842;
const POLYMERIZATION: u16 = 4837;
const GIANT_SOLDIER: u16 = 4080; // Giant Soldier of Stone: Level 3 Rock, 1300/2000, no effect
const PSYCHIC_COMMANDER: u16 = 7718; // a Level 3 Psychic Tuner
const WATTSYCHIC_FIGHTER: u16 = 11206; // a Level 3 Psychic
const GOYO: u16 = 7736; // Goyo Guardian: a Level 6 Synchro (the override lets it take any Tuner)

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn faceup(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }
fn banished(team: u32, cid: u16) -> Spawn { Spawn { team, place: Banished, cid } }

/// `cards` with six Feral Imps on top of team 0's Deck first: a Deck spawn lies on top, and the opening hand (5) and turn 1's
/// draw (1) would take a card a test means to find in the Deck.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

fn duel(lp: u32, extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let decks = [(&[FILLER; 40][..], extra[0]), (&[FILLER; 40][..], extra[1])];
    let mut s = Scenario::start_field(&engine_dir()?, 7, lp, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard at the end of turn 1 takes Feral Imps
    Some(s)
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel(8000, [&[], &[]], spawns) }

fn field_extra(extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> { duel(8000, [extra, &[]], spawns) }

fn hand_len(s: &Scenario, team: usize) -> usize { s.state()[team]["hand"].as_array().map_or(0, Vec::len) }

fn deck_len(s: &Scenario, team: usize) -> u64 { s.state()[team]["deck"].as_u64().unwrap_or(0) }

// ---------------------------------------------------------------------------------------------------------------
// Arms Regeneration
// ---------------------------------------------------------------------------------------------------------------

/// Arms Regeneration: "Target 1 face-up monster you control; it gains 800 ATK until the end of this turn." With no Equip Spell in a
/// Graveyard that is the only effect on offer: Warwolf (2000) has 2800.
#[test]
fn arms_regeneration_gives_a_monster_800_attack() {
    let arms = card("Arms Regeneration");
    let Some(mut s) = field(&[hand(0, arms), mon(0, WARWOLF)]) else { return };
    s.run(&[Activate(arms)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, WARWOLF), Some(2800), "{}", s.context());
    assert_eq!(s.count(0, "grave", arms), 1, "{}", s.context());
}

/// Arms Regeneration: "Target 1 Equip Spell in either GY; Set it to your field, or equip it to 1 appropriate monster you control."
/// With no monster of its own, the Axe of Despair in the Graveyard is Set to the field.
#[test]
fn arms_regeneration_sets_an_equip_spell_from_the_graveyard() {
    let (arms, axe) = (card("Arms Regeneration"), card("Axe of Despair"));
    let Some(mut s) = field(&[hand(0, arms), grave(0, axe)]) else { return };
    s.run(&[Activate(arms)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "szone", axe), s.count(0, "grave", axe)), (1, 0), "{}", s.context());
}

/// Arms Regeneration: the same effect, equipping the Axe of Despair (+1000) from the Graveyard to Warwolf: the second effect at the
/// activation and the "equip" at the resolution.
#[test]
fn arms_regeneration_equips_an_equip_spell_from_the_graveyard() {
    let (arms, axe) = (card("Arms Regeneration"), card("Axe of Despair"));
    let Some(mut s) = field(&[hand(0, arms), mon(0, WARWOLF), grave(0, axe)]) else { return };
    s.choose_options(&[1, 1]);
    s.run(&[Activate(arms)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "szone", axe), s.count(0, "grave", axe)), (1, 0), "{}", s.context());
    assert_eq!(s.attack_of(0, WARWOLF), Some(3000), "2000 + 1000: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Blazing Bombardment Beast
// ---------------------------------------------------------------------------------------------------------------

/// Blazing Bombardment Beast: "If this card is Special Summoned: You can destroy all monsters your opponent controls with 1900 or
/// less ATK." Fusion Summoned from Reflect Bounder and Mr. Volcano by Polymerization, it destroys the Feral Imp (1300) and leaves
/// Warwolf (2000).
#[test]
fn blazing_bombardment_beast_destroys_the_opponents_weak_monsters_when_special_summoned() {
    let (beast, bounder, volcano) = (card("Blazing Bombardment Beast"), card("Reflect Bounder"), card("Mr. Volcano"));
    let Some(mut s) = field_extra(&[beast], &[hand(0, POLYMERIZATION), mon(0, bounder), mon(0, volcano), mon(1, FILLER), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(POLYMERIZATION), Chain(beast)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", beast), 1, "{}", s.context());
    assert_eq!((s.count(1, "grave", FILLER), s.count(1, "mzone", FILLER)), (1, 0), "{}", s.context());
    assert_eq!(s.count(1, "mzone", WARWOLF), 1, "2000 ATK is above 1900: {}", s.context());
}

/// Blazing Bombardment Beast: "If this card is sent to the GY: You can target 1 monster your opponent controls with 1900 or less
/// ATK; destroy that monster, and if you do, inflict damage to your opponent equal to its original ATK." Warwolf (2000) destroys it
/// in battle (1900); the Feral Imp is destroyed and team 1 takes 1300.
#[test]
fn blazing_bombardment_beast_destroys_a_monster_and_burns_its_attack_when_sent_to_the_graveyard() {
    let beast = card("Blazing Bombardment Beast");
    let Some(mut s) = field_extra(&[beast], &[mon(0, beast), mon(1, WARWOLF), mon(1, FILLER)]) else { return };
    s.prefer(&[(1, FILLER)]);
    s.run_both([&[Chain(beast)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", beast), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", FILLER), 1, "{}", s.context());
    assert_eq!(s.lp(1), 6700, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Burgundy the Magic Elf
// ---------------------------------------------------------------------------------------------------------------

/// Burgundy: "If a card(s) is discarded from your opponent's hand by card effect: You can inflict 400 damage to your opponent for
/// each card discarded." Delinquent Duo (1000 LP; the opponent discards 1 random card, then 1 of its own choice) discards cards in
/// two steps, each its own event: the first one is 400 (the effect is once per turn).
#[test]
fn burgundy_burns_400_for_each_card_the_opponent_discards_by_an_effect() {
    let (burgundy, duo) = (card("Burgundy the Magic Elf"), card("Delinquent Duo"));
    let Some(mut s) = field(&[mon(0, burgundy), hand(0, duo)]) else { return };
    let before = hand_len(&s, 1);
    s.run(&[Activate(duo), Chain(burgundy)]).unwrap();
    clean(&s);
    assert_eq!(hand_len(&s, 1), before - 2, "{}", s.context());
    assert_eq!(s.lp(1), 7600, "400 for the discard that opened the window: {}", s.context());
    assert_eq!(s.lp(0), 7000, "the 1000 LP of the cost: {}", s.context());
}

/// Burgundy: "...You can inflict 400 damage to your opponent for each card discarded." Card Destruction makes both players
/// discard their whole hands in one event: every card of team 1's hand is 400 damage, and team 0's own discards do not count.
#[test]
fn burgundy_burns_400_for_each_card_discarded_in_one_event() {
    let (burgundy, destruction) = (card("Burgundy the Magic Elf"), card("Card Destruction"));
    let Some(mut s) = field(&[mon(0, burgundy), hand(0, destruction)]) else { return };
    let discarded = hand_len(&s, 1) as i64;
    assert!(discarded >= 2, "{}", s.context());
    s.run(&[Activate(destruction), Chain(burgundy)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", FILLER) as i64, discarded, "all of team 1's hand was discarded: {}", s.context());
    assert_eq!(s.lp(1), 8000 - 400 * discarded, "400 for each card, once: {}", s.context());
    assert_eq!(s.lp(0), 8000, "{}", s.context());
}

/// Burgundy: "When this card is destroyed by battle and sent to the GY: You can discard 1 random card from your opponent's hand."
/// Warwolf destroys it: team 1's hand is one card smaller than in the same turn with a Feral Imp in its place.
#[test]
fn burgundy_discards_a_random_card_when_destroyed_by_battle() {
    let burgundy = card("Burgundy the Magic Elf");
    let Some(mut s) = field(&[mon(0, burgundy), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(burgundy)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", burgundy), 1, "{}", s.context());
    let Some(mut control) = field(&[mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    control.run_both([&[], &[Attack(WARWOLF)]]).unwrap();
    assert_eq!(hand_len(&s, 1) + 1, hand_len(&control, 1), "one card fewer: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Crystal Girl
// ---------------------------------------------------------------------------------------------------------------

/// Crystal Girl: "If this card is Normal or Special Summoned: You can activate this effect; during the End Phase of this turn, add 1
/// Level 5 or higher WATER monster from your Deck to your hand." Flagged "promised TOHAND/SEARCH, never done in 13 resolutions": the
/// effect is a legal no-op without such a monster in the Deck (the fuzz's Deck holds the card and the cards its text names in quotes,
/// none a Level 5+ WATER), and the End Phase search is on its own delayed effect. With The Legendary Fisherman in the Deck it adds him.
#[test]
fn crystal_girl_searches_a_level_5_water_monster_in_the_end_phase() {
    let (girl, fisherman) = (card("Crystal Girl"), card("The Legendary Fisherman"));
    let Some(mut s) = field(&buried(&[hand(0, girl), deck(0, fisherman)])) else { return };
    s.run_both([&[Summon(girl), Chain(girl), EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", fisherman), 1, "{}", s.context());
}

/// Crystal Girl: the same Summon without a Level 5+ WATER monster in the Deck adds nothing: the legal no-op the fuzz saw.
#[test]
fn crystal_girl_finds_nothing_without_a_level_5_water_monster_in_the_deck() {
    let (girl, fisherman) = (card("Crystal Girl"), card("The Legendary Fisherman"));
    let Some(mut s) = field(&buried(&[hand(0, girl), hand(0, fisherman)])) else { return };
    let before = hand_len(&s, 0);
    s.run_both([&[Summon(girl), Chain(girl), EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", fisherman), 1, "{}", s.context());
    assert_eq!(hand_len(&s, 0), before - 1, "only the Summon left the hand: {}", s.context());
}

/// Crystal Girl: "If you control a Level 5 or higher WATER monster and this card is in your GY: You can Special Summon this card,
/// but banish it when it leaves the field." Next to The Legendary Fisherman she returns; Dark Hole then banishes her.
#[test]
fn crystal_girl_is_summoned_from_the_graveyard_and_banished_when_it_leaves() {
    let (girl, fisherman) = (card("Crystal Girl"), card("The Legendary Fisherman"));
    let Some(mut s) = field(&[grave(0, girl), mon(0, fisherman), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Activate(girl)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", girl), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", girl), s.count(0, "grave", fisherman)), (0, 1), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Dark Desertapir
// ---------------------------------------------------------------------------------------------------------------

/// Dark Desertapir: "When this card is removed from play, you can select 1 Level 4 or lower Beast-Type monster in your Graveyard and
/// Special Summon it." Soul Release banishes it from the Graveyard: Dig Beak (Level 2) returns.
#[test]
fn dark_desertapir_summons_a_beast_when_it_is_banished() {
    let (desertapir, beak, release) = (card("Dark Desertapir"), card("Dig Beak"), 4857);
    let Some(mut s) = field(&[grave(0, desertapir), grave(0, beak), hand(0, release)]) else { return };
    s.prefer(&[(0, desertapir)]);
    s.run(&[Activate(release), Chain(desertapir)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", desertapir), 1, "{}", s.context());
    assert_eq!((s.count(0, "mzone", beak), s.count(0, "grave", beak)), (1, 0), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Enma's Judgment
// ---------------------------------------------------------------------------------------------------------------

/// Enma's Judgment (a Normal Trap): "When your opponent Special Summons a monster(s): Destroy it, then you can banish 5 Zombie
/// monsters from your GY, and if you do, Special Summon 1 Level 7 or higher Zombie monster from your hand or Deck." Flagged
/// "promised REMOVE/SPECIAL_SUMMON never done in 6 resolutions": only the destruction is certain; the banish and the Special Summon
/// need five Zombies in the Graveyard and a Level 7+ Zombie in the hand or Deck, which the fuzz's Decks never had together, so they
/// were legal no-ops. Here team 1 revives a Feral Imp with Monster Reborn and the Imp is destroyed; no Zombie, nothing else.
#[test]
fn enmas_judgment_destroys_a_monster_the_opponent_special_summons() {
    let enma = card("Enma's Judgment");
    let Some(mut s) = field(&[set(0, enma), hand(1, MONSTER_REBORN), grave(1, FILLER)]) else { return };
    s.run_both([&[Chain(enma)], &[Activate(MONSTER_REBORN)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", enma), 1, "{}", s.context());
    assert_eq!((s.count(1, "mzone", FILLER), s.count(1, "grave", FILLER)), (0, 1), "{}", s.context());
}

/// Enma's Judgment: with five Zombies in the Graveyard and Red-Eyes Zombie Dragon (Level 7) in the hand, the banish and the Special
/// Summon both happen after the destruction: the five Zombies are banished and the Dragon is on the field.
#[test]
fn enmas_judgment_banishes_five_zombies_and_summons_a_level_7_zombie() {
    let (enma, dragon) = (card("Enma's Judgment"), card("Red-Eyes Zombie Dragon"));
    let zombies = ["Temple of Skulls", "Wood Remains", "Armored Zombie", "Bone Mouse", "Master Kyonshee"].map(card);
    let mut spawns = vec![set(0, enma), hand(0, dragon), hand(1, MONSTER_REBORN), grave(1, FILLER)];
    spawns.extend(zombies.iter().map(|&z| grave(0, z)));
    let Some(mut s) = field(&spawns) else { return };
    s.run_both([&[Chain(enma)], &[Activate(MONSTER_REBORN)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", FILLER), 1, "the Imp was destroyed: {}", s.context());
    for z in zombies {
        assert_eq!((s.count(0, "removed", z), s.count(0, "grave", z)), (1, 0), "{}", s.context());
    }
    assert_eq!((s.count(0, "mzone", dragon), s.count(0, "hand", dragon)), (1, 0), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Ganbara Knight
// ---------------------------------------------------------------------------------------------------------------

/// Ganbara Knight (0/1800): "When this face-up Attack Position card is targeted for an attack: You can change it to Defense
/// Position." A Feral Imp (1300) attacks it: in Defense Position the Knight survives and the attacker's team takes 500.
#[test]
fn ganbara_knight_changes_to_defense_position_when_attacked() {
    let knight = card("Ganbara Knight");
    let Some(mut s) = field(&[mon(0, knight), mon(1, FILLER)]) else { return };
    s.run_both([&[Chain(knight)], &[Attack(FILLER)]]).unwrap();
    clean(&s);
    assert_eq!(s.position_of(0, knight), Some(4), "face-up Defense: {}", s.context());
    assert_eq!((s.count(0, "mzone", knight), s.lp(0), s.lp(1)), (1, 8000, 7500), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Ice Doll Mirror
// ---------------------------------------------------------------------------------------------------------------

/// Ice Doll Mirror: "Send 1 WATER monster from your hand or face-up field to the GY; Special Summon 1 monster from your hand or Deck
/// with the same name as 1 WATER monster you control, also you cannot Special Summon for the rest of this turn after this card
/// resolves, except WATER monsters." Water Omotics on the field, a second in the hand (the cost) and a third in the Deck: it comes
/// to the field; Poisonous Viper (DARK, a Special Summon from the hand of its own) is then no longer on offer.
#[test]
fn ice_doll_mirror_summons_a_copy_of_a_water_monster_and_stops_other_special_summons() {
    let (mirror, omotics, viper) = (card("Ice Doll Mirror"), card("Water Omotics"), card("Poisonous Viper"));
    let Some(mut s) = field(&buried(&[hand(0, mirror), mon(0, omotics), hand(0, omotics), deck(0, omotics), hand(0, viper)])) else { return };
    s.prefer(&[(0, omotics)]);
    s.run(&[Activate(mirror)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", omotics), s.count(0, "grave", omotics), s.count(0, "hand", omotics)), (2, 1, 0), "{}", s.context());
    assert!(s.run(&[SpSummon(viper)]).is_err() && s.count(0, "mzone", viper) == 0, "no more Special Summons but WATER: {}", s.context());
}

/// Ice Doll Mirror: "You can banish this card from your GY; add 1 "Ice Doll" from your Deck or GY to your hand." Flagged "search,
/// promised, never done": it needs the card in the Graveyard (banished as the cost) and an Ice Doll in the Deck or Graveyard, and
/// the fuzz's Deck rarely had the two together. With both, the Doll is added.
#[test]
fn ice_doll_mirror_banishes_itself_to_add_an_ice_doll() {
    let (mirror, doll) = (card("Ice Doll Mirror"), card("Ice Doll"));
    let Some(mut s) = field(&buried(&[grave(0, mirror), deck(0, doll)])) else { return };
    s.run(&[Activate(mirror)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", doll), s.count(0, "removed", mirror), s.count(0, "grave", mirror)), (1, 1, 0), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Onmoraki
// ---------------------------------------------------------------------------------------------------------------

/// Onmoraki: "If this card in your possession is destroyed by an opponent's card effect and sent to your GY ...: You can draw 1
/// card." Team 1's Dark Hole destroys it: team 0's hand is one card larger than with a Feral Imp in its place.
#[test]
fn onmoraki_draws_a_card_when_the_opponent_destroys_it() {
    let onmoraki = card("Onmoraki");
    let Some(mut s) = field(&[mon(0, onmoraki), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Chain(onmoraki)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", onmoraki), 1, "{}", s.context());
    let Some(mut control) = field(&[mon(0, FILLER), hand(1, DARK_HOLE)]) else { return };
    control.run_both([&[], &[Activate(DARK_HOLE)]]).unwrap();
    assert_eq!(hand_len(&s, 0), hand_len(&control, 0) + 1, "{}", s.context());
}

/// Onmoraki: "... or if this card is Special Summoned from the GY: You can draw 1 card." Monster Reborn brings it back: the hand is
/// one larger than with a Feral Imp revived.
#[test]
fn onmoraki_draws_a_card_when_it_is_summoned_from_the_graveyard() {
    let onmoraki = card("Onmoraki");
    let Some(mut s) = field(&[grave(0, onmoraki), hand(0, MONSTER_REBORN)]) else { return };
    s.run(&[Activate(MONSTER_REBORN), Chain(onmoraki)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", onmoraki), 1, "{}", s.context());
    let Some(mut control) = field(&[grave(0, FILLER), hand(0, MONSTER_REBORN)]) else { return };
    control.run(&[Activate(MONSTER_REBORN)]).unwrap();
    assert_eq!(hand_len(&s, 0), hand_len(&control, 0) + 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Out of the Blue
// ---------------------------------------------------------------------------------------------------------------

/// Out of the Blue (a Continuous Spell): "Destroy this card if your opponent activates a card or effect that targets a card(s) in
/// the Graveyard. When this card is destroyed by this effect and sent to the Graveyard, your opponent shuffles all cards in their
/// Graveyard into the Deck." Flagged "promised TODECK never done in 16 resolutions": the shuffle is the opponent's whole Graveyard
/// and it is a legal no-op when that is empty, which it was whenever the fuzz's Out of the Blue was destroyed. Here team 1 targets
/// its own Feral Imp with Monster Reborn: Out of the Blue is destroyed and team 1's Graveyard (the other Imps, Monster Reborn
/// itself) goes back to its Deck.
#[test]
fn out_of_the_blue_shuffles_the_opponents_graveyard_into_the_deck_when_it_is_destroyed() {
    let blue = card("Out of the Blue");
    let Some(mut s) = field(&[hand(0, blue), hand(1, MONSTER_REBORN), grave(1, FILLER), grave(1, WARWOLF)]) else { return };
    s.prefer(&[(1, FILLER)]);
    let deck_before = deck_len(&s, 1);
    s.run_both([&[Activate(blue)], &[Activate(MONSTER_REBORN)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", blue), 1, "destroyed by its own effect: {}", s.context());
    assert_eq!(s.count(1, "mzone", FILLER), 1, "Monster Reborn still resolved: {}", s.context());
    let graveyard = s.state()[1]["grave"].as_array().map_or(0, Vec::len);
    assert_eq!(graveyard, 0, "{}", s.context());
    assert!(deck_len(&s, 1) > deck_before, "the Graveyard went to the Deck: {}", s.context());
}

/// Out of the Blue: an effect that does not target the Graveyard leaves it: Dark Hole does not.
#[test]
fn out_of_the_blue_stays_when_the_opponent_does_not_target_the_graveyard() {
    let blue = card("Out of the Blue");
    let Some(mut s) = field(&[hand(0, blue), hand(1, DARK_HOLE), mon(1, FILLER), grave(1, WARWOLF)]) else { return };
    s.run_both([&[Activate(blue)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", blue), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Psychic Feel Zone
// ---------------------------------------------------------------------------------------------------------------

/// Psychic Feel Zone: "Select 2 of your removed from play monsters (1 Psychic-Type Tuner and 1 Psychic-Type non-Tuner), return them
/// to the Graveyard, and Special Summon 1 Psychic-Type Synchro Monster from your Extra Deck in face-up Defense Position, whose Level
/// equals the total Levels of the returned monsters." Psychic Commander and Wattsychic Fighter (Level 3 + 3) return; Psychic
/// Nightmare (Level 6) comes in Defense Position.
#[test]
fn psychic_feel_zone_returns_two_banished_psychics_and_summons_a_synchro_of_their_total_level() {
    let (zone, nightmare) = (card("Psychic Feel Zone"), card("Psychic Nightmare"));
    let Some(mut s) = field_extra(&[nightmare], &[hand(0, zone), banished(0, PSYCHIC_COMMANDER), banished(0, WATTSYCHIC_FIGHTER)]) else { return };
    s.run(&[Activate(zone)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", PSYCHIC_COMMANDER), s.count(0, "grave", WATTSYCHIC_FIGHTER)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "mzone", nightmare), 1, "{}", s.context());
    assert_eq!(s.position_of(0, nightmare), Some(4), "face-up Defense: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Psychic Reactor
// ---------------------------------------------------------------------------------------------------------------

/// Psychic Reactor (a Normal Trap): "If you control a Psychic-Type monster: Apply this effect to all Psychic-Type monsters you currently control,
/// for the rest of this turn. When a Psychic-Type monster you control battles an opponent's monster, after damage calculation: Banish
/// that Psychic-Type monster, also banish that opponent's monster." Set, the Reactor is activated in turn 3; Wattsychic Fighter
/// then attacks a Feral Imp: both are banished.
#[test]
fn psychic_reactor_banishes_the_psychic_monster_and_the_monster_it_battled() {
    let reactor = card("Psychic Reactor");
    let Some(mut s) = field(&[set(0, reactor), mon(0, WATTSYCHIC_FIGHTER), mon(1, FILLER)]) else { return };
    s.run(&[EndTurn, Activate(reactor), Attack(WATTSYCHIC_FIGHTER)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", WATTSYCHIC_FIGHTER), s.count(1, "removed", FILLER)), (1, 1), "{}", s.context());
    assert_eq!((s.count(0, "grave", WATTSYCHIC_FIGHTER), s.count(1, "grave", FILLER)), (0, 0), "{}", s.context());
}

/// Psychic Reactor: the effect needs a monster battled: a direct attack of the Psychic-Type monster banishes nothing.
#[test]
fn psychic_reactor_does_nothing_to_a_direct_attack() {
    let reactor = card("Psychic Reactor");
    let Some(mut s) = field(&[set(0, reactor), mon(0, WATTSYCHIC_FIGHTER)]) else { return };
    s.run(&[EndTurn, Activate(reactor), Attack(WATTSYCHIC_FIGHTER)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", WATTSYCHIC_FIGHTER), s.count(0, "removed", WATTSYCHIC_FIGHTER)), (1, 0), "{}", s.context());
    assert!(s.lp(1) < 8000, "the attack went through: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Red Lotus King, Flame Crime
// ---------------------------------------------------------------------------------------------------------------

/// Red Lotus King, Flame Crime: "During the Main Phase, if you control a Fiend Tuner, or your opponent controls a Special Summoned
/// monster (Quick Effect): You can Special Summon this card from your hand." With Dark Resonator (a Fiend Tuner) it comes from the
/// hand; without a Fiend Tuner (a spawned monster of the opponent is no Special Summoned one) it is not on offer.
#[test]
fn red_lotus_king_is_summoned_from_the_hand_while_a_fiend_tuner_is_controlled() {
    let (king, resonator) = (card("Red Lotus King, Flame Crime"), card("Dark Resonator"));
    let Some(mut s) = field(&[hand(0, king), mon(0, resonator)]) else { return };
    s.run(&[Activate(king)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", king), s.count(0, "hand", king)), (1, 0), "{}", s.context());
    let Some(mut s) = field(&[hand(0, king), mon(0, FILLER)]) else { return };
    assert!(s.run(&[Activate(king)]).is_err(), "no Fiend Tuner: {}", s.context());
}

/// Red Lotus King: "If this card is Special Summoned: You can inflict 400 damage to your opponent for each FIRE monster you control
/// with different names." Special Summoned from the hand next to Mr. Volcano (FIRE), the King (FIRE) makes two: 800.
#[test]
fn red_lotus_king_burns_400_for_each_fire_monster_with_a_different_name() {
    let (king, resonator, volcano) = (card("Red Lotus King, Flame Crime"), card("Dark Resonator"), card("Mr. Volcano"));
    let Some(mut s) = field(&[hand(0, king), mon(0, resonator), mon(0, volcano)]) else { return };
    s.run(&[Activate(king), Chain(king)]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 7200, "{}", s.context());
}

/// Red Lotus King: "If this card is sent to the GY as Synchro Material: You can send 1 Normal Trap from your Deck to the GY."
/// Red Lotus King (Level 3, non-Tuner) and Dark Resonator (Level 3 Tuner) make Goyo Guardian (Level 6): Mirror Force goes from the
/// Deck to the Graveyard.
#[test]
fn red_lotus_king_sends_a_normal_trap_to_the_graveyard_as_synchro_material() {
    let (king, resonator, mirror) = (card("Red Lotus King, Flame Crime"), card("Dark Resonator"), card("Mirror Force"));
    let Some(mut s) = field_extra(&[GOYO], &buried(&[mon(0, king), mon(0, resonator), deck(0, mirror)])) else { return };
    s.run(&[SpSummon(GOYO), Chain(king)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", GOYO), s.count(0, "grave", king)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "grave", mirror), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Reptia Egg
// ---------------------------------------------------------------------------------------------------------------

/// Reptia Egg: "Cannot be destroyed by battle. If this card was Normal Summoned, during the Standby Phase of the Summoning player's
/// next turn: You can Tribute this card; Special Summon up to 3 Level 4 or lower Reptile and/or Rock monsters from your hand and/or
/// Deck, but banish them during the End Phase. (If you Special Summon 2 or more monsters, they must have the same name.)" Normal
/// Summoned in turn 1, in turn 3's Standby Phase it is Tributed for the three Giant Soldiers of Stone of the Deck.
#[test]
fn reptia_egg_summons_three_monsters_of_one_name_in_the_next_standby_phase() {
    let egg = card("Reptia Egg");
    let Some(mut s) = field(&buried(&[deck(0, FILLER), hand(0, egg), deck(0, GIANT_SOLDIER), deck(0, GIANT_SOLDIER), deck(0, GIANT_SOLDIER)])) else { return };
    s.prefer(&[(0, GIANT_SOLDIER), (0, FILLER)]); // the Soldiers first, then the hand-size discard
    s.prefer_most(true);
    s.run_both([&[Summon(egg), EndTurn, Chain(egg)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", egg), 1, "Tributed: {}", s.context());
    assert_eq!(s.count(0, "mzone", GIANT_SOLDIER), 3, "{}", s.context());
}

/// Reptia Egg: the monsters are banished in the End Phase of that turn.
#[test]
fn reptia_egg_banishes_its_monsters_in_the_end_phase() {
    let egg = card("Reptia Egg");
    let Some(mut s) = field(&buried(&[deck(0, FILLER), hand(0, egg), deck(0, GIANT_SOLDIER), deck(0, GIANT_SOLDIER), deck(0, GIANT_SOLDIER)])) else { return };
    s.prefer(&[(0, GIANT_SOLDIER), (0, FILLER)]); // the Soldiers first, then the hand-size discard
    s.prefer_most(true);
    s.run_both([&[Summon(egg), EndTurn, Chain(egg), EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", GIANT_SOLDIER), s.count(0, "mzone", GIANT_SOLDIER)), (3, 0), "{}", s.context());
}

/// Reptia Egg: "Cannot be destroyed by battle." Warwolf (2000) attacks the Egg (0/0): it stays.
#[test]
fn reptia_egg_survives_battle() {
    let egg = card("Reptia Egg");
    let Some(mut s) = field(&[mon(0, egg), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", egg), s.count(0, "grave", egg)), (1, 0), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Rose Bell of Revelation
// ---------------------------------------------------------------------------------------------------------------

/// Rose Bell of Revelation: "Add 1 Plant monster with 2400 or more ATK from your Deck to your hand." Gigaplant (2400).
#[test]
fn rose_bell_of_revelation_adds_a_strong_plant_from_the_deck() {
    let (bell, gigaplant) = (card("Rose Bell of Revelation"), card("Gigaplant"));
    let Some(mut s) = field(&buried(&[hand(0, bell), deck(0, gigaplant)])) else { return };
    s.run(&[Activate(bell)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", gigaplant), 1, "{}", s.context());
}

/// Rose Bell of Revelation: "You can banish this card from your GY; Special Summon 1 Plant monster with 2400 or more ATK from
/// your hand."
#[test]
fn rose_bell_of_revelation_banishes_itself_to_summon_a_strong_plant_from_the_hand() {
    let (bell, gigaplant) = (card("Rose Bell of Revelation"), card("Gigaplant"));
    let Some(mut s) = field(&[grave(0, bell), hand(0, gigaplant)]) else { return };
    s.run(&[Activate(bell)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", gigaplant), s.count(0, "removed", bell)), (1, 1), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Snyffus
// ---------------------------------------------------------------------------------------------------------------

/// Snyffus: "When a Plant-Type monster(s) on the field is destroyed while this card is in the Graveyard, you can Special Summon this
/// card from the Graveyard. If you do, remove this card from play when it is removed from the field." Team 1's Dark Hole destroys
/// Mushroom Man (Plant): Snyffus returns; a second Dark Hole destroys it again and it is banished.
#[test]
fn snyffus_returns_from_the_graveyard_when_a_plant_is_destroyed_and_is_banished_when_it_leaves() {
    let (snyffus, plant) = (card("Snyffus"), card("Mushroom Man"));
    let Some(mut s) = field(&[grave(0, snyffus), mon(0, plant), hand(1, DARK_HOLE), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Chain(snyffus)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", snyffus), s.count(0, "grave", plant)), (1, 1), "{}", s.context());
    s.run_both([&[], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", snyffus), s.count(0, "grave", snyffus)), (1, 0), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Six Strike - Thunder Blast
// ---------------------------------------------------------------------------------------------------------------

/// Six Strike - Thunder Blast (a Normal Trap): "Remove 1 Bushido Counter from your side of the field to activate 1 of these effects.
/// ● Target 1 monster your opponent controls; destroy that target." The Counter comes from Gateway of the Six, which gets one when
/// The Six Samurai - Irou is Normal Summoned; the Trap, Set, is activated in turn 3 and Warwolf is destroyed.
#[test]
fn six_strike_thunder_blast_destroys_a_monster_for_a_bushido_counter() {
    let (strike, gateway, irou) = (card("Six Strike - Thunder Blast"), card("Gateway of the Six"), card("The Six Samurai - Irou"));
    let Some(mut s) = field(&[set(0, strike), faceup(0, gateway), hand(0, irou), mon(1, WARWOLF), mon(1, FILLER)]) else { return };
    s.prefer(&[(1, WARWOLF)]);
    s.run(&[Summon(irou), EndTurn, Activate(strike)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", WARWOLF), s.count(1, "mzone", FILLER)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "grave", strike), 1, "{}", s.context());
}

/// Six Strike - Thunder Blast: "● Target 1 card your opponent controls; return that target to the hand." Warwolf returns to team 1's
/// hand, not the Graveyard.
#[test]
fn six_strike_thunder_blast_returns_a_card_to_the_hand_for_a_bushido_counter() {
    let (strike, gateway, irou) = (card("Six Strike - Thunder Blast"), card("Gateway of the Six"), card("The Six Samurai - Irou"));
    let Some(mut s) = field(&[set(0, strike), faceup(0, gateway), hand(0, irou), mon(1, WARWOLF), mon(1, FILLER)]) else { return };
    s.prefer(&[(1, WARWOLF)]);
    s.choose_options(&[1]);
    s.run(&[Summon(irou), EndTurn, Activate(strike)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "hand", WARWOLF), s.count(1, "mzone", WARWOLF), s.count(1, "grave", WARWOLF)), (1, 0, 0), "{}", s.context());
}

/// Six Strike - Thunder Blast: without a Bushido Counter it can't be activated.
#[test]
fn six_strike_thunder_blast_needs_a_bushido_counter() {
    let strike = card("Six Strike - Thunder Blast");
    let Some(mut s) = field(&[set(0, strike), mon(1, WARWOLF)]) else { return };
    assert!(s.run(&[EndTurn, Activate(strike)]).is_err(), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Skull Meister
// ---------------------------------------------------------------------------------------------------------------

/// Skull Meister: "When a card effect is activated in your opponent's GY (Quick Effect): You can send this card from your hand to
/// the GY; negate that effect." Team 1 banishes Ghost Sleeper from its Graveyard to return Temple of Skulls (the banish is a cost):
/// Skull Meister negates it, so the Temple stays banished.
#[test]
fn skull_meister_negates_an_effect_activated_in_the_opponents_graveyard() {
    let (meister, sleeper, temple) = (card("Skull Meister"), card("Ghost Sleeper, the Underworld Princess"), card("Temple of Skulls"));
    let Some(mut s) = field(&[hand(0, meister), grave(1, sleeper), banished(1, temple)]) else { return };
    s.run_both([&[Chain(meister)], &[Activate(sleeper)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", meister), 1, "{}", s.context());
    assert_eq!((s.count(1, "removed", temple), s.count(1, "hand", temple)), (1, 0), "negated: {}", s.context());
    assert_eq!(s.count(1, "removed", sleeper), 1, "the cost was paid: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The Ice-Bound God
// ---------------------------------------------------------------------------------------------------------------

/// The Ice-Bound God (a Normal Trap): "If 2 or more WATER monsters are on the field: Target 1 face-up monster your opponent controls; that face-up
/// monster cannot attack, also its effects are negated." With two Water Omotics on the field, Urubonus' 300 loss for Warwolf is
/// negated (2000 again) and Urubonus can't attack.
#[test]
fn the_ice_bound_god_negates_a_monster_and_stops_its_attack() {
    let (god, omotics, urubonus) = (card("The Ice-Bound God"), card("Water Omotics"), card("Urubonus, the Avatar of Malice"));
    let Some(mut s) = field(&[set(0, god), mon(0, omotics), mon(0, omotics), mon(0, WARWOLF), mon(1, urubonus)]) else { return };
    assert_eq!(s.attack_of(0, WARWOLF), Some(1700), "before: {}", s.context());
    s.prefer(&[(1, urubonus)]);
    s.run(&[EndTurn, Activate(god)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, WARWOLF), Some(2000), "Urubonus' effect negated: {}", s.context());
    assert!(s.run_both([&[EndTurn], &[Attack(urubonus)]]).is_err(), "it can't attack: {}", s.context());
    assert_eq!(s.lp(0), 8000, "{}", s.context());
    let Some(mut control) = field(&[mon(0, omotics), mon(0, omotics), mon(0, WARWOLF), mon(1, urubonus)]) else { return };
    control.run_both([&[EndTurn], &[Attack(urubonus)]]).unwrap();
    assert!(control.lp(0) < 8000, "the control: Urubonus attacks without the God: {}", control.context());
}

/// The Ice-Bound God: with fewer than 2 WATER monsters on the field it can't be activated.
#[test]
fn the_ice_bound_god_needs_two_water_monsters() {
    let (god, omotics) = (card("The Ice-Bound God"), card("Water Omotics"));
    let Some(mut s) = field(&[set(0, god), mon(0, omotics), mon(1, WARWOLF)]) else { return };
    assert!(s.run(&[EndTurn, Activate(god)]).is_err(), "{}", s.context());
}

/// The Ice-Bound God: "If a Level 5 or higher WATER monster(s) is Normal or Special Summoned to your field, while this card is in
/// your GY: You can Set this card, but banish it when it leaves the field." Monster Reborn brings back The Legendary Fisherman
/// (Level 5): the God is Set from the Graveyard.
#[test]
fn the_ice_bound_god_sets_itself_when_a_level_5_water_monster_is_summoned() {
    let (god, fisherman) = (card("The Ice-Bound God"), card("The Legendary Fisherman"));
    let Some(mut s) = field(&[grave(0, god), grave(0, fisherman), hand(0, MONSTER_REBORN)]) else { return };
    s.prefer(&[(0, fisherman)]);
    s.run(&[Activate(MONSTER_REBORN), Chain(god)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", fisherman), 1, "{}", s.context());
    assert_eq!((s.count(0, "szone", god), s.count(0, "grave", god)), (1, 0), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Viper's Grudge
// ---------------------------------------------------------------------------------------------------------------

/// Viper's Grudge (a Continuous Trap): "Non-Reptile monsters you control cannot attack, also you cannot activate their effects."
/// Warwolf can't attack with it face-up; Armored Lizard (a Reptile) can.
#[test]
fn vipers_grudge_stops_non_reptiles_from_attacking() {
    let (grudge, lizard) = (card("Viper's Grudge"), card("Armored Lizard"));
    let Some(mut s) = field(&[faceup(0, grudge), mon(0, WARWOLF)]) else { return };
    assert!(s.run(&[Attack(WARWOLF)]).is_err(), "{}", s.context());
    let Some(mut s) = field(&[faceup(0, grudge), mon(0, lizard)]) else { return };
    s.run(&[Attack(lizard)]).unwrap();
    clean(&s);
    assert!(s.lp(1) < 8000, "the Reptile attacked: {}", s.context());
}

/// Viper's Grudge: "If a face-up Reptile monster(s) you control is destroyed by battle or sent to the GY: You can Special Summon 1
/// Level 4 or lower Reptile monster from your Deck." Flagged "promised SPECIAL_SUMMON never done": it needs a Reptile of the
/// player's destroyed while the Trap is face-up and another in the Deck, and the fuzz's Decks had no second Reptile. Warwolf destroys
/// Armored Lizard in battle: the Lizard of the Deck is Special Summoned.
#[test]
fn vipers_grudge_summons_a_reptile_when_one_is_destroyed_by_battle() {
    let (grudge, lizard) = (card("Viper's Grudge"), card("Armored Lizard"));
    let Some(mut s) = field(&buried(&[faceup(0, grudge), mon(0, lizard), deck(0, lizard), mon(1, WARWOLF)])) else { return };
    s.run_both([&[Chain(grudge)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", lizard), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", lizard), 1, "the Deck's Lizard: {}", s.context());
}

/// Viper's Grudge: the same Special Summon when the Reptile is sent to the Graveyard otherwise: Dark Hole destroys Armored Lizard
/// (and Warwolf of team 1) and the Deck's Lizard is Special Summoned.
#[test]
fn vipers_grudge_summons_a_reptile_when_one_is_sent_to_the_graveyard_by_an_effect() {
    let (grudge, lizard) = (card("Viper's Grudge"), card("Armored Lizard"));
    let Some(mut s) = field(&buried(&[faceup(0, grudge), mon(0, lizard), deck(0, lizard), hand(1, DARK_HOLE)])) else { return };
    s.run_both([&[Chain(grudge)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", lizard), s.count(0, "mzone", lizard)), (1, 1), "{}", s.context());
}

/// Viper's Grudge: "If this card is destroyed in the Spell & Trap Zone: You can return all your banished Reptile monsters to your
/// GY." Mystical Space Typhoon destroys it: the two banished Reptiles go to the Graveyard (a Warwolf stays banished).
#[test]
fn vipers_grudge_returns_banished_reptiles_to_the_graveyard_when_destroyed() {
    let (grudge, lizard, viper) = (card("Viper's Grudge"), card("Armored Lizard"), card("Poisonous Viper"));
    let Some(mut s) = field(&[faceup(0, grudge), banished(0, lizard), banished(0, viper), banished(0, WARWOLF), hand(1, MST)]) else { return };
    s.run_both([&[Chain(grudge)], &[Activate(MST)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", lizard), s.count(0, "grave", viper), s.count(0, "removed", WARWOLF)), (1, 1, 1), "{}", s.context());
    assert_eq!((s.count(0, "grave", grudge), s.count(0, "removed", lizard)), (1, 0), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Votis
// ---------------------------------------------------------------------------------------------------------------

/// Votis: "When this card is Normal Summoned: You can excavate the top 3 cards of your Deck, and if you do, you can banish 1
/// excavated monster to add 1 monster with its same name to your hand, from either your Deck or the other excavated cards, also
/// shuffle the rest into the Deck." Flagged "promised REMOVE/TOHAND/SEARCH never done in 14 resolutions": the banish is a second,
/// optional question and needs a monster of the three with a second copy anywhere in the remaining Deck. In the old pool,
/// the random player declined the one eligible choice in a 16-duel replay. Two Giant Soldiers of Stone on top guarantee a target.
#[test]
fn votis_banishes_an_excavated_monster_and_adds_a_copy() {
    let votis = card("Votis");
    let Some(mut s) = field(&buried(&[deck(0, FILLER), hand(0, votis), deck(0, GIANT_SOLDIER), deck(0, GIANT_SOLDIER)])) else { return };
    s.prefer(&[(0, GIANT_SOLDIER), (0, FILLER)]); // the Soldier is the one banished and searched (an Imp has copies too)
    s.run(&[Summon(votis), Chain(votis)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", GIANT_SOLDIER), s.count(0, "hand", GIANT_SOLDIER)), (1, 1), "{}", s.context());
}

/// Votis: the same with a Deck of nothing but Feral Imps (a controlled fixture, not a random fuzz Deck): an Imp is banished and another added.
#[test]
fn votis_works_on_a_deck_of_identical_monsters() {
    let votis = card("Votis");
    let Some(mut s) = field(&[hand(0, votis)]) else { return };
    let hand_before = hand_len(&s, 0);
    s.run(&[Summon(votis), Chain(votis)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", FILLER), 1, "{}", s.context());
    assert_eq!(hand_len(&s, 0), hand_before, "the Summon left the hand, the Imp came in: {}", s.context());
}

/// Votis: "Once per turn, during the End Phase, if this card is in your GY because it was sent there this turn after being Normal
/// Summoned/Set: You can excavate the top 3 cards of your Deck, and if you do, place them on top of the Deck in any order." Dark
/// Hole destroys Votis right after its Summon: the End Phase effect asks its player for the order of the three cards (the order
/// itself is not visible to the client, the Deck keeps its size).
#[test]
fn votis_sorts_the_top_of_the_deck_in_the_end_phase_when_it_was_destroyed_the_turn_it_was_summoned() {
    let votis = card("Votis");
    let Some(mut s) = field(&buried(&[hand(0, votis), hand(0, DARK_HOLE), mon(1, FILLER)])) else { return };
    s.run(&[Summon(votis), Activate(DARK_HOLE), Chain(votis), EndTurn]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", votis), 1, "{}", s.context());
    assert!(s.prompts.contains(&(0, msg::SORT_CARD)), "the three cards were put in order: {:?}", s.prompts);
}

// ---------------------------------------------------------------------------------------------------------------
// Red Lotus King, Flame Crime: the opponent's Special Summoned monster
// ---------------------------------------------------------------------------------------------------------------

/// Red Lotus King: "...or your opponent controls a Special Summoned monster": team 1's Monster Reborn brings Warwolf back in its
/// own Main Phase; the King answers from team 0's hand and its own Special Summon burns 400 (itself, one FIRE monster).
#[test]
fn red_lotus_king_answers_the_opponents_special_summon() {
    let king = card("Red Lotus King, Flame Crime");
    let Some(mut s) = field(&[hand(0, king), hand(1, MONSTER_REBORN), grave(1, WARWOLF)]) else { return };
    s.prefer(&[(1, WARWOLF), (0, FILLER), (1, FILLER)]);
    s.run_both([&[EndTurn], &[]]).unwrap();
    s.run_both([&[Chain(king), Chain(king)], &[Activate(MONSTER_REBORN)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", WARWOLF), 1, "{}", s.context());
    assert_eq!((s.count(0, "mzone", king), s.count(0, "hand", king)), (1, 0), "{}", s.context());
    assert_eq!(s.lp(1), 7600, "{}", s.context());
}

/// Votis: the End Phase effect puts the three excavated cards back "in any order". The prompt lists them top first (Warwolf,
/// Giant Soldier, Psychic Commander in some order); answered with the reverse order, the card that was third is drawn in team 0's
/// next Draw Phase, and with the engine's own order (the control) the one that was first.
#[test]
fn votis_puts_the_excavated_cards_back_in_the_order_chosen() {
    use yo3_server::ocg::Response;
    let votis = card("Votis");
    let trio = [WARWOLF, GIANT_SOLDIER, PSYCHIC_COMMANDER];
    let spawns = buried(&[deck(0, trio[0]), deck(0, trio[1]), deck(0, trio[2]), hand(0, votis), hand(0, DARK_HOLE), mon(1, FILLER)]);
    let drawn = |order: Option<serde_json::Value>| -> (Vec<u64>, Vec<u16>) {
        let mut s = field(&spawns).unwrap();
        s.decline(&[votis]); // the Summon's excavation is left alone: the three cards on top stay the three on top
        s.run_to(&[Summon(votis), Activate(DARK_HOLE), Chain(votis), EndTurn], |p| p["type"] == msg::SORT_CARD).unwrap();
        let listed: Vec<u64> = s.prompt()["cards"].as_array().unwrap().iter().map(|c| c["cid"].as_u64().unwrap()).collect();
        s.respond(Response::Sort(order).json()).unwrap();
        s.run_both([&[], &[EndTurn]]).unwrap();
        clean(&s);
        assert_eq!(s.count(0, "grave", votis), 1, "{}", s.context());
        (listed, trio.into_iter().filter(|c| s.count(0, "hand", *c) == 1).collect())
    };
    let (listed, kept) = drawn(None);
    assert_eq!(kept.len(), 1, "one of the three is the turn's draw: {kept:?}");
    assert_eq!(listed.len(), 3, "{listed:?}");
    assert_eq!(u64::from(kept[0]), listed[0], "the engine's own order keeps the first on top: {listed:?}");
    let (listed2, reversed) = drawn(Some(serde_json::json!([2, 1, 0])));
    assert_eq!(listed2, listed, "the same duel, the same top three");
    assert_eq!(reversed.len(), 1, "{reversed:?}");
    assert_eq!(u64::from(reversed[0]), listed[2], "the reverse order puts the third on top: {listed:?}");
}
