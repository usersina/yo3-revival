//! "Waking the Dragons": the Lady of Lament, the Wicked Gods' and Relinquished's later support.
//! Each scenario runs the real core and compares both clients' boards after each step.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp (Fiend, DARK, Level 4, 1300/1400)

fn spawn(team: u32, place: SpawnPlace, cid: u16) -> Spawn {
    Spawn { team, place, cid }
}

fn field(spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], &[][..]); 2];
    Some(Scenario::start_field(&dir, 7, 8000, decks, spawns).unwrap())
}

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "{:#?}\n{}", s.problems, s.context());
}

/// Deck spawns for `team` that the opening and turn draws (six cards) leave in place: filler on top, then these cards.
fn deck(team: u32, cids: &[u16]) -> Vec<Spawn> {
    let mut spawns = vec![spawn(team, Deck, FILLER); 6];
    spawns.extend(cids.iter().map(|&cid| spawn(team, Deck, cid)));
    spawns
}

fn hand(s: &Scenario, team: usize) -> usize {
    s.state()[team]["hand"].as_array().map_or(0, Vec::len)
}

/// How many of these cards a team has in a place.
fn total(s: &Scenario, team: usize, place: &str, cids: &[u16]) -> usize {
    cids.iter().map(|&cid| s.count(team, place, cid)).sum()
}

/// "You can banish 1 Trap from your hand or GY; Special Summon this card from your hand."
#[test]
fn alice_special_summons_herself_by_banishing_a_trap() {
    let [alice, hole] = ["Alice, Lady of Lament", "Trap Hole"].map(card);
    let Some(mut s) = field(&[spawn(0, Hand, alice), spawn(0, Grave, hole)]) else { return };
    s.run(&[Activate(alice)]).unwrap();
    assert_eq!((s.count(0, "mzone", alice), s.count(0, "removed", hole)), (1, 1), "{}", s.context());
    clean(&s);
}

/// "When this card is Normal Summoned: You can target 1 "Lady of Lament" monster in your GY; Special Summon it."
#[test]
fn alice_normal_summon_revives_a_lady_of_lament() {
    let [alice, lilith] = ["Alice, Lady of Lament", "Lilith, Lady of Lament"].map(card);
    let Some(mut s) = field(&[spawn(0, Hand, alice), spawn(0, Grave, lilith)]) else { return };
    s.run(&[Summon(alice)]).unwrap();
    assert_eq!((s.count(0, "mzone", alice), s.count(0, "mzone", lilith)), (1, 1), "{}", s.context());
    clean(&s);
}

/// "If this card is Tributed ...: You can add 1 Fiend monster whose combined ATK & DEF equal 2000 from your Deck to your
/// hand, except "Alice"" (Malice's Tribute pays with Alice; Dark Mimic LV3 is 1000/1000, Feral Imp 1300/1400 is not).
#[test]
fn alice_searches_a_two_thousand_fiend_when_tributed() {
    let [alice, malice, hole, mimic] =
        ["Alice, Lady of Lament", "Malice, Lady of Lament", "Trap Hole", "Dark Mimic LV3"].map(card);
    let mut spawns = vec![spawn(0, Monster, alice), spawn(0, Monster, malice), spawn(0, Grave, hole)];
    spawns.extend(deck(0, &[FILLER, mimic]));
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, alice), (0, malice), (0, mimic)]);
    s.run(&[Activate(malice)]).unwrap();
    assert_eq!((s.count(0, "grave", alice), s.count(0, "hand", mimic), s.count(0, "hand", FILLER)), (1, 1, 6), "{}", s.context());
    clean(&s);
}

/// "(Quick Effect): You can Tribute 1 DARK monster; reveal 3 Normal Traps from your Deck, your opponent randomly chooses
/// 1 for you to Set on your field, and you shuffle the rest back into your Deck."
#[test]
fn lilith_tributes_a_dark_monster_to_set_one_of_three_revealed_traps() {
    let [lilith, hole, mirror, armor] = ["Lilith, Lady of Lament", "Trap Hole", "Mirror Force", "Sakuretsu Armor"].map(card);
    let traps = [hole, mirror, armor];
    let mut spawns = vec![spawn(0, Monster, lilith), spawn(0, Monster, FILLER)];
    spawns.extend(deck(0, &traps));
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, FILLER)]);
    s.prefer_most(true);
    s.run(&[Activate(lilith)]).unwrap();
    assert_eq!((s.count(0, "grave", FILLER), total(&s, 0, "szone", &traps)), (1, 1), "{}", s.context());
    clean(&s);
}

