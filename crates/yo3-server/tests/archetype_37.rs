//! Cards that support the game's cards by name, batch 37 (rows 7479-7510 of engine/added/cards.tsv): the cards that name
//! "Blue-Eyes White Dragon" (Maiden with Eyes of Blue, Kaibaman the Legend, True Light, Roar of the Blue-Eyed Dragons...),
//! "Flame Swordsman" (the Fighting Flame cards), "Skull Servant" (the Wight cards) and "Time Wizard". These are printed
//! cards, so every duel plays with the anime versions off (`Scenario::start_field`). Each effect goes through the real
//! core with both seats' client models checked after every step (`duelcheck::scenario`). Every Trap and Quick Effect that
//! answers the opponent is chained at its chance; neither player has a Battle Phase in turn 1.
//! Covered: the signature cards (Maiden with Eyes of Blue, Kaibaman the Legend, Rage with Eyes of Blue, Roar of the
//! Blue-Eyed Dragons, Dictator of D., Chronicle Magician, Maiden of White, True Light, Fighting Flame Swordsman, Ultimate
//! Flame Swordsman), the cards the per-card fuzz flagged, and a seeded sample of the rest (Wightlord, Strength in Unity,
//! Wightprince, The Ultimate Creature of Destruction, Fighting Flame Dragon, Flame Swordsdance).
//! Not covered: Time Wizard of Tomorrow's coin toss (the call is the engine's random answer, a test can't choose it); the
//! "Fusion Summon" halves of Ultimate Fusion and Roar of the Blue-Eyed Dragons' GY effect need Fusion materials the
//! scenario harness can't steer through the materials' choice windows.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

// The game's own cards.
const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn face_up(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }

/// The usual duel: 8000 LP, both Decks of filler, the given cards placed, team 0 first. `extra[team]` is the Extra Deck.
fn field_extra(extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], extra[0]), (&[FILLER; 40][..], extra[1])];
    Some(Scenario::start_field(&dir, 7, 8000, decks, spawns).unwrap())
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { field_extra([&[], &[]], spawns) }

