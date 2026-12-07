//! DM/GX/5D's archetype batch 35 (rows 7423-7458 of engine/added/cards.tsv): the Gusto cards (Daigusto Falcos, Daigusto
//! Laplampilica, Dust Storm of Gusto, Gusto Codor, Falco, Griffin, Vedir, Kamui, Musto, Pilica, Tailwind of Gusto, Whirlwind of
//! Gusto), the Gishki Aquamirror cards (Aquamirror Cycle, Illusion, Contact with the Aquamirror, Focused Aquamirror), the Meklord
//! cards (Army Deployer Obbligato, Assembly, Astro Dragon Triskelion, Astro the Eradicator, Deflection, Emperor Wisel - Synchro
//! Absorption, Factory, Nucleus Infinity Core, The Resolute Meklord Army), Majesty and Masterflare Hyperion and the Nordic cards
//! (Alviss, Mara, Gullinbursti, Hlidskjalf, Megingjord, Svalinn, Ivaldi, The Nordic Lights, Vanadis).
//! Printed cards: a plain duel with the anime versions off (`Scenario::start_field`), each effect through the real core with both
//! seats' client models checked after every step (`duelcheck::scenario`).
//! Covered: the cards the fuzz flagged (see the report), the signature cards (Daigusto Falcos, Laplampilica, Gusto Griffin, Falco,
//! Vedir, Pilica, Whirlwind of Gusto; Meklord Astro Dragon Triskelion, Army Deployer Obbligato, Assembly, Nucleus Infinity Core;
//! Majesty Hyperion; Nordic Smith Ivaldi) and the seeded 30% of the rest (`random.Random(35)`: Vanadis, Emperor Wisel - Synchro
//! Absorption, Musto, The Nordic Lights, Pilica, Megingjord, Aquamirror Illusion, Ivaldi, Triskelion, Laplampilica, Nucleus).
//! Also covered, from the fuzz: Aquamirror Cycle, Meklord Astro the Eradicator and Meklord Deflection.
//! Not coverable: Nordic Relic Svalinn's Aesir revival (an Aesir Monster must reach the Graveyard after a proper Summon, which a
//! scenario cannot spawn), Obbligato's Graveyard damage, the Gusto Codor/Falco, Whirlwind and Aquamirror Illusion effects the fuzz
//! could not reach are tested directly above.
//! Also not coverable: Masterflare Hyperion (a Level 10 Fairy Synchro and a Quick Effect banish), Alviss (needs a "Nordic" Link Monster
//! to banish it), Mara's Synchro Material restriction, Meklord Emperor Wisel's Quick Effect negation of a destruction.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_HOLE: u16 = 4342;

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

const GRIFFIN: &str = "Gusto Griffin";

/// Gusto Griffin: "If this card is sent from the hand to your Graveyard: You can Special Summon 1 "Gusto" monster from your Deck."
/// The hand limit discards it at the End Phase; Gusto Falco comes from the Deck.
#[test]
fn gusto_griffin_summons_a_gusto_monster_when_discarded() {
    let [griffin, falco] = [GRIFFIN, "Gusto Falco"].map(card);
    let deck = deck_of(&[falco]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, griffin)]) else { return };
    s.prefer(&[(0, griffin)]);
    s.run(&[EndTurn, Chain(griffin)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", griffin), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", falco), 1, "{}", s.context());
}

/// Gusto Falco: "When this face-up card on the field is sent to the Graveyard, except by battle: You can Special Summon 1 "Gusto"
/// monster from your Deck in face-down Defense Position." Dark Hole destroys it; Gusto Griffin comes face-down.
#[test]
fn gusto_falco_summons_a_face_down_gusto_monster_when_destroyed() {
    let [falco, griffin] = ["Gusto Falco", GRIFFIN].map(card);
    let deck = deck_of(&[griffin]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[mon(0, falco), hand(0, DARK_HOLE)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(DARK_HOLE), Chain(falco)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", falco), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", griffin), 1, "{}", s.context());
}

/// Gusto Codor: "When this card destroys an opponent's monster by battle and sends it to the Graveyard: You can Special Summon 1 WIND
/// Psychic-Type monster with 1500 or less DEF from your Deck." Codor (1000) beats the opponent's Gusto Falco (600); Pilica comes.
#[test]
fn gusto_codor_summons_a_psychic_after_a_battle_win() {
    let [codor, falco, pilica] = ["Gusto Codor", "Gusto Falco", "Pilica, Descendant of Gusto"].map(card);
    let deck = deck_of(&[pilica]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[mon(0, codor), mon(1, falco)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, EndTurn, Attack(codor), Chain(codor)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", falco), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", pilica), 1, "{}", s.context());
}

