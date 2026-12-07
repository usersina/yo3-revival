//! DM/GX/5D's archetype batch 36 (rows 7459-7478 of engine/added/cards.tsv): the T.G. cards (T.G. Token, Shooting Star Dragon
//! T.G. EX, All Clear, Booster Raptor, Close, Glaive Blaster, Limiter Removal, Mighty Striker, Over Dragonar, Rocket Salamander,
//! Screw Serpent, Star Guardian, Tank Grub), Timelord Progenitor Vorpgate and the Cubic cards (Crimson Nova Trinity the Dark Cubic
//! Lord, Cubic Ascension, Causality, Dharma, Duza the Meteor Cubic Vessel, Unification of the Cubic Lords).
//! Printed cards: a plain duel with the anime versions off (`Scenario::start_field`), each effect through the real core with both
//! seats' client models checked after every step (`duelcheck::scenario`).
//! Covered: the cards the fuzz flagged (see the report), the Token (T.G. Token from T.G. Tank Grub), the signature cards (T.G.
//! Over Dragonar, Star Guardian, Mighty Striker, Tank Grub, Booster Raptor, Limiter Removal, Crimson Nova Trinity, Unification of
//! the Cubic Lords, Cubic Ascension, Duza) and the seeded 30% of the rest (`random.Random(36)`: Screw Serpent, Shooting Star Dragon
//! T.G. EX, T.G. Token, Rocket Salamander, All Clear, Cubic Dharma).
//! Not coverable: T.G. Glaive Blaster (three Synchro Monsters as materials) and Shooting Star Dragon T.G. EX's Summon and its
//! Graveyard effect (Tuner and non-Tuner Synchro Monsters, Tribute 2 Synchro Monsters), T.G. Close (needs a Machine "T.G."
//! monster, only the Tank Grub's Token is one), Timelord Progenitor Vorpgate (its battle effects need a Special Summoned monster
//! of the opponent's and a Damage Step), Cubic Causality's counters, the Graveyard half of Cubic Dharma.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const POLYMERIZATION: u16 = 4837;

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

fn duel_with(seed: u64, deck: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(deck, extra[0]), (&[FILLER; 40][..], extra[1])];
    Some(Scenario::start_field(&dir, seed, 8000, decks, spawns).unwrap())
}

/// Team 0's Main Deck of `cards` and then Feral Imps up to 40.
fn deck_of(cards: &[u16]) -> Vec<u16> {
    cards.iter().copied().chain(std::iter::repeat(FILLER)).take(40).collect()
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], [&[], &[]], spawns) }

fn keep_hands(s: &mut Scenario) {
    s.prefer(&[(0, FILLER), (1, FILLER)]);
}


/// T.G. Screw Serpent: "If this card is Normal or Special Summoned: You can target 1 Level 4 or lower "T.G." monster in your GY,
/// except "T.G. Screw Serpent"; Special Summon that monster, but its effects are negated." Striker comes back.
#[test]
fn tg_screw_serpent_summons_a_tg_monster_from_the_graveyard() {
    let [serpent, striker] = ["T.G. Screw Serpent", "T.G. Striker"].map(card);
    let Some(mut s) = field(&[hand(0, serpent), grave(0, striker)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(serpent), Chain(serpent)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", striker), 1, "{}", s.context());
}

/// T.G. Rocket Salamander: "You can Tribute 1 "T.G." monster; Special Summon 1 "T.G." monster from your Deck with a different original
/// name than that Tributed monster's." Striker is Tributed and Rush Rhino comes from the Deck.
#[test]
fn tg_rocket_salamander_tributes_for_a_tg_monster_from_the_deck() {
    let [salamander, striker, rhino] = ["T.G. Rocket Salamander", "T.G. Striker", "T.G. Rush Rhino"].map(card);
    let deck = deck_of(&[rhino]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[mon(0, salamander), mon(0, striker)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(salamander)]).unwrap();
    clean(&s);
    // The Salamander is a "T.G." monster too: it may Tribute itself, as it does here.
    assert_eq!(s.count(0, "grave", striker) + s.count(0, "grave", salamander), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", rhino), 1, "{}", s.context());
}

/// T.G. All Clear: "During your Main Phase: You can destroy 1 "T.G." monster in your hand or field, and if you do, add 1 "T.G."
/// monster with a different name from your Deck or GY to your hand." Striker is destroyed and Rush Rhino added.
#[test]
fn tg_all_clear_trades_a_tg_monster_for_another() {
    let [all_clear, striker, rhino] = ["T.G. All Clear", "T.G. Striker", "T.G. Rush Rhino"].map(card);
    let deck = deck_of(&[rhino]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, all_clear), mon(0, striker)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(all_clear), Activate(all_clear)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", striker), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", rhino), 1, "{}", s.context());
}

/// T.G. Tank Grub: "If this card is sent to the GY as Synchro Material for a "T.G." monster: You can Special Summon 1 "T.G. Token"
/// (Machine/EARTH/Level 1/ATK 0/DEF 0) in Attack Position." Tank Grub and Rush Rhino make T.G. Over Dragonar; the Token comes.
#[test]
fn tg_tank_grub_summons_a_token_when_used_as_synchro_material() {
    let [grub, rhino, dragonar, token] = ["T.G. Tank Grub", "T.G. Rush Rhino", "T.G. Over Dragonar", "T.G. Token"].map(card);
    let Some(mut s) = duel_with(7, &[FILLER; 40], [&[dragonar], &[]], &[mon(0, grub), mon(0, rhino)]) else { return };
    keep_hands(&mut s);
    s.run(&[SpSummon(dragonar), Chain(grub)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragonar), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", grub), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", token), 1, "the T.G. Token: {}", s.context());
}

