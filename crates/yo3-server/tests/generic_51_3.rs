//! Batch 51, group 3 (rows 7973-7996 of engine/added/cards.tsv: the printed cards of the era in no archetype): 17 cards, chosen as
//! the signature cards (Maxx "C" and Droll & Lock Bird, the hand traps; Psychic Nightmare and Vortex the Whirlwind, the Synchros;
//! The Grand Jupiter, The Blazing Mars, The Despair Uranus, The Tripper Mercury, Queen Butterfly Danaus, Chaos Hunter), the Token
//! maker (Division, in its printed and its anime version), a seeded 30% sample (`random.Random(51)`: Psi-Blocker, Esper Girl,
//! Mental Seeker, Silent Psychic Wizard, Mischief of the Yokai, Super Rush Recklessly) and every effect of each. Printed cards,
//! anime off (`Scenario::start_field`), except Division's anime version (`Scenario::start_anime_field`); each effect goes through
//! the real core with both seats' client models checked after every step.
//! Later additions: the effects the first pass left untested. Droll & Lock Bird's Draw Phase exception (no chance in the Draw Phase,
//! the lock over with the turn), Psi-Blocker's other restrictions (a declared monster can't attack, change position or be Synchro
//! Material) and Queen Butterfly Danaus' negated revivals (Leghul loses its direct attack).
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_HOLE: u16 = 4342;
const MST: u16 = 4909; // Mystical Space Typhoon
const POT_OF_GREED: u16 = 4844;
const MONSTER_REBORN: u16 = 4842;
const SOUL_RELEASE: u16 = 4857; // targets up to 5 monsters in either Graveyard and banishes them
const DIMENSION_FUSION: u16 = 5906; // pays 2000 LP: each player Special Summons their banished monsters
const HARPIE_LADY: u16 = 4068; // a Level 4 Winged Beast
const GUSTO_EGUL: &str = "Gusto Egul"; // a Level 1 Winged Beast Tuner
const PSYCHIC_COMMANDER: u16 = 7718; // a Level 3 Psychic Tuner
const WATTSYCHIC_FIGHTER: u16 = 11206; // a Level 3 Psychic
const MIND_MASTER: u16 = 7714; // a Level 1 Psychic Tuner
const DIG_BEAK: u16 = 4165; // a Level 2 Beast
const LEVEL_LIMIT_AREA_B: u16 = 6054; // a Continuous Spell
const MINOR_GOBLIN_OFFICIAL: u16 = 4949; // a Continuous Trap
const PETIT_MOTH: u16 = 4284; // a Level 1 Insect
const BASIC_INSECT: u16 = 4056; // a Level 2 Insect
const KATTAPILLAR: u16 = 4505; // a Level 1 Insect
const GOYO: u16 = 7736; // Goyo Guardian: a Level 6 Synchro (the override lets it take any Tuner)

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn up(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }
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

/// The cards in a team's hand.
fn hand_size(s: &Scenario, team: usize) -> usize { s.state()[team]["hand"].as_array().map_or(0, Vec::len) }

/// Whether the prompt now asked offers this card among its activations / Normal Summons.
fn offers(s: &Scenario, list: &str, cid: u16) -> bool {
    s.prompt()[list].as_array().is_some_and(|v| v.iter().any(|c| c["cid"] == cid))
}

// ---------------------------------------------------------------------------------------------------------------
// Synchro Monsters
// ---------------------------------------------------------------------------------------------------------------

/// Psychic Nightmare: "1 Tuner + 1 or more non-Tuner Psychic-Type monsters". Psychic Commander (Tuner, Level 3) and Wattsychic
/// Fighter (Level 3) make the Level 6 Synchro Monster.
#[test]
fn psychic_nightmare_is_synchro_summoned_from_a_psychic_tuner_and_a_psychic() {
    let nightmare = card("Psychic Nightmare");
    let Some(mut s) = field_extra(&[nightmare], &[mon(0, PSYCHIC_COMMANDER), mon(0, WATTSYCHIC_FIGHTER)]) else { return };
    s.prefer(&[(0, PSYCHIC_COMMANDER), (0, WATTSYCHIC_FIGHTER)]);
    s.prefer_most(true);
    s.run(&[SpSummon(nightmare)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", nightmare), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", PSYCHIC_COMMANDER), s.count(0, "grave", WATTSYCHIC_FIGHTER)), (1, 1), "{}", s.context());
    assert_eq!((s.attack_of(0, nightmare), s.level_of(0, nightmare)), (Some(2400), Some(6)), "{}", s.context());
}

/// Psychic Nightmare: "Once per turn, during your Main Phase, you can pick 1 random card in your opponent's hand and call what type
/// of card it is (Monster, Spell or Trap). If you call it right, this card gains 1000 ATK until your opponent's End Phase." Team
/// 1's hand holds only Monsters (Feral Imps): calling Monster gives 3400 ATK.
#[test]
fn psychic_nightmare_gains_1000_atk_for_a_right_call() {
    let nightmare = card("Psychic Nightmare");
    let Some(mut s) = field(&[mon(0, nightmare)]) else { return };
    s.choose_options(&[0]); // Monster
    s.run(&[Activate(nightmare)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, nightmare), Some(3400), "Monster was right: {}", s.context());
}

