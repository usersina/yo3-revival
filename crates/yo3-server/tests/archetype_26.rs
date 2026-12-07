//! Batch 26 (rows 7138-7164): the Gladiator Beasts and their support, the Arcana Force monsters, King Beast Barbaros and the
//! Yubel monsters: the newer printed cards of the DM/GX/5D's archetypes. Covered: every Gladiator Beast and Yubel card the
//! fuzz flagged except the ones listed below, and the seeded 30% sample (Barbaros, Essedarii, Arcana Force XIX - The Sun,
//! Vespasius). Each test checks what the card's text does. No override was needed.
//!
//! "Gladiator Beast Gistel" ("reveal this card and 1 Gladiator Beast monster in your hand; Special Summon both") is how the
//! Gladiator Beasts below get "Special Summoned by the effect of a Gladiator Beast monster": the second monster is chosen
//! with `prefer`. Gladiator Beast Tygerius can't be Fusion Material, so the contact Fusions use the other Gladiator Beasts.
//!
//! Not covered: Gladiator Beast United (a Battle Phase Spell that needs a Fusion Monster's materials shuffled in), Gladiator
//! Naumachia and Gladiator Rejection (Continuous cards: "must attack" and a Special Summon from the Main Deck), the "At the
//! end of the Battle Phase, if this card battled" swaps of every Gladiator Beast, Claudius' double Battle Phase and
//! Domitianus' negation, Phantom of Yubel's Tribute effect, Spirit of Yubel's other effects, Gladiator Beast Augustus' and
//! Attorix's Level and name changes, Barbaros' destruction effect, Arcana Force V and the coin results of the rest.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

// The game's own cards.
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
const DARK_BLADE: u16 = 5581; // Level 4 Warrior, 1800/1500, vanilla
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
const DARK_HOLE: u16 = 4342;
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
const RAIGEKI_BREAK: u16 = 5544; // Trap: discard 1 card; target 1 card on the field; destroy it

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn mon_def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn banished(team: u32, cid: u16) -> Spawn { Spawn { team, place: Banished, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn spell(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }

/// A duel (seed 7, 8000 LP) with team 0's Main Deck `deck` followed by Feral Imps up to 40, team 1's 40 Feral Imps, the
/// Extra Decks given and `spawns` in place. The core shuffles the Decks (the seed fixes it), so a test finds a card it
/// wants in a Deck by what the Deck holds, not by where it lies.
fn duel(deck: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let main: Vec<u16> = deck.iter().copied().chain(std::iter::repeat(FILLER)).take(40).collect();
    let decks = [(&main[..], extra[0]), (&[FILLER; 40][..], extra[1])];
    Some(Scenario::start_field(&dir, 7, 8000, decks, spawns).unwrap())
}

/// The usual duel: both Decks of filler.
fn field(spawns: &[Spawn]) -> Option<Scenario> { duel(&[], [&[], &[]], spawns) }

/// Hand-size discards take Feral Imps and no other card, for both players.
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn keep_hands(s: &mut Scenario) {
    s.prefer(&[(0, FILLER), (1, FILLER)]);
}

#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn hand_size(s: &Scenario, team: usize) -> usize {
    s.state()[team]["hand"].as_array().map_or(0, Vec::len)
}

#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn deck_size(s: &Scenario, team: usize) -> i64 {
    s.state()[team]["deck"].as_i64().unwrap()
}

#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn never_possible(s: &mut Scenario, plan: &[yo3_server::duelcheck::scenario::Action], why: &str) {
    let err = s.run(plan).expect_err(why);
    assert!(err.contains("never became possible"), "{why}: {err}");
}
use yo3_server::duelcheck::scenario::Action;

fn gb(name: &str) -> u16 { card(&format!("Gladiator Beast {name}")) }

/// "Gladiator Beast Gistel": "You can reveal this card and 1 "Gladiator Beast" monster in your hand; Special Summon both." The
/// other monster is then Special Summoned by the effect of a "Gladiator Beast" monster, which the Gladiator Beasts below wait for.
/// The `deck` cards lie in the Deck under eight Feral Imps, so the opening hand and turn 1's draw don't take them.
fn gistel_and(other: &str, hand_extra: &[u16], deck: &[u16], answer: &[Action]) -> Option<Scenario> {
    let [gistel, other] = [gb("Gistel"), gb(other)];
    let mut spawns: Vec<Spawn> = std::iter::repeat_with(|| Spawn { team: 0, place: Deck, cid: FILLER }).take(8).collect();
    spawns.extend(deck.iter().map(|&cid| Spawn { team: 0, place: Deck, cid }));
    spawns.extend([hand(0, gistel), hand(0, other)]);
    spawns.extend(hand_extra.iter().map(|&c| hand(0, c)));
    let mut s = field(&spawns)?;
    s.prefer(&[(0, other), (0, FILLER), (1, FILLER)]);
    let mut plan = vec![Activate(gistel)];
    plan.extend_from_slice(answer);
    s.run(&plan).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", gistel), s.count(0, "mzone", other)), (1, 1), "both were Special Summoned: {}", s.context());
    Some(s)
}

