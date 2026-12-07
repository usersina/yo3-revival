//! DM/GX/5D's support batch 38 (rows 7511-7542 of engine/added/cards.tsv): the printed cards that name the game's
//! "Dark Magician" (Dark Magical Circle, Eternal Soul, Bond Between Teacher and Student, Magician of Dark Illusion, Magician's
//! Robe and Rod, Illusion Magic, Dark Magic Expanded, Inheritance, Twin Burst, Talisman, Mirror Force, Magicians' Souls and
//! Combination, Timaeus, the Chaos Magicians...) and the first Gaia the Dragon Champion cards (Sky Galloping Gaia, Curse of
//! Dragon the Cursed Dragon, Gaia the Magical Knight of Dragons), plus Wight Reanimator ("King of the Skull Servants").
//! These are printed cards: a plain duel with the anime versions off (`Scenario::start_field`), each effect through the real
//! core with both seats' client models checked after every step (`duelcheck::scenario`).
//! Covered: the signature cards (Dark Magical Circle, Bond Between Teacher and Student, Illusion Magic, Magician of Dark
//! Illusion, Magicians' Souls, Magician's Rod, Apprentice Illusion Magician, Dark Magical Curtain, Dark Magic Inheritance,
//! Timaeus the United Dragon, Master of Chaos, Sky Galloping Gaia, Gaia the Magical Knight of Dragons, Curse of Dragon the
//! Cursed Dragon) and the seeded 30% of the rest (`random.Random(38)`: The Gaze of Timaeus, Dark Cavalry, Dark Magician of
//! Destruction, Dark Magic Mirror Force, Palladium Oracle Mahad, Eternal Soul, Apprentice Illusion Magician, Master of Chaos,
//! Dark Magic Twin Burst, Timaeus the United Magical Dragon).
//! Not tested (no fuzz flag, not signature, not in the sample): Wight Reanimator, Magician's Robe, Soul Servant, Magician of
//! Chaos, Magicians' Combination, Magician's Salvation, Illusion of Chaos, Dark Magic Talisman, Curse of Dragon the Cursed
//! Dragon's Graveyard effect. Not coverable: the opponent's-turn clauses of Magician of Dark Illusion and Magician's Robe (a
//! Quick-Effect window on the opponent's turn the scenario's plan cannot open), Eternal Soul's "leaves the field" clause and
//! Dark Magic Expanded's 2+/3+ clauses (checked only as far as the 1+ gain); nothing here is Xyz, Link or Pendulum.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7 DARK Spellcaster, 2500/2100, vanilla

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn up(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }
fn top(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }

fn duel_with(seed: u64, deck: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(deck, extra[0]), (&[FILLER; 40][..], extra[1])];
    // Cards spawned onto the Deck lie on top and the opening hand and the first draw would take them: seven Feral Imps go
    // on top of them first.
    let mut all: Vec<Spawn> = vec![];
    if spawns.iter().any(|s| s.team == 0 && matches!(s.place, Deck)) {
        all.extend((0..7).map(|_| top(0, FILLER)));
    }
    all.extend_from_slice(spawns);
    Some(Scenario::start_field(&dir, seed, 8000, decks, &all).unwrap())
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], [&[], &[]], spawns) }

fn field_extra(extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], extra, spawns) }

fn keep_hands(s: &mut Scenario) {
    s.prefer(&[(0, FILLER), (1, FILLER)]);
}

fn deck_size(s: &Scenario, team: usize) -> i64 {
    s.state()[team]["deck"].as_i64().unwrap()
}

fn not_offered(s: &mut Scenario, plan: &[yo3_server::duelcheck::scenario::Action]) {
    let err = s.run(plan).expect_err("the card is not offered");
    assert!(err.contains("never became possible"), "{err}");
    clean(s);
}

// ---------------------------------------------------------------------------------------------------------------
// Dark Magical Circle, Bond Between Teacher and Student, Eternal Soul, Illusion Magic
// ---------------------------------------------------------------------------------------------------------------