/// "If this card is Normal Summoned, its original ATK becomes 1000."
#[test]
fn lilith_normal_summoned_has_one_thousand_attack() {
    let lilith = card("Lilith, Lady of Lament");
    let Some(mut s) = field(&[spawn(0, Hand, lilith)]) else { return };
    s.run(&[Summon(lilith)]).unwrap();
    assert_eq!(s.attack_of(0, lilith), Some(1000), "{}", s.context());
    clean(&s);
}

/// "(Quick Effect): You can Tribute 2 monsters, then target 1 of your Normal Traps that is banished or in your GY; Set that
/// target, but place it on the bottom of the Deck when it leaves the field."
#[test]
fn malice_tributes_two_monsters_to_set_a_trap_from_the_graveyard() {
    let [malice, hole] = ["Malice, Lady of Lament", "Trap Hole"].map(card);
    let Some(mut s) = field(&[spawn(0, Monster, malice), spawn(0, Monster, FILLER), spawn(0, Grave, hole)]) else { return };
    s.run(&[Activate(malice)]).unwrap();
    assert_eq!((s.count(0, "grave", malice), s.count(0, "grave", FILLER)), (1, 1), "{}", s.context());
    assert_eq!((s.count(0, "szone", hole), s.count(0, "grave", hole)), (1, 0), "{}", s.context());
    clean(&s);
}

/// "You can target 3 or 6 of your Normal Traps that are banished and/or in your GY; place them on the bottom of your Deck
/// in any order, then draw 1 card for every 3 cards placed."
#[test]
fn loris_returns_three_traps_to_the_deck_and_draws_one() {
    let [loris, hole, mirror, armor] = ["Loris, Lady of Lament", "Trap Hole", "Mirror Force", "Sakuretsu Armor"].map(card);
    let traps = [hole, mirror, armor];
    let mut spawns = vec![spawn(0, Monster, loris)];
    spawns.extend([spawn(0, Grave, hole), spawn(0, Grave, mirror), spawn(0, Banished, armor)]);
    let Some(mut s) = field(&spawns) else { return };
    let before = hand(&s, 0);
    s.run(&[Activate(loris)]).unwrap();
    assert_eq!((total(&s, 0, "grave", &traps), total(&s, 0, "removed", &traps)), (0, 0), "{}", s.context());
    assert_eq!(hand(&s, 0), before + 1, "{}", s.context());
    clean(&s);
}

/// "If another monster(s) is Tributed ...: You can target 1 Normal Trap in your GY; Set it." (Malice Tributes two Feral
/// Imps and sets one Trap; Loris sets the other.)
#[test]
fn loris_sets_a_trap_when_another_monster_is_tributed() {
    let [loris, malice, hole, mirror] = ["Loris, Lady of Lament", "Malice, Lady of Lament", "Trap Hole", "Mirror Force"].map(card);
    let spawns = [spawn(0, Monster, loris), spawn(0, Monster, malice), spawn(0, Monster, FILLER), spawn(0, Monster, FILLER),
        spawn(0, Grave, hole), spawn(0, Grave, mirror)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, FILLER)]);
    s.prefer_most(true);
    s.run(&[Activate(malice)]).unwrap();
    assert_eq!(total(&s, 0, "szone", &[hole, mirror]), 2, "{}", s.context());
    clean(&s);
}

/// "Tribute 1 DARK monster with 1500 or more ATK; destroy all monsters that were Special Summoned this turn."
#[test]
fn darklight_tributes_a_dark_monster_to_destroy_special_summoned_monsters() {
    let [darklight, skull, reborn] = ["Darklight", "Summoned Skull", "Monster Reborn"].map(card);
    let spawns = [spawn(0, SpellSet, darklight), spawn(0, Monster, skull), spawn(1, Hand, reborn), spawn(1, Grave, FILLER)];
    let Some(mut s) = field(&spawns) else { return };
    s.run_both([&[EndTurn, Chain(darklight)], &[Activate(reborn)]]).unwrap();
    assert_eq!((s.count(0, "grave", skull), s.count(1, "grave", FILLER), s.count(1, "mzone", FILLER)), (1, 1, 0), "{}", s.context());
    clean(&s);
}