/// T.G. Over Dragonar: "If this card is Synchro Summoned: You can Special Summon any number of "T.G." monsters from your GY in Defense
/// Position." Screw Serpent and Booster Raptor make it (Level 4 + 1); Striker comes back.
#[test]
fn tg_over_dragonar_revives_tg_monsters_when_synchro_summoned() {
    let [dragonar, serpent, raptor, striker] = ["T.G. Over Dragonar", "T.G. Screw Serpent", "T.G. Booster Raptor", "T.G. Striker"].map(card);
    let spawns = [mon(0, serpent), mon(0, raptor), grave(0, striker)];
    let Some(mut s) = duel_with(7, &[FILLER; 40], [&[dragonar], &[]], &spawns) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, striker)]);
    s.prefer_most(true);
    s.run(&[SpSummon(dragonar), Chain(dragonar)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragonar), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", striker), 1, "{}", s.context());
}

/// T.G. Star Guardian: "During your Main Phase: You can Special Summon 1 "T.G." monster from your hand." Screw Serpent and Booster
/// Raptor make it; Striker comes from the hand.
#[test]
fn tg_star_guardian_summons_a_tg_monster_from_the_hand() {
    let [guardian, serpent, raptor, striker] = ["T.G. Star Guardian", "T.G. Screw Serpent", "T.G. Booster Raptor", "T.G. Striker"].map(card);
    let spawns = [mon(0, serpent), mon(0, raptor), hand(0, striker)];
    let Some(mut s) = duel_with(7, &[FILLER; 40], [&[guardian], &[]], &spawns) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, striker)]);
    s.run(&[SpSummon(guardian), Chain(guardian), Activate(guardian)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", guardian), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", striker), 1, "{}", s.context());
}

/// T.G. Mighty Striker: "If this card is Synchro Summoned: You can add 1 "T.G." Spell/Trap from your Deck to your hand." Tank Grub
/// and Booster Raptor (Level 1 + 1) make it; All Clear is added.
#[test]
fn tg_mighty_striker_adds_a_tg_spell_when_synchro_summoned() {
    let [striker, grub, raptor, all_clear] = ["T.G. Mighty Striker", "T.G. Tank Grub", "T.G. Booster Raptor", "T.G. All Clear"].map(card);
    let deck = deck_of(&[all_clear]);
    let Some(mut s) = duel_with(7, &deck, [&[striker], &[]], &[mon(0, grub), mon(0, raptor)]) else { return };
    keep_hands(&mut s);
    s.run(&[SpSummon(striker), Chain(striker)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", striker), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", all_clear), 1, "{}", s.context());
}