/// Dark Magical Circle: "When this card is activated: Look at the top 3 cards of your Deck, then you can reveal 1 of them that is
/// "Dark Magician" or a Spell/Trap that mentions "Dark Magician", and add it to your hand, also place the remaining cards on top
/// of your Deck in any order." Dark Magician and two Feral Imps lie on top: the Circle adds Dark Magician and the Deck loses one
/// card. "If "Dark Magician" is Normal or Special Summoned to your field: You can target 1 card your opponent controls; banish it":
/// with the Circle face-up, Summoning Dark Magician (Tribute-Summoned over Warwolf and the Imp) banishes team 1's Warwolf.
#[test]
fn dark_magical_circle_adds_dark_magician_and_banishes_a_card_on_summon() {
    let circle = card("Dark Magical Circle");
    let Some(mut s) = field(&[hand(0, circle), top(0, FILLER), top(0, DARK_MAGICIAN), top(0, FILLER)]) else { return };
    s.prefer(&[(0, DARK_MAGICIAN)]);
    let before = deck_size(&s, 0);
    s.run(&[Activate(circle)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(deck_size(&s, 0), before - 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", circle), 1, "a Continuous Spell stays: {}", s.context());
    // The banishing trigger: a face-up Circle, Dark Magician Special Summoned (Magician's Rod's friend would do; Polymerization
    // is not needed: Dark Magician is Tribute Summoned over two monsters).
    let spawns = [up(0, circle), hand(0, DARK_MAGICIAN), mon(0, FILLER), mon(0, FILLER), mon(1, WARWOLF)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, FILLER), (1, WARWOLF)]);
    s.run(&[Summon(DARK_MAGICIAN), Chain(circle)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(s.count(1, "removed", WARWOLF), 1, "banished by the Circle: {}", s.context());
}

/// Bond Between Teacher and Student: "If you control "Dark Magician": Special Summon 1 "Dark Magician Girl" from your hand, Deck, or
/// GY, then, you can Set 1 "Dark Magic Attack", "Dark Burning Attack", "Dark Burning Magic", or "Dark Magic Twin Burst" directly
/// from your Deck." Dark Magician Girl comes from the Deck and Dark Magic Attack is Set from the Deck; with no Dark Magician the
/// Spell is not offered.
#[test]
fn bond_between_teacher_and_student_summons_the_girl_and_sets_a_spell() {
    let [bond, girl, attack] = ["Bond Between Teacher and Student", "Dark Magician Girl", "Dark Magic Attack"].map(card);
    let Some(mut s) = field(&[hand(0, bond), mon(0, DARK_MAGICIAN), top(0, girl), top(0, attack)]) else { return };
    s.prefer(&[(0, girl), (0, attack)]);
    let before = deck_size(&s, 0);
    s.run(&[Activate(bond)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", girl), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", attack), 1, "Set from the Deck: {}", s.context());
    assert_eq!(deck_size(&s, 0), before - 2, "{}", s.context());
    let Some(mut s) = field(&[hand(0, bond), top(0, girl)]) else { return };
    not_offered(&mut s, &[Activate(bond)]);
}

/// Eternal Soul: "You can activate 1 of these effects; Special Summon 1 "Dark Magician" from your hand or GY. / Add 1 "Dark Magic
/// Attack" or "Dark Magic Attack" from your Deck to your hand." Set and activated, it Special Summons Dark Magician from the hand
/// (the first option) and, face-up, Dark Magician is unaffected by the opponent's effects: team 1's Dark Hole destroys Warwolf and
/// leaves Dark Magician standing.
#[test]
fn eternal_soul_summons_dark_magician_and_protects_it() {
    let soul = card("Eternal Soul");
    let dark_hole = card("Dark Hole");
    let Some(mut s) = field(&[set(0, soul), hand(0, DARK_MAGICIAN), mon(0, WARWOLF), hand(1, dark_hole)]) else { return };
    keep_hands(&mut s);
    s.choose_options(&[0]);
    s.run_both([&[EndTurn, Activate(soul)], &[Activate(dark_hole)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "Special Summoned: {}", s.context());
    assert_eq!(s.count(0, "szone", soul), 1, "{}", s.context());
    // Dark Hole in the second turn, with the Soul face-up.
    let Some(mut s) = field(&[up(0, soul), mon(0, DARK_MAGICIAN), mon(0, WARWOLF), hand(1, dark_hole)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn], &[Activate(dark_hole)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "unaffected by Dark Hole: {}", s.context());
    assert_eq!(s.count(0, "grave", WARWOLF), 1, "{}", s.context());
}

/// Illusion Magic: "Tribute 1 Spellcaster monster; add up to 2 copies of "Dark Magician" from your Deck and/or GY to your hand."
/// Mystical Elf is Tributed and the Deck's Dark Magician and the Graveyard's both come to the hand; without a Spellcaster to
/// Tribute it is not offered.
#[test]
fn illusion_magic_tributes_a_spellcaster_for_two_dark_magicians() {
    let magic = card("Illusion Magic");
    let elf = card("Mystical Elf");
    let spawns = [hand(0, magic), mon(0, elf), top(0, DARK_MAGICIAN), grave(0, DARK_MAGICIAN)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, elf), (0, DARK_MAGICIAN)]);
    s.prefer_most(true);
    s.run(&[Activate(magic)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", DARK_MAGICIAN), 2, "{}", s.context());
    assert_eq!(s.count(0, "grave", elf), 1, "the Tribute: {}", s.context());
    let Some(mut s) = field(&[hand(0, magic), mon(0, WARWOLF), top(0, DARK_MAGICIAN)]) else { return };
    not_offered(&mut s, &[Activate(magic)]);
}

// ---------------------------------------------------------------------------------------------------------------
// Dark Magic Twin Burst, Dark Magic Expanded, Dark Magic Inheritance, Dark Magical Curtain
// ---------------------------------------------------------------------------------------------------------------

/// Dark Magic Twin Burst: "Target 1 "Dark Magician" you control; it gains ATK equal to the combined ATK of all "Dark Magician Girl"
/// currently on the field and in the GYs, until the end of this turn." Dark Magician Girl (2000) in the Graveyard and one on the
/// field (2000) make Dark Magician 2500 + 4000 = 6500, and the gain ends with the turn.
#[test]
fn dark_magic_twin_burst_adds_the_girls_attack() {
    let [burst, girl] = ["Dark Magic Twin Burst", "Dark Magician Girl"].map(card);
    let Some(mut s) = field(&[hand(0, burst), mon(0, DARK_MAGICIAN), mon(0, girl), grave(0, girl)]) else { return };
    assert_eq!(s.attack_of(0, DARK_MAGICIAN), Some(2500), "{}", s.context());
    s.run(&[Activate(burst)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, DARK_MAGICIAN), Some(6500), "{}", s.context());
    assert_eq!(s.attack_of(0, girl), Some(2000), "only Dark Magician gains: {}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    assert_eq!(s.attack_of(0, DARK_MAGICIAN), Some(2500), "until the end of the turn: {}", s.context());
}

/// Dark Magic Expanded: "1+: 1 DARK Spellcaster monster on the field gains 1000 ATK until the end of this turn" (Dark Magician and
/// Dark Magician Girl on the field: both count, 2+ also lets the Spells/Traps stand against effects). Dark Magician becomes 3500;
/// with no Dark Magician or Dark Magician Girl anywhere (Warwolf only) it is not offered.
#[test]
fn dark_magic_expanded_gives_a_dark_spellcaster_1000_attack() {
    let [expanded, girl] = ["Dark Magic Expanded", "Dark Magician Girl"].map(card);
    let Some(mut s) = field(&[hand(0, expanded), mon(0, DARK_MAGICIAN), mon(0, girl)]) else { return };
    s.prefer(&[(0, DARK_MAGICIAN)]);
    s.run(&[Activate(expanded)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, DARK_MAGICIAN), Some(3500), "{}", s.context());
    assert_eq!(s.count(0, "grave", expanded), 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, expanded), mon(0, WARWOLF)]) else { return };
    not_offered(&mut s, &[Activate(expanded)]);
}

/// Dark Magic Inheritance: "Banish 2 Spells from your GY; add 1 Spell/Trap from your Deck to your hand, that specifically lists the
/// card "Dark Magician" or "Dark Magician Girl" in its text, except "Dark Magic Inheritance"." Pot of Greed and Dark Hole leave
/// the Graveyard and Dark Magic Attack (it names Dark Magician) comes from the Deck; with one Spell in the Graveyard it is not
/// offered.
#[test]
fn dark_magic_inheritance_banishes_two_spells_for_a_dark_magician_card() {
    let [inheritance, attack, pot, hole] = ["Dark Magic Inheritance", "Dark Magic Attack", "Pot of Greed", "Dark Hole"].map(card);
    let spawns = [hand(0, inheritance), grave(0, pot), grave(0, hole), top(0, attack)];
    let Some(mut s) = field(&spawns) else { return };
    s.run(&[Activate(inheritance)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", attack), 1, "{}", s.context());
    assert_eq!((s.count(0, "removed", pot), s.count(0, "removed", hole)), (1, 1), "{}", s.context());
    let Some(mut s) = field(&[hand(0, inheritance), grave(0, pot), top(0, attack)]) else { return };
    not_offered(&mut s, &[Activate(inheritance)]);
}

/// Dark Magical Curtain: "Each player can Special Summon 1 DARK Spellcaster monster from their hand or Deck (but neither player can
/// activate their effects this turn), then if you Special Summoned a monster whose original name is "Dark Magician" or "Dark
/// Magician Girl", you can add 1 Spell/Trap that mentions "Dark Magician" from your Deck to your hand." Team 0 summons Dark
/// Magician from the hand and adds Dark Magic Attack; team 1 Summons its Dark Magician Girl from its hand.
#[test]
fn dark_magical_curtain_lets_each_player_summon_a_dark_spellcaster() {
    let [curtain, attack, girl] = ["Dark Magical Curtain", "Dark Magic Attack", "Dark Magician Girl"].map(card);
    let spawns = [hand(0, curtain), hand(0, DARK_MAGICIAN), top(0, attack), hand(1, girl)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, DARK_MAGICIAN), (0, attack), (1, girl)]);
    s.run(&[Activate(curtain)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(s.count(1, "mzone", girl), 1, "the opponent too: {}", s.context());
    assert_eq!(s.count(0, "hand", attack), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The Dark Magician monsters
// ---------------------------------------------------------------------------------------------------------------

/// Magician of Dark Illusion: "This card's name becomes "Dark Magician" while on the field. If you activate a Spell/Trap Card or
/// effect while this card is face-up on your field (except during the Damage Step): You can target 1 "Dark Magician" in your GY;
/// Special Summon it." Pot of Greed (a Spell activated) brings Dark Magician back from the Graveyard.
#[test]
fn magician_of_dark_illusion_calls_dark_magician_back_when_a_spell_is_activated() {
    let [illusion, pot] = ["Magician of Dark Illusion", "Pot of Greed"].map(card);
    let Some(mut s) = field(&[mon(0, illusion), hand(0, pot), grave(0, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(pot), Chain(illusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", illusion), 1, "{}", s.context());
    // The control: without it Pot of Greed leaves the Graveyard alone.
    let Some(mut s) = field(&[hand(0, pot), grave(0, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(pot)]).unwrap();
    assert_eq!(s.count(0, "grave", DARK_MAGICIAN), 1, "{}", s.context());
}

/// Apprentice Illusion Magician: "You can Special Summon this card (from your hand) by discarding 1 card. If this card is Normal or
/// Special Summoned: You can add 1 "Dark Magician" from your Deck to your hand." A Feral Imp is discarded, the Apprentice comes
/// out and Dark Magician comes from the Deck.
#[test]
fn apprentice_illusion_magician_summons_itself_and_adds_dark_magician() {
    let apprentice = card("Apprentice Illusion Magician");
    let Some(mut s) = field(&[hand(0, apprentice), top(0, DARK_MAGICIAN)]) else { return };
    keep_hands(&mut s);
    let discards = s.count(0, "grave", FILLER);
    s.run(&[SpSummon(apprentice), Chain(apprentice)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", apprentice), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), discards + 1, "the discard: {}", s.context());
    assert_eq!(s.count(0, "hand", DARK_MAGICIAN), 1, "{}", s.context());
}

/// Palladium Oracle Mahad: "If this card battles a DARK monster, its ATK is doubled during the Damage Step only. If this card is
/// destroyed by battle or card effect: You can Special Summon 1 "Dark Magician" from your hand, Deck, or Graveyard." Mahad
/// (2500) attacks a Feral Imp (DARK, 1300): 5000 against 1300 is 3700 damage; and Dark Hole, destroying Mahad, Special Summons
/// Dark Magician from the Deck.
#[test]
fn palladium_oracle_mahad_doubles_against_dark_and_calls_dark_magician() {
    let [mahad, hole] = ["Palladium Oracle Mahad", "Dark Hole"].map(card);
    let Some(mut s) = field(&[mon(1, mahad), mon(0, FILLER)]) else { return };
    s.run_both([&[EndTurn], &[Attack(mahad)]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 8000 - 3700, "doubled to 5000 against 1300: {}", s.context());
    let Some(mut s) = field(&[mon(0, mahad), hand(0, hole), top(0, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(hole), Chain(mahad)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", mahad), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "{}", s.context());
}

/// Magician's Rod: "When this card is Normal Summoned: You can add 1 Spell/Trap from your Deck to your hand, that mentions "Dark
/// Magician"." Summoned, it adds Dark Magic Attack from the Deck.
#[test]
fn magicians_rod_adds_a_dark_magician_spell_when_summoned() {
    let [rod, attack] = ["Magician's Rod", "Dark Magic Attack"].map(card);
    let Some(mut s) = field(&[hand(0, rod), top(0, attack)]) else { return };
    s.run(&[Summon(rod), Chain(rod)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", attack), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", rod), 1, "{}", s.context());
}

/// Magicians' Souls: "You can send up to 2 Spells/Traps from your hand and/or field to the GY; draw that many cards." Dark Hole and
/// Soul Release go to the Graveyard and two cards are drawn.
#[test]
fn magicians_souls_sends_two_spells_to_draw_two() {
    let [souls, hole, release] = ["Magicians' Souls", "Dark Hole", "Soul Release"].map(card);
    let Some(mut s) = field(&[mon(0, souls), hand(0, hole), hand(0, release)]) else { return };
    s.prefer(&[(0, hole), (0, release)]);
    s.prefer_most(true);
    let (cards, before) = (s.state()[0]["hand"].as_array().unwrap().len(), deck_size(&s, 0));
    s.run(&[Activate(souls)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", hole), s.count(0, "grave", release)), (1, 1), "{}", s.context());
    assert_eq!(deck_size(&s, 0), before - 2, "{}", s.context());
    assert_eq!(s.state()[0]["hand"].as_array().unwrap().len(), cards, "two out, two drawn: {}", s.context());
}

/// Timaeus the United Dragon: "You can send 1 Spellcaster monster, or 1 Spell/Trap that mentions "Dark Magician", from your hand or
/// face-up field to the GY; Special Summon this card from your hand." Mystical Elf is sent and Timaeus (2800) comes out; with
/// nothing to send it is not offered.
#[test]
fn timaeus_the_united_dragon_summons_itself_for_a_spellcaster() {
    let [timaeus, elf] = ["Timaeus the United Dragon", "Mystical Elf"].map(card);
    let Some(mut s) = field(&[hand(0, timaeus), mon(0, elf)]) else { return };
    s.run(&[Activate(timaeus)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", timaeus), s.count(0, "grave", elf)), (1, 1), "{}", s.context());
    let Some(mut s) = field(&[hand(0, timaeus), mon(0, WARWOLF)]) else { return };
    not_offered(&mut s, &[Activate(timaeus)]);
}

/// Dark Cavalry: "Gains 100 ATK for each Spell/Trap on the field and in the GYs." Two Spells/Traps on the field and one in the
/// Graveyard of either side make 2800 + 300 = 3100; and "If this card attacks a Defense Position monster, inflict piercing battle
/// damage": attacking a Defense Position Feral Imp (1400 DEF) in turn 3 deals the difference.
#[test]
fn dark_cavalry_grows_with_spells_and_traps_and_pierces() {
    let cavalry = card("Dark Cavalry");
    let [hole, pot] = ["Dark Hole", "Pot of Greed"].map(card);
    let spawns = [mon(0, cavalry), set(0, hole), up(1, hole), grave(1, pot), Spawn { team: 1, place: MonsterDefense, cid: FILLER }];
    let Some(mut s) = field_extra([&[cavalry], &[]], &spawns) else { return };
    assert_eq!(s.attack_of(0, cavalry), Some(3100), "{}", s.context());
    s.run_both([&[EndTurn, Attack(cavalry)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 8000 - (3100 - 1400), "piercing damage: {}", s.context());
}

/// Master of Chaos: "You can Tribute 1 LIGHT and 1 DARK monster; banish all monsters your opponent controls." Mystical Elf (LIGHT)
/// and Dark Magician (DARK) are Tributed and team 1's Warwolf and Feral Imp are banished.
#[test]
fn master_of_chaos_tributes_light_and_dark_to_banish_the_opponents_monsters() {
    let [master, elf] = ["Master of Chaos", "Mystical Elf"].map(card);
    let spawns = [mon(0, master), mon(0, elf), mon(0, DARK_MAGICIAN), mon(1, WARWOLF), mon(1, FILLER)];
    let Some(mut s) = field_extra([&[master], &[]], &spawns) else { return };
    s.prefer(&[(0, elf), (0, DARK_MAGICIAN)]);
    s.run(&[Activate(master)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "removed", WARWOLF), s.count(1, "removed", FILLER)), (1, 1), "{}", s.context());
    // The DARK Tribute may be Master of Chaos itself (a DARK monster): two of the three left, the Elf always one of them.
    assert_eq!(s.count(0, "grave", elf), 1, "the LIGHT Tribute: {}", s.context());
    assert_eq!(s.count(0, "grave", master) + s.count(0, "grave", DARK_MAGICIAN), 1, "the DARK Tribute: {}", s.context());
}

/// Secrets of Dark Magic and Dark Magician of Destruction: "Fusion Summon 1 Fusion Monster from your Extra Deck, using monsters
/// from your hand or field, including "Dark Magician" or "Dark Magician Girl", as Fusion Material." Dark Magician and Mystical Elf
/// (LIGHT) make Dark Magician of Destruction ("Dark Magician" + 1 LIGHT or DARK monster); "If this card is Special Summoned: You
/// can add 1 "Dark Magician" or 1 card that mentions it from your Deck to your hand" brings Dark Magic Attack (the Deck's only
/// card that does) to the hand.
#[test]
fn secrets_of_dark_magic_fuses_dark_magician_of_destruction_which_adds_a_card() {
    let [secrets, destruction, elf, attack] = ["Secrets of Dark Magic", "Dark Magician of Destruction", "Mystical Elf", "Dark Magic Attack"].map(card);
    let spawns = [hand(0, secrets), mon(0, DARK_MAGICIAN), mon(0, elf), top(0, attack)];
    let Some(mut s) = field_extra([&[destruction], &[]], &spawns) else { return };
    s.prefer(&[(0, destruction), (0, attack)]);
    s.run(&[Activate(secrets), Chain(destruction)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", destruction), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", DARK_MAGICIAN), 1, "the material: {}", s.context());
    assert_eq!(s.count(0, "hand", attack), 1, "{}", s.context());
}

/// Timaeus the United Magical Dragon: "During your opponent's turn (Quick Effect): You can target 1 Spell/Trap on the field;
/// destroy it." Team 1 has Swords of Revealing Light face-up and activates Pot of Greed in its turn: Timaeus answers in the chain
/// and destroys the Swords.
#[test]
fn timaeus_the_united_magical_dragon_destroys_a_spell_on_the_opponents_turn() {
    let [timaeus, swords, pot] = ["Timaeus the United Magical Dragon", "Swords of Revealing Light", "Pot of Greed"].map(card);
    let spawns = [mon(0, timaeus), up(1, swords), hand(1, pot)];
    let Some(mut s) = field_extra([&[timaeus], &[]], &spawns) else { return };
    s.prefer(&[(1, swords)]);
    s.run_both([&[Chain(timaeus)], &[Activate(pot)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", swords), 1, "{}", s.context());
}

/// The Gaze of Timaeus: "Target 1 "Dark Magician" or "Dark Magician Girl" in your field or GY; Fusion Summon 1 Fusion Monster from
/// your Extra Deck that mentions that monster as material, by shuffling it into the Deck as material, but banish it during the End
/// Phase of the next turn." Dark Magician in the Graveyard goes back to the Deck and Dark Cavalry ("Dark Magician" + a Warrior,
/// with Warwolf on the field as the second material) is Fusion Summoned.
#[test]
fn the_gaze_of_timaeus_fuses_from_the_graveyard() {
    let [gaze, cavalry] = ["The Gaze of Timaeus", "Dark Cavalry"].map(card);
    let dark_blade = 5581; // Level 4 Warrior, 1800/1500
    let Some(mut s) = field_extra([&[cavalry], &[]], &[hand(0, gaze), grave(0, DARK_MAGICIAN), mon(0, dark_blade)]) else { return };
    s.run(&[Activate(gaze)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", cavalry), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", DARK_MAGICIAN), 0, "shuffled into the Deck: {}", s.context());
}

/// Dark Magic Mirror Force (random 30%): "When an opponent's monster declares an attack ... while a monster that mentions "Shining
/// Sarcophagus" is on the field: Destroy as many Attack Position monsters your opponent controls as possible, then if you control
/// "Dark Magician", inflict 500 damage for each monster destroyed". Dark Magician the Magician of Black Magic (mentions it) is on
/// the field: team 1's attacking Warwolf is destroyed, and without that monster the Trap is not offered.
#[test]
fn dark_magic_mirror_force_destroys_the_attackers() {
    let [force, magic] = ["Dark Magic Mirror Force", "Dark Magician the Magician of Black Magic"].map(card);
    let Some(mut s) = field(&[set(0, force), mon(0, magic), mon(0, DARK_MAGICIAN), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, ChainOnAttack(force)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
    assert_eq!(s.lp(1), 8000 - 500, "500 for the one monster destroyed, as Dark Magician is controlled: {}", s.context());
    assert_eq!(s.lp(0), 8000, "{}", s.context());
    assert_eq!(s.count(0, "mzone", magic), 1, "{}", s.context());
    // The control: no monster that mentions Shining Sarcophagus, no answer: the attack lands.
    let Some(mut s) = field(&[set(0, force), mon(0, WARWOLF), mon(1, DARK_MAGICIAN)]) else { return };
    s.run_both([&[EndTurn], &[Attack(DARK_MAGICIAN)]]).unwrap();
    assert_eq!(s.count(1, "grave", DARK_MAGICIAN), 0, "{}", s.context());
    assert_eq!(s.count(0, "szone", force), 1, "still Set: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The Gaia the Dragon Champion cards
// ---------------------------------------------------------------------------------------------------------------

/// Curse of Dragon, the Cursed Dragon: "If this card is Normal or Special Summoned: You can add 1 Spell/Trap from your Deck to your
/// hand, that specifically lists the card "Gaia the Dragon Champion" in its text." Summoned (Tribute-free Level 5 is Set over one
/// Tribute) it adds Spiral Spear Strike.
#[test]
fn curse_of_dragon_the_cursed_dragon_adds_a_gaia_spell() {
    let [cursed, strike] = ["Curse of Dragon, the Cursed Dragon", "Spiral Spear Strike"].map(card);
    let Some(mut s) = field(&[hand(0, cursed), mon(0, FILLER), top(0, strike)]) else { return };
    s.run(&[Summon(cursed), Chain(cursed)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", strike), 1, "{}", s.context());
}

/// Sky Galloping Gaia the Dragon Champion: "If this card is Special Summoned: You can add 1 "Spiral Spear Strike" from your Deck or
/// Graveyard to your hand." Polymerization with Gaia The Fierce Knight and Curse of Dragon fuses it and Spiral Spear Strike
/// comes from the Deck.
#[test]
fn sky_galloping_gaia_fuses_and_adds_spiral_spear_strike() {
    let [sky, knight, dragon, strike] =
        ["Sky Galloping Gaia the Dragon Champion", "Gaia The Fierce Knight", "Curse of Dragon", "Spiral Spear Strike"].map(card);
    let poly = 4837; // Polymerization
    let spawns = [hand(0, poly), hand(0, knight), hand(0, dragon), top(0, strike)];
    let Some(mut s) = field_extra([&[sky], &[]], &spawns) else { return };
    s.run(&[Activate(poly), Chain(sky)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", sky), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", strike), 1, "{}", s.context());
}

/// Gaia the Magical Knight of Dragons: "During the Main Phase (Quick Effect): You can target 1 other card on the field; this card
/// loses exactly 2600 ATK, and if it does, destroy that card." Team 1's Warwolf is destroyed and the Knight (2600) drops to 0.
#[test]
fn gaia_the_magical_knight_of_dragons_trades_its_attack_for_a_destruction() {
    let knight = card("Gaia the Magical Knight of Dragons");
    let Some(mut s) = field_extra([&[knight], &[]], &[mon(0, knight), mon(1, WARWOLF)]) else { return };
    assert_eq!(s.attack_of(0, knight), Some(2600), "{}", s.context());
    s.run(&[Activate(knight)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, knight), Some(0), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Cards the fuzz flagged
// ---------------------------------------------------------------------------------------------------------------

/// Magician's Salvation: "When this card is activated: You can Set 1 "Eternal Soul" directly from your Deck." Eternal Soul is
/// Set from the Deck.
#[test]
fn magicians_salvation_sets_eternal_soul_from_the_deck() {
    let [salvation, soul] = ["Magician's Salvation", "Eternal Soul"].map(card);
    let Some(mut s) = field(&[hand(0, salvation), top(0, soul)]) else { return };
    s.run(&[Activate(salvation)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "szone", soul), s.count(0, "szone", salvation)), (1, 1), "{}", s.context());
}

/// Magician of Chaos: "Once per turn, when a Spell/Trap Card or effect is activated (Quick Effect): You can target 1 card on the
/// field; destroy it." Team 0 activates Pot of Greed and the Magician destroys team 1's Warwolf in the chain.
#[test]
fn magician_of_chaos_destroys_a_card_when_a_spell_is_activated() {
    let [chaos, pot] = ["Magician of Chaos", "Pot of Greed"].map(card);
    let Some(mut s) = field(&[mon(0, chaos), hand(0, pot), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(1, WARWOLF)]);
    s.run(&[Activate(pot), Chain(chaos)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
}

/// Magician's Robe: "During your opponent's turn (Quick Effect): You can discard 1 Spell/Trap; Special Summon 1 "Dark Magician" from
/// your Deck." The Robe is on the field (its Quick Effect works from there). Team 1 activates Pot of Greed in its turn; Dark Hole is discarded from the hand and Dark Magician comes from the Deck.
#[test]
fn magicians_robe_summons_dark_magician_on_the_opponents_turn() {
    let [robe, hole, pot] = ["Magician's Robe", "Dark Hole", "Pot of Greed"].map(card);
    let Some(mut s) = field(&[mon(0, robe), hand(0, hole), top(0, DARK_MAGICIAN), hand(1, pot)]) else { return };
    s.prefer(&[(0, FILLER), (0, hole), (0, DARK_MAGICIAN)]);
    s.run_both([&[EndTurn, Chain(robe)], &[Activate(pot)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", hole), 1, "the discard: {}", s.context());
}

/// Magicians' Combination: "Once per turn, when a card or effect is activated: You can Tribute 1 "Dark Magician" or 1 "Dark Magician
/// Girl"; Special Summon 1 "Dark Magician" or 1 "Dark Magician Girl" from your hand or GY, with a different name from the Tributed
/// monster, and if you do, negate that activated effect." Team 1's Pot of Greed is negated (no draw) and Dark Magician Girl takes
/// Dark Magician's place.
#[test]
fn magicians_combination_swaps_a_magician_and_negates() {
    let [combination, girl, pot] = ["Magicians' Combination", "Dark Magician Girl", "Pot of Greed"].map(card);
    let Some(mut s) = field(&[up(0, combination), mon(0, DARK_MAGICIAN), hand(0, girl), hand(1, pot)]) else { return };
    s.prefer(&[(0, DARK_MAGICIAN), (0, girl), (0, FILLER)]);
    let drawn = s.state()[1]["hand"].as_array().unwrap().len();
    s.run_both([&[EndTurn, Chain(combination)], &[Activate(pot)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", girl), s.count(0, "grave", DARK_MAGICIAN)), (1, 1), "{}", s.context());
    assert_eq!(s.count(1, "grave", pot), 1, "{}", s.context());
    assert!(s.state()[1]["hand"].as_array().unwrap().len() < drawn + 1, "no cards drawn: {}", s.context());
}

/// Illusion of Chaos: "When your opponent activates a monster effect (Quick Effect): You can return this card to the hand, and if you
/// do, Special Summon 1 "Dark Magician" from your GY, and if you do that, negate that activated effect." Team 1's Artillery Catapult
/// Turtle is negated, Dark Magician returns from the Graveyard and Illusion of Chaos is in the hand.
#[test]
fn illusion_of_chaos_returns_to_the_hand_for_dark_magician_and_negates() {
    let [chaos, turtle, knight] = ["Illusion of Chaos", "Artillery Catapult Turtle", "Gaia The Fierce Knight"].map(card);
    let spawns = [mon(0, chaos), grave(0, DARK_MAGICIAN), mon(1, turtle), mon(1, FILLER), hand(1, knight)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(1, FILLER), (1, knight)]);
    s.run_both([&[EndTurn, Chain(chaos)], &[Activate(turtle)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", chaos), s.count(0, "mzone", DARK_MAGICIAN)), (1, 1), "{}", s.context());
    assert_eq!(s.count(1, "mzone", knight), 0, "the Turtle's effect was negated: {}", s.context());
}

/// Dark Magic Talisman: "When a monster effect is activated in response to the card or effect activation of a card that mentions
/// "Dark Magician": Negate that effect". Team 0 (the Talisman Set in turn 1) plays Dark Magic Attack (it names Dark Magician; team 1 has a Set card for it to destroy); team 1's Magician's Robe answers
/// with its Quick Effect and the Talisman negates it: no Dark Magician comes for team 1. The Robe needs a Dark Magician in its Deck
/// to be offered at all: one under eight Feral Imps (a card placed on top would be drawn in the opening hand).
#[test]
fn dark_magic_talisman_negates_a_monster_effect_answering_a_dark_magician_card() {
    let [talisman, attack, robe, hole] = ["Dark Magic Talisman", "Dark Magic Attack", "Magician's Robe", "Dark Hole"].map(card);
    let spawns = [set(0, talisman), mon(0, DARK_MAGICIAN), hand(0, attack), mon(1, robe), hand(1, hole), up(1, card("Swords of Revealing Light"))];
    let spawns: Vec<Spawn> = spawns.into_iter().chain((0..8).map(|_| top(1, FILLER))).chain([top(1, DARK_MAGICIAN)]).collect();
    let Some(mut s) = field(&spawns) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, FILLER), (1, FILLER), (1, hole)]);
    // The Robe answers Dark Magic Attack only (`ChainTo`): left to itself, it would answer turn 1's End Phase.
    s.run_both([&[EndTurn, Activate(attack), ChainTo(talisman, robe)], &[ChainTo(robe, attack)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", talisman), 0, "{}", s.context());
    assert_eq!(s.count(0, "grave", talisman), 1, "the Talisman was played: {}", s.context());
    assert_eq!(s.count(1, "mzone", DARK_MAGICIAN), 0, "Robe's effect was negated: {}", s.context());
}