/// Gladiator Beast Tygerius: "When this card is Special Summoned by the effect of a "Gladiator Beast" monster, you can discard 1
/// "Gladiator Beast" card to add 1 "Gladiator Beast" monster from your Deck to your hand." Attorix is discarded and Noxious
/// comes from the Deck.
#[test]
fn gladiator_beast_tygerius_discards_for_a_gladiator_beast() {
    let [attorix, noxious] = [gb("Attorix"), gb("Noxious")];
    let Some(s) = gistel_and("Tygerius", &[attorix], &[noxious], &[]) else { return };
    assert_eq!((s.count(0, "grave", attorix), s.count(0, "hand", attorix)), (1, 0), "Attorix paid the cost: {}", s.context());
    assert_eq!(s.count(0, "hand", noxious), 1, "{}", s.context());
}

/// Gladiator Beast Sagittarii: "If this card is Special Summoned by the effect of a "Gladiator Beast" monster: You can discard
/// 1 "Gladiator Beast" card; draw 2 cards."
#[test]
fn gladiator_beast_sagittarii_discards_to_draw_two() {
    let [attorix, sagittarii] = [gb("Attorix"), gb("Sagittarii")];
    let Some(mut s) = duel(&[], [&[], &[]], &[hand(0, gb("Gistel")), hand(0, sagittarii), hand(0, attorix)]) else { return };
    s.prefer(&[(0, sagittarii), (0, attorix), (0, FILLER), (1, FILLER)]);
    let before = hand_size(&s, 0);
    s.run(&[Activate(gb("Gistel")), Chain(sagittarii)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", attorix), 1, "{}", s.context());
    assert_eq!(hand_size(&s, 0), before - 3 + 2, "{}", s.context());
}

/// Gladiator Beast Attorix: "If this card is Special Summoned by the effect of a "Gladiator Beast" monster: You can send 1
/// "Gladiator Beast" monster from your Deck or Extra Deck to the GY ..." Noxious goes from the Deck to the Graveyard.
#[test]
fn gladiator_beast_attorix_sends_a_gladiator_beast_from_the_deck() {
    let [attorix, noxious] = [gb("Attorix"), gb("Noxious")];
    let Some(s) = gistel_and("Attorix", &[], &[noxious], &[Chain(attorix)]) else { return };
    assert_eq!(s.count(0, "grave", noxious), 1, "{}", s.context());
}

/// Gladiator Beast Noxious: "When an opponent's monster declares a direct attack: You can Special Summon this card from your
/// hand, and if you do, change the attack target to this card, and proceed to damage calculation. This card cannot be
/// destroyed by that battle." Dark Magician attacks directly in turn 2: Noxious (0 ATK) stands in front, survives and its controller takes the 2500 of battle damage.
#[test]
fn gladiator_beast_noxious_takes_a_direct_attack() {
    let noxious = gb("Noxious");
    let Some(mut s) = field(&[hand(0, noxious), mon(1, DARK_MAGICIAN)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, ChainOnAttack(noxious)], &[Attack(DARK_MAGICIAN)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", noxious), 1, "it was not destroyed: {}", s.context());
    assert_eq!(s.lp(0), 8000 - 2500, "Noxious has 0 ATK: the battle damage is its controller's: {}", s.context());
}

/// Gladiator Beast Essedarii: "2 "Gladiator Beast" monsters. Must first be Special Summoned (from your Extra Deck) by shuffling
/// the above cards you control into the Deck." Gistel and Attorix are shuffled.
#[test]
fn gladiator_beast_essedarii_is_summoned_by_shuffling_two_gladiator_beasts() {
    let [essedarii, gistel, attorix] = [gb("Essedarii"), gb("Gistel"), gb("Attorix")];
    let Some(mut s) = duel(&[], [&[essedarii], &[]], &[mon(0, gistel), mon(0, attorix)]) else { return };
    s.prefer(&[(0, gistel), (0, attorix)]);
    s.prefer_most(true);
    s.run(&[SpSummon(essedarii)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", essedarii), 1, "{}", s.context());
    assert_eq!((s.count(0, "mzone", gistel), s.count(0, "mzone", attorix)), (0, 0), "{}", s.context());
}

/// Gladiator Beast Nerokius: "3 "Gladiator Beast" monsters. Must first be Special Summoned (from your Extra Deck) by shuffling
/// the above cards you control into the Deck. Cannot be destroyed by battle." Gistel, Attorix and Sagittarii are shuffled (Tygerius can't be Fusion Material); the
/// opponent's attack in turn 2 does not destroy it.
#[test]
fn gladiator_beast_nerokius_cannot_be_destroyed_by_battle() {
    let [nerokius, gistel, attorix, tygerius] = [gb("Nerokius"), gb("Gistel"), gb("Attorix"), gb("Sagittarii")];
    let Some(mut s) = duel(&[], [&[nerokius], &[]], &[mon(0, gistel), mon(0, attorix), mon(0, tygerius), mon(1, DARK_MAGICIAN)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, gistel), (0, attorix), (0, tygerius)]);
    s.prefer_most(true);
    s.run_both([&[SpSummon(nerokius), EndTurn], &[Attack(DARK_MAGICIAN)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", nerokius), 1, "{}", s.context());
}

/// Gladiator Beast Andabata: ""Gladiator Beast Augustus" + 2 "Gladiator Beast" monsters ... If Summoned this way: You can
/// Special Summon 1 Level 7 or lower "Gladiator Beast" Fusion Monster from your Extra Deck, ignoring its Summoning
/// conditions." Essedarii (Level 5) follows.
#[test]
fn gladiator_beast_andabata_summons_a_second_fusion_monster() {
    let [andabata, essedarii, augustus, gistel, attorix] = [gb("Andabata"), gb("Essedarii"), gb("Augustus"), gb("Gistel"), gb("Attorix")];
    let Some(mut s) = duel(&[], [&[andabata, essedarii], &[]], &[mon(0, augustus), mon(0, gistel), mon(0, attorix)]) else { return };
    s.prefer(&[(0, augustus), (0, gistel), (0, attorix)]);
    s.prefer_most(true);
    s.run(&[SpSummon(andabata), Chain(andabata)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", andabata), s.count(0, "mzone", essedarii)), (1, 1), "{}", s.context());
}

/// Gladiator Beast Tamer Editor: "2 Level 5 or higher "Gladiator Beast" monsters ... Once per turn: You can Special Summon 1
/// "Gladiator Beast" Fusion Monster from your Extra Deck, except "Gladiator Beast Tamer Editor", ignoring its Summoning
/// conditions." Augustus and Noxious make it; Essedarii comes.
#[test]
fn gladiator_beast_tamer_editor_summons_a_gladiator_beast_fusion_monster() {
    let [editor, essedarii, augustus, noxious] = [gb("Tamer Editor"), gb("Essedarii"), gb("Augustus"), gb("Noxious")];
    let Some(mut s) = duel(&[], [&[editor, essedarii], &[]], &[mon(0, augustus), mon(0, noxious)]) else { return };
    s.prefer(&[(0, augustus), (0, noxious)]);
    s.prefer_most(true);
    s.run(&[SpSummon(editor), Activate(editor)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", editor), s.count(0, "mzone", essedarii)), (1, 1), "{}", s.context());
}

/// Gladiator Beast Claudius: "5 "Gladiator Beast" monsters. Must first be Special Summoned (from your Extra Deck) by shuffling
/// the above cards from your field and/or GY into the Deck/Extra Deck."
#[test]
fn gladiator_beast_claudius_is_summoned_by_shuffling_five_gladiator_beasts() {
    let claudius = gb("Claudius");
    let five = ["Gistel", "Attorix", "Augustus", "Sagittarii", "Noxious"].map(gb);
    let spawns: Vec<Spawn> = five.iter().map(|&c| mon(0, c)).collect();
    let Some(mut s) = duel(&[], [&[claudius], &[]], &spawns) else { return };
    s.prefer(&five.iter().map(|&c| (0, c)).collect::<Vec<_>>());
    s.prefer_most(true);
    s.run(&[SpSummon(claudius)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", claudius), 1, "{}", s.context());
    assert_eq!(five.iter().map(|&c| s.count(0, "mzone", c)).sum::<usize>(), 0, "{}", s.context());
}

/// Gladiator Beast Domitianus: ""Gladiator Beast Vespasius" + 2 "Gladiator Beast" monsters ... You choose the attack targets for
/// your opponent's attacks." Vespasius, Gistel and Attorix make it.
#[test]
fn gladiator_beast_domitianus_is_summoned_from_vespasius_and_two_gladiator_beasts() {
    let [domitianus, vespasius, gistel, attorix] = [gb("Domitianus"), gb("Vespasius"), gb("Gistel"), gb("Attorix")];
    let Some(mut s) = duel(&[], [&[domitianus], &[]], &[mon(0, vespasius), mon(0, gistel), mon(0, attorix)]) else { return };
    s.prefer(&[(0, vespasius), (0, gistel), (0, attorix)]);
    s.prefer_most(true);
    s.run(&[SpSummon(domitianus)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", domitianus), 1, "{}", s.context());
}

/// Gladiator Beast Vespasius: "At the start of the Damage Step, if your "Gladiator Beast" monster battles a monster: You can
/// Special Summon this card from your hand." Gistel attacks Warwolf in turn 3.
#[test]
fn gladiator_beast_vespasius_joins_a_battle_of_a_gladiator_beast() {
    let [vespasius, gistel] = [gb("Vespasius"), gb("Gistel")];
    let Some(mut s) = field(&[hand(0, vespasius), mon(0, gistel), mon(1, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, EndTurn, Attack(gistel), Chain(vespasius)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", vespasius), 1, "{}", s.context());
}

/// Flavian - Colosseum of the Gladiator Beasts: "You can discard 1 card; add 1 "Gladiator Beast" monster from your Deck to
/// your hand."
#[test]
fn flavian_colosseum_of_the_gladiator_beasts_searches_a_gladiator_beast() {
    let [flavian, noxious] = [card("Flavian - Colosseum of the Gladiator Beasts"), gb("Noxious")];
    let Some(mut s) = duel(&[noxious], [&[], &[]], &[spell(0, flavian)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(flavian)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", noxious), 1, "{}", s.context());
}

/// Flavian: "When an opponent's monster declares an attack: You can Special Summon 1 "Gladiator Beast" monster from your Deck,
/// and it cannot be destroyed by battle." Dark Magician attacks in turn 2 and Noxious comes from the Deck.
#[test]
fn flavian_colosseum_of_the_gladiator_beasts_answers_an_attack() {
    let [flavian, noxious] = [card("Flavian - Colosseum of the Gladiator Beasts"), gb("Noxious")];
    let Some(mut s) = duel(&[noxious], [&[], &[]], &[spell(0, flavian), mon(1, DARK_MAGICIAN)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, Chain(flavian)], &[Attack(DARK_MAGICIAN)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", noxious), 1, "{}", s.context());
}

/// Gladiator Beast's Comeback: "Special Summon 1 "Gladiator Beast" monster from your hand or GY, with a different Type from
/// the monsters you control. It cannot be destroyed by battle."
#[test]
fn gladiator_beasts_comeback_summons_one_of_another_type() {
    let [comeback, gistel, noxious] = [card("Gladiator Beast's Comeback"), gb("Gistel"), gb("Noxious")];
    let Some(mut s) = field(&[hand(0, comeback), mon(0, gistel), hand(0, noxious)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(comeback)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", noxious), 1, "{}", s.context());
}

/// Gladiator Taming: "If a face-up "Gladiator Beast" monster is on the field, activate 1 of these effects: ● Select 1 face-up
/// monster your opponent controls, and change its battle position." Dark Magician (attack) goes to Defense.
#[test]
fn gladiator_taming_changes_a_monsters_position() {
    let [taming, gistel] = [card("Gladiator Taming"), gb("Gistel")];
    let Some(mut s) = field(&[hand(0, taming), mon(0, gistel), mon(1, DARK_MAGICIAN)]) else { return };
    keep_hands(&mut s);
    s.choose_options(&[0]);
    s.run(&[Activate(taming)]).unwrap();
    clean(&s);
    assert_eq!(s.position_of(1, DARK_MAGICIAN), Some(4), "Defense Position: {}", s.context());
}

/// Gladiator Beast Charge (a Trap): "Target face-up cards on the field, up to the number of "Gladiator Beast" monsters you
/// control with different names; destroy them." Two Gladiator Beasts: Dark Magician and Warwolf are destroyed.
#[test]
fn gladiator_beast_charge_destroys_as_many_cards_as_gladiator_beasts() {
    let [charge, gistel, attorix] = [card("Gladiator Beast Charge"), gb("Gistel"), gb("Attorix")];
    let Some(mut s) = field(&[set(1, charge), mon(1, gistel), mon(1, attorix), mon(0, DARK_MAGICIAN), mon(0, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, DARK_MAGICIAN), (0, WARWOLF), (0, FILLER), (1, FILLER)]);
    s.prefer_most(true);
    s.run_both([&[EndTurn], &[Activate(charge)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", DARK_MAGICIAN), s.count(0, "grave", WARWOLF)), (1, 1), "{}", s.context());
}

/// King Beast Barbaros: "You can Tribute monsters whose total Levels equal 8 or more; Special Summon this card from your hand."
/// Two Level 4 monsters are Tributed.
#[test]
fn king_beast_barbaros_is_summoned_by_tributing_eight_levels() {
    let barbaros = card("King Beast Barbaros");
    let Some(mut s) = field(&[hand(0, barbaros), mon(0, DARK_BLADE), mon(0, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(barbaros)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", barbaros), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", DARK_BLADE), s.count(0, "grave", WARWOLF)), (1, 1), "{}", s.context());
}

/// Spirit of Yubel: "When an opponent's monster declares an attack: You can Special Summon this card from your hand." Dark
/// Magician attacks in turn 2.
#[test]
fn spirit_of_yubel_answers_an_attack_from_the_hand() {
    let spirit = card("Spirit of Yubel");
    let Some(mut s) = field(&[hand(0, spirit), mon(1, DARK_MAGICIAN)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, ChainOnAttack(spirit)], &[Attack(DARK_MAGICIAN)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", spirit), 1, "{}", s.context());
}

/// Yubel - The Loving Defender Forever: ""Yubel" monster + 1+ Effect Monsters on the field. If this card is Fusion Summoned:
/// You can inflict 500 damage to your opponent for each material used." Yubel and Marauding Captain: 1000 damage.
#[test]
fn yubel_the_loving_defender_forever_burns_for_each_material() {
    let [defender, yubel, captain] = [card("Yubel - The Loving Defender Forever"), card("Yubel"), card("Marauding Captain")];
    let Some(mut s) = duel(&[], [&[defender], &[]], &[hand(0, 4837), mon(0, yubel), mon(0, captain)]) else { return };
    s.prefer(&[(0, yubel), (0, captain)]);
    s.run(&[Activate(4837), Chain(defender)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", defender), 1, "{}", s.context());
    assert_eq!(s.lp(1), 7000, "{}", s.context());
}

/// Phantom of Yubel: ""Yubel" monster + 1 Fiend monster with 0 ATK/DEF. Must be Special Summoned (from your Extra Deck) by
/// shuffling the above cards from your hand, field, and/or GY into the Deck/Extra Deck." Yubel and Spirit of Yubel.
#[test]
fn phantom_of_yubel_is_summoned_by_shuffling_yubel_and_a_zero_fiend() {
    let [phantom, yubel, spirit] = [card("Phantom of Yubel"), card("Yubel"), card("Spirit of Yubel")];
    let Some(mut s) = duel(&[], [&[phantom], &[]], &[mon(0, yubel), mon(0, spirit)]) else { return };
    s.prefer(&[(0, yubel), (0, spirit)]);
    s.prefer_most(true);
    s.run(&[SpSummon(phantom)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", phantom), 1, "{}", s.context());
}

/// Arcana Force EX - The Chaos Ruler: "3 "Arcana Force" monsters with different names. Must be Special Summoned (from your Extra
/// Deck) by sending the above cards from either field to the GY. If this card is Special Summoned: Toss a coin ..." The coin
/// decides: a Level 10 Arcana Force monster from the Deck, or a card with a coin effect added.
#[test]
fn arcana_force_ex_the_chaos_ruler_is_summoned_and_tosses_a_coin() {
    let [ruler, sun, hierophant, magician] =
        [card("Arcana Force EX - The Chaos Ruler"), card("Arcana Force XIX - The Sun"), card("Arcana Force V - The Hierophant"), card("Arcana Force I - The Magician")];
    let Some(mut s) = duel(&[], [&[ruler], &[]], &[mon(0, sun), mon(0, hierophant), mon(0, magician)]) else { return };
    s.prefer(&[(0, sun), (0, hierophant), (0, magician)]);
    s.prefer_most(true);
    s.run(&[SpSummon(ruler)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", ruler), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", sun), s.count(0, "grave", hierophant), s.count(0, "grave", magician)), (1, 1, 1), "{}", s.context());
}

/// Arcana Force XIX - The Sun: "If a card that has a coin tossing effect is on the field: You can Special Summon this card from
/// your hand." Arcana Force I - The Magician is on the field.
#[test]
fn arcana_force_xix_the_sun_summons_itself_next_to_a_coin_card() {
    let [sun, magician] = [card("Arcana Force XIX - The Sun"), card("Arcana Force I - The Magician")];
    let Some(mut s) = field(&[hand(0, sun), mon(0, magician)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(sun)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", sun), 1, "{}", s.context());
}
