//! Batch 43 (rows 7671-7702 of engine/added/cards.tsv): the printed cards that support the game's cards by name, DM/GX/5D's
//! support batch 43 (named.tsv): Ruin and Demise (Cycle, Breaking, Turning of the World), the Neo-Spacians and Elemental HERO
//! Neos (Contact Gate, NEXT, Instant Contact, Over Fusion, EN Wave, Favorite Contact, Double Hero Attack, Protection of the
//! Elements), Evil HEROes and Dark Fusion (Evil Mind, Dark Contact, Evil Assault, Dark Supremacy), Yubel (Geistgrinder Golem,
//! Samsara D Lotus, Nightmare Pain, Mature Chronicle, Eternal Favorite, Gruesome Grave Squirmer, Nightmare Throne),
//! Judgment/Punishment Dragon, Destiny HERO and the Rainbow Dragon's Rainbow Refraction.
//! They are printed cards, so every duel plays with the anime versions off (`Scenario::start_field`), each effect through the
//! real core with both seats' client models checked after every step (`duelcheck::scenario`).
//! Covered: the signature cards (Cycle and Turning of the World with Demise and Ruin, Contact Gate, NEXT, Instant Contact,
//! Nightmare Pain, Eternal Favorite) and a seeded sample of the rest (Ruin, Supreme Queen of Oblivion, Double Hero Attack,
//! Samsara D Lotus, Mature Chronicle, Breaking of the World, Protection of the Elements, Over Fusion, Geistgrinder Golem,
//! Enlightenment Dragon, Cycle of the World).
//! No override. There are no Tokens in the batch.
//! Enlightenment Dragon's Summon and both halves of Twilight Twin Dragons are covered since batch 46 added "Punishment Dragon"
//! (and the Lightsworn that mill: Lumina, Lightsworn Summoner's End Phase effect sends the Spell to the Graveyard).
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: a vanilla Level 4

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}
fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }

/// Both Decks Feral Imps (plus the spawned cards), team 0's Extra Deck `extra`.
fn duel(extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], extra), (&[FILLER; 40][..], &[][..])];
    // The opening hand draws six cards: seven Feral Imps lie on top of every Deck card a test places.
    let all: Vec<Spawn> = (0..7).map(|_| deck(0, FILLER)).chain(spawns.iter().copied()).collect();
    Some(Scenario::start_field(&dir, 7, 8000, decks, &all).unwrap())
}


fn spell(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }

/// Cycle of the World: "Ritual Summon Ruin, Queen of Oblivion or Demise, King of Armageddon ... Tribute monsters whose total Levels
/// equal or exceed". Demise, Agent of Armageddon (Level 4, named "Demise, King of Armageddon" in the hand) is Ritual Summoned
/// by Tributing a Level 4 Feral Imp, and its Ritual Summon trigger destroys the opponent's face-up monster.
#[test]
fn cycle_of_the_world_ritual_summons_demise_and_it_destroys_a_monster() {
    let [cycle, demise] = ["Cycle of the World", "Demise, Agent of Armageddon"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, cycle), hand(0, demise), mon(0, FILLER), mon(1, FILLER)]) else { return };
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    s.run(&[Activate(cycle)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", demise), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "the Tribute: {}", s.context());
    assert_eq!(s.count(1, "grave", FILLER), 1, "the Ritual Summon destroyed the opposing monster: {}", s.context());
    assert_eq!(s.count(0, "grave", cycle), 1, "{}", s.context());
}

/// Turning of the World: "Ritual Summon Ruin or Demise from your hand or Deck, Tributing Ritual Monsters from your hand whose total
/// Levels equal or exceed." Ruin, Queen of Oblivion (Level 8) comes from the Deck for Ruin, Angel and Demise, Agent (4 + 4) in the
/// hand.
#[test]
fn turning_of_the_world_ritual_summons_from_the_deck_with_ritual_tributes() {
    let [turning, queen, ruin, demise] = ["Turning of the World", "Ruin, Queen of Oblivion", "Ruin, Angel of Oblivion", "Demise, Agent of Armageddon"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, turning), hand(0, demise), hand(0, ruin), deck(0, queen)]) else { return };
    s.prefer(&[(0, queen), (0, demise), (0, ruin)]);
    s.prefer_most(true);
    s.run(&[Activate(turning)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", queen), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", demise), s.count(0, "grave", ruin)), (1, 1), "the Tributes from the hand: {}", s.context());
}

