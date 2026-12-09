//! Batch 51, group 2 (rows 7942-7971 of engine/added/cards.tsv: the printed cards of the DM/GX/5D's era that are in no archetype,
//! with their Tokens): 17 cards, chosen as the signature cards (Urubonus, Poisonous Viper, Ghost Fusion with the Ghost monsters that
//! search it and the Fusion it brings, Dark Alligator and Dragonecro Nethersoul Dragon), the Token makers (Guivre's Wyvern Token,
//! Dragonecro's Dark Soul Token, Dark Alligator's Alligator Tokens) and a seeded 30% sample (`random.Random(51)`). Printed cards,
//! anime off (`Scenario::start_field`); each effect goes through the real core with both seats' client models checked after every
//! step, so a Token that reaches the field with the wrong stats, or one the client can't follow, fails here. The second half
//! (end of the file) holds the effects first left untested: Urubonus' Tribute of another monster, Dark Alligator's battle
//! destruction and two Tributes, Poisonous Viper's banished branch, Ghost Fusion's Deck and Graveyard materials and Dragonecro's
//! "Must first be Fusion Summoned".
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_HOLE: u16 = 4342;
const MST: u16 = 4909; // Mystical Space Typhoon

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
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

// ---------------------------------------------------------------------------------------------------------------
// Urubonus, the Avatar of Malice
// ---------------------------------------------------------------------------------------------------------------