/// "When an opponent's monster declares an attack: You can discard 1 Spell/Trap, then target 1 Divine-Beast monster in your
/// GY; Special Summon it in Defense Position, then change the attack target to it." Obelisk (DEF 4000) takes the Feral
/// Imp's attack, so the attacker's controller takes the 2700 difference (Obelisk, Special Summoned from the Graveyard,
/// goes back there at the End Phase by its own rule).
#[test]
fn ultimate_divine_beast_redirects_an_attack_to_a_revived_divine_beast() {
    let [udb, obelisk, hole] = ["Ultimate Divine-Beast", "Obelisk the Tormentor", "Dark Hole"].map(card);
    let spawns = [spawn(0, SpellSet, udb), spawn(0, Hand, hole), spawn(0, Grave, obelisk), spawn(1, Monster, FILLER)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, hole), (0, obelisk)]);
    s.run_both([&[Summon(FILLER), EndTurn, Chain(udb)], &[Summon(FILLER), Attack(FILLER)]]).unwrap();
    assert_eq!((s.count(0, "grave", hole), s.lp(0), s.lp(1)), (1, 8000, 5300), "{}", s.context());
    assert_eq!(s.count(0, "szone", udb), 1, "{}", s.context());
    clean(&s);
}

/// "During the End Phase, if you control a Divine-Beast monster: You can destroy all face-up cards your opponent controls
/// that activated their effects on the field this turn." (The opponent's Swords of Revealing Light stays on the field.)
#[test]
fn ultimate_divine_beast_destroys_the_opponents_cards_that_activated_on_the_field() {
    let [udb, obelisk, swords] = ["Ultimate Divine-Beast", "Obelisk the Tormentor", "Swords of Revealing Light"].map(card);
    let spawns = [spawn(0, SpellSet, udb), spawn(0, Monster, obelisk), spawn(1, Hand, swords)];
    let Some(mut s) = field(&spawns) else { return };
    s.run_both([&[EndTurn, Chain(udb), Chain(udb)], &[Activate(swords)]]).unwrap();
    assert_eq!((s.count(1, "szone", swords), s.count(1, "grave", swords)), (0, 1), "{}", s.context());
    assert_eq!(s.count(0, "szone", udb), 1, "{}", s.context());
    clean(&s);
}

/// "If this card battles a monster, neither can be destroyed by that battle." (3000 ATK against a 1300 ATK Feral Imp.)
#[test]
fn vouiburial_and_its_battle_target_survive_battle() {
    let vouiburial = card("Vouiburial, the Dragon Undertaker");
    let Some(mut s) = field(&[spawn(0, Monster, vouiburial), spawn(1, Monster, FILLER)]) else { return };
    s.run_both([&[EndTurn, EndTurn, Attack(vouiburial)], &[]]).unwrap();
    assert_eq!((s.count(0, "mzone", vouiburial), s.count(1, "mzone", FILLER)), (1, 1), "{}", s.context());
    assert_eq!(s.lp(1), 6300, "{}", s.context());
    clean(&s);
}

/// "During the Main Phase, if a monster(s) your opponent controls is sent to the GY: ... Hand: Special Summon this card."
#[test]
fn vouiburial_special_summons_itself_from_the_hand_when_an_opponent_monster_is_destroyed() {
    let [vouiburial, ground] = ["Vouiburial, the Dragon Undertaker", "Smashing Ground"].map(card);
    let Some(mut s) = field(&[spawn(0, Hand, vouiburial), spawn(0, Hand, ground), spawn(1, Monster, FILLER)]) else { return };
    s.run(&[Activate(ground), Chain(vouiburial)]).unwrap();
    assert_eq!((s.count(1, "mzone", FILLER), s.count(0, "mzone", vouiburial)), (0, 1), "{}", s.context());
    clean(&s);
}