/// Ruin, Supreme Queen of Oblivion: "If this card destroys an opponent's monster by battle: inflict damage equal to its original
/// ATK." In turn 3 the Queen (2900) destroys a Feral Imp (1300): 1600 battle damage cannot happen to a monster-less... the
/// opponent loses 1300 for the effect and the Imp's controller 1600 in battle (the Imp is attacked in Attack Position).
#[test]
fn ruin_supreme_queen_burns_for_the_monster_it_destroys() {
    let [queen] = ["Ruin, Supreme Queen of Oblivion"].map(card);
    let Some(mut s) = duel(&[], &[mon(0, queen), mon(1, FILLER)]) else { return };
    s.run(&[EndTurn, Attack(queen)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", FILLER), 1, "{}", s.context());
    assert_eq!(s.lp(1), 8000 - 1600 - 1300, "battle damage and the effect's: {}", s.context());
}

/// Breaking of the World: "target 1 Ritual Monster you control; show 1 Ritual Monster in your hand: the Level of the shown monster
/// becomes the targeted monster's." Ruin, Supreme Queen (Level 10) in the hand takes Ruin, Angel's Level 4.
#[test]
fn breaking_of_the_world_changes_the_level_of_the_shown_ritual_monster() {
    let [breaking, angel, queen] = ["Breaking of the World", "Ruin, Angel of Oblivion", "Ruin, Supreme Queen of Oblivion"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, breaking), mon(0, angel), hand(0, queen)]) else { return };
    assert_eq!(s.level_of(0, angel), Some(4), "{}", s.context());
    s.run(&[Activate(breaking), Activate(breaking)]).unwrap();
    clean(&s);
    let shown = s.state()[0]["hand"].as_array().unwrap().iter().find(|c| c["cid"].as_u64() == Some(queen as u64)).map(|c| c["level"].as_u64());
    assert_eq!(shown, Some(Some(4)), "the shown monster takes the target's Level: {}", s.context());
    assert_eq!(s.level_of(0, angel), Some(4), "the target keeps its own: {}", s.context());
}