/// Urubonus: "Monsters your opponent controls lose 300 ATK/DEF." Warwolf (2000/100) has 1700 ATK next to it, and 2000 without.
#[test]
fn urubonus_takes_300_attack_from_the_opponents_monsters() {
    let urubonus = card("Urubonus, the Avatar of Malice");
    let Some(s) = field(&[mon(0, urubonus), mon(1, WARWOLF)]) else { return };
    clean(&s);
    assert_eq!(s.attack_of(1, WARWOLF), Some(1700), "{}", s.context());
    let Some(s) = field(&[mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    assert_eq!(s.attack_of(1, WARWOLF), Some(2000), "the control: {}", s.context());
}

/// Urubonus: "You can Tribute 1 Reptile monster; Special Summon this card from your hand." Armored Lizard is Tributed.
#[test]
fn urubonus_is_summoned_from_the_hand_by_tributing_a_reptile() {
    let (urubonus, lizard) = (card("Urubonus, the Avatar of Malice"), card("Armored Lizard"));
    let Some(mut s) = field(&[hand(0, urubonus), mon(0, lizard)]) else { return };
    s.run(&[Activate(urubonus)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", urubonus), s.count(0, "hand", urubonus)), (1, 0), "{}", s.context());
    assert_eq!((s.count(0, "grave", lizard), s.count(0, "mzone", lizard)), (1, 0), "{}", s.context());
}

/// Urubonus: "You can Tribute 1 monster; all monsters your opponent currently controls lose ATK/DEF equal to the original ATK of
/// the Tributed monster, until the end of this turn." Urubonus (2000) Tributes itself, the only monster: Blue-Eyes White Dragon
/// has 3000 - 2000 = 1000 ATK.
#[test]
fn urubonus_tributes_a_monster_to_take_its_attack_from_the_opponents_monsters() {
    let (urubonus, bewd) = (card("Urubonus, the Avatar of Malice"), card("Blue-Eyes White Dragon"));
    let Some(mut s) = field(&[mon(0, urubonus), mon(1, bewd)]) else { return };
    s.run(&[Activate(urubonus)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", urubonus), 1, "the Tribute is the only monster, Urubonus itself: {}", s.context());
    assert_eq!(s.attack_of(1, bewd), Some(1000), "3000 - 2000, Urubonus' 300 gone with it: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Poisonous Viper
// ---------------------------------------------------------------------------------------------------------------

/// Poisonous Viper: "You can reveal this card in your hand; Special Summon it, or if your opponent controls no monsters, Special
/// Summon it to their field in Defense Position instead." Team 1 has no monster: the Viper lands on team 1's field.
#[test]
fn poisonous_viper_is_summoned_to_the_opponents_field_when_it_has_no_monster() {
    let viper = card("Poisonous Viper");
    let Some(mut s) = field(&[hand(0, viper)]) else { return };
    s.run(&[Activate(viper)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "mzone", viper), s.count(0, "mzone", viper), s.count(0, "hand", viper)), (1, 0, 0), "{}", s.context());
    assert_eq!(s.position_of(1, viper), Some(4), "in Defense Position: {}", s.context());
}

/// Poisonous Viper: the same Special Summon, with an opponent's monster on the field, is to the Viper's own field.
#[test]
fn poisonous_viper_is_summoned_to_its_own_field_when_the_opponent_has_a_monster() {
    let viper = card("Poisonous Viper");
    let Some(mut s) = field(&[hand(0, viper), mon(1, FILLER)]) else { return };
    s.run(&[Activate(viper)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", viper), s.count(1, "mzone", viper)), (1, 0), "{}", s.context());
    assert_eq!(s.position_of(0, viper), Some(1), "face-up Attack: {}", s.context());
}

/// Poisonous Viper with anime cards on plays its printed effect: its anime version (engine/anime/cards.tsv, Kept) is typed as a
/// Token, so the engine took it out of the Deck at the start and the client still counted it (batch 51's smoke).
#[test]
fn poisonous_viper_stays_in_the_deck_and_plays_its_printed_effect_with_anime_cards_on() {
    let viper = card("Poisonous Viper");
    let dir = match engine_dir() { Some(d) => d, None => return };
    let decks = [(&[FILLER; 40][..], &[][..]), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_anime_field(&dir, 7, 8000, decks, &[hand(0, viper), deck(0, viper), deck(1, viper)]).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    clean(&s);
    s.run(&[Activate(viper)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", viper), 1, "summoned to the empty opposing field: {}", s.context());
}

/// Poisonous Viper: "Once per turn, during your Standby Phase: Take 500 damage." Team 0 has taken it in the Standby Phases of turn 1
/// and turn 3: 7000.
#[test]
fn poisonous_viper_burns_its_controller_in_the_standby_phase() {
    let viper = card("Poisonous Viper");
    let Some(mut s) = field(&[mon(0, viper)]) else { return };
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 7000, "{}", s.context());
}

/// Poisonous Viper: "If this card is banished, or sent to the GY by card effect: You can target 1 Set Spell/Trap your opponent
/// controls; destroy it." Team 1's Dark Hole destroys the Viper; team 0 destroys team 1's Set Mystical Space Typhoon.
#[test]
fn poisonous_viper_destroys_a_set_spell_when_it_is_sent_to_the_graveyard_by_an_effect() {
    let viper = card("Poisonous Viper");
    let Some(mut s) = field(&[mon(0, viper), set(1, MST), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Chain(viper)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", viper), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", MST), 1, "the Set card was destroyed: {}", s.context());
    assert_eq!(s.count(1, "szone", MST), 0, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Guivre (Wyvern Token)
// ---------------------------------------------------------------------------------------------------------------

/// Guivre: "Gains 400 ATK for each Dragon monster you control." Alone it counts itself (1300 + 400); next to Lesser Dragon, 2100.
#[test]
fn guivre_gains_400_attack_for_each_dragon() {
    let (guivre, lesser) = (card("Guivre"), card("Lesser Dragon"));
    let Some(s) = field(&[mon(0, guivre)]) else { return };
    assert_eq!(s.attack_of(0, guivre), Some(1700), "{}", s.context());
    let Some(s) = field(&[mon(0, guivre), mon(0, lesser)]) else { return };
    clean(&s);
    assert_eq!(s.attack_of(0, guivre), Some(2100), "{}", s.context());
}

/// Guivre: "When this card destroys a monster by battle: You can Special Summon 1 "Wyvern Token" (Dragon/LIGHT/Level 1/ATK
/// 400/DEF 400)." Guivre (1700 with itself) destroys a Feral Imp; the Token comes to the field with 400/400 and Level 1, and as a
/// Dragon it gives Guivre 400 more ATK.
#[test]
fn guivre_makes_a_wyvern_token_when_it_destroys_a_monster_by_battle() {
    let (guivre, token) = (card("Guivre"), card("Wyvern Token"));
    let Some(mut s) = field(&[mon(0, guivre), mon(1, FILLER)]) else { return };
    s.run_both([&[EndTurn, Attack(guivre), Chain(guivre)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", FILLER), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", token), 1, "{}", s.context());
    assert_eq!((s.attack_of(0, token), s.level_of(0, token)), (Some(400), Some(1)), "{}", s.context());
    assert_eq!(s.monster(0, token).map(|m| m["defense"].as_i64()), Some(Some(400)), "{}", s.context());
    assert_eq!(s.attack_of(0, guivre), Some(2100), "the Token is a Dragon: {}", s.context());
}

/// Guivre: "During the Battle Phase or Main Phase 2, you can (Quick Effect): Immediately after this effect resolves, Tribute
/// Summon 1 Dragon monster face-up." In the Battle Phase Guivre is the Tribute for Curse of Dragon (Level 5) in the hand.
#[test]
fn guivre_tribute_summons_a_dragon_in_the_battle_phase() {
    let (guivre, curse) = (card("Guivre"), card("Curse of Dragon"));
    let Some(mut s) = field(&[mon(0, guivre), hand(0, curse)]) else { return };
    s.run(&[BattleActivate(guivre, "")]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", curse), s.count(0, "hand", curse)), (1, 0), "{}", s.context());
    assert_eq!(s.count(0, "grave", guivre), 1, "Tributed: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Born from Draconis
// ---------------------------------------------------------------------------------------------------------------

/// Born from Draconis (a Normal Trap): "Banish all LIGHT Machine monsters from your GY and your face-up field; Special Summon 1 Level 6 or higher
/// LIGHT Machine monster from your hand, ignoring its Summoning conditions, and if you do, its ATK/DEF become equal to the number
/// of monsters banished x 500." Reflect Bounder (field) and Cyber Dragon Nachster (GY) are banished: UFOroid has 1000/1000.
#[test]
fn born_from_draconis_summons_a_machine_with_500_for_each_banished_monster() {
    let (born, ufo, bounder, nachster) =
        (card("Born from Draconis"), card("UFOroid"), card("Reflect Bounder"), card("Cyber Dragon Nachster"));
    let Some(mut s) = field(&[set(0, born), hand(0, ufo), mon(0, bounder), grave(0, nachster)]) else { return };
    // a Trap Card: Set, it is activated from the next turn on (and the spawned monster is no Special Summon of that turn)
    s.run_both([&[EndTurn, Activate(born)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", bounder), s.count(0, "removed", nachster)), (1, 1), "{}", s.context());
    assert_eq!((s.count(0, "mzone", ufo), s.count(0, "hand", ufo)), (1, 0), "{}", s.context());
    assert_eq!(s.attack_of(0, ufo), Some(1000), "{}", s.context());
    assert_eq!(s.monster(0, ufo).map(|m| m["defense"].as_i64()), Some(Some(1000)), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Long-Tailed Black Horse
// ---------------------------------------------------------------------------------------------------------------

/// Long-Tailed Black Horse: "If this card is Normal or Special Summoned: You can reveal 1 Zombie monster in your hand and send 1
/// EARTH Zombie monster from your Deck to the GY; send the revealed monster to the GY, and if you do, this card gains 500 ATK
/// until the end of this turn." Wood Remains from the hand and Master Kyonshee from the Deck go to the Graveyard; the Horse has 1900.
#[test]
fn long_tailed_black_horse_sends_two_zombies_and_gains_500_attack() {
    let (horse, wood, kyonshee) = (card("Long-Tailed Black Horse"), card("Wood Remains"), card("Master Kyonshee"));
    let Some(mut s) = field(&buried(&[hand(0, horse), hand(0, wood), deck(0, kyonshee)])) else { return };
    s.run(&[Summon(horse), Chain(horse)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", wood), s.count(0, "grave", kyonshee)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, horse), Some(1900), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Ghost Lancer, the Underworld Spearman
// ---------------------------------------------------------------------------------------------------------------

/// Ghost Lancer: "If only your opponent controls a monster, you can Special Summon this card (from your hand)." With a monster on
/// each side it is not on offer.
#[test]
fn ghost_lancer_is_summoned_from_the_hand_only_when_the_opponent_alone_has_a_monster() {
    let lancer = card("Ghost Lancer, the Underworld Spearman");
    let Some(mut s) = field(&[hand(0, lancer), mon(1, FILLER)]) else { return };
    s.run(&[SpSummon(lancer)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", lancer), s.count(0, "hand", lancer)), (1, 0), "{}", s.context());
    let Some(mut s) = field(&[hand(0, lancer), mon(0, FILLER), mon(1, FILLER)]) else { return };
    assert!(s.run(&[SpSummon(lancer)]).is_err(), "not with a monster of its own: {}", s.context());
}

/// Ghost Lancer: "Cannot be destroyed by battle, except with monsters Special Summoned from the Extra Deck." Warwolf (2000) attacks
/// it (2000 ATK): Warwolf is destroyed, the Lancer stays.
#[test]
fn ghost_lancer_survives_a_battle_it_would_lose() {
    let lancer = card("Ghost Lancer, the Underworld Spearman");
    let Some(mut s) = field(&[mon(0, lancer), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", lancer), s.count(0, "grave", lancer)), (1, 0), "{}", s.context());
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
}

/// Ghost Lancer: "If this card attacks a Defense Position monster, inflict piercing battle damage." Lancer (2000 ATK) attacks a
/// Feral Imp in Defense (1400 DEF): the Imp is destroyed and team 1 takes 600.
#[test]
fn ghost_lancer_pierces_a_defense_position_monster() {
    let lancer = card("Ghost Lancer, the Underworld Spearman");
    let Some(mut s) = field(&[mon(0, lancer), def(1, FILLER)]) else { return };
    s.run_both([&[EndTurn, Attack(lancer)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", FILLER), 1, "{}", s.context());
    assert_eq!(s.lp(1), 7400, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Mighty Warrior
// ---------------------------------------------------------------------------------------------------------------

/// Mighty Warrior: "1 Tuner + 1 or more non-Tuner monsters. If this card destroys an opponent's monster by battle: Inflict damage
/// to your opponent equal to half the destroyed monster's original ATK." Synchro Summoned from Water Spirit (Level 1) and Curse of
/// Dragon (Level 5), it attacks Warwolf in Defense (2000 ATK, 100 DEF): no battle damage, 1000 from the effect.
#[test]
fn mighty_warrior_burns_half_the_attack_of_the_monster_it_destroys() {
    let (warrior, spirit, curse) = (card("Mighty Warrior"), card("Water Spirit"), card("Curse of Dragon"));
    let Some(mut s) = field_extra(&[warrior], &[mon(0, spirit), mon(0, curse), def(1, WARWOLF)]) else { return };
    s.run(&[SpSummon(warrior)]).unwrap();
    assert_eq!((s.count(0, "mzone", warrior), s.count(0, "grave", spirit), s.count(0, "grave", curse)), (1, 1, 1), "{}", s.context());
    s.run_both([&[EndTurn, Attack(warrior)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
    assert_eq!(s.lp(1), 7000, "half of 2000: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Ghost Sleeper, Ghost Fusion, Ghost Wyvern, Dragonecro Nethersoul Dragon (Dark Soul Token)
// ---------------------------------------------------------------------------------------------------------------

/// Ghost Sleeper: "If this card is sent to the GY: You can add 1 "Ghost Fusion" from your Deck to your hand." Team 1's Dark Hole
/// destroys her.
#[test]
fn ghost_sleeper_searches_ghost_fusion_when_it_is_sent_to_the_graveyard() {
    let (sleeper, fusion) = (card("Ghost Sleeper, the Underworld Princess"), card("Ghost Fusion"));
    let Some(mut s) = field(&buried(&[mon(0, sleeper), deck(0, fusion), hand(1, DARK_HOLE)])) else { return };
    s.run_both([&[Chain(sleeper)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", sleeper), s.count(0, "hand", fusion)), (1, 1), "{}", s.context());
}

/// Ghost Sleeper: "If this card is in your GY, except the turn it was sent there: You can banish this card and discard 1 card, then
/// target 1 of your banished Level 4 or higher Zombie monsters; add it to your hand." Temple of Skulls (Level 4) returns, a card
/// is discarded and the Princess is banished.
#[test]
fn ghost_sleeper_banishes_itself_to_return_a_banished_zombie() {
    let (sleeper, temple) = (card("Ghost Sleeper, the Underworld Princess"), card("Temple of Skulls"));
    let Some(mut s) = field(&[grave(0, sleeper), banished(0, temple)]) else { return };
    s.run(&[Activate(sleeper)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", temple), s.count(0, "removed", temple)), (1, 0), "{}", s.context());
    assert_eq!((s.count(0, "removed", sleeper), s.count(0, "grave", sleeper)), (1, 0), "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "the discard: {}", s.context());
}

/// Ghost Fusion: "Fusion Summon 1 Fusion Monster from your Extra Deck, using only Zombie monsters you control as material."
/// Wood Remains and Armored Zombie fuse into Dragonecro Nethersoul Dragon.
#[test]
fn ghost_fusion_fuses_zombies_on_the_field() {
    let (fusion, dragonecro, wood, armored) =
        (card("Ghost Fusion"), card("Dragonecro Nethersoul Dragon"), card("Wood Remains"), card("Armored Zombie"));
    let Some(mut s) = field_extra(&[dragonecro], &[hand(0, fusion), mon(0, wood), mon(0, armored)]) else { return };
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragonecro), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", wood), s.count(0, "grave", armored)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, dragonecro), Some(3000), "{}", s.context());
}

/// Ghost Fusion: "If your LP are lower than your opponent's, you can also banish up to 1 Zombie monster from your hand, Deck, or
/// GY as material." Poisonous Viper takes 500 from team 0 in each Standby Phase (7000 by turn 3); then Wood Remains on the field and Armored Zombie
/// in the hand (banished) fuse into Dragonecro.
#[test]
fn ghost_fusion_banishes_a_zombie_from_the_hand_while_behind_in_life_points() {
    let (fusion, dragonecro, wood, armored, viper) = (
        card("Ghost Fusion"),
        card("Dragonecro Nethersoul Dragon"),
        card("Wood Remains"),
        card("Armored Zombie"),
        card("Poisonous Viper"),
    );
    let Some(mut s) = field_extra(&[dragonecro], &[hand(0, fusion), mon(0, wood), hand(0, armored), mon(0, viper)]) else { return };
    s.run_both([&[EndTurn, Activate(fusion)], &[EndTurn]]).unwrap();
    clean(&s);
    assert!(s.lp(0) < s.lp(1), "behind in Life Points: {}", s.context());
    assert_eq!(s.count(0, "mzone", dragonecro), 1, "{}", s.context());
    assert_eq!((s.count(0, "removed", armored), s.count(0, "grave", wood)), (1, 1), "the hand's Zombie is banished: {}", s.context());
}

/// Ghost Wyvern: "If this card is Normal or Special Summoned: You can add 1 "Ghost Fusion" from your Deck to your hand."
#[test]
fn ghost_wyvern_searches_ghost_fusion_when_summoned() {
    let (wyvern, fusion) = (card("Ghost Wyvern, the Underworld Dragon"), card("Ghost Fusion"));
    let Some(mut s) = field(&buried(&[hand(0, wyvern), deck(0, fusion)])) else { return };
    s.run(&[Summon(wyvern), Chain(wyvern)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", wyvern), s.count(0, "hand", fusion)), (1, 1), "{}", s.context());
}

/// Ghost Wyvern: "During the End Phase, if this card is currently banished, and was banished this turn: You can take 1 Level 2 or
/// lower Zombie Tuner from your Deck, and either add it to your hand or send it to the GY." Soul Release banishes the Wyvern from
/// the Graveyard; in the End Phase Mad Mauler leaves the Deck.
#[test]
fn ghost_wyvern_takes_a_zombie_tuner_in_the_end_phase_when_it_was_banished_this_turn() {
    let (wyvern, release, mauler) = (card("Ghost Wyvern, the Underworld Dragon"), card("Soul Release"), card("Mad Mauler"));
    let Some(mut s) = field(&buried(&[grave(0, wyvern), hand(0, release), deck(0, mauler)])) else { return };
    s.prefer(&[(0, wyvern), (0, mauler)]);
    s.run(&[Activate(release), EndTurn, Chain(wyvern)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", wyvern), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", mauler) + s.count(0, "grave", mauler), 1, "to the hand or the GY: {}", s.context());
}

/// Dragonecro Nethersoul Dragon: "Monsters cannot be destroyed by battle with this card. At the end of the Damage Step, if this
/// card battled a monster: Change that monster's ATK to 0, also, if that monster is still face-up on the field, Special Summon 1
/// "Dark Soul Token" (Zombie/DARK/Level ?/ATK ?/DEF 0) with the same Level/ATK as the original Level/ATK of that monster."
/// Dragonecro attacks Warwolf (Level 4, 2000): Warwolf stays with 0 ATK and the Token comes out as a Level 4, 2000/0 Zombie.
#[test]
fn dragonecro_nethersoul_dragon_zeroes_the_monster_and_makes_a_dark_soul_token_of_its_stats() {
    let (dragonecro, token) = (card("Dragonecro Nethersoul Dragon"), card("Dark Soul Token"));
    let Some(mut s) = field_extra(&[dragonecro], &[mon(0, dragonecro), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Attack(dragonecro)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", WARWOLF), 1, "it cannot be destroyed by battle with Dragonecro: {}", s.context());
    assert_eq!(s.attack_of(1, WARWOLF), Some(0), "{}", s.context());
    assert_eq!(s.lp(1), 7000, "3000 against 2000: {}", s.context());
    assert_eq!(s.count(0, "mzone", token), 1, "{}", s.context());
    assert_eq!((s.attack_of(0, token), s.level_of(0, token)), (Some(2000), Some(4)), "{}", s.context());
    assert_eq!(s.monster(0, token).map(|m| m["defense"].as_i64()), Some(Some(0)), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Ice Doll
// ---------------------------------------------------------------------------------------------------------------

/// Ice Doll: "You can discard 1 other WATER monster; Special Summon this card from your hand. If this card is Normal or Special
/// Summoned: You can add 1 WATER Spellcaster monster from your Deck to your hand." Neo Aqua Madoor is discarded, Ice Doll comes out
/// and Aqua Madoor (WATER Spellcaster) comes from the Deck.
#[test]
fn ice_doll_discards_a_water_monster_to_come_out_and_searches_a_water_spellcaster() {
    let (doll, neo, aqua) = (card("Ice Doll"), card("Neo Aqua Madoor"), card("Aqua Madoor"));
    let Some(mut s) = field(&buried(&[hand(0, doll), hand(0, neo), deck(0, aqua)])) else { return };
    s.run(&[Activate(doll), Chain(doll)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", doll), s.count(0, "grave", neo)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "hand", aqua), 1, "{}", s.context());
}

/// Ice Doll: Normal Summoned, the same search (the Special Summon restriction is only for effects used after discarding).
#[test]
fn ice_doll_searches_a_water_spellcaster_when_normal_summoned() {
    let (doll, aqua) = (card("Ice Doll"), card("Aqua Madoor"));
    let Some(mut s) = field(&buried(&[hand(0, doll), deck(0, aqua)])) else { return };
    s.run(&[Summon(doll), Chain(doll)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", doll), s.count(0, "hand", aqua)), (1, 1), "{}", s.context());
}

/// Ice Doll: "If this card is sent from the field to the GY: You can add 1 "Ice Doll Mirror" from your Deck to your hand." Team 1's
/// Dark Hole destroys it.
#[test]
fn ice_doll_adds_ice_doll_mirror_when_it_is_sent_from_the_field_to_the_graveyard() {
    let (doll, mirror) = (card("Ice Doll"), card("Ice Doll Mirror"));
    let Some(mut s) = field(&buried(&[mon(0, doll), deck(0, mirror), hand(1, DARK_HOLE)])) else { return };
    s.run_both([&[Chain(doll)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", doll), s.count(0, "hand", mirror)), (1, 1), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Daidara-Bocchi
// ---------------------------------------------------------------------------------------------------------------

/// Daidara-Bocchi: "You can Tribute Summon this card face-up by Tributing 1 Zombie monster." Wood Remains is the only monster, so
/// it is the one Tribute (a Level 10 monster needs two otherwise).
#[test]
fn daidara_bocchi_is_tribute_summoned_with_one_zombie() {
    let (daidara, wood) = (card("Daidara-Bocchi"), card("Wood Remains"));
    let Some(mut s) = field(&[hand(0, daidara), mon(0, wood)]) else { return };
    s.run(&[Summon(daidara)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", daidara), s.count(0, "grave", wood)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, daidara), Some(2900), "no other Zombie: {}", s.context());
}

/// Daidara-Bocchi: "Gains 200 ATK for each Zombie monster you control, except this card." Two Zombies beside it: 2900 + 400.
#[test]
fn daidara_bocchi_gains_200_attack_for_each_other_zombie() {
    let (daidara, wood, armored) = (card("Daidara-Bocchi"), card("Wood Remains"), card("Armored Zombie"));
    let Some(s) = field(&[mon(0, daidara), mon(0, wood), mon(0, armored)]) else { return };
    clean(&s);
    assert_eq!(s.attack_of(0, daidara), Some(3300), "{}", s.context());
}

/// Daidara-Bocchi: "At the start of your Main Phase 1, if you have this card, and 2 or more Zombie monsters other than
/// "Daidara-Bocchi", in your GY: You can discard 1 card; add this card to your hand."
#[test]
fn daidara_bocchi_returns_to_the_hand_from_the_graveyard_with_two_other_zombies() {
    let (daidara, wood, armored) = (card("Daidara-Bocchi"), card("Wood Remains"), card("Armored Zombie"));
    let Some(mut s) = field(&[grave(0, daidara), grave(0, wood), grave(0, armored)]) else { return };
    s.run(&[Activate(daidara)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", daidara), s.count(0, "grave", daidara)), (1, 0), "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "the discard: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Dark Alligator (Alligator Token)
// ---------------------------------------------------------------------------------------------------------------

/// Dark Alligator: "You can Tribute Summon this card by Tributing 1 Reptile monster. When this card is Tribute Summoned: You can
/// Special Summon "Alligator Tokens" (Reptile/DARK/Level 1/ATK 2000/DEF 0), up to the number of Reptile monsters Tributed." One
/// Armored Lizard Tributed: one Alligator Token, 2000/0 and Level 1.
#[test]
fn dark_alligator_makes_an_alligator_token_for_the_reptile_it_tributed() {
    let (alligator, lizard, token) = (card("Dark Alligator"), card("Armored Lizard"), card("Alligator Token"));
    let Some(mut s) = field(&[hand(0, alligator), mon(0, lizard)]) else { return };
    s.run(&[Summon(alligator), Chain(alligator)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", alligator), s.count(0, "grave", lizard)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "mzone", token), 1, "{}", s.context());
    assert_eq!((s.attack_of(0, token), s.level_of(0, token)), (Some(2000), Some(1)), "{}", s.context());
    assert_eq!(s.monster(0, token).map(|m| m["defense"].as_i64()), Some(Some(0)), "{}", s.context());
}

/// Dark Alligator: "If this Tribute Summoned card is destroyed by battle, or is destroyed by an opponent's card effect while in
/// its owner's Monster Zone: You can add 1 Reptile monster from your Deck to your hand, except "Dark Alligator"." Team 1's Dark
/// Hole destroys it (and its Token); Beaked Snake comes from the Deck.
#[test]
fn dark_alligator_adds_a_reptile_when_a_tribute_summoned_one_is_destroyed_by_an_opponents_effect() {
    let (alligator, lizard, snake) = (card("Dark Alligator"), card("Armored Lizard"), card("Beaked Snake"));
    let Some(mut s) = field(&buried(&[hand(0, alligator), mon(0, lizard), deck(0, snake), hand(1, DARK_HOLE)])) else { return };
    s.run_both([&[Summon(alligator), Chain(alligator), Chain(alligator)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", alligator), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", snake), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Akz, the Pumer
// ---------------------------------------------------------------------------------------------------------------

/// Akz, the Pumer: "This card can only be Special Summoned by removing from play 2 Beast-Warrior-Type monsters in your Graveyard."
/// Two Mountain Warriors are banished.
#[test]
fn akz_the_pumer_is_summoned_by_banishing_two_beast_warriors() {
    let (akz, warrior) = (card("Akz, the Pumer"), card("Mountain Warrior"));
    let Some(mut s) = field(&[hand(0, akz), grave(0, warrior), grave(0, warrior)]) else { return };
    s.run(&[SpSummon(akz)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", akz), s.count(0, "removed", warrior), s.count(0, "grave", warrior)), (1, 2, 0), "{}", s.context());
}

/// Akz, the Pumer: "Once per turn, you can discard 1 Beast-Warrior-Type monster to activate 1 of the following effects: Double this
/// card's ATK until the End Phase." The first option: 1500 becomes 3000.
#[test]
fn akz_the_pumer_doubles_its_attack_by_discarding_a_beast_warrior() {
    let (akz, warrior) = (card("Akz, the Pumer"), card("Mountain Warrior"));
    let Some(mut s) = field(&[mon(0, akz), hand(0, warrior)]) else { return };
    s.choose_options(&[0]);
    s.run(&[Activate(akz)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", warrior), 1, "the discard: {}", s.context());
    assert_eq!(s.attack_of(0, akz), Some(3000), "{}", s.context());
}

/// Akz, the Pumer: "This card can attack your opponent directly this turn." The second option: Akz attacks past Warwolf and team 1
/// takes 1500.
#[test]
fn akz_the_pumer_attacks_directly_by_discarding_a_beast_warrior() {
    let (akz, warrior) = (card("Akz, the Pumer"), card("Mountain Warrior"));
    let Some(mut s) = field(&[mon(0, akz), hand(0, warrior), mon(1, WARWOLF)]) else { return };
    s.choose_options(&[1]);
    s.run_both([&[EndTurn, Activate(akz), Attack(akz)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 6500, "{}", s.context());
    assert_eq!(s.count(1, "mzone", WARWOLF), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Magical King Moonstar
// ---------------------------------------------------------------------------------------------------------------

/// Magical King Moonstar: "If you control a Tuner, you can Special Summon this card (from your hand)."
#[test]
fn magical_king_moonstar_is_summoned_from_the_hand_while_a_tuner_is_controlled() {
    let (moonstar, spirit) = (card("Magical King Moonstar"), card("Water Spirit"));
    let Some(mut s) = field(&[hand(0, moonstar), mon(0, spirit)]) else { return };
    s.run(&[SpSummon(moonstar)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", moonstar), s.count(0, "hand", moonstar)), (1, 0), "{}", s.context());
    let Some(mut s) = field(&[hand(0, moonstar), mon(0, FILLER)]) else { return };
    assert!(s.run(&[SpSummon(moonstar)]).is_err(), "no Tuner, no Special Summon: {}", s.context());
}

/// Magical King Moonstar: "If this card is Normal or Special Summoned: You can target 1 other face-up monster you control or in your
/// GY; until the end of this turn, this card's Level becomes the same as that monster's, also you cannot Special Summon, except by
/// Synchro Summon." Curse of Dragon (Level 5) is the target: Moonstar (Level 3) is Level 5 and a second Moonstar can't be Summoned.
#[test]
fn magical_king_moonstar_copies_a_level_and_stops_special_summons() {
    let (moonstar, spirit, curse) = (card("Magical King Moonstar"), card("Water Spirit"), card("Curse of Dragon"));
    let Some(mut s) = field(&[hand(0, moonstar), hand(0, moonstar), mon(0, spirit), mon(0, curse)]) else { return };
    s.prefer(&[(0, curse)]);
    s.run(&[SpSummon(moonstar), Chain(moonstar)]).unwrap();
    clean(&s);
    assert_eq!(s.level_of(0, moonstar), Some(5), "{}", s.context());
    assert!(s.run(&[SpSummon(moonstar)]).is_err(), "no other Special Summon this turn: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// D.D. Destroyer
// ---------------------------------------------------------------------------------------------------------------

/// D.D. Destroyer: "When this card on the field is banished: You can target 1 face-up card your opponent controls; destroy that
/// target." Team 1's Dimensional Prison banishes it as it attacks, and Warwolf is destroyed.
#[test]
fn dd_destroyer_destroys_a_card_when_it_is_banished_from_the_field() {
    let (destroyer, prison) = (card("D.D. Destroyer"), card("Dimensional Prison"));
    let Some(mut s) = field(&[mon(0, destroyer), set(1, prison), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Attack(destroyer), Chain(destroyer)], &[ChainOnAttack(prison)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", destroyer), s.count(0, "mzone", destroyer)), (1, 0), "{}", s.context());
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The effects first left untested
// ---------------------------------------------------------------------------------------------------------------

/// Urubonus: "You can Tribute 1 monster; all monsters your opponent currently controls lose ATK/DEF equal to the original ATK of
/// the Tributed monster." Armored Lizard (1500) is Tributed, not Urubonus: Blue-Eyes has 3000 - 300 - 1500 = 1200 and Urubonus
/// stays. The Tribute is a cost chosen one card at a time (`SELECT_UNSELECT_CARD`), which `prefer` answers only with `prefer_most`.
#[test]
fn urubonus_tributes_another_monster_to_take_its_attack_from_the_opponents_monsters() {
    let (urubonus, lizard, bewd) = (card("Urubonus, the Avatar of Malice"), card("Armored Lizard"), card("Blue-Eyes White Dragon"));
    let Some(mut s) = field(&[mon(0, urubonus), mon(0, lizard), mon(1, bewd)]) else { return };
    s.prefer(&[(0, lizard)]);
    s.prefer_most(true);
    s.run(&[Activate(urubonus)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", lizard), s.count(0, "mzone", urubonus)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(1, bewd), Some(1200), "{}", s.context());
}

/// Dark Alligator: "If this Tribute Summoned card is destroyed by battle ...: You can add 1 Reptile monster from your Deck to your
/// hand." The Alligator (2500) is Tribute Summoned and team 1's Blue-Eyes White Dragon (3000) destroys it in battle; Beaked Snake comes from the Deck.
#[test]
fn dark_alligator_adds_a_reptile_when_a_tribute_summoned_one_is_destroyed_by_battle() {
    let (alligator, lizard, snake, bewd) =
        (card("Dark Alligator"), card("Armored Lizard"), card("Beaked Snake"), card("Blue-Eyes White Dragon"));
    let Some(mut s) = field(&buried(&[hand(0, alligator), mon(0, lizard), deck(0, snake), mon(1, bewd)])) else { return };
    s.prefer(&[(0, lizard), (0, FILLER), (1, FILLER)]);
    s.run_both([&[Summon(alligator), Chain(alligator), EndTurn], &[EndTurn, Attack(bewd)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", alligator), 1, "destroyed by Blue-Eyes: {}", s.context());
    assert_eq!(s.count(0, "hand", snake), 1, "{}", s.context());
}

/// Dark Alligator: Tokens "up to the number of Reptile monsters Tributed". Armored Lizard and Beaked Snake (Level 4 and 3) are both
/// Tributed for the Level 8: two Alligator Tokens.
#[test]
fn dark_alligator_makes_two_tokens_for_two_reptiles_tributed() {
    let (alligator, lizard, snake, token) =
        (card("Dark Alligator"), card("Armored Lizard"), card("Beaked Snake"), card("Alligator Token"));
    let Some(mut s) = field(&[hand(0, alligator), mon(0, lizard), mon(0, snake)]) else { return };
    s.prefer(&[(0, lizard), (0, snake)]);
    s.prefer_most(true);
    s.run(&[Summon(alligator), Chain(alligator)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", lizard), s.count(0, "grave", snake)), (1, 1), "{}", s.context());
    assert_eq!((s.count(0, "mzone", alligator), s.count(0, "mzone", token)), (1, 2), "{}", s.context());
}

/// Poisonous Viper: "If this card is banished ...: You can target 1 Set Spell/Trap your opponent controls; destroy it." Soul Release
/// banishes the Viper from the Graveyard; team 1's Set Mystical Space Typhoon is destroyed.
#[test]
fn poisonous_viper_destroys_a_set_spell_when_it_is_banished() {
    let (viper, release) = (card("Poisonous Viper"), card("Soul Release"));
    let Some(mut s) = field(&[grave(0, viper), hand(0, release), set(1, MST)]) else { return };
    s.prefer(&[(0, viper)]);
    s.run(&[Activate(release), Chain(viper)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", viper), 1, "{}", s.context());
    assert_eq!((s.count(1, "grave", MST), s.count(1, "szone", MST)), (1, 0), "{}", s.context());
}

/// Ghost Fusion: "you can also banish up to 1 Zombie monster from your hand, Deck, or GY as material." The Zombie is in the Deck
/// (team 0 is behind after the Viper's burn): it is banished.
#[test]
fn ghost_fusion_banishes_a_zombie_from_the_deck_while_behind_in_life_points() {
    let (fusion, dragonecro, wood, armored, viper) = (
        card("Ghost Fusion"),
        card("Dragonecro Nethersoul Dragon"),
        card("Wood Remains"),
        card("Armored Zombie"),
        card("Poisonous Viper"),
    );
    let Some(mut s) = field_extra(&[dragonecro], &buried(&[hand(0, fusion), mon(0, wood), deck(0, armored), mon(0, viper)])) else { return };
    s.prefer(&[(0, armored), (0, FILLER), (1, FILLER)]); // the hand-size discard still takes Imps, not the Fusion
    s.run_both([&[EndTurn, Activate(fusion)], &[EndTurn]]).unwrap();
    clean(&s);
    assert!(s.lp(0) < s.lp(1), "behind in Life Points: {}", s.context());
    assert_eq!(s.count(0, "mzone", dragonecro), 1, "{}", s.context());
    assert_eq!((s.count(0, "removed", armored), s.count(0, "grave", wood)), (1, 1), "the Deck's Zombie is banished: {}", s.context());
}

/// Ghost Fusion: the same, with the Zombie in the Graveyard: it is banished, not sent again.
#[test]
fn ghost_fusion_banishes_a_zombie_from_the_graveyard_while_behind_in_life_points() {
    let (fusion, dragonecro, wood, armored, viper) = (
        card("Ghost Fusion"),
        card("Dragonecro Nethersoul Dragon"),
        card("Wood Remains"),
        card("Armored Zombie"),
        card("Poisonous Viper"),
    );
    let Some(mut s) = field_extra(&[dragonecro], &[hand(0, fusion), mon(0, wood), grave(0, armored), mon(0, viper)]) else { return };
    s.prefer(&[(0, armored), (0, FILLER), (1, FILLER)]); // the hand-size discard still takes Imps, not the Fusion
    s.run_both([&[EndTurn, Activate(fusion)], &[EndTurn]]).unwrap();
    clean(&s);
    assert!(s.lp(0) < s.lp(1), "behind in Life Points: {}", s.context());
    assert_eq!(s.count(0, "mzone", dragonecro), 1, "{}", s.context());
    assert_eq!((s.count(0, "removed", armored), s.count(0, "grave", armored)), (1, 0), "{}", s.context());
}

/// Dragonecro Nethersoul Dragon: "Must first be Fusion Summoned." It lies in the Graveyard next to Wood Remains, which Monster
/// Reborn can bring back and Dragonecro it cannot.
#[test]
fn dragonecro_cannot_be_special_summoned_without_a_fusion_summon() {
    let (dragonecro, wood, reborn) = (card("Dragonecro Nethersoul Dragon"), card("Wood Remains"), card("Monster Reborn"));
    let Some(mut s) = field(&[grave(0, dragonecro), grave(0, wood), hand(0, reborn)]) else { return };
    s.prefer(&[(0, dragonecro), (0, wood)]);
    s.run(&[Activate(reborn)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", wood), 1, "{}", s.context());
    assert_eq!((s.count(0, "mzone", dragonecro), s.count(0, "grave", dragonecro)), (0, 1), "{}", s.context());
}