/// Psychic Nightmare: the same effect with the wrong call (Spell against a hand of Monsters) leaves the ATK alone.
#[test]
fn psychic_nightmare_gains_nothing_for_a_wrong_call() {
    let nightmare = card("Psychic Nightmare");
    let Some(mut s) = field(&[mon(0, nightmare)]) else { return };
    s.choose_options(&[1]); // Spell
    s.run(&[Activate(nightmare)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, nightmare), Some(2400), "Spell was wrong: {}", s.context());
}

/// Vortex the Whirlwind: "1 Tuner + 1 or more non-Tuner Winged Beast-Type monsters". Gusto Egul (Tuner, Level 1) and Harpie Lady
/// (Level 4) make the Level 5 Synchro Monster.
#[test]
fn vortex_the_whirlwind_is_synchro_summoned_from_a_winged_beast_tuner_and_a_winged_beast() {
    let vortex = card("Vortex the Whirlwind");
    let egul = card(GUSTO_EGUL);
    let Some(mut s) = field_extra(&[vortex], &[mon(0, egul), mon(0, HARPIE_LADY)]) else { return };
    s.prefer(&[(0, egul), (0, HARPIE_LADY)]);
    s.prefer_most(true);
    s.run(&[SpSummon(vortex)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", vortex), s.count(0, "grave", egul), s.count(0, "grave", HARPIE_LADY)), (1, 1, 1), "{}", s.context());
    assert_eq!((s.attack_of(0, vortex), s.level_of(0, vortex)), (Some(2100), Some(5)), "{}", s.context());
}

/// Vortex the Whirlwind: "When this card is destroyed by battle and sent to the Graveyard, you can Special Summon 1 Level 4 or
/// lower Winged Beast-Type monster from your Deck." Team 1's Warwolf (2000) destroys it in Defense Position (700): Harpie Lady
/// comes from the Deck.
#[test]
fn vortex_the_whirlwind_brings_a_winged_beast_when_destroyed_by_battle() {
    let vortex = card("Vortex the Whirlwind");
    let Some(mut s) = field(&buried(&[def(0, vortex), mon(1, WARWOLF), deck(0, HARPIE_LADY)])) else { return };
    s.run_both([&[EndTurn, Chain(vortex)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", vortex), s.count(0, "mzone", vortex)), (1, 0), "{}", s.context());
    assert_eq!(s.count(0, "mzone", HARPIE_LADY), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Hand traps
// ---------------------------------------------------------------------------------------------------------------

/// Maxx "C": "(Quick Effect): You can send this card from your hand to the GY; this turn, each time your opponent Special Summons a
/// monster(s), immediately draw 1 card." Team 1's Monster Reborn Special Summons Warwolf: team 0, which sent Maxx "C" in response,
/// draws 1 card and ends with the hand it started with (Maxx "C" out, one card in).
#[test]
fn maxx_c_draws_a_card_when_the_opponent_special_summons() {
    let maxx = card("Maxx \"C\"");
    let Some(mut s) = field(&[hand(0, maxx), hand(1, MONSTER_REBORN), grave(1, WARWOLF)]) else { return };
    s.prefer(&[(1, WARWOLF), (0, FILLER)]);
    s.run_both([&[EndTurn], &[]]).unwrap();
    let before = hand_size(&s, 0);
    let deck_before = s.state()[0]["deck"].as_u64().unwrap_or(0);
    s.run_both([&[Chain(maxx)], &[Activate(MONSTER_REBORN)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", maxx), 1, "{}", s.context());
    assert_eq!(s.count(1, "mzone", WARWOLF), 1, "Monster Reborn resolved: {}", s.context());
    assert_eq!(hand_size(&s, 0), before, "-1 for Maxx \"C\", +1 for the draw: {}", s.context());
    assert_eq!(s.state()[0]["deck"].as_u64().unwrap_or(0), deck_before - 1, "{}", s.context());
}

/// Droll & Lock Bird: "If a card(s) is added from the Main Deck to your opponent's hand, except during the Draw Phase (Quick
/// Effect): You can send this card from your hand to the GY; for the rest of this turn, cards cannot be added from either player's
/// Main Deck to the hand." Team 1's Pot of Greed draws 2; Droll & Lock Bird answers and team 1's second Pot of Greed can no longer
/// be activated (without Droll & Lock Bird it can).
#[test]
fn droll_and_lock_bird_stops_the_cards_a_deck_adds_to_the_hand() {
    let droll = card("Droll & Lock Bird");
    let Some(mut s) = field(&[hand(0, droll), hand(1, POT_OF_GREED), hand(1, POT_OF_GREED)]) else { return };
    s.run_both([&[EndTurn, Chain(droll)], &[Activate(POT_OF_GREED)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", droll), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", POT_OF_GREED), 1, "{}", s.context());
    assert!(!offers(&s, "activates", POT_OF_GREED), "the second Pot of Greed cannot draw: {}", s.context());

    let Some(mut s) = field(&[hand(1, POT_OF_GREED), hand(1, POT_OF_GREED)]) else { return };
    s.run_both([&[EndTurn], &[Activate(POT_OF_GREED)]]).unwrap();
    assert!(offers(&s, "activates", POT_OF_GREED), "the control: the second Pot of Greed may be activated: {}", s.context());
}

/// Droll & Lock Bird: "...except during the Draw Phase". Team 1's draw for its turn adds a card from the Deck to its hand and gives
/// Droll & Lock Bird no chance (team 1's first prompt is its Main Phase, Droll still in team 0's hand); its Pot of Greed in the Main
/// Phase does, and the lock then ends with the turn: team 0's own draw in its next Draw Phase still works.
#[test]
fn droll_and_lock_bird_lets_the_draw_phase_draw_through_and_ends_with_the_turn() {
    let droll = card("Droll & Lock Bird");
    let Some(mut s) = field(&[hand(0, droll), hand(1, POT_OF_GREED)]) else { return };
    let (deck0, deck1) = (s.state()[0]["deck"].as_u64().unwrap(), s.state()[1]["deck"].as_u64().unwrap());
    let team1_idle = |p: &serde_json::Value| p["player"] == 1 && p["type"] == 11;
    let droll_chance = |p: &serde_json::Value| p["type"] == 8 && p["selects"].as_array().is_some_and(|v| v.iter().any(|c| c["cid"] == droll));
    s.run_to(&[EndTurn], |p| team1_idle(p) || droll_chance(p)).unwrap();
    clean(&s);
    assert!(team1_idle(s.prompt()), "no chance for Droll & Lock Bird in the Draw Phase: {}", s.context());
    assert_eq!(s.state()[1]["deck"].as_u64().unwrap(), deck1 - 1, "team 1 drew: {}", s.context());
    assert_eq!(s.count(0, "hand", droll), 1, "{}", s.context());

    s.run_both([&[Chain(droll)], &[Activate(POT_OF_GREED)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", droll), 1, "the Pot's draw, in the Main Phase, answered: {}", s.context());
    assert_eq!(s.state()[1]["deck"].as_u64().unwrap(), deck1 - 3, "the Pot's two cards were already drawn: {}", s.context());

    // Past the End Phase the lock is over: team 0 draws in its next Draw Phase.
    let hand0 = hand_size(&s, 0);
    s.run_both([&[], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.state()[0]["deck"].as_u64().unwrap(), deck0 - 1, "team 0's draw went through: {}", s.context());
    assert_eq!(hand_size(&s, 0), hand0 + 1, "{}", s.context());
}

/// Chaos Hunter: "When your opponent Special Summons a monster (except during the Damage Step): You can discard 1 card; Special
/// Summon this card from your hand." Team 1's Monster Reborn Special Summons Warwolf: Chaos Hunter comes from team 0's hand
/// and a Feral Imp is discarded.
#[test]
fn chaos_hunter_comes_out_when_the_opponent_special_summons() {
    let hunter = card("Chaos Hunter");
    let Some(mut s) = field(&[hand(0, hunter), hand(1, MONSTER_REBORN), grave(1, WARWOLF)]) else { return };
    s.prefer(&[(1, WARWOLF), (0, FILLER)]);
    s.run_both([&[EndTurn], &[]]).unwrap();
    let imps = s.count(0, "grave", FILLER);
    s.run_both([&[Chain(hunter)], &[Activate(MONSTER_REBORN)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", hunter), s.count(0, "hand", hunter)), (1, 0), "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), imps + 1, "one card was discarded: {}", s.context());
    assert_eq!(s.count(1, "mzone", WARWOLF), 1, "{}", s.context());
}

/// Chaos Hunter: "Your opponent cannot banish cards." Team 1's Soul Release, which banishes Warwolf from team 0's Graveyard, can be
/// activated without Chaos Hunter and cannot with it on the field.
#[test]
fn chaos_hunter_stops_the_opponent_from_banishing() {
    let hunter = card("Chaos Hunter");
    let Some(mut s) = field(&[grave(0, WARWOLF), hand(1, SOUL_RELEASE)]) else { return };
    s.run_both([&[EndTurn], &[]]).unwrap();
    assert!(offers(&s, "activates", SOUL_RELEASE), "the control: Soul Release is on offer: {}", s.context());
    let Some(mut s) = field(&[mon(0, hunter), grave(0, WARWOLF), hand(1, SOUL_RELEASE)]) else { return };
    s.run_both([&[EndTurn], &[]]).unwrap();
    assert!(!offers(&s, "activates", SOUL_RELEASE), "Chaos Hunter forbids banishing: {}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Level 8 Tribute Monsters
// ---------------------------------------------------------------------------------------------------------------

/// The Despair Uranus: "When this card is Tribute Summoned while you control no Spells/Traps: You can activate this effect; your
/// opponent declares either Continuous Spell or Continuous Trap, then you Set 1 card of that type directly from your Deck." The
/// opponent's first choice (Continuous Spell) Sets Level Limit - Area B.
#[test]
fn the_despair_uranus_sets_the_continuous_spell_the_opponent_declares() {
    let uranus = card("The Despair Uranus");
    let Some(mut s) = field(&buried(&[hand(0, uranus), mon(0, FILLER), mon(0, FILLER), deck(0, LEVEL_LIMIT_AREA_B), deck(0, MINOR_GOBLIN_OFFICIAL)]))
    else { return };
    s.choose_options(&[0]);
    s.run(&[Summon(uranus), Chain(uranus)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", uranus), 1, "{}", s.context());
    assert_eq!((s.count(0, "szone", LEVEL_LIMIT_AREA_B), s.count(0, "szone", MINOR_GOBLIN_OFFICIAL)), (1, 0), "{}", s.context());
}

/// The Despair Uranus: the same Tribute Summon with the opponent declaring Continuous Trap Sets Minor Goblin Official instead.
#[test]
fn the_despair_uranus_sets_the_continuous_trap_the_opponent_declares() {
    let uranus = card("The Despair Uranus");
    let Some(mut s) = field(&buried(&[hand(0, uranus), mon(0, FILLER), mon(0, FILLER), deck(0, LEVEL_LIMIT_AREA_B), deck(0, MINOR_GOBLIN_OFFICIAL)]))
    else { return };
    s.choose_options(&[1]);
    s.run(&[Summon(uranus), Chain(uranus)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "szone", LEVEL_LIMIT_AREA_B), s.count(0, "szone", MINOR_GOBLIN_OFFICIAL)), (0, 1), "{}", s.context());
}

/// The Despair Uranus: "This card gains 300 ATK for each face-up Spell/Trap you control." One face-up Continuous Spell: 3200.
#[test]
fn the_despair_uranus_gains_300_atk_for_each_face_up_spell_or_trap() {
    let uranus = card("The Despair Uranus");
    let Some(mut s) = field(&[mon(0, uranus), up(0, LEVEL_LIMIT_AREA_B)]) else { return };
    s.run(&[]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, uranus), Some(3200), "{}", s.context());
}

/// The Despair Uranus: "Face-up cards in your Spell & Trap Zone cannot be destroyed by card effects." Team 1's Mystical Space
/// Typhoon targets the face-up Continuous Spell and it stays.
#[test]
fn the_despair_uranus_protects_the_face_up_cards_in_the_spell_and_trap_zone() {
    let uranus = card("The Despair Uranus");
    let Some(mut s) = field(&[mon(0, uranus), up(0, LEVEL_LIMIT_AREA_B), hand(1, MST)]) else { return };
    s.prefer(&[(0, LEVEL_LIMIT_AREA_B)]);
    s.run_both([&[EndTurn], &[Activate(MST)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", LEVEL_LIMIT_AREA_B), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", MST), 1, "{}", s.context());
}

/// The Tripper Mercury: "When this card is Tribute Summoned: You can change all monsters on the field to face-up Attack Position."
/// Tribute Summoned with two Feral Imps, it turns team 1's Defense Position Warwolf face-up Attack.
#[test]
fn the_tripper_mercury_turns_all_monsters_to_attack_position_when_tribute_summoned() {
    let mercury = card("The Tripper Mercury");
    let Some(mut s) = field(&[hand(0, mercury), mon(0, FILLER), mon(0, FILLER), def(1, WARWOLF)]) else { return };
    assert_eq!(s.position_of(1, WARWOLF), Some(4), "the start: {}", s.context());
    s.run(&[Summon(mercury), Chain(mercury)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", mercury), 1, "{}", s.context());
    assert_eq!(s.position_of(1, WARWOLF), Some(1), "face-up Attack Position: {}", s.context());
}

/// The Tripper Mercury: "You can Tribute 3 monsters to Tribute Summon (but not Set) this card. If Summoned this way, while this card
/// is on the field all monsters your opponent controls lose ATK equal to their original ATK." Three Feral Imps tributed, team 1's
/// Warwolf has 0 ATK.
#[test]
fn the_tripper_mercury_takes_the_attack_of_the_opponents_monsters_when_summoned_with_three_tributes() {
    let mercury = card("The Tripper Mercury");
    let Some(mut s) = field(&[hand(0, mercury), mon(0, FILLER), mon(0, FILLER), mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    // Both ways to Summon it are offered at the Summon: the second option is the card's own, with three Tributes.
    s.choose_options(&[1]);
    s.prefer(&[(0, FILLER)]);
    s.prefer_most(true);
    s.run(&[Summon(mercury)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", mercury), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", FILLER), 0, "three Tributes: {}", s.context());
    assert_eq!(s.attack_of(1, WARWOLF), Some(0), "{}", s.context());
}

/// The Tripper Mercury: "This card can make a second attack during each Battle Phase." In turn 3 it destroys both of team 1's Feral
/// Imps in one Battle Phase.
#[test]
fn the_tripper_mercury_attacks_twice() {
    let mercury = card("The Tripper Mercury");
    let Some(mut s) = field(&[mon(0, mercury), mon(1, FILLER), mon(1, FILLER)]) else { return };
    s.run_both([&[EndTurn, Attack(mercury), Attack(mercury)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", FILLER), s.count(1, "mzone", FILLER)), (2, 0), "{}", s.context());
}

/// Queen Butterfly Danaus: "If you control this Normal Summoned/Set card (Quick Effect): You can target up to 3 Level 4 or lower
/// Insect monsters in your GY; change this card's ATK to 0, and if you do, Special Summon those monsters, but their effects are
/// negated." Tribute Summoned with two Feral Imps, she Special Summons the three Insects of the Graveyard and has 0 ATK.
#[test]
fn queen_butterfly_danaus_revives_three_insects_and_loses_her_attack() {
    let queen = card("Queen Butterfly Danaus");
    let Some(mut s) = field(&[hand(0, queen), mon(0, FILLER), mon(0, FILLER), grave(0, PETIT_MOTH), grave(0, BASIC_INSECT), grave(0, KATTAPILLAR)])
    else { return };
    s.prefer(&[(0, FILLER), (0, PETIT_MOTH), (0, BASIC_INSECT), (0, KATTAPILLAR)]);
    s.prefer_most(true);
    s.run(&[Summon(queen), Activate(queen)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", PETIT_MOTH), s.count(0, "mzone", BASIC_INSECT), s.count(0, "mzone", KATTAPILLAR)), (1, 1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, queen), Some(0), "{}", s.context());
}

/// Queen Butterfly Danaus: "...Special Summon those monsters, but their effects are negated." Leghul ("This monster may attack
/// your opponent's Life Points directly") is Special Summoned by her in turn 1; in turn 3's Battle Phase it can attack directly when
/// it was put on the field by hand (the control) and cannot when Queen revived it.
#[test]
fn queen_butterfly_danaus_negates_the_effects_of_the_monsters_she_revives() {
    let (queen, leghul) = (card("Queen Butterfly Danaus"), card("Leghul"));
    let direct = |s: &Scenario| s.prompt()["attacks"].as_array().and_then(|a| a.iter().find(|c| c["cid"] == leghul)).map(|c| c["can_direct"] == true);
    let in_battle = |p: &serde_json::Value| p["type"] == 10;
    let Some(mut s) = field(&[mon(0, leghul), mon(1, FILLER)]) else { return };
    s.run_to(&[EndTurn, Attack(leghul)], in_battle).unwrap();
    assert_eq!(direct(&s), Some(true), "the control: Leghul attacks directly: {}", s.context());

    let Some(mut s) = field(&[hand(0, queen), mon(0, FILLER), mon(0, FILLER), grave(0, leghul), mon(1, FILLER)]) else { return };
    s.prefer(&[(0, FILLER), (0, leghul)]);
    s.run_to(&[Summon(queen), Activate(queen), EndTurn, Attack(leghul)], in_battle).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", leghul), 1, "{}", s.context());
    assert_eq!(direct(&s), Some(false), "Leghul's effect is negated: it can attack, not directly: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Spells
// ---------------------------------------------------------------------------------------------------------------

/// Super Rush Recklessly (a Normal Trap, Set and activated in the next turn): "Target 1 Beast monster you control and 1 monster your opponent controls; destroy the first target, and if
/// you do, shuffle the second target into the Deck." Dig Beak is destroyed and team 1's Warwolf goes into the Deck, not the Graveyard.
#[test]
fn super_rush_recklessly_destroys_a_beast_and_shuffles_an_opponents_monster_into_the_deck() {
    let rush = card("Super Rush Recklessly");
    let Some(mut s) = field(&[hand(0, rush), mon(0, DIG_BEAK), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, DIG_BEAK), (1, WARWOLF)]);
    s.run(&[SetSpell(rush), Activate(rush)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", DIG_BEAK), s.count(0, "mzone", DIG_BEAK)), (1, 0), "{}", s.context());
    assert_eq!((s.count(1, "mzone", WARWOLF), s.count(1, "grave", WARWOLF)), (0, 0), "shuffled into the Deck: {}", s.context());
    assert_eq!(s.count(0, "grave", rush), 1, "{}", s.context());
}

/// Mischief of the Yokai (a Normal Trap, Set and activated in the next turn): "Each face-up monster on the field loses 2 Levels, until the End Phase." Both Warwolves (Level 4) are
/// Level 2.
#[test]
fn mischief_of_the_yokai_lowers_every_monster_by_two_levels() {
    let mischief = card("Mischief of the Yokai");
    let Some(mut s) = field(&[hand(0, mischief), mon(0, WARWOLF), mon(1, FILLER)]) else { return };
    s.run(&[SetSpell(mischief), Activate(mischief)]).unwrap();
    clean(&s);
    assert_eq!((s.level_of(0, WARWOLF), s.level_of(1, FILLER)), (Some(2), Some(2)), "{}", s.context());
    assert_eq!(s.count(0, "grave", mischief), 1, "{}", s.context());
}

/// Mischief of the Yokai: "You can remove from play this card from your Graveyard to select 1 face-up monster, and reduce its Level
/// by 1, until the End Phase." Banished from the Graveyard, it lowers Warwolf to Level 3.
#[test]
fn mischief_of_the_yokai_banishes_itself_from_the_graveyard_to_lower_a_level_by_one() {
    let mischief = card("Mischief of the Yokai");
    let Some(mut s) = field(&[grave(0, mischief), mon(0, WARWOLF)]) else { return };
    s.prefer(&[(0, WARWOLF)]);
    s.run(&[Activate(mischief)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", mischief), 1, "{}", s.context());
    assert_eq!(s.level_of(0, WARWOLF), Some(3), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Psychic monsters
// ---------------------------------------------------------------------------------------------------------------

/// Psi-Blocker: "Once per turn: You can declare 1 card name; until the end of your opponent's next turn, ... They cannot be
/// activated ... They cannot be Summoned or Set." Declaring Dark Hole, which team 1 holds, takes it off team 1's activations
/// (without the declaration it is there).
#[test]
fn psi_blocker_stops_a_declared_card_from_being_activated() {
    let blocker = card("Psi-Blocker");
    let Some(mut s) = field(&[hand(1, DARK_HOLE), mon(1, FILLER)]) else { return };
    s.run_both([&[EndTurn], &[]]).unwrap();
    assert!(offers(&s, "activates", DARK_HOLE), "the control: Dark Hole is on offer: {}", s.context());

    let Some(mut s) = field(&[mon(0, blocker), hand(1, DARK_HOLE), mon(1, FILLER)]) else { return };
    s.declare_card(Some(DARK_HOLE));
    s.run_both([&[Activate(blocker), EndTurn], &[]]).unwrap();
    clean(&s);
    assert!(!offers(&s, "activates", DARK_HOLE), "Dark Hole is declared: {}", s.context());
}

/// Psi-Blocker: declaring a monster name stops it from being Summoned or Set: Warwolf leaves team 1's Normal Summons.
#[test]
fn psi_blocker_stops_a_declared_monster_from_being_summoned() {
    let blocker = card("Psi-Blocker");
    let Some(mut s) = field(&[hand(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[]]).unwrap();
    assert!(offers(&s, "summons", WARWOLF), "the control: Warwolf may be Summoned: {}", s.context());

    let Some(mut s) = field(&[mon(0, blocker), hand(1, WARWOLF)]) else { return };
    s.declare_card(Some(WARWOLF));
    s.run_both([&[Activate(blocker), EndTurn], &[]]).unwrap();
    clean(&s);
    assert!(!offers(&s, "summons", WARWOLF), "Warwolf is declared: {}", s.context());
    assert!(!offers(&s, "monster_sets", WARWOLF), "nor Set: {}", s.context());
}

/// Esper Girl: "When this removed from play card is Special Summoned, remove from play the top card of your Deck, face-down. When
/// this card is sent from the field to the Graveyard, add that removed card to your hand." Dimension Fusion brings her back; the
/// Deck loses its top card; team 1's Dark Hole destroys her and the card returns to the hand.
#[test]
fn esper_girl_banishes_the_top_card_and_returns_it_to_the_hand_when_sent_to_the_graveyard() {
    let esper = card("Esper Girl");
    let Some(mut s) = field(&[banished(0, esper), hand(0, DIMENSION_FUSION), hand(1, DARK_HOLE)]) else { return };
    let (deck, removed) = (s.state()[0]["deck"].as_u64().unwrap(), s.state()[0]["removed"].as_array().map_or(0, Vec::len));
    s.run(&[Activate(DIMENSION_FUSION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", esper), 1, "{}", s.context());
    assert_eq!(s.state()[0]["deck"].as_u64().unwrap(), deck - 1, "the top card left the Deck: {}", s.context());
    assert_eq!(s.state()[0]["removed"].as_array().map_or(0, Vec::len), removed, "Esper Girl out, the card in: {}", s.context());
    let hand_before = hand_size(&s, 0);
    s.run_both([&[EndTurn], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", esper), 1, "{}", s.context());
    assert_eq!(hand_size(&s, 0), hand_before + 1, "the banished card came back: {}", s.context());
    assert_eq!(s.state()[0]["removed"].as_array().map_or(0, Vec::len), removed - 1, "nothing is left banished: {}", s.context());
}

/// Mental Seeker: "When this removed from play card is Special Summoned, reveal the top 3 cards of your opponent's Deck. Choose 1 of
/// those cards and remove it from play. Then, shuffle the others into the Deck." Dimension Fusion brings it back: team 1's Deck loses
/// a card, which is banished.
#[test]
fn mental_seeker_banishes_one_of_the_top_three_cards_of_the_opponents_deck() {
    let seeker = card("Mental Seeker");
    let Some(mut s) = field(&[banished(0, seeker), hand(0, DIMENSION_FUSION)]) else { return };
    let deck = s.state()[1]["deck"].as_u64().unwrap();
    s.run(&[Activate(DIMENSION_FUSION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", seeker), 1, "{}", s.context());
    assert_eq!(s.state()[1]["deck"].as_u64().unwrap(), deck - 1, "{}", s.context());
    assert_eq!(s.count(1, "removed", FILLER), 1, "{}", s.context());
}

/// Silent Psychic Wizard: "When this card is Normal Summoned: You can target 1 Psychic-Type monster in your Graveyard; banish that
/// target. If this card is sent from the field to the Graveyard: Special Summon that monster banished by this effect." Mind Master
/// is banished when she is Summoned and returns when team 1's Dark Hole destroys her.
#[test]
fn silent_psychic_wizard_banishes_a_psychic_and_brings_it_back_when_she_leaves_the_field() {
    let wizard = card("Silent Psychic Wizard");
    let Some(mut s) = field(&[hand(0, wizard), grave(0, MIND_MASTER), hand(1, DARK_HOLE)]) else { return };
    s.run(&[Summon(wizard), Chain(wizard)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", MIND_MASTER), s.count(0, "grave", MIND_MASTER)), (1, 0), "{}", s.context());
    s.run_both([&[EndTurn], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", wizard), 1, "{}", s.context());
    assert_eq!((s.count(0, "mzone", MIND_MASTER), s.count(0, "removed", MIND_MASTER)), (1, 0), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Level 8 monsters of the planets
// ---------------------------------------------------------------------------------------------------------------

/// The Grand Jupiter: "Once per turn: You can discard 2 cards, then target 1 face-up monster your opponent controls; equip that
/// face-up monster to this card. This card gains ATK equal to the combined original ATK of the monsters equipped to it by this
/// effect." Warwolf (2000) is equipped: 4500 ATK, and two cards are discarded.
#[test]
fn the_grand_jupiter_discards_two_cards_to_equip_an_opponents_monster() {
    let jupiter = card("The Grand Jupiter");
    let Some(mut s) = field(&[mon(0, jupiter), mon(1, WARWOLF)]) else { return };
    let (imps, hand) = (s.count(0, "grave", FILLER), hand_size(&s, 0));
    s.run(&[Activate(jupiter)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "szone", WARWOLF), s.count(1, "mzone", WARWOLF)), (1, 0), "equipped, not destroyed: {}", s.context());
    assert_eq!(s.attack_of(0, jupiter), Some(4500), "{}", s.context());
    assert_eq!((s.count(0, "grave", FILLER) - imps, hand - hand_size(&s, 0)), (2, 2), "{}", s.context());
}

/// The Grand Jupiter: "Once per turn, during the End Phase: You can target 1 Monster Card equipped to this card by this card's
/// effect; Special Summon it to your field." At the End Phase the equipped Warwolf comes to team 0's field.
#[test]
fn the_grand_jupiter_summons_the_equipped_monster_in_the_end_phase() {
    let jupiter = card("The Grand Jupiter");
    let Some(mut s) = field(&[mon(0, jupiter), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(jupiter), EndTurn, Chain(jupiter)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", WARWOLF), s.count(0, "szone", WARWOLF)), (1, 0), "{}", s.context());
    assert_eq!(s.attack_of(0, jupiter), Some(2500), "the equip is gone: {}", s.context());
}

/// The Blazing Mars: "While this card is in your hand or GY: You can banish 3 other monsters from your GY; Special Summon this card,
/// also you cannot Special Summon other monsters for the rest of this turn." Three Feral Imps are banished from the Graveyard and
/// Mars comes from the hand; Monster Reborn, with a target in the Graveyard, can no longer be activated.
#[test]
fn the_blazing_mars_banishes_three_monsters_from_the_graveyard_to_special_summon_itself() {
    let mars = card("The Blazing Mars");
    let Some(mut s) = field(&[hand(0, mars), grave(0, FILLER), grave(0, FILLER), grave(0, FILLER), grave(0, WARWOLF), hand(0, MONSTER_REBORN)])
    else { return };
    s.prefer(&[(0, FILLER)]);
    s.prefer_most(true);
    s.run(&[Activate(mars)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", mars), s.count(0, "hand", mars)), (1, 0), "{}", s.context());
    assert_eq!((s.count(0, "removed", FILLER), s.count(0, "grave", WARWOLF)), (3, 1), "{}", s.context());
    assert!(!offers(&s, "activates", MONSTER_REBORN), "no more Special Summons this turn: {}", s.context());
}

/// The Blazing Mars: "During your Main Phase 1: You can send all other monsters you control to the GY; inflict 500 damage to your
/// opponent for each monster sent to the GY." Two Feral Imps are sent: team 1 takes 1000.
#[test]
fn the_blazing_mars_sends_the_other_monsters_to_the_graveyard_for_500_damage_each() {
    let mars = card("The Blazing Mars");
    let Some(mut s) = field(&[mon(0, mars), mon(0, FILLER), mon(0, WARWOLF)]) else { return };
    s.run(&[Activate(mars)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", mars), s.count(0, "grave", FILLER), s.count(0, "grave", WARWOLF)), (1, 1, 1), "{}", s.context());
    assert_eq!(s.lp(1), 7000, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Division
// ---------------------------------------------------------------------------------------------------------------

/// Division: "You can Tribute all face-up "Division(s)" you control: Special Summon up to twice that many "Machine Tokens", and each
/// time 1 is destroyed, your opponent takes 500 damage." One Division, two Tokens declared; team 1's Dark Hole destroys both Tokens
/// and team 1 takes 1000.
#[test]
fn division_makes_two_machine_tokens_that_hurt_the_opponent_when_destroyed() {
    let division = card("Division");
    let token = card("Machine Token");
    let Some(mut s) = field(&[mon(0, division), hand(1, DARK_HOLE)]) else { return };
    s.declare_number(Some(2));
    s.run(&[Activate(division)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", division), s.count(0, "grave", division), s.count(0, "mzone", token)), (0, 1, 2), "{}", s.context());
    assert_eq!((s.attack_of(0, token), s.level_of(0, token)), (Some(200), Some(1)), "{}", s.context());
    s.run_both([&[EndTurn], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", token), 0, "{}", s.context());
    assert_eq!(s.lp(1), 7000, "500 for each of the two Tokens: {}", s.context());
}

/// Division: "If this card is banished: You can target any number of Tokens you control; destroy them." Team 1's Soul Release
/// banishes Division from team 0's Graveyard (it was Tributed) and the two Tokens are destroyed, each for 500 damage.
#[test]
fn division_destroys_the_tokens_when_it_is_banished() {
    let division = card("Division");
    let token = card("Machine Token");
    let Some(mut s) = field(&[mon(0, division), hand(1, SOUL_RELEASE)]) else { return };
    s.declare_number(Some(2));
    s.prefer(&[(0, division), (0, token)]);
    s.prefer_most(true);
    s.run_both([&[Activate(division), EndTurn, Chain(division)], &[Activate(SOUL_RELEASE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", division), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", token), 0, "{}", s.context());
    assert_eq!(s.lp(1), 7000, "{}", s.context());
}

/// Division, its anime version (the pinned unofficial script): "Tribute this card: Special Summon 2 Machine Tokens" of the anime
/// (the Token card the anime's has, 0 ATK and DEF), with anime cards on.
#[test]
fn division_in_the_anime_makes_two_anime_machine_tokens() {
    let division = card("Division");
    let token = card("Machine Token (Manga)");
    let Some(dir) = engine_dir() else { return };
    let decks = [(&[FILLER; 40][..], &[][..]), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_anime_field(&dir, 7, 8000, decks, &[mon(0, division)]).unwrap();
    s.run(&[Activate(division)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", division), s.count(0, "grave", division), s.count(0, "mzone", token)), (0, 1, 2), "{}", s.context());
}

/// Psi-Blocker: "They cannot attack, nor can they change their battle positions." Warwolf of team 1, declared, is on its field in
/// its own turn but has no attack and no position change; without the declaration it has both.
#[test]
fn psi_blocker_stops_a_declared_monster_from_attacking_and_changing_its_position() {
    let blocker = card("Psi-Blocker");
    let Some(mut s) = field(&[mon(0, blocker), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[EndTurn, Attack(WARWOLF)]]).unwrap();
    assert!(s.lp(0) < 8000, "the control: Warwolf attacked: {}", s.context());
    let Some(mut s) = field(&[mon(0, blocker), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[]]).unwrap();
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    assert!(offers(&s, "pos_changes", WARWOLF), "the control: Warwolf may change its position: {}", s.context());

    let Some(mut s) = field(&[mon(0, blocker), mon(1, WARWOLF)]) else { return };
    s.declare_card(Some(WARWOLF));
    let r = s.run_both([&[Activate(blocker), EndTurn], &[Attack(WARWOLF)]]);
    assert!(r.is_err_and(|e| e.contains("can't attack")), "Warwolf is declared: {}", s.context());
    assert_eq!(s.lp(0), 8000, "{}", s.context());

    let Some(mut s) = field(&[mon(0, blocker), mon(1, WARWOLF)]) else { return };
    s.declare_card(Some(WARWOLF));
    s.run_both([&[Activate(blocker), EndTurn], &[]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", WARWOLF), 1, "it stays on the field: {}", s.context());
    assert!(!offers(&s, "pos_changes", WARWOLF), "no position change: {}", s.context());
}

/// Psi-Blocker: "They cannot be used as material for a Special Summon that requires materials." Krebons (Level 2 Tuner) and Warwolf
/// (Level 4) make Goyo Guardian (Level 6) for team 1; with Warwolf declared Goyo Guardian is not on offer.
#[test]
fn psi_blocker_stops_a_declared_monster_from_being_synchro_material() {
    let (blocker, krebons) = (card("Psi-Blocker"), card("Krebons"));
    let spawns = [mon(0, blocker), mon(1, krebons), mon(1, WARWOLF)];
    let Some(mut s) = duel(8000, [&[], &[GOYO]], &spawns) else { return };
    s.run_both([&[EndTurn], &[]]).unwrap();
    assert!(offers(&s, "special_summons", GOYO), "the control: Goyo Guardian is on offer: {}", s.context());

    let Some(mut s) = duel(8000, [&[], &[GOYO]], &spawns) else { return };
    s.declare_card(Some(WARWOLF));
    s.run_both([&[Activate(blocker), EndTurn], &[]]).unwrap();
    clean(&s);
    assert!(!offers(&s, "special_summons", GOYO), "Warwolf is declared: {}", s.context());
}