/// "Field: Make 1 Effect Monster your opponent controls lose 1500 ATK, then if its ATK becomes 0 by this effect, you can
/// destroy it." (Smashing Ground destroys the Imp; Vouiburial then weakens Sangan, 1000 ATK, to 0 and destroys it.)
#[test]
fn vouiburial_on_the_field_drains_an_effect_monster_to_zero_and_destroys_it() {
    let [vouiburial, ground, sangan] = ["Vouiburial, the Dragon Undertaker", "Smashing Ground", "Sangan"].map(card);
    let spawns = [spawn(0, Monster, vouiburial), spawn(0, Hand, ground), spawn(1, Monster, FILLER), spawn(1, Monster, sangan)];
    let Some(mut s) = field(&spawns) else { return };
    s.run(&[Activate(ground)]).unwrap();
    assert_eq!((s.count(1, "grave", FILLER), s.count(1, "grave", sangan), s.count(1, "mzone", sangan)), (1, 1, 0), "{}", s.context());
    clean(&s);
}

/// Jongleur-Ghoul Illusionist is a Level 4 Illusion Normal Monster (2000/0): it has no effect, so the test is that the
/// added card Normal Summons with its stats.
#[test]
fn jongleur_ghoul_illusionist_is_a_vanilla_illusion() {
    let jongleur = card("Jongleur-Ghoul Illusionist");
    let Some(mut s) = field(&[spawn(0, Hand, jongleur)]) else { return };
    s.run(&[Summon(jongleur)]).unwrap();
    assert_eq!((s.attack_of(0, jongleur), s.level_of(0, jongleur)), (Some(2000), Some(4)), "{}", s.context());
    clean(&s);
}

/// "If a DARK monster you control is Tributed ...: You can Special Summon this card from your GY ... or hand."
/// (Malice Tributes two Feral Imps.)
#[test]
fn darkest_diabolos_special_summons_itself_when_a_dark_monster_is_tributed() {
    let [diabolos, malice, hole] = ["Darkest Diabolos, Lord of the Lair", "Malice, Lady of Lament", "Trap Hole"].map(card);
    let spawns = [spawn(0, Hand, diabolos), spawn(0, Monster, malice), spawn(0, Monster, FILLER), spawn(0, Grave, hole)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, FILLER), (0, malice)]);
    s.run(&[Activate(malice), Chain(diabolos)]).unwrap();
    assert_eq!((s.count(0, "mzone", diabolos), s.count(0, "hand", diabolos)), (1, 0), "{}", s.context());
    clean(&s);
}

/// "You can Tribute 1 DARK monster; your opponent places 1 card from their hand on either the top or bottom of the Deck."
#[test]
fn darkest_diabolos_tributes_a_dark_monster_to_return_an_opponent_hand_card() {
    let diabolos = card("Darkest Diabolos, Lord of the Lair");
    let Some(mut s) = field(&[spawn(0, Monster, diabolos), spawn(0, Monster, FILLER)]) else { return };
    let (cards, deck) = (hand(&s, 1), s.state()[1]["deck"].as_u64());
    s.prefer(&[(0, FILLER)]);
    s.prefer_most(true);
    s.run(&[Activate(diabolos)]).unwrap();
    assert_eq!((s.count(0, "grave", FILLER), s.count(0, "mzone", diabolos)), (1, 1), "{}", s.context());
    assert_eq!((hand(&s, 1), s.state()[1]["deck"].as_u64()), (cards - 1, deck.map(|n| n + 1)), "{}", s.context());
    clean(&s);
}

/// "Tribute Summon 1 Divine-Beast monster. When you do, you can Tribute a monster(s) your opponent controls": Obelisk
/// (three Tributes) is Summoned from the hand with one of ours and two of theirs.
#[test]
fn soul_crossing_tribute_summons_a_divine_beast_with_the_opponents_monsters() {
    let [crossing, obelisk] = ["Soul Crossing", "Obelisk the Tormentor"].map(card);
    let spawns = [spawn(0, Hand, crossing), spawn(0, Hand, obelisk), spawn(0, Monster, FILLER), spawn(1, Monster, FILLER),
        spawn(1, Monster, FILLER)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(1, FILLER), (0, FILLER)]);
    s.run(&[Activate(crossing)]).unwrap();
    assert_eq!((s.count(0, "mzone", obelisk), s.count(0, "grave", FILLER), s.count(1, "grave", FILLER)), (1, 1, 2), "{}", s.context());
    clean(&s);
}

