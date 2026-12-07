//! Batch 48 (rows 7787-7790 of engine/added/cards.tsv): the DM/GX/5D cards of a kind the client lacks, each shown as one it
//! has while the engine, which reads the database, plays the real one (`tools/engine/added-cards.py`'s `shown_type`): Blue-Eyes
//! Toon Ultimate Dragon (a Toon Fusion, shown as a Fusion), Blackwing - Sudri the Phantom Glimmer and its Phantom Glimmer
//! Token (a Tuner Token, shown as a Token) and Big Bang Dragon Blow (the anime's Fusion of The Claw of Hermos, an Equip
//! Spell, shown as a Fusion Monster as the game shows the printed Hermos Fusions).
//! Each effect runs through the real core with both seats' client models checked after every step (`duelcheck::scenario`):
//! the printed cards with the anime versions off (`Scenario::start_field`), Big Bang Dragon Blow with them on.
//! Covered: every card: the Toon Fusion's Summon by shuffling its materials back and its Toons' direct attacks, Sudri's Token
//! and the Token as a Synchro's Tuner, Big Bang Dragon Blow's activation by The Claw of Hermos and its Quick Effect.
use yo3_ocg::msg;
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }

fn decks(extra: &[u16]) -> [(&[u16], &[u16]); 2] {
    [(&[FILLER; 40][..], extra), (&[FILLER; 40][..], &[])]
}

fn field(extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    Some(Scenario::start_field(&engine_dir()?, 7, 8000, decks(extra), spawns).unwrap())
}

/// Blue-Eyes Toon Ultimate Dragon: ""Blue-Eyes Toon Dragon" + 2 Toon monsters. Must be Special Summoned (from your Extra Deck)
/// by shuffling the above cards from your hand, field, and/or GY into the Deck/Extra Deck. Your Toon monsters can attack
/// directly." Blue-Eyes Toon Dragon from the hand, Toon Mermaid and Toon Gemini Elf from the Graveyard go back to the Deck; the
/// Dragon, a Toon to the engine though a Fusion to the client, is offered a direct attack past the opponent's Feral Imp.
#[test]
fn blue_eyes_toon_ultimate_dragon_summons_by_shuffling_and_attacks_directly() {
    let [ultimate, dragon, mermaid, elf] =
        ["Blue-Eyes Toon Ultimate Dragon", "Blue-Eyes Toon Dragon", "Toon Mermaid", "Toon Gemini Elf"].map(card);
    let spawns = [hand(0, dragon), grave(0, mermaid), grave(0, elf), mon(1, FILLER)];
    let Some(mut s) = field(&[ultimate], &spawns) else { return };
    s.prefer(&[(0, dragon), (0, mermaid), (0, elf)]);
    s.run(&[SpSummon(ultimate)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, ultimate), Some(4500), "{}", s.context());
    assert_eq!((s.count(0, "grave", mermaid), s.count(0, "grave", elf), s.count(0, "hand", dragon)), (0, 0, 0), "{}", s.context());
    // In the Battle Phase the engine offers it a direct attack though the opponent has the Imp: the Toon's clause.
    s.run_to(&[EndTurn, Attack(ultimate)], |p| p["type"] == msg::SELECT_BATTLECMD && p["player"] == 0).unwrap();
    let attack = s.prompt()["attacks"].as_array().and_then(|a| a.iter().find(|a| a["cid"] == ultimate)).cloned();
    assert_eq!(attack.map(|a| a["can_direct"].clone()), Some(serde_json::json!(true)), "{}", s.prompt());
    assert_eq!(s.count(1, "mzone", FILLER), 1, "{}", s.context());
}

/// Blackwing - Sudri the Phantom Glimmer: "You can Tribute 1 monster; Special Summon 1 "Phantom Glimmer Token" (Winged
/// Beast/Tuner/DARK/Level 2/ATK 700/DEF 700), then you take 700 damage." A Feral Imp is the Tribute; the Token, a Token to the
/// client and a Tuner to the engine, tunes Sudri (Level 4) into Goyo Guardian (Level 6: 1 Tuner + 1+ non-Tuners, its 2010 text in engine/overrides/).
#[test]
fn sudris_phantom_glimmer_token_is_a_tuner_for_a_synchro() {
    let [sudri, token, goyo] = ["Blackwing - Sudri the Phantom Glimmer", "Phantom Glimmer Token", "Goyo Guardian"].map(card);
    let Some(mut s) = field(&[goyo], &[mon(0, sudri), mon(0, FILLER)]) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run(&[Activate(sudri)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", token), s.lp(0)), (1, 8000 - 700), "{}", s.context());
    s.prefer(&[(0, token), (0, sudri)]);
    s.run(&[SpSummon(goyo)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", goyo), s.count(0, "mzone", token), s.count(0, "grave", sudri)), (1, 0, 1), "{}", s.context());
}

/// Big Bang Dragon Blow (anime): ""Big Bang Blow" + "The Claw of Hermos". (Quick Effect): You can Tribute 1 Dragon-Type monster;
/// destroy all monsters your opponent controls, then, inflict damage to your opponent equal to the combined ATK of those
/// monsters. (This card is always treated as an Equip Spell.)" The Claw of Hermos (anime) sends itself and Big Bang Blow and
/// activates it from the Extra Deck, equipped to a Feral Imp; then Blue-Eyes White Dragon is the Tribute (tributing the equipped
/// monster would take the Equip with it) and the opponent's two Feral Imps go: 2600.
#[test]
fn big_bang_dragon_blow_is_activated_by_the_claw_of_hermos() {
    let Some(dir) = engine_dir() else { return };
    let [blow, big_bang, claw, blue_eyes] =
        ["Big Bang Dragon Blow", "Big Bang Blow", "The Claw of Hermos", "Blue-Eyes White Dragon"].map(card);
    let spawns = [mon(0, big_bang), mon(0, blue_eyes), mon(0, FILLER), hand(0, claw), mon(1, FILLER), mon(1, FILLER)];
    let mut s = Scenario::start_anime_field(&dir, 7, 8000, decks(&[blow]), &spawns).unwrap();
    s.prefer(&[(0, big_bang), (0, FILLER)]); // the material, then the Equip's monster
    s.run(&[Activate(claw)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "szone", blow), s.count(0, "grave", big_bang)), (1, 1), "an Equip Spell: {}", s.context());
    s.prefer(&[(0, blue_eyes)]);
    s.run(&[Activate(blow)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "mzone", FILLER), s.lp(1)), (0, 8000 - 2600), "{}", s.context());
}