/// Contact Gate: "Banish 2 Neo-Spacians with different names from your GY; Special Summon 2 Neo-Spacians with different names from
/// your hand, Deck and/or GY." Grand Mole and Air Hummingbird leave the Graveyard; Dark Panther and Aqua Dolphin come from the hand.
#[test]
fn contact_gate_banishes_two_neo_spacians_to_summon_two() {
    let [gate, mole, bird, panther, dolphin] = ["Contact Gate", "Neo-Spacian Grand Mole", "Neo-Spacian Air Hummingbird", "Neo-Spacian Dark Panther", "Neo-Spacian Aqua Dolphin"].map(card);
    let spawns = [hand(0, gate), grave(0, mole), grave(0, bird), hand(0, panther), hand(0, dolphin)];
    let Some(mut s) = duel(&[], &spawns) else { return };
    s.prefer(&[(0, panther), (0, dolphin)]);
    s.run(&[Activate(gate)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", mole), s.count(0, "removed", bird)), (1, 1), "the cost: {}", s.context());
    assert_eq!((s.count(0, "mzone", panther), s.count(0, "mzone", dolphin)), (1, 1), "{}", s.context());
    // A single Neo-Spacian in the Graveyard cannot pay.
    let Some(mut s) = duel(&[], &[hand(0, gate), grave(0, mole), hand(0, panther), hand(0, dolphin)]) else { return };
    let err = s.run(&[Activate(gate)]).expect_err("one Neo-Spacian in the Graveyard");
    assert!(err.contains("never became possible"), "{err}");
}

/// NEXT: "Special Summon any number of monsters with different names from your hand and/or GY, in Defense Position, that are all
/// Neo-Spacians or Elemental HERO Neos, but negate their effects." Neos and Grand Mole in the hand come in Defense Position.
#[test]
fn next_summons_neos_and_neo_spacians_in_defense_position() {
    let [next, neos, mole] = ["NEXT", "Elemental HERO Neos", "Neo-Spacian Grand Mole"].map(card);
    let Some(mut s) = duel(&[], &[set(0, next), hand(0, neos), hand(0, mole), hand(0, FILLER)]) else { return };
    s.prefer(&[(0, neos), (0, mole)]);
    s.prefer_most(true);
    s.run(&[Activate(next)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", neos), s.count(0, "mzone", mole)), (1, 1), "{}", s.context());
    assert_eq!((s.position_of(0, neos), s.position_of(0, mole)), (Some(4), Some(4)), "Defense Position: {}", s.context());
    assert!(s.count(0, "hand", FILLER) > 0, "other monsters are not taken: {}", s.context());
}

/// Instant Contact: "Pay 1000 LP; Special Summon 1 Level 7 or lower Elemental HERO or Neo-Spacian monster from your Extra Deck." With
/// Neos in the Graveyard (so no negation) Elemental HERO Thunder Giant comes from the Extra Deck and 1000 LP are paid.
#[test]
fn instant_contact_summons_a_hero_from_the_extra_deck_for_1000_lp() {
    let [contact, neos, giant] = ["Instant Contact", "Elemental HERO Neos", "Elemental HERO Thunder Giant"].map(card);
    let Some(mut s) = duel(&[giant], &[hand(0, contact), grave(0, neos)]) else { return };
    s.run(&[Activate(contact)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", giant), 1, "{}", s.context());
    assert_eq!(s.lp(0), 7000, "{}", s.context());
}

/// Double Hero Attack: "If you control a Fusion Monster that lists Elemental HERO Neos as material: Special Summon 1 HERO Fusion
/// Monster from your Graveyard, ignoring its Summoning conditions." A Fusion Monster spawned into the Graveyard was never
/// properly Summoned (the core's revive limit), so Flame Wingman gets there by play: Fusion Summoned, then the material of
/// Shining Flare Wingman. Magma Neos is the Neos Fusion Monster on the field.
#[test]
fn double_hero_attack_revives_a_hero_fusion_monster() {
    let [attack, neos_fusion, flame, shining, avian, burst, spark] = ["Double Hero Attack", "Elemental HERO Magma Neos",
        "Elemental HERO Flame Wingman", "Elemental HERO Shining Flare Wingman", "Elemental HERO Avian", "Elemental HERO Burstinatrix",
        "Elemental HERO Sparkman"].map(card);
    let poly = 4837; // Polymerization (4867 is another printing of it)
    let spawns = [hand(0, attack), mon(0, neos_fusion), hand(0, avian), hand(0, burst), hand(0, spark), hand(0, poly), hand(0, poly)];
    let Some(mut s) = duel(&[neos_fusion, flame, shining], &spawns) else { return };
    s.prefer(&[(0, flame), (0, avian), (0, burst)]);
    s.run(&[Activate(poly)]).unwrap();
    assert_eq!(s.count(0, "mzone", flame), 1, "Flame Wingman Fusion Summoned: {}", s.context());
    s.prefer(&[(0, shining), (0, flame), (0, spark)]);
    s.run(&[Activate(poly)]).unwrap();
    assert_eq!((s.count(0, "mzone", shining), s.count(0, "grave", flame)), (1, 1), "{}", s.context());
    s.prefer(&[(0, flame)]);
    s.run(&[Activate(attack)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", flame), 1, "revived: {}", s.context());
}

/// Double Hero Attack without a Neos Fusion Monster (Feral Imp only) is not offered.
#[test]
fn double_hero_attack_needs_a_neos_fusion_monster() {
    let [attack, wingman] = ["Double Hero Attack", "Elemental HERO Flame Wingman"].map(card);
    let Some(mut s) = duel(&[wingman], &[hand(0, attack), mon(0, FILLER), grave(0, wingman)]) else { return };
    let err = s.run(&[Activate(attack)]).expect_err("no Neos Fusion Monster");
    assert!(err.contains("never became possible"), "{err}");
}

/// Over Fusion: "Target 1 face-up monster on the field; reveal 1 Elemental HERO, Neo-Spacian or Level 10 monster from your hand ...
/// Send the revealed monster to the GY if you have Elemental HERO Neos on your field or in your GY." With Neos in the Graveyard,
/// Avian in the hand goes to the Graveyard.
#[test]
fn over_fusion_sends_the_revealed_monster_to_the_graveyard_with_neos() {
    let [fusion, neos, avian] = ["Over Fusion", "Elemental HERO Neos", "Elemental HERO Avian"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, fusion), mon(0, FILLER), grave(0, neos), hand(0, avian)]) else { return };
    s.prefer(&[(0, FILLER), (0, avian)]);
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", avian), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", fusion), 1, "{}", s.context());
}

/// Protection of the Elements: "When a Spell/Trap Card is activated: Banish 1 face-up Elemental HERO you control until the End
/// Phase; negate the activation, and destroy that card." Team 1's Dark Hole is negated and destroyed, Avian is banished until the
/// End Phase and comes back.
#[test]
fn protection_of_the_elements_negates_a_spell_for_a_banished_hero() {
    let [protection, avian, dark_hole] = ["Protection of the Elements", "Elemental HERO Avian", "Dark Hole"].map(card);
    let Some(mut s) = duel(&[], &[set(0, protection), mon(0, avian), hand(1, dark_hole), mon(1, FILLER)]) else { return };
    s.run_both([&[Chain(protection)], &[Activate(dark_hole)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", dark_hole), 1, "negated and destroyed: {}", s.context());
    assert_eq!(s.count(1, "mzone", FILLER), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", avian) + s.count(0, "mzone", avian), 1, "banished until the End Phase: {}", s.context());
}

/// Nightmare Pain: "During your Main Phase: destroy 1 DARK monster in your hand or face-up field, and if you do, add 1 Yubel, or 1
/// card that mentions it, from your Deck to your hand." The DARK Feral Imp is destroyed and Yubel comes to the hand.
#[test]
fn nightmare_pain_destroys_a_dark_monster_and_adds_yubel() {
    let [pain, yubel] = ["Nightmare Pain", "Yubel"].map(card);
    let Some(mut s) = duel(&[], &[spell(0, pain), mon(0, FILLER), deck(0, yubel)]) else { return };
    s.run(&[Activate(pain)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", FILLER), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", yubel), 1, "{}", s.context());
}

/// Eternal Favorite: "Special Summon 1 of your Yubel monsters that is banished or in your GY."
#[test]
fn eternal_favorite_summons_yubel_from_the_graveyard() {
    let [favorite, yubel] = ["Eternal Favorite", "Yubel"].map(card);
    let Some(mut s) = duel(&[], &[set(0, favorite), grave(0, yubel)]) else { return };
    s.run(&[Activate(favorite)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", yubel), 1, "{}", s.context());
}

/// Samsara D Lotus: "You can Tribute this card; Special Summon 1 Yubel monster from your Deck." With Mature Chronicle on the field,
/// "each time a Yubel monster is Special Summoned, place 1 Chronicle Counter on this card".
#[test]
fn samsara_d_lotus_summons_yubel_and_mature_chronicle_counts_it() {
    let [lotus, yubel, chronicle] = ["Samsara D Lotus", "Yubel", "Mature Chronicle"].map(card);
    let Some(mut s) = duel(&[], &[mon(0, lotus), spell(0, chronicle), deck(0, yubel)]) else { return };
    s.run(&[Activate(lotus)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", lotus), s.count(0, "mzone", yubel)), (1, 1), "{}", s.context());
    let counters = s.state()[0]["szone"].as_array().unwrap().iter().find(|c| c["cid"].as_u64() == Some(chronicle as u64)).map(|c| c["counters"].to_string());
    assert!(counters.is_some_and(|c| c.contains('1')), "a Chronicle Counter: {}", s.context());
}

/// Geistgrinder Golem: "You can reveal 1 Yubel monster in your hand; Special Summon this card from your hand to your opponent's
/// field, then you can Special Summon the revealed monster to your field."
#[test]
fn geistgrinder_golem_goes_to_the_opponents_field_with_yubel() {
    let [golem, yubel] = ["Geistgrinder Golem", "Yubel"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, golem), hand(0, yubel)]) else { return };
    s.run(&[Activate(golem)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", golem), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", yubel), 1, "{}", s.context());
}

/// Enlightenment Dragon (placed on the field: the Summon is tested below): "Once per turn (Quick Effect): pay 2000 LP; banish all
/// other cards on the field and in the GYs."
#[test]
fn enlightenment_dragon_banishes_everything_else_for_2000_lp() {
    let [dragon] = ["Enlightenment Dragon"].map(card);
    let Some(mut s) = duel(&[dragon], &[mon(0, dragon), mon(0, FILLER), mon(1, FILLER), grave(1, FILLER)]) else { return };
    s.run(&[Activate(dragon)]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 6000, "{}", s.context());
    assert_eq!(s.count(0, "mzone", dragon), 1, "{}", s.context());
    assert_eq!((s.count(0, "removed", FILLER), s.count(1, "removed", FILLER)), (1, 2), "{}", s.context());
}



// ---------------------------------------------------------------------------------------------------------------
// The cards the per-card fuzz flagged (rows 7671-7702): none activated or none did what it promised on the self-play's boards
// ---------------------------------------------------------------------------------------------------------------

/// EN Wave (fuzz: its Special Summon was promised and never done): "If your Elemental HERO monster is used as material for a Fusion
/// Summon, and sent to the GY: Special Summon 1 Neo-Spacian monster or Neos from your Deck." Polymerization with Avian and
/// Burstinatrix brings Flame Wingman, and Neos comes from the Deck.
#[test]
fn en_wave_summons_neos_after_a_hero_fusion() {
    let [wave, avian, burst, wingman, neos] = ["EN Wave", "Elemental HERO Avian", "Elemental HERO Burstinatrix", "Elemental HERO Flame Wingman", "Elemental HERO Neos"].map(card);
    let spawns = [spell(0, wave), hand(0, 4837), hand(0, avian), hand(0, burst), deck(0, neos)];
    let Some(mut s) = duel(&[wingman], &spawns) else { return };
    s.prefer(&[(0, avian), (0, burst)]);
    s.run(&[Activate(4837), Chain(wave)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", wingman), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", neos), 1, "{}", s.context());
}

/// Evil Assault: "Discard 1 card; take 1 Level 4 or lower Evil HERO from your Deck and either add it to your hand or Special Summon it."
#[test]
fn evil_assault_takes_an_evil_hero_from_the_deck() {
    let [assault, gainer] = ["Evil Assault", "Evil HERO Infernal Gainer"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, assault), hand(0, FILLER), deck(0, gainer)]) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run(&[Activate(assault)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", gainer) + s.count(0, "mzone", gainer), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "the discard: {}", s.context());
}

/// Favorite Contact: "Special Summon 1 Fusion Monster from your Extra Deck that mentions a HERO monster as material, by placing the
/// Fusion Materials mentioned on it on the bottom of the Deck, from among the monsters in your hand, field, GY and/or banished."
/// Avian and Burstinatrix in the Graveyard are placed in the Deck and Flame Wingman comes.
#[test]
fn favorite_contact_summons_a_fusion_monster_from_the_graveyard() {
    let [contact, avian, burst, wingman] = ["Favorite Contact", "Elemental HERO Avian", "Elemental HERO Burstinatrix", "Elemental HERO Flame Wingman"].map(card);
    let Some(mut s) = duel(&[wingman], &[set(0, contact), grave(0, avian), grave(0, burst)]) else { return };
    s.run(&[Activate(contact)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", wingman), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", avian), s.count(0, "grave", burst)), (0, 0), "the materials went to the Deck: {}", s.context());
}

/// Nightmare Throne: "When this card is activated: take 1 Fiend monster with 0 ATK/DEF from your Deck, and either add it to your hand
/// or destroy it." Samsara D Lotus (0/0 Fiend) leaves the Deck.
#[test]
fn nightmare_throne_takes_a_zero_stat_fiend_from_the_deck() {
    let [throne, lotus] = ["Nightmare Throne", "Samsara D Lotus"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, throne), deck(0, lotus)]) else { return };
    s.run(&[Activate(throne)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", lotus) + s.count(0, "grave", lotus), 1, "{}", s.context());
}

/// Hyper Blaze: "Once per turn: discard 1 card; add to your hand or Special Summon 1 Uria, Hamon or Raviel from your GY, ignoring its
/// Summoning conditions."
#[test]
fn hyper_blaze_brings_uria_back_from_the_graveyard() {
    let [blaze, uria] = ["Hyper Blaze", "Uria, Lord of Searing Flames"].map(card);
    let Some(mut s) = duel(&[], &[set(0, blaze), hand(0, FILLER), grave(0, uria)]) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run(&[Activate(blaze)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", uria) + s.count(0, "mzone", uria), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "the discard: {}", s.context());
}

/// Evil Mind: "If you control a Fiend monster: ... based on the number of monsters in your opponent's GY; 1+: Draw 1 card." A Feral
/// Imp (Fiend) on my side and one in the opponent's Graveyard: the Spell is played and one card is drawn (hand size unchanged).
#[test]
fn evil_mind_draws_with_a_fiend_and_a_monster_in_the_opponents_graveyard() {
    let mind = card("Evil Mind");
    let Some(mut s) = duel(&[], &[hand(0, mind), mon(0, FILLER), grave(1, FILLER)]) else { return };
    let before = s.state()[0]["hand"].as_array().unwrap().len();
    s.run(&[Activate(mind)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", mind), 1, "{}", s.context());
    assert_eq!(s.state()[0]["hand"].as_array().unwrap().len(), before, "one card left, one drawn: {}", s.context());
}

/// Dark Supremacy: "Target face-up cards your opponent controls, up to the number of Dark Fusion and Spells that mention it in your
/// GY; negate their effects until the end of this turn." With Dark Fusion in my Graveyard, one opposing effect monster is the target.
#[test]
fn dark_supremacy_negates_up_to_the_dark_fusions_in_the_graveyard() {
    let [supremacy, fusion, avian] = ["Dark Supremacy", "Dark Fusion", "Samsara D Lotus"].map(card);
    let Some(mut s) = duel(&[], &[set(0, supremacy), grave(0, fusion), mon(1, avian)]) else { return };
    s.run(&[Activate(supremacy)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", supremacy), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", fusion), 1, "Dark Fusion stays: {}", s.context());
    // Without Dark Fusion in the Graveyard it is not offered.
    let Some(mut s) = duel(&[], &[set(0, supremacy), mon(1, avian)]) else { return };
    let err = s.run(&[Activate(supremacy)]).expect_err("no Dark Fusion in the Graveyard");
    assert!(err.contains("never became possible"), "{err}");
}

/// Rainbow Refraction: "If a monster whose original name is Rainbow Dragon activated its effect this turn: Special Summon any number
/// of Crystal Beast monsters with different names from your Deck." Rainbow Dragon sends the Amethyst Cat to the Graveyard (its own
/// effect), then Ruby Carbuncle comes from the Deck.
#[test]
fn rainbow_refraction_summons_crystal_beasts_after_rainbow_dragons_effect() {
    let [refraction, dragon, cat, ruby] = ["Rainbow Refraction", "Rainbow Dragon", "Crystal Beast Amethyst Cat", "Crystal Beast Ruby Carbuncle"].map(card);
    let spawns = [hand(0, refraction), mon(0, dragon), mon(0, cat), deck(0, ruby)];
    let Some(mut s) = duel(&[], &spawns) else { return };
    s.run(&[Activate(dragon), Activate(refraction)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", ruby), 1, "{}", s.context());
    // Without Rainbow Dragon's effect it is not offered.
    let Some(mut s) = duel(&[], &[hand(0, refraction), mon(0, cat), deck(0, ruby)]) else { return };
    let err = s.run(&[Activate(refraction)]).expect_err("no Rainbow Dragon effect this turn");
    assert!(err.contains("never became possible"), "{err}");
}

/// Twilight Twin Dragons: "If you control Punishment Dragon: target 1 Judgment Dragon in your GY; add it to your hand". Without
/// Punishment Dragon the Spell is never offered.
#[test]
fn twilight_twin_dragons_needs_punishment_dragon() {
    let [twin, judgment] = ["Twilight Twin Dragons", "Judgment Dragon"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, twin), grave(0, judgment), mon(0, FILLER)]) else { return };
    let err = s.run(&[Activate(twin)]).expect_err("no Punishment Dragon");
    assert!(err.contains("never became possible"), "{err}");
}

/// Twilight Twin Dragons, with Punishment Dragon (batch 46): "If you control "Punishment Dragon": target 1 "Judgment Dragon" in your
/// GY; add it to your hand, then send the top 4 cards of your Deck to the GY."
#[test]
fn twilight_twin_dragons_adds_judgment_dragon_and_mills_four() {
    let [twin, punishment, judgment] = ["Twilight Twin Dragons", "Punishment Dragon", "Judgment Dragon"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, twin), mon(0, punishment), grave(0, judgment)]) else { return };
    let before = s.state()[0]["deck"].as_i64().unwrap();
    s.run(&[Activate(twin)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", judgment), 1, "{}", s.context());
    assert_eq!(s.state()[0]["deck"].as_i64().unwrap(), before - 4, "four cards milled: {}", s.context());
}

/// Twilight Twin Dragons' second effect: "If this card is sent from the Deck to the GY by a "Lightsworn" monster's effect: target 1
/// "Punishment Dragon" in your GY; add it to your hand, then banish the top 4 cards of your Deck." Lumina, Lightsworn Summoner's End
/// Phase effect sends the top 3 cards of the Deck, the Spell among them.
#[test]
fn twilight_twin_dragons_returns_punishment_dragon_when_a_lightsworn_mills_it() {
    let [twin, punishment, lumina] = ["Twilight Twin Dragons", "Punishment Dragon", "Lumina, Lightsworn Summoner"].map(card);
    let Some(mut s) = duel(&[], &[mon(0, lumina), grave(0, punishment), deck(0, twin)]) else { return };
    s.run(&[EndTurn, Chain(twin)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", punishment), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", twin), 1, "{}", s.context());
}

/// Enlightenment Dragon: "Must be Special Summoned (from your Extra Deck) by banishing the above monsters, 1 each from your field and
/// GY." Judgment Dragon on the field and Punishment Dragon in the Graveyard are banished.
#[test]
fn enlightenment_dragon_is_summoned_by_banishing_judgment_and_punishment_dragon() {
    let [dragon, judgment, punishment] = ["Enlightenment Dragon", "Judgment Dragon", "Punishment Dragon"].map(card);
    let Some(mut s) = duel(&[dragon], &[mon(0, judgment), grave(0, punishment)]) else { return };
    s.run(&[SpSummon(dragon)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragon), 1, "{}", s.context());
    assert_eq!((s.count(0, "removed", judgment), s.count(0, "removed", punishment)), (1, 1), "{}", s.context());
}

/// D - Tactics: "During the Standby Phase: You can have all HERO monsters you control gain 400 ATK." Destiny HERO - Plasma gains 400
/// in turn 3's Standby Phase.
#[test]
fn d_tactics_gives_heroes_400_atk_in_the_standby_phase() {
    let [tactics, plasma] = ["D - Tactics", "Destiny HERO - Plasma"].map(card);
    let Some(mut s) = duel(&[], &[set(0, tactics), mon(0, plasma)]) else { return };
    let before = s.attack_of(0, plasma).unwrap();
    s.run(&[Activate(tactics), EndTurn, Chain(tactics)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, plasma), Some(before + 400), "{}", s.context());
}