/// "When an opponent's monster declares an attack: Special Summon 1 Illusion monster from your hand or GY, and if you do,
/// return the attacking monster to the hand."
#[test]
fn mirage_mirror_force_summons_an_illusion_and_returns_the_attacker() {
    let [mirage, jongleur] = ["Mirage Mirror Force", "Jongleur-Ghoul Illusionist"].map(card);
    let spawns = [spawn(0, SpellSet, mirage), spawn(0, Hand, jongleur), spawn(1, Monster, FILLER)];
    let Some(mut s) = field(&spawns) else { return };
    // The opponent's turn draws a card first, then the Feral Imp comes back.
    let hand_before = hand(&s, 1) + 1;
    s.run_both([&[EndTurn, ChainOnAttack(mirage)], &[Attack(FILLER)]]).unwrap();
    assert_eq!((s.count(0, "mzone", jongleur), s.count(0, "grave", mirage)), (1, 1), "{}", s.context());
    assert_eq!((s.count(1, "mzone", FILLER), hand(&s, 1)), (0, hand_before + 1), "{}", s.context());
    assert_eq!(s.lp(0), 8000, "{}", s.context());
    clean(&s);
}

/// "If a face-up Illusion monster(s) you control leaves the field by an opponent's card effect, while this card is in your
/// GY: You can banish this card; Special Summon 1 Illusion monster from your hand or GY." (Raigeki destroys the first.)
#[test]
fn mirage_mirror_force_banishes_itself_from_the_graveyard_to_replace_an_illusion() {
    let [mirage, jongleur, raigeki] = ["Mirage Mirror Force", "Jongleur-Ghoul Illusionist", "Raigeki"].map(card);
    let spawns = [spawn(0, Grave, mirage), spawn(0, Monster, jongleur), spawn(0, Hand, jongleur), spawn(1, Hand, raigeki)];
    let Some(mut s) = field(&spawns) else { return };
    s.run_both([&[EndTurn, Chain(mirage)], &[Activate(raigeki)]]).unwrap();
    assert_eq!((s.count(0, "removed", mirage), s.count(0, "mzone", jongleur), s.count(0, "grave", jongleur)), (1, 1, 1), "{}", s.context());
    clean(&s);
}

/// "All face-up monsters on the field become DARK." (Gemini Elf is EARTH.)
#[test]
fn lair_of_darkness_makes_every_face_up_monster_dark() {
    let [lair, elf] = ["Lair of Darkness", "Gemini Elf"].map(card);
    let Some(mut s) = field(&[spawn(0, Hand, lair), spawn(1, Monster, elf)]) else { return };
    let before = s.monster(1, elf).unwrap()["attribute"].as_u64();
    s.run(&[Activate(lair)]).unwrap();
    let after = s.monster(1, elf).unwrap()["attribute"].as_u64();
    assert_eq!((before, after), (Some(1), Some(0x20)), "{}", s.context());
    clean(&s);
}

/// "Once per turn, during the End Phase: Special Summon as many "Torment Tokens" (Fiend/DARK/Level 3/ATK 1000/DEF 1000) as
/// possible to the turn player's field in Defense Position, up to the number of monsters Tributed this turn while this card
/// was face-up." (Malice Tributes herself and a Feral Imp: two Tokens.)
#[test]
fn lair_of_darkness_makes_a_torment_token_for_each_tributed_monster() {
    let [lair, malice, hole, token] = ["Lair of Darkness", "Malice, Lady of Lament", "Trap Hole", "Torment Token"].map(card);
    let spawns = [spawn(0, Hand, lair), spawn(0, Monster, malice), spawn(0, Monster, FILLER), spawn(0, Grave, hole)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, FILLER), (0, malice)]);
    s.run(&[Activate(lair), Activate(malice), EndTurn]).unwrap();
    assert_eq!(s.count(0, "mzone", token), 2, "{}", s.context());
    assert_eq!((s.attack_of(0, token), s.level_of(0, token), s.position_of(0, token)), (Some(1000), Some(3), Some(4)), "{}", s.context());
    clean(&s);
}