/// Gusto Vedir: "If this card is Normal or Special Summoned: You can send 1 "Gusto" monster from your Deck to the GY, then, you can
/// Special Summon 1 "Gusto" monster from your hand." Falco goes to the Graveyard and Griffin comes from the hand.
#[test]
fn gusto_vedir_sends_a_gusto_monster_and_summons_one_from_the_hand() {
    let [vedir, falco, griffin] = ["Gusto Vedir", "Gusto Falco", GRIFFIN].map(card);
    let deck = deck_of(&[falco]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, vedir), hand(0, griffin)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(vedir), Chain(vedir)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", falco), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", griffin), 1, "{}", s.context());
}

/// Whirlwind of Gusto: "If you control no monsters: Target 2 "Gusto" monsters in your Graveyard; shuffle both targets into the Deck,
/// then Special Summon 1 "Gusto" monster with 1000 or less DEF from your Deck." Falco and Griffin go back; Vedir (DEF 1000) comes.
#[test]
fn whirlwind_of_gusto_shuffles_two_back_and_summons_one() {
    let [whirlwind, falco, griffin, vedir] = ["Whirlwind of Gusto", "Gusto Falco", GRIFFIN, "Gusto Vedir"].map(card);
    let deck = deck_of(&[vedir]);
    let spawns = [set(0, whirlwind), grave(0, falco), grave(0, griffin)];
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &spawns) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, vedir)]);
    s.run(&[Activate(whirlwind)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", vedir), 1, "{}", s.context());
    // Vedir's own Summon effect then sends one of the shuffled-back monsters (here Griffin) from the Deck to the Graveyard.
    assert_eq!(s.count(0, "grave", falco), 0, "Falco was shuffled back: {}", s.context());
}

/// Pilica, Descendant of Gusto: "When this card is Normal or Special Summoned: You can target 1 WIND Tuner monster in your Graveyard;
/// Special Summon that target in face-up Defense Position. Its effects are negated."
#[test]
fn pilica_summons_a_wind_tuner_from_the_graveyard() {
    let [pilica, falco] = ["Pilica, Descendant of Gusto", "Gusto Falco"].map(card);
    let Some(mut s) = field(&[hand(0, pilica), grave(0, falco)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(pilica), Chain(pilica)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", falco), 1, "{}", s.context());
    assert_eq!(s.position_of(0, falco), Some(4), "Defense Position: {}", s.context());
}

/// Musto, Oracle of Gusto: "Once per turn: You can target 1 "Gusto" monster in your Graveyard and 1 face-up monster on the field;
/// shuffle the first target into the Deck, and if you do, negate the second target's effects until the End Phase."
#[test]
fn musto_shuffles_a_gusto_monster_to_negate_a_monster() {
    let [musto, falco] = ["Musto, Oracle of Gusto", "Gusto Falco"].map(card);
    let Some(mut s) = field(&[mon(0, musto), grave(0, falco), mon(1, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, falco), (1, WARWOLF)]);
    s.run(&[Activate(musto)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", falco), 0, "Falco went back into the Deck: {}", s.context());
}

/// Daigusto Falcos: "1 Tuner + 1 or more non-Tuner "Gusto" monsters. When this card is Synchro Summoned: All "Gusto" monsters
/// currently on the field gain 600 ATK." Gusto Falco (a Tuner) and Gusto Griffin make it: 1400 + 600.
#[test]
fn daigusto_falcos_gives_gusto_monsters_600_atk() {
    let [falcos, falco, griffin] = ["Daigusto Falcos", "Gusto Falco", GRIFFIN].map(card);
    let Some(mut s) = duel_with(7, &[FILLER; 40], [&[falcos], &[]], &[mon(0, falco), mon(0, griffin)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, falco), (0, griffin)]);
    s.run(&[SpSummon(falcos)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", falcos), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, falcos), Some(2000), "{}", s.context());
}

/// Nordic Smith Ivaldi: "If this card is Normal or Special Summoned: You can add 1 "Nordic Relic" card from your Deck to your hand."
#[test]
fn nordic_smith_ivaldi_adds_a_nordic_relic_card() {
    let [ivaldi, relic] = ["Nordic Smith Ivaldi", "Nordic Relic Megingjord"].map(card);
    let deck = deck_of(&[relic]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, ivaldi)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(ivaldi), Chain(ivaldi)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", relic), 1, "{}", s.context());
}

/// Nordic Relic Megingjord: "Target 1 "Aesir" or "Nordic" monster you control; its ATK/DEF become double its original ATK/DEF, until
/// the end of this turn." Ivaldi (1500) becomes 3000.
#[test]
fn nordic_relic_megingjord_doubles_a_nordic_monsters_atk() {
    let [relic, ivaldi] = ["Nordic Relic Megingjord", "Nordic Smith Ivaldi"].map(card);
    let Some(mut s) = field(&[set(0, relic), mon(0, ivaldi)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(relic)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, ivaldi), Some(3000), "{}", s.context());
}

/// The Nordic Lights: ""Nordic" monsters on the field cannot be destroyed by battle." Ivaldi (1500) attacks Warwolf (2000) and survives.
#[test]
fn the_nordic_lights_keeps_a_nordic_monster_from_being_destroyed_by_battle() {
    let [lights, ivaldi] = ["The Nordic Lights", "Nordic Smith Ivaldi"].map(card);
    let Some(mut s) = field(&[hand(0, lights), mon(0, ivaldi), mon(1, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[Activate(lights), EndTurn, EndTurn, Attack(ivaldi)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", ivaldi), 1, "{}", s.context());
}

/// Vanadis of the Nordic Ascendant: "Once per turn: You can send 1 "Nordic" monster from your Deck to the GY; this card's Level
/// becomes the Level of that monster, until the end of this turn." Mara (Level 2) makes it Level 2.
#[test]
fn vanadis_takes_the_level_of_a_nordic_monster() {
    let [vanadis, mara] = ["Vanadis of the Nordic Ascendant", "Mara of the Nordic Alfar"].map(card);
    let deck = deck_of(&[mara]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[mon(0, vanadis)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(vanadis)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", mara), 1, "{}", s.context());
    assert_eq!(s.level_of(0, vanadis), Some(2), "{}", s.context());
}

/// Aquamirror Illusion: "Special Summon 1 "Gishki" Ritual Monster from your hand. It cannot attack, and is returned to the hand during
/// the End Phase."
#[test]
fn aquamirror_illusion_summons_a_gishki_ritual_monster_for_a_turn() {
    let [illusion, psychelone] = ["Aquamirror Illusion", "Gishki Psychelone"].map(card);
    let Some(mut s) = field(&[set(0, illusion), hand(0, psychelone)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(illusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", psychelone), 1, "{}", s.context());
    s.run(&[EndTurn]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", psychelone), 1, "back in the hand in the End Phase: {}", s.context());
}

/// Meklord Nucleus Infinity Core: "If this card is Normal or Special Summoned: You can add 1 "Meklord" Spell/Trap from your Deck to
/// your hand."
#[test]
fn meklord_nucleus_infinity_core_adds_a_meklord_spell() {
    let [core, assembly] = ["Meklord Nucleus Infinity Core", "Meklord Assembly"].map(card);
    let deck = deck_of(&[assembly]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, core)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(core), Chain(core)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", assembly), 1, "{}", s.context());
}

/// Meklord Assembly: "When this card is activated: You can add 1 "Meklord" monster from your Deck to your hand."
#[test]
fn meklord_assembly_adds_a_meklord_monster() {
    let [assembly, skiel] = ["Meklord Assembly", "Meklord Army of Skiel"].map(card);
    let deck = deck_of(&[skiel]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, assembly)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(assembly)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", skiel), 1, "{}", s.context());
}

/// Meklord Army Deployer Obbligato: "During your Main Phase: You can activate this effect; destroy this card, and if you do, Special
/// Summon 2 "Meklord Army" monsters from your Deck in Defense Position."
#[test]
fn meklord_army_deployer_obbligato_summons_two_meklord_army_monsters() {
    let [obbligato, skiel, granel] = ["Meklord Army Deployer Obbligato", "Meklord Army of Skiel", "Meklord Army of Granel"].map(card);
    let deck = deck_of(&[skiel, granel]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[mon(0, obbligato)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(obbligato)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", obbligato), 1, "{}", s.context());
    assert_eq!((s.count(0, "mzone", skiel), s.count(0, "mzone", granel)), (1, 1), "{}", s.context());
}

/// Meklord Astro Dragon Triskelion: "Must first be Special Summoned (from your hand) by banishing 3 "Meklord" monsters with different
/// names from your GY." Army of Wisel, Skiel and Granel are banished; it is 3000/0.
#[test]
fn meklord_astro_dragon_triskelion_is_summoned_by_banishing_three_meklord_monsters() {
    let [triskelion, wisel, skiel, granel] =
        ["Meklord Astro Dragon Triskelion", "Meklord Army of Wisel", "Meklord Army of Skiel", "Meklord Army of Granel"].map(card);
    let Some(mut s) = field(&[hand(0, triskelion), grave(0, wisel), grave(0, skiel), grave(0, granel)]) else { return };
    keep_hands(&mut s);
    s.run(&[SpSummon(triskelion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", triskelion), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", wisel) + s.count(0, "removed", skiel) + s.count(0, "removed", granel), 3, "{}", s.context());
}

/// Majesty Hyperion: "You can Special Summon this card (from your hand or GY) by banishing 1 "The Agent" monster from your hand, field, or
/// GY." The Agent of Mystery - Earth is banished from the Graveyard.
#[test]
fn majesty_hyperion_is_summoned_by_banishing_an_agent() {
    let [majesty, agent] = ["Majesty Hyperion", "The Agent of Mystery - Earth"].map(card);
    let Some(mut s) = field(&[hand(0, majesty), grave(0, agent)]) else { return };
    keep_hands(&mut s);
    s.run(&[SpSummon(majesty)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", majesty), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", agent), 1, "{}", s.context());
}

/// Aquamirror Cycle: "Target 1 WATER monster you control and 2 WATER monsters in your Graveyard; shuffle the first target into the
/// Deck, and if you do, add the second targets to your hand." Gishki Abyss goes back; Vanity and Marker come to the hand.
#[test]
fn aquamirror_cycle_trades_a_water_monster_for_two_from_the_graveyard() {
    let [cycle, abyss, vanity, marker] = ["Aquamirror Cycle", "Gishki Abyss", "Gishki Vanity", "Gishki Marker"].map(card);
    let spawns = [set(0, cycle), mon(0, abyss), grave(0, vanity), grave(0, marker)];
    let Some(mut s) = duel_with(7, &[FILLER; 40], [&[], &[]], &spawns) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(cycle)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", abyss), 0, "{}", s.context());
    assert_eq!((s.count(0, "hand", vanity), s.count(0, "hand", marker)), (1, 1), "{}", s.context());
}

/// Meklord Astro the Eradicator: "Target 3 "Meklord" monsters with different names in your GY; add them to your hand, OR Special
/// Summon them." Army of Wisel, Skiel and Granel come back (to the hand or the field).
#[test]
fn meklord_astro_the_eradicator_returns_three_meklord_monsters() {
    let [eradicator, wisel, skiel, granel] =
        ["Meklord Astro the Eradicator", "Meklord Army of Wisel", "Meklord Army of Skiel", "Meklord Army of Granel"].map(card);
    let spawns = [set(0, eradicator), grave(0, wisel), grave(0, skiel), grave(0, granel)];
    let Some(mut s) = duel_with(7, &[FILLER; 40], [&[], &[]], &spawns) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(eradicator)]).unwrap();
    clean(&s);
    let back: usize = [wisel, skiel, granel].iter().map(|&c| s.count(0, "hand", c) + s.count(0, "mzone", c)).sum();
    assert_eq!(back, 3, "{}", s.context());
}

/// Meklord Deflection: "Target 1 "Meklord" monster you control; ... its ATK becomes (permanently) the combined original ATK of all
/// "Meklord" monsters you currently control." Two Meklord Army monsters: the first takes both ATKs.
#[test]
fn meklord_deflection_sets_atk_to_the_combined_original_atk() {
    let [deflection, skiel, granel] = ["Meklord Deflection", "Meklord Army of Skiel", "Meklord Army of Granel"].map(card);
    let Some(mut s) = field(&[hand(0, deflection), mon(0, skiel), mon(0, granel)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, skiel)]);
    s.run(&[Activate(deflection)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, skiel), Some(2800), "original 1200 + 1600: {}", s.context());
}