/// T.G. Booster Raptor: "If you control a "T.G." monster, you can Special Summon this card (from your hand)."
#[test]
fn tg_booster_raptor_summons_itself_beside_a_tg_monster() {
    let [raptor, striker] = ["T.G. Booster Raptor", "T.G. Striker"].map(card);
    let Some(mut s) = field(&[hand(0, raptor), mon(0, striker)]) else { return };
    keep_hands(&mut s);
    s.run(&[SpSummon(raptor)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", raptor), 1, "{}", s.context());
}

/// T.G. Limiter Removal: "Discard 1 card; add 2 "T.G." monsters with different names from your Deck to your hand."
#[test]
fn tg_limiter_removal_adds_two_tg_monsters() {
    let [limiter, striker, rhino] = ["T.G. Limiter Removal", "T.G. Striker", "T.G. Rush Rhino"].map(card);
    let deck = deck_of(&[striker, rhino]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, limiter)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(limiter)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", striker), s.count(0, "hand", rhino)), (1, 1), "{}", s.context());
}

/// Duza the Meteor Cubic Vessel: "If this card is Normal or Special Summoned: You can send 1 "Cubic" card from your Deck to the GY."
#[test]
fn duza_sends_a_cubic_card_from_the_deck() {
    let [duza, wave] = ["Duza the Meteor Cubic Vessel", "Cubic Wave"].map(card);
    let deck = deck_of(&[wave]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, duza)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(duza), Chain(duza)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", wave), 1, "{}", s.context());
}

/// Cubic Dharma: "You can send 1 "Cubic" card from your hand to the GY, and if you do, draw 1 card." Duza is sent and a card drawn.
#[test]
fn cubic_dharma_sends_a_cubic_card_to_draw() {
    let [dharma, duza] = ["Cubic Dharma", "Duza the Meteor Cubic Vessel"].map(card);
    let Some(mut s) = field(&[hand(0, dharma), hand(0, duza)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(dharma), Activate(dharma)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", duza), 1, "{}", s.context());
}

/// Crimson Nova Trinity the Dark Cubic Lord: "3 x "Crimson Nova the Dark Cubic Lord" ... Cannot be targeted, or destroyed by, your
/// opponent's card effects. When this card declares an attack: Halve your opponent's LP." Three Novas and Polymerization make it.
#[test]
fn crimson_nova_trinity_is_fused_from_three_crimson_novas() {
    let [trinity, nova] = ["Crimson Nova Trinity the Dark Cubic Lord", "Crimson Nova the Dark Cubic Lord"].map(card);
    let spawns = [hand(0, POLYMERIZATION), mon(0, nova), mon(0, nova), mon(0, nova)];
    let Some(mut s) = duel_with(7, &[FILLER; 40], [&[trinity], &[]], &spawns) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", trinity), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, trinity), Some(4500), "{}", s.context());
}

/// Unification of the Cubic Lords: "Fusion Summon 1 "Cubic" Fusion Monster from your Extra Deck, using monsters from your hand or field
/// as Fusion Materials." Three Crimson Novas make Trinity.
#[test]
fn unification_of_the_cubic_lords_fusion_summons_a_cubic_monster() {
    let [unification, trinity, nova] = ["Unification of the Cubic Lords", "Crimson Nova Trinity the Dark Cubic Lord", "Crimson Nova the Dark Cubic Lord"].map(card);
    let spawns = [set(0, unification), mon(0, nova), mon(0, nova), mon(0, nova)];
    let Some(mut s) = duel_with(7, &[FILLER; 40], [&[trinity], &[]], &spawns) else { return };
    keep_hands(&mut s);
    s.run(&[EndTurn, EndTurn, Activate(unification)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", trinity), 1, "{}", s.context());
}

/// Cubic Ascension: "When an opponent's monster declares an attack: Special Summon 1 "Vijam the Cubic Seed" from your Deck, and if
/// you do, change the attack target to it, and perform damage calculation."
#[test]
fn cubic_ascension_summons_vijam_and_redirects_the_attack() {
    let [ascension, vijam] = ["Cubic Ascension", "Vijam the Cubic Seed"].map(card);
    let deck = deck_of(&[vijam]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[set(0, ascension), mon(1, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, Chain(ascension)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", ascension), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", vijam), 1, "Vijam battled and became a Continuous Spell: {}", s.context());
    assert_eq!(s.lp(0), 6000, "Vijam (0 ATK) took the attack, so the player took 2000: {}", s.context());
}

/// Shooting Star Dragon T.G. EX: "When an opponent's monster declares an attack: You can negate the attack." Warwolf's attack on the
/// turn after is negated and no damage is dealt.
#[test]
fn shooting_star_dragon_tg_ex_negates_an_attack() {
    let ex = card("Shooting Star Dragon T.G. EX");
    let Some(mut s) = field(&[mon(0, ex), mon(1, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, Chain(ex)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 8000, "the attack was negated: {}", s.context());
}