/// "Once per turn, if you would Tribute a monster you control to activate a card effect, you can Tribute 1 DARK monster
/// your opponent controls, even though you do not control it." (Malice, alone on her side, needs two Tributes.)
#[test]
fn lair_of_darkness_lets_an_effect_tribute_an_opponents_dark_monster() {
    let [lair, malice, hole] = ["Lair of Darkness", "Malice, Lady of Lament", "Trap Hole"].map(card);
    let spawns = [spawn(0, Hand, lair), spawn(0, Monster, malice), spawn(0, Grave, hole), spawn(1, Monster, FILLER)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(1, FILLER), (0, malice)]);
    s.run(&[Activate(lair), Activate(malice)]).unwrap();
    assert_eq!((s.count(1, "grave", FILLER), s.count(0, "grave", malice), s.count(0, "szone", hole)), (1, 1, 1), "{}", s.context());
    clean(&s);
}

/// "If the total Levels of monsters you control are 10 or higher: Add to your hand or Special Summon 1 Level 10 monster
/// from your hand or Deck."
#[test]
fn northern_crossfire_finds_a_level_ten_monster_when_you_control_ten_levels() {
    let [crossfire, obelisk, dreadroot] = ["Northern Crossfire", "Obelisk the Tormentor", "The Wicked Dreadroot"].map(card);
    let mut spawns = vec![spawn(0, SpellSet, crossfire), spawn(0, Monster, obelisk)];
    spawns.extend(deck(0, &[dreadroot]));
    let Some(mut s) = field(&spawns) else { return };
    s.run(&[Activate(crossfire)]).unwrap();
    assert_eq!(s.count(0, "hand", dreadroot) + s.count(0, "mzone", dreadroot), 1, "{}", s.context());
    clean(&s);
}

/// "If the total Levels of monsters your opponent controls are 10 or higher: You can banish this card and 1 Level 10 monster
/// from your GY, then target 1 card your opponent controls; banish it." (Obelisk can't be targeted, so
/// the opponent's Level 10 is The Wicked Avatar.)
#[test]
fn northern_crossfire_banishes_an_opponent_card_from_the_graveyard() {
    let [crossfire, dreadroot, avatar] = ["Northern Crossfire", "The Wicked Dreadroot", "The Wicked Avatar"].map(card);
    let spawns = [spawn(0, Grave, crossfire), spawn(0, Grave, dreadroot), spawn(1, Monster, avatar)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(1, avatar)]);
    s.run_both([&[EndTurn, Chain(crossfire)], &[Summon(FILLER)]]).unwrap();
    assert_eq!((s.count(1, "removed", avatar), s.count(0, "removed", crossfire), s.count(0, "removed", dreadroot)), (1, 1, 1), "{}", s.context());
    clean(&s);
}

/// "Take control of all your opponent's monsters in this card's column."
#[test]
fn distrust_paranoia_takes_control_of_the_monster_in_its_column() {
    let paranoia = card("Distrust Paranoia");
    // Columns face each other mirrored: the Trap in the first Spell & Trap Zone is across from the opponent's fifth monster.
    let mut spawns = vec![spawn(0, SpellSet, paranoia)];
    spawns.extend([spawn(1, Monster, FILLER); 5]);
    let Some(mut s) = field(&spawns) else { return };
    s.run(&[Activate(paranoia)]).unwrap();
    assert_eq!((s.count(0, "mzone", FILLER), s.count(1, "mzone", FILLER)), (1, 4), "{}", s.context());
    clean(&s);
}

/// "If this Set card in its owner's control has left the field by an opponent's effect, and is now in the GY or banished:
/// You can Special Summon this card as an Effect Monster (Fiend/DARK/Level 10/ATK 4000/DEF 4000)."
#[test]
fn distrust_paranoia_becomes_a_monster_when_an_opponent_destroys_it_face_down() {
    let [paranoia, mst] = ["Distrust Paranoia", "Mystical Space Typhoon"].map(card);
    let Some(mut s) = field(&[spawn(0, SpellSet, paranoia), spawn(1, Hand, mst)]) else { return };
    s.prefer(&[(0, paranoia)]);
    s.run_both([&[EndTurn, Chain(paranoia)], &[Activate(mst)]]).unwrap();
    assert_eq!((s.count(0, "mzone", paranoia), s.attack_of(0, paranoia), s.level_of(0, paranoia)), (1, Some(4000), Some(10)), "{}", s.context());
    clean(&s);
}