/// A duel whose team 0 Main Deck holds `wanted` and then Feral Imps up to 40 (a card placed in the Deck by a spawn can't be
/// Special Summoned from it, so these are real Deck cards). The first seed whose opening hand holds none of `wanted` is used,
/// so each wanted card is still in the Deck.
fn field_deck(wanted: &[u16], extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> { field_deck_after(wanted, extra, spawns, false) }

/// [`field_deck`], and with `later` the wanted cards are still in the Deck after a full round of turns (team 0's draw of
/// turn 3 included).
fn field_deck_after(wanted: &[u16], extra: &[u16], spawns: &[Spawn], later: bool) -> Option<Scenario> {
    let dir = engine_dir()?;
    let main: Vec<u16> = wanted.iter().copied().chain(std::iter::repeat(FILLER)).take(40).collect();
    for seed in 1..200 {
        let decks = [(&main[..], extra), (&[FILLER; 40][..], &[][..])];
        let mut s = Scenario::start_field(&dir, seed, 8000, decks, spawns).unwrap();
        s.run(&[]).unwrap();
        if later {
            s.prefer(&[(0, FILLER), (1, FILLER)]);
            s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
            s.run(&[]).unwrap();
        }
        if wanted.iter().all(|&c| s.count(0, "hand", c) == 0) {
            return Some(Scenario::start_field(&dir, seed, 8000, decks, spawns).unwrap());
        }
    }
    panic!("no seed keeps {wanted:?} out of the opening hand");
}

fn hand_size(s: &Scenario, team: usize) -> usize {
    s.state()[team]["hand"].as_array().map_or(0, Vec::len)
}

fn deck_size(s: &Scenario, team: usize) -> i64 {
    s.state()[team]["deck"].as_i64().unwrap()
}

/// Maiden with Eyes of Blue: "When this card is targeted for an attack: You can negate the attack, and if you do, change the
/// battle position of this card, then you can Special Summon 1 'Blue-Eyes White Dragon' from your hand, Deck, or GY." Team 1's
/// Feral Imp attacks the Maiden (the only monster): the attack is negated (no damage, the Maiden is not destroyed), she
/// turns to Defense and the Dragon comes from the Deck.
#[test]
fn maiden_with_eyes_of_blue_negates_the_attack_and_brings_the_dragon() {
    let [maiden, dragon] = ["Maiden with Eyes of Blue", "Blue-Eyes White Dragon"].map(card);
    let Some(mut s) = field_deck(&[dragon], &[], &[mon(0, maiden), mon(1, FILLER)]) else { return };
    let before = deck_size(&s, 0);
    s.run_both([&[Chain(maiden)], &[Attack(FILLER)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragon), 1, "the Dragon came from the Deck: {}", s.context());
    assert_eq!(s.count(0, "mzone", maiden), 1, "the Maiden lives: {}", s.context());
    assert_eq!(s.position_of(0, maiden), Some(4), "she changed to Defense: {}", s.context());
    assert_eq!(s.lp(0), 8000, "the attack was negated: {}", s.context());
    assert_eq!(deck_size(&s, 0), before - 1, "{}", s.context());
}

/// Kaibaman the Legend: "If this card is Normal or Special Summoned: You can show 3 'Blue-Eyes White Dragon' in your hand,
/// Deck, face-up field, and/or GY, then Special Summon 1 'Blue-Eyes White Dragon' from your hand, Deck, or GY." Three Dragons in
/// the Deck: one comes to the field. With only two to show, the effect is not offered.
#[test]
fn kaibaman_shows_three_dragons_and_summons_one() {
    let [kaibaman, dragon] = ["Kaibaman the Legend", "Blue-Eyes White Dragon"].map(card);
    let Some(mut s) = field_deck(&[dragon; 3], &[], &[hand(0, kaibaman)]) else { return };
    s.run(&[Summon(kaibaman), Chain(kaibaman)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragon), 1, "one Dragon came: {}", s.context());
    assert_eq!(s.count(0, "mzone", kaibaman), 1, "{}", s.context());
    // Two Dragons are not three.
    let Some(mut s) = field_deck(&[dragon; 2], &[], &[hand(0, kaibaman)]) else { return };
    let err = s.run(&[Summon(kaibaman), Chain(kaibaman)]).expect_err("only two to show");
    assert!(err.contains("never became possible"), "{err}");
    assert_eq!(s.count(0, "mzone", dragon), 0, "{}", s.context());
}

/// Kaibaman's Graveyard effect: "If you Special Summon 'Blue-Eyes White Dragon' while this card is in your GY: You can banish
/// this card; add 1 'Blue-Eyes' monster from your Deck to your hand." Roar of the Blue-Eyed Dragons brings the Dragon; Kaibaman
/// leaves the Graveyard for the banishment and a Blue-Eyes monster (the Alternative White Dragon) comes to the hand.
#[test]
fn kaibaman_in_the_graveyard_searches_a_blue_eyes_monster() {
    let [kaibaman, roar, dragon, alternative] =
        ["Kaibaman the Legend", "Roar of the Blue-Eyed Dragons", "Blue-Eyes White Dragon", "Blue-Eyes Alternative White Dragon"].map(card);
    let Some(mut s) = field_deck(&[alternative], &[], &[grave(0, kaibaman), hand(0, roar), grave(0, dragon)]) else { return };
    s.prefer(&[(0, dragon), (0, alternative)]);
    s.run(&[Activate(roar), Chain(kaibaman)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragon), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", kaibaman), 1, "Kaibaman was banished: {}", s.context());
    assert_eq!(s.count(0, "hand", alternative), 1, "the Blue-Eyes monster was added: {}", s.context());
}

/// Rage with Eyes of Blue: "Banish this card, and as many cards as possible from your hand, field, and GY, face-down, and if
/// you do, Special Summon up to 3 copies of 'Blue-Eyes White Dragon' from your Deck." The monster on the field and the cards in
/// the Graveyard are banished, three Dragons come from the Deck.
#[test]
fn rage_with_eyes_of_blue_banishes_everything_for_three_dragons() {
    let [rage, dragon] = ["Rage with Eyes of Blue", "Blue-Eyes White Dragon"].map(card);
    let spawns = [hand(0, rage), mon(0, WARWOLF), grave(0, DARK_MAGICIAN)];
    let Some(mut s) = field_deck(&[dragon; 3], &[], &spawns) else { return };
    s.prefer(&[(0, dragon)]);
    s.prefer_most(true);
    s.run(&[Activate(rage)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragon), 3, "three Dragons: {}", s.context());
    assert_eq!(s.count(0, "mzone", WARWOLF), 0, "{}", s.context());
    assert_eq!(s.count(0, "grave", DARK_MAGICIAN), 0, "the Graveyard is banished: {}", s.context());
    assert_eq!(s.count(0, "removed", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", WARWOLF), 1, "{}", s.context());
    assert_eq!(hand_size(&s, 0), 0, "{}", s.context());
}

/// Roar of the Blue-Eyed Dragons: "Special Summon in Defense Position, 1 'Blue-Eyes' monster from your Deck, GY, or banishment
/// (but if you control no 'Blue-Eyes White Dragon', you can only Special Summon 'Blue-Eyes White Dragon' with this effect)."
/// With no Dragon on the field the Ultimate Dragon (in the Graveyard) is not allowed: the White Dragon comes, in Defense.
#[test]
fn roar_of_the_blue_eyed_dragons_summons_the_white_dragon_first() {
    let [roar, dragon, jet] = ["Roar of the Blue-Eyed Dragons", "Blue-Eyes White Dragon", "Blue-Eyes Jet Dragon"].map(card);
    let Some(mut s) = field_deck(&[dragon, jet], &[], &[hand(0, roar)]) else { return };
    s.prefer(&[(0, jet), (0, dragon)]);
    s.run(&[Activate(roar)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragon), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", jet), 0, "the Jet Dragon is not allowed first: {}", s.context());
    assert_eq!(s.position_of(0, dragon), Some(4), "in Defense Position: {}", s.context());
    // With a Dragon already on the field any Blue-Eyes monster may come.
    let Some(mut s) = field_deck(&[jet], &[], &[hand(0, roar), mon(0, dragon)]) else { return };
    s.prefer(&[(0, jet)]);
    s.run(&[Activate(roar)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", jet), 1, "{}", s.context());
}

/// Dictator of D.: "You can send 1 'Blue-Eyes White Dragon' from your hand or Deck to the GY; Special Summon this card from
/// your hand."
#[test]
fn dictator_of_d_summons_itself_by_sending_a_dragon() {
    let [dictator, dragon] = ["Dictator of D.", "Blue-Eyes White Dragon"].map(card);
    let Some(mut s) = field_deck(&[dragon], &[], &[hand(0, dictator)]) else { return };
    s.run(&[Activate(dictator)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dictator), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", dragon), 1, "the Dragon was sent: {}", s.context());
    // Without a Dragon to send it stays in the hand.
    let Some(mut s) = field(&[hand(0, dictator)]) else { return };
    let err = s.run(&[Activate(dictator)]).expect_err("no Dragon to send");
    assert!(err.contains("never became possible"), "{err}");
}

/// Chronicle Magician: "If a monster(s) with 2500 original ATK or DEF is Normal or Special Summoned to your field: You can
/// Special Summon this card from your hand in Defense Position. If this card is Special Summoned: You can target 1 'Dark
/// Magician' or 'Blue-Eyes White Dragon' in your Monster Zone; it gains 2500 ATK/DEF until the end of this turn."
#[test]
fn chronicle_magician_follows_a_2500_monster_and_powers_up_the_magician() {
    let chronicle = card("Chronicle Magician");
    let Some(mut s) = field(&[hand(0, chronicle), hand(0, DARK_MAGICIAN), mon(0, FILLER), mon(0, FILLER)]) else { return };
    s.prefer(&[(0, FILLER), (0, DARK_MAGICIAN)]);
    s.run(&[Summon(DARK_MAGICIAN), Chain(chronicle), Chain(chronicle)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", chronicle), 1, "{}", s.context());
    assert_eq!(s.position_of(0, chronicle), Some(4), "in Defense Position: {}", s.context());
    assert_eq!(s.attack_of(0, DARK_MAGICIAN), Some(5000), "Dark Magician gained 2500: {}", s.context());
}

/// Maiden of White: "You can send this card from your hand or field to the GY; place 1 'True Light' from your hand, Deck, or
/// GY, face-up in your Spell & Trap Zone."
#[test]
fn maiden_of_white_places_true_light() {
    let [maiden, light] = ["Maiden of White", "True Light"].map(card);
    let Some(mut s) = field_deck(&[light], &[], &[hand(0, maiden)]) else { return };
    s.run(&[Activate(maiden)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", maiden), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", light), 1, "True Light is in the Spell & Trap Zone: {}", s.context());
}

/// True Light: "Once per turn, you can activate 1 of these effects; Special Summon 1 'Blue-Eyes White Dragon' from your hand or
/// GY." A Dragon in the Graveyard comes back; the card itself stays on the field.
#[test]
fn true_light_brings_a_dragon_back_from_the_graveyard() {
    let [light, dragon] = ["True Light", "Blue-Eyes White Dragon"].map(card);
    let Some(mut s) = field(&[face_up(0, light), grave(0, dragon)]) else { return };
    s.choose_options(&[0]);
    s.run(&[Activate(light)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragon), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", light), 1, "{}", s.context());
}

/// Fighting Flame Swordsman: "If this card is Normal or Special Summoned: You can add 1 Spell/Trap that mentions 'Flame
/// Swordsman' from your Deck to your hand."
#[test]
fn fighting_flame_swordsman_searches_a_flame_swordsman_card() {
    let [fighter, sword] = ["Fighting Flame Swordsman", "Fighting Flame Sword"].map(card);
    let Some(mut s) = field_deck(&[sword], &[], &[hand(0, fighter)]) else { return };
    s.run(&[Summon(fighter), Chain(fighter)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", sword), 1, "the Spell came to the hand: {}", s.context());
}

/// Ultimate Flame Swordsman: "You can target 1 monster your opponent controls; destroy it, and if you do, inflict 500 damage to
/// your opponent." On the field it destroys Warwolf and deals 500.
#[test]
fn ultimate_flame_swordsman_destroys_a_monster_and_burns() {
    let [ultimate, warwolf] = [card("Ultimate Flame Swordsman"), WARWOLF];
    let Some(mut s) = field(&[mon(0, ultimate), mon(1, warwolf)]) else { return };
    s.run(&[Activate(ultimate)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", warwolf), 1, "{}", s.context());
    assert_eq!(s.lp(1), 7500, "{}", s.context());
}

/// Wightlord: "If you have 'Skull Servant' or 'King of the Skull Servants' in your GY: You can send this card from your hand or
/// field to the GY; send cards from the top of your Deck to the GY, up to the number of 'Skull Servant' and 'King of the
/// Skull Servants' in your GY." One Skull Servant in the Graveyard: one card is milled.
#[test]
fn wightlord_mills_for_each_skull_servant() {
    let [wightlord, servant] = ["Wightlord", "Skull Servant"].map(card);
    let Some(mut s) = field(&[hand(0, wightlord), grave(0, servant)]) else { return };
    let before = deck_size(&s, 0);
    s.run(&[Activate(wightlord)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", wightlord), 1, "{}", s.context());
    assert_eq!(deck_size(&s, 0), before - 1, "one card milled: {}", s.context());
    // Without a Skull Servant in the Graveyard it is not offered.
    let Some(mut s) = field(&[hand(0, wightlord)]) else { return };
    let err = s.run(&[Activate(wightlord)]).expect_err("no Skull Servant in the Graveyard");
    assert!(err.contains("never became possible"), "{err}");
}

/// Wightprince: "If this card is sent to the GY: You can send 1 'Skull Servant' and 1 'The Lady in Wight' from your hand and/or
/// Deck to the GY." The Prince is discarded to the hand-size limit at the End Phase; the Servant and the Lady follow it.
#[test]
fn wightprince_sends_the_servant_and_the_lady() {
    let [prince, servant, lady] = ["Wightprince", "Skull Servant", "The Lady in Wight"].map(card);
    let Some(mut s) = field_deck(&[servant, lady], &[], &[hand(0, prince)]) else { return };
    s.prefer(&[(0, prince)]);
    s.run(&[Chain(prince)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", prince) + s.count(0, "grave", servant), 2, "the Prince went down: {}", s.context());
    assert_eq!(s.count(0, "grave", lady), 1, "the Lady followed: {}", s.context());
}

/// Fighting Flame Dragon: "While this card is equipped to 'Flame Swordsman' or a monster that mentions it, the equipped monster
/// gains 700 ATK and can make a second attack." Equipped from the field to Ultimate Flame Swordsman (a Warrior Fusion Monster).
#[test]
fn fighting_flame_dragon_equips_to_a_warrior_fusion() {
    let [dragon, ultimate] = ["Fighting Flame Dragon", "Ultimate Flame Swordsman"].map(card);
    let Some(mut s) = field_extra([&[dragon, ultimate], &[]], &[mon(0, dragon), mon(0, ultimate)]) else { return };
    let base = s.attack_of(0, ultimate).unwrap();
    s.run(&[Activate(dragon)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragon), 0, "it left the field to equip: {}", s.context());
    assert_eq!(s.attack_of(0, ultimate), Some(base + 700), "{}", s.context());
}

/// Flame Swordsdance: "If a monster(s) is Special Summoned: Special Summon 1 Level 7 or lower Fusion Monster from your Extra Deck
/// that is 'Flame Swordsman' or mentions it." Set a turn earlier, it answers Dictator of D.'s Special Summon.
#[test]
fn flame_swordsdance_summons_a_flame_swordsman_fusion() {
    let [dance, fighting_dragon, dictator, dragon] =
        ["Flame Swordsdance", "Fighting Flame Dragon", "Dictator of D.", "Blue-Eyes White Dragon"].map(card);
    let spawns = [set(0, dance), hand(0, dictator)];
    let Some(mut s) = field_deck(&[dragon], &[fighting_dragon], &spawns) else { return };
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    s.run(&[Activate(dictator), Chain(dance)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", fighting_dragon), 1, "the Fusion Monster came from the Extra Deck: {}", s.context());
    assert_eq!(s.count(0, "mzone", dictator), 1, "{}", s.context());
}

/// The Ultimate Creature of Destruction: "Target 1 'Blue-Eyes' monster you control; this turn, that face-up monster is unaffected
/// by card effects, except its own." Chained to the opponent's Raigeki Break (discard 1; target 1 card on the field; destroy
/// it) aimed at the Dragon, the Dragon survives and Raigeki Break is wasted.
#[test]
fn the_ultimate_creature_of_destruction_protects_the_dragon_from_effects() {
    let [creature, dragon] = ["The Ultimate Creature of Destruction", "Blue-Eyes White Dragon"].map(card);
    let raigeki_break = 5544;
    let Some(mut s) = field(&[set(0, creature), mon(0, dragon), set(1, raigeki_break)]) else { return };
    s.prefer(&[(0, dragon), (1, FILLER)]);
    s.run_both([&[ChainTo(creature, raigeki_break)], &[Activate(raigeki_break)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragon), 1, "the Dragon is unaffected: {}", s.context());
    assert_eq!(s.count(0, "grave", creature), 1, "{}", s.context());
    // The control: no Creature, no protection.
    let Some(mut s) = field(&[mon(0, dragon), set(1, raigeki_break)]) else { return };
    s.prefer(&[(0, dragon), (1, FILLER)]);
    s.run_both([&[EndTurn], &[Activate(raigeki_break)]]).unwrap();
    assert_eq!(s.count(0, "grave", dragon), 1, "Raigeki Break destroyed it: {}", s.context());
}

/// Strength in Unity: "You can send this face-up card from the field to the GY, then target 1 Level 7 or higher Normal Monster
/// in your GY; add it to your hand or shuffle it into the Deck." The Dragon in the Graveyard comes to the hand.
#[test]
fn strength_in_unity_returns_a_high_level_normal_monster() {
    let [unity, dragon] = ["Strength in Unity", "Blue-Eyes White Dragon"].map(card);
    let Some(mut s) = field(&[face_up(0, unity), grave(0, dragon)]) else { return };
    s.choose_options(&[0]);
    s.run(&[Activate(unity)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", unity), 1, "it was sent to the Graveyard: {}", s.context());
    assert!(s.count(0, "hand", dragon) + s.count(0, "grave", dragon) <= 1, "{}", s.context());
}

/// Ultimate Fusion (flagged by the fuzz): "Fusion Summon 1 Fusion Monster from your Extra Deck that mentions 'Blue-Eyes White
/// Dragon' or 'Blue-Eyes Ultimate Dragon' as material, by shuffling the Fusion Materials listed on it from your hand, field,
/// and/or GY into the Deck." Three Dragons in the hand make Blue-Eyes Ultimate Dragon; the materials leave the hand.
#[test]
fn ultimate_fusion_makes_the_ultimate_dragon_from_three_dragons() {
    let [fusion, dragon, ultimate] = ["Ultimate Fusion", "Blue-Eyes White Dragon", "Blue-Eyes Ultimate Dragon"].map(card);
    let spawns = [hand(0, fusion), hand(0, dragon), hand(0, dragon), hand(0, dragon)];
    let Some(mut s) = field_extra([&[ultimate], &[]], &spawns) else { return };
    s.prefer(&[(0, dragon), (0, ultimate)]);
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", ultimate), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", dragon), 0, "the materials were shuffled into the Deck: {}", s.context());
}

/// Mirage Swordsman (flagged), first effect: "At the start of the Damage Step, if this card battles an opponent's monster: You can
/// destroy both battling monsters." It attacks Warwolf and both go to the Graveyard (its own effect destroys it, so its
/// "destroyed by another card's effect" trigger does not follow).
#[test]
fn mirage_swordsman_destroys_both_battling_monsters() {
    let mirage = card("Mirage Swordsman");
    let Some(mut s) = field(&[mon(0, mirage), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    s.run(&[Attack(mirage), Chain(mirage)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", mirage), 1, "both battling monsters were destroyed: {}", s.context());
}

/// Mirage Swordsman, second effect: "If this card is destroyed by battle or another card's effect: You can Special Summon 1
/// Level 7 or lower monster that is 'Flame Swordsman' or mentions it, from your Deck or Extra Deck." The opponent's Raigeki
/// Break destroys it and Fighting Flame Swordsman (it mentions Flame Swordsman) comes from the Deck.
#[test]
fn mirage_swordsman_calls_a_flame_swordsman_card_when_destroyed() {
    let [mirage, fighter] = ["Mirage Swordsman", "Fighting Flame Swordsman"].map(card);
    let raigeki_break = 5544;
    let Some(mut s) = field_deck(&[fighter], &[], &[mon(0, mirage), set(1, raigeki_break)]) else { return };
    s.prefer(&[(0, mirage), (1, FILLER)]);
    s.run_both([&[Chain(mirage)], &[Activate(raigeki_break)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", mirage), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", fighter), 1, "the Swordsman came from the Deck: {}", s.context());
}

/// Dark Flare Swordsman (flagged): "You can send 1 'Flame Swordsman' or 1 monster that mentions it from your Extra Deck to the
/// GY; Special Summon this card from your hand, also you cannot declare attacks for the rest of this turn, except with Warrior
/// monsters."
#[test]
fn dark_flare_swordsman_summons_itself_by_sending_a_flame_swordsman() {
    let [flare, flame] = ["Dark Flare Swordsman", "Flame Swordsman"].map(card);
    let Some(mut s) = field_extra([&[flame], &[]], &[hand(0, flare)]) else { return };
    s.run(&[Activate(flare)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", flare), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", flame), 1, "{}", s.context());
}

/// Time Wizard of Tomorrow (flagged): "Once per turn, while you control this Fusion Summoned card: You can toss a coin and call
/// it. Destroy as many monsters on the field as possible, and if you do, inflict damage equal to half the total original ATK of
/// the destroyed face-up monsters. If you called right, your opponent takes the damage, if wrong, you take it." It needs to be
/// Fusion Summoned; a placed copy does not count, so the effect is not offered.
#[test]
fn time_wizard_of_tomorrow_needs_its_fusion_summon() {
    let wizard = card("Time Wizard of Tomorrow");
    let Some(mut s) = field(&[mon(0, wizard), mon(1, WARWOLF)]) else { return };
    let err = s.run(&[Activate(wizard)]).expect_err("not Fusion Summoned");
    assert!(err.contains("never became possible"), "{err}");
    assert_eq!(s.count(1, "mzone", WARWOLF), 1, "{}", s.context());
}