/// "You can discard this card; add 1 "Lair of Darkness" from your Deck to your hand."
#[test]
fn ahrima_discards_itself_to_search_lair_of_darkness() {
    let [ahrima, lair] = ["Ahrima, the Wicked Warden", "Lair of Darkness"].map(card);
    let mut spawns = vec![spawn(0, Hand, ahrima)];
    spawns.extend(deck(0, &[lair]));
    let Some(mut s) = field(&spawns) else { return };
    s.run(&[Activate(ahrima)]).unwrap();
    assert_eq!((s.count(0, "grave", ahrima), s.count(0, "hand", lair)), (1, 1), "{}", s.context());
    clean(&s);
}

/// "You can Tribute 1 DARK monster; draw 1 card, or, if you Tributed a DARK monster other than this card to activate this
/// effect, you can add 1 DARK monster with 2000 or more DEF from your Deck to your hand, instead." (Tributing herself
/// can only draw.)
#[test]
fn ahrima_tributes_itself_to_draw_a_card() {
    let ahrima = card("Ahrima, the Wicked Warden");
    let Some(mut s) = field(&[spawn(0, Monster, ahrima)]) else { return };
    let before = hand(&s, 0);
    s.run(&[Activate(ahrima)]).unwrap();
    assert_eq!((s.count(0, "grave", ahrima), hand(&s, 0)), (1, before + 1), "{}", s.context());
    clean(&s);
}

/// The same effect with another DARK monster as the Tribute can add a DARK monster with 2000 or more DEF instead (Alice, DEF
/// 2000, rather than the draw).
#[test]
fn ahrima_tributes_another_dark_monster_to_search_a_high_defense_one() {
    let [ahrima, alice] = ["Ahrima, the Wicked Warden", "Alice, Lady of Lament"].map(card);
    let mut spawns = vec![spawn(0, Monster, ahrima), spawn(0, Monster, FILLER)];
    spawns.extend(deck(0, &[alice]));
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, FILLER), (0, alice)]);
    s.prefer_most(true);
    s.run(&[Activate(ahrima)]).unwrap();
    assert_eq!((s.count(0, "grave", FILLER), s.count(0, "hand", alice), s.count(0, "mzone", ahrima)), (1, 1, 1), "{}", s.context());
    clean(&s);
}

/// "You can banish up to 3 Traps from your GY; apply this effect, based on the number banished. 1: Draw 1 card, then place
/// 1 card from your hand on top of the Deck. 2: Draw 1 card. 3: Draw 2 cards, then discard 1 card."
#[test]
fn dark_eye_nightmare_draws_by_the_number_of_traps_banished() {
    let [nightmare, hole, mirror, armor] =
        ["Dark Eye Nightmare", "Trap Hole", "Mirror Force", "Sakuretsu Armor"].map(card);
    let traps = [hole, mirror, armor];
    for (banished, hand_change, discarded) in [(1, 0, 0), (2, 1, 0), (3, 1, 1)] {
        let mut spawns = vec![spawn(0, Monster, nightmare)];
        spawns.extend(traps[..banished].iter().map(|&trap| spawn(0, Grave, trap)));
        let Some(mut s) = field(&spawns) else { return };
        s.prefer(&traps.map(|trap| (0, trap)));
        s.prefer_most(true);
        let before = hand(&s, 0);
        s.run(&[Activate(nightmare)]).unwrap();
        assert_eq!(total(&s, 0, "removed", &traps), banished, "{}", s.context());
        assert_eq!((hand(&s, 0) as i64 - before as i64, s.count(0, "grave", FILLER)), (hand_change, discarded), "{}", s.context());
        clean(&s);
    }
}

/// "Once per turn, if this card would be destroyed by battle, you can banish 1 Trap from your GY instead."
#[test]
fn dark_eye_nightmare_survives_a_battle_by_banishing_a_trap() {
    let [nightmare, hole, skull] = ["Dark Eye Nightmare", "Trap Hole", "Summoned Skull"].map(card);
    let Some(mut s) = field(&[spawn(0, Monster, nightmare), spawn(0, Grave, hole), spawn(1, Monster, skull)]) else { return };
    s.run_both([&[EndTurn], &[Attack(skull)]]).unwrap();
    assert_eq!((s.count(0, "mzone", nightmare), s.count(0, "removed", hole), s.count(0, "grave", nightmare)), (1, 1, 0), "{}", s.context());
    assert_eq!(s.lp(0), 7200, "{}", s.context());
    clean(&s);
}
