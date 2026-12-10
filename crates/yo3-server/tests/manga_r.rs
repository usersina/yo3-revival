//! Yu-Gi-Oh! R additions and the printed and manga versions of GX's Yokai.
//! Each scenario runs the real core and compares both clients' boards after each step.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp

fn spawn(team: u32, place: SpawnPlace, cid: u16) -> Spawn {
    Spawn { team, place, cid }
}

fn field(anime: bool, spawns: &[Spawn]) -> Option<Scenario> {
    field_with_lp(anime, 8000, spawns)
}

fn field_with_lp(anime: bool, lp: u32, spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], &[][..]); 2];
    let duel = if anime {
        Scenario::start_anime_field(&dir, 7, lp, decks, spawns)
    } else {
        Scenario::start_field(&dir, 7, lp, decks, spawns)
    };
    Some(duel.unwrap())
}

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "{:#?}\n{}", s.problems, s.context());
}

#[test]
fn powered_crawler_destroys_a_weaker_monster_when_summoned() {
    let crawler = card("Powered Crawler");
    let Some(mut s) = field(false, &[spawn(0, Hand, crawler), spawn(0, Monster, FILLER), spawn(0, Monster, FILLER), spawn(1, Monster, FILLER)]) else { return };
    s.run(&[Summon(crawler)]).unwrap();
    assert_eq!(s.count(1, "grave", FILLER), 1, "{}", s.context());
    clean(&s);
}

#[test]
fn puppet_queen_calls_puppet_king_and_boosts_both_warriors() {
    let [queen, king] = ["Puppet Queen", "Puppet King"].map(card);
    let Some(mut s) = field(false, &[spawn(0, Hand, queen), spawn(0, Monster, FILLER), spawn(0, Grave, king)]) else { return };
    s.run(&[Summon(queen)]).unwrap();
    assert_eq!(s.attack_of(0, king), Some(3800), "{}", s.context());
    assert_eq!(s.attack_of(0, queen), Some(3200), "{}", s.context());
    clean(&s);
}

#[test]
fn gozuki_mills_a_yokai_in_manga_mode_and_a_zombie_in_printed_mode() {
    let [gozuki, skull, crow] = ["Gozuki", "Skull Servant", "Crow Tengu"].map(card);
    let mut spawns = vec![spawn(0, Monster, gozuki)];
    spawns.extend([spawn(0, Deck, FILLER); 6]);
    spawns.extend([spawn(0, Deck, skull), spawn(0, Deck, crow)]);
    for (anime, expected, other) in [(false, skull, crow), (true, crow, skull)] {
        let Some(mut s) = field(anime, &spawns) else { return };
        s.prefer(&[(0, if anime { other } else { expected })]);
        s.run(&[Activate(gozuki)]).unwrap();
        assert_eq!((s.count(0, "grave", expected), s.count(0, "grave", other)), (1, 0), "{}", s.context());
        assert_eq!(s.monster(0, gozuki).unwrap()["race"].as_u64(), Some(if anime { 1 << 62 } else { 0x10 }));
        clean(&s);
    }
}

#[test]
fn manga_haunted_shrine_revives_yokai_but_not_zombies() {
    let [shrine, nurikabe, skull] = ["Haunted Shrine", "Nurikabe", "Skull Servant"].map(card);
    for (anime, candidate, can_revive) in [(true, nurikabe, true), (true, skull, false), (false, skull, true)] {
        let Some(mut s) = field(anime, &[spawn(0, SpellSet, shrine), spawn(0, Grave, candidate)]) else { return };
        if can_revive {
            s.run(&[Activate(shrine)]).unwrap();
            assert_eq!(s.count(0, "mzone", candidate), 1, "{}", s.context());
        } else {
            let err = s.run(&[Activate(shrine)]).expect_err("a Zombie is not a Yokai");
            assert!(err.contains("never became possible"), "{err}");
            assert_eq!(s.count(0, "grave", candidate), 1, "{}", s.context());
        }
        clean(&s);
    }
}

#[test]
fn puppet_pawn_attacks_directly_and_searches_promotion() {
    let [pawn, promotion] = ["Puppet Pawn", "Promotion"].map(card);
    let mut spawns = vec![spawn(0, Monster, pawn), spawn(1, Monster, FILLER)];
    spawns.extend([spawn(0, Deck, FILLER); 6]);
    spawns.push(spawn(0, Deck, promotion));
    let Some(mut s) = field(false, &spawns) else { return };
    s.prefer(&[(0, FILLER), (0, promotion)]);
    s.run_both([&[EndTurn, Attack(pawn)], &[EndTurn]]).unwrap();
    assert_eq!(s.count(0, "hand", promotion), 1, "{}", s.context());
    assert_eq!(s.count(1, "mzone", FILLER), 1, "{}", s.context());
    assert!(s.lp(1) < 8000, "{}", s.context());
    clean(&s);
}

#[test]
fn puppet_rook_loads_puppet_king_into_the_graveyard() {
    let [rook, king] = ["Puppet Rook", "Puppet King"].map(card);
    let mut spawns = vec![spawn(0, Hand, rook)];
    spawns.extend([spawn(0, Deck, FILLER); 6]);
    spawns.push(spawn(0, Deck, king));
    let Some(mut s) = field(false, &spawns) else { return };
    s.prefer(&[(0, king)]);
    s.run(&[Summon(rook)]).unwrap();
    assert_eq!(s.count(0, "grave", king), 1, "{}", s.context());
    clean(&s);
}

#[test]
fn toy_tank_revives_after_typhoon_then_tributes_itself_for_a_monster() {
    let [tank, mst, skull] = ["Toy Tank", "Mystical Space Typhoon", "Skull Servant"].map(card);
    let spawns = [spawn(0, Hand, tank), spawn(0, Hand, mst), spawn(0, Hand, skull)];
    let Some(mut s) = field(false, &spawns) else { return };
    s.prefer(&[(0, tank), (0, skull)]);
    s.run(&[SetSpell(tank), Activate(mst), Activate(tank)]).unwrap();
    assert_eq!(s.count(0, "grave", tank), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", skull), 1, "{}", s.context());
    clean(&s);
}

#[test]
fn repair_job_revives_a_motor_monster_by_banishing_a_dark_machine() {
    let [repair, motor, dark_machine] = ["Two-for-One Repair Job", "Motor Shell", "Cannon Soldier"].map(card);
    let Some(mut s) = field(false, &[spawn(0, Hand, repair), spawn(0, Grave, motor), spawn(0, Grave, dark_machine)]) else { return };
    s.prefer(&[(0, dark_machine), (0, motor)]);
    s.run(&[Activate(repair)]).unwrap();
    assert_eq!(s.count(0, "removed", dark_machine), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", motor), 1, "{}", s.context());
    clean(&s);
}

#[test]
fn crow_tengu_destroys_an_attack_position_monster_when_revived_in_both_modes() {
    let [crow, reborn] = ["Crow Tengu", "Monster Reborn"].map(card);
    let spawns = [spawn(0, Grave, crow), spawn(0, Hand, reborn), spawn(1, Monster, FILLER)];
    for anime in [false, true] {
        let Some(mut s) = field(anime, &spawns) else { return };
        s.prefer(&[(0, crow), (1, FILLER)]);
        s.run(&[Activate(reborn)]).unwrap();
        assert_eq!(s.count(0, "mzone", crow), 1, "{}", s.context());
        assert_eq!(s.count(1, "grave", FILLER), 1, "{}", s.context());
        clean(&s);
    }
}

#[test]
fn mantis_egg_hatches_a_baby_mantis_on_the_next_own_standby_phase() {
    let [egg, mantis] = ["Mantis Egg", "Guard Mantis"].map(card);
    let Some(dir) = engine_dir() else { return };
    let token = yo3_data::added::Added::load(&dir).unwrap()
        .cards.into_iter().find(|row| row.passcode == 511009033).unwrap().cid;
    let Some(mut s) = field(true, &[spawn(0, Hand, egg), spawn(0, Monster, mantis)]) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run_both([&[Activate(egg), EndTurn], &[EndTurn]]).unwrap();
    assert_eq!(s.count(0, "mzone", token), 1, "{}", s.context());
    clean(&s);
}

#[test]
fn alpha_wave_emission_lowers_both_sides_attack_and_prevents_attacks() {
    let wave = card("Alpha-Wave Emission");
    let Some(mut s) = field(true, &[spawn(0, Hand, wave), spawn(0, Monster, FILLER), spawn(1, Monster, FILLER)]) else { return };
    s.run(&[Activate(wave)]).unwrap();
    assert_eq!((s.attack_of(0, FILLER), s.attack_of(1, FILLER)), (Some(1000), Some(1000)), "{}", s.context());
    let error = s.run_both([&[EndTurn], &[Attack(FILLER)]]).expect_err("attack should never be offered");
    assert!(error.contains("can't attack"), "{error}");
    assert_eq!((s.lp(0), s.lp(1)), (8000, 8000), "{}", s.context());
    clean(&s);
}

#[test]
fn disarm_destroys_a_set_card_without_playing_the_printed_namesake() {
    let [disarm, victim] = ["Disarm (Manga)", "Mystical Space Typhoon"].map(card);
    let Some(mut s) = field(true, &[spawn(0, SpellSet, disarm), spawn(1, SpellSet, victim)]) else { return };
    s.prefer(&[(1, victim)]);
    s.run(&[Activate(disarm)]).unwrap();
    assert_eq!(s.count(1, "grave", victim), 1, "{}", s.context());
    clean(&s);
}

#[test]
fn manga_traps_pay_half_at_finite_and_infinite_lp() {
    let [deal, comparable, target, replacement] =
        ["Forceful Deal", "Comparable Level", "Baby Dragon", "Sangan"].map(card);
    for (starting, remaining) in [(8000, 4000), (19_999_998, 19_999_998)] {
        let spawns = [spawn(0, SpellSet, deal), spawn(0, Monster, FILLER), spawn(1, Hand, target)];
        let Some(mut s) = field_with_lp(true, starting, &spawns) else { return };
        s.run_both([&[EndTurn, Chain(deal)], &[Summon(target)]]).unwrap();
        assert_eq!((s.lp(0), s.count(0, "mzone", target), s.count(0, "grave", FILLER)), (remaining, 1, 1), "{}", s.context());
        clean(&s);
        let spawns = [spawn(0, SpellSet, comparable), spawn(0, Hand, replacement), spawn(1, Hand, target)];
        let Some(mut s) = field_with_lp(true, starting, &spawns) else { return };
        s.prefer(&[(0, FILLER), (0, replacement)]);
        s.run_both([&[EndTurn, Chain(comparable)], &[Summon(target)]]).unwrap();
        assert_eq!((s.lp(0), s.count(0, "mzone", replacement)), (remaining, 1), "{}", s.context());
        clean(&s);
    }
}

#[test]
fn comparable_level_does_not_summon_if_a_chain_fills_the_board() {
    let [comparable, trio, target, replacement] =
        ["Comparable Level", "Ojama Trio", "Celtic Guardian", "Armored Lizard"].map(card);
    let spawns = [spawn(0, SpellSet, comparable), spawn(0, Monster, FILLER), spawn(0, Monster, FILLER),
        spawn(0, Hand, replacement), spawn(1, SpellSet, trio), spawn(1, Hand, target)];
    let Some(mut s) = field(true, &spawns) else { return };
    s.prefer(&[(0, FILLER), (0, replacement)]);
    s.run_both([&[EndTurn, Chain(comparable)], &[Summon(target), ChainTo(trio, comparable)]]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "mzone", replacement), s.count(1, "grave", trio)), (4000, 0, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn blood_curse_replaces_a_destroyed_monster_with_a_vampire_from_the_deck() {
    let [curse, vampire, hole] = ["Blood Curse", "Vampire Lady", "Dark Hole"].map(card);
    let mut spawns = vec![spawn(0, SpellSet, curse), spawn(0, Monster, FILLER), spawn(0, Hand, hole)];
    spawns.extend([spawn(0, Deck, FILLER); 6]);
    spawns.push(spawn(0, Deck, vampire));
    let Some(mut s) = field(true, &spawns) else { return };
    s.run(&[Activate(hole), Chain(curse)]).unwrap();
    assert_eq!((s.count(0, "grave", FILLER), s.count(0, "mzone", vampire)), (1, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn antlion_reduces_the_attackers_atk_during_damage_calculation() {
    let [antlion, attacker] = ["Antlion", "La Jinn the Mystical Genie of the Lamp"].map(card);
    let Some(mut s) = field(true, &[spawn(0, Monster, antlion), spawn(1, Monster, attacker)]) else { return };
    s.run_both([&[EndTurn], &[Attack(attacker)]]).unwrap();
    // La Jinn (1800) drops to 1300 against Antlion (1500), reversing the battle result.
    assert_eq!((s.lp(1), s.count(0, "mzone", antlion), s.count(1, "grave", attacker)), (7800, 1, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn extra_boost_turns_defense_into_attack_then_sends_the_monster_to_the_graveyard() {
    let boost = card("Extra Boost");
    let Some(mut s) = field(true, &[spawn(0, Hand, boost), spawn(0, Monster, FILLER)]) else { return };
    s.run(&[Activate(boost)]).unwrap();
    assert_eq!(s.attack_of(0, FILLER), Some(2000), "{}", s.context());
    s.run_both([&[EndTurn], &[]]).unwrap();
    assert_eq!(s.count(0, "grave", FILLER), 1, "{}", s.context());
    clean(&s);
}

#[test]
fn repair_job_makes_the_engine_token_when_a_dark_machine_goes_to_the_graveyard() {
    let [repair, machine, hole] = ["Two-for-One Repair Job", "Cannon Soldier", "Dark Hole"].map(card);
    let Some(dir) = engine_dir() else { return };
    let spawns = [spawn(0, Grave, repair), spawn(0, Monster, machine), spawn(0, Hand, hole)];
    let mut s = Scenario::start_field(&dir, 7, 8000, [(&[FILLER; 40], &[]); 2], &spawns).unwrap();
    s.run(&[Activate(hole)]).unwrap();
    assert_eq!(s.count(0, "removed", repair), 1, "{}", s.context());
    // The engine has no numeric client ID for the stock token. The translator resolves it by name.
    let mut occupied = s.state()[0]["mzone"].as_array().unwrap().iter().filter(|slot| !slot.is_null());
    let token = occupied.next().expect("Engine Token reached the field");
    assert_eq!((token["attack"].as_i64(), token["position"].as_i64()), (Some(200), Some(1)), "{}", s.context());
    assert!(occupied.next().is_none(), "{}", s.context());
    clean(&s);
}

#[test]
fn puppet_rook_revives_puppet_king_and_redirects_the_attack() {
    let [rook, king] = ["Puppet Rook", "Puppet King"].map(card);
    let Some(mut s) = field(false, &[spawn(0, Monster, rook), spawn(0, Grave, king), spawn(1, Monster, FILLER)]) else { return };
    s.prefer(&[(0, king)]);
    s.run_both([&[EndTurn], &[Attack(FILLER)]]).unwrap();
    assert_eq!((s.count(0, "grave", rook), s.count(0, "mzone", king), s.count(1, "grave", FILLER)), (1, 1, 1), "{}", s.context());
    assert_eq!(s.lp(1), 6500, "Puppet King took the attack: {}", s.context());
    clean(&s);
}

#[test]
fn gozuki_banishes_another_zombie_to_summon_a_zombie_from_hand() {
    let [gozuki, skull, lady, hole] = ["Gozuki", "Skull Servant", "Vampire Lady", "Dark Hole"].map(card);
    let Some(mut s) = field(false, &[spawn(0, Monster, gozuki), spawn(0, Grave, skull), spawn(0, Hand, lady), spawn(0, Hand, hole)]) else { return };
    s.prefer(&[(0, skull), (0, lady)]);
    s.run(&[Activate(hole), Chain(gozuki)]).unwrap();
    assert_eq!((s.count(0, "removed", skull), s.count(0, "mzone", lady)), (1, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn eva_abductor_changes_the_position_of_the_monster_it_took() {
    let abductor = card("Eva Abductor");
    let Some(mut s) = field(true, &[spawn(0, Monster, abductor), spawn(1, Monster, FILLER)]) else { return };
    s.run(&[Activate(abductor)]).unwrap();
    assert_eq!(s.position_of(0, FILLER), Some(1), "{}", s.context());
    s.run(&[Reposition(abductor)]).unwrap();
    assert_eq!((s.position_of(0, abductor), s.position_of(0, FILLER)), (Some(4), Some(4)), "{}", s.context());
    clean(&s);
}

#[test]
fn cosmic_space_supplies_life_star_counters_for_lyra_and_eva_epsilon() {
    let [space, lyra, eva, destroy] = ["Cosmic Space", "Lyra the Giver", "Eva Epsilon", "Offerings to the Doomed"].map(card);
    let spawns = [spawn(0, Hand, space), spawn(0, Monster, lyra), spawn(0, Monster, eva), spawn(0, Hand, destroy)];
    let Some(mut s) = field(true, &spawns) else { return };
    let counters = |s: &Scenario, cid| s.monster(0, cid).unwrap()["counters"]["4361"].as_u64().unwrap_or(0);
    s.run(&[Activate(space)]).unwrap();
    let (lyra_before, eva_before) = (counters(&s, lyra), counters(&s, eva));
    assert!(lyra_before > 0 && eva_before > 0, "{}", s.context());
    s.prefer(&[(0, eva)]);
    s.run(&[Activate(lyra)]).unwrap();
    assert_eq!((counters(&s, lyra), counters(&s, eva)), (lyra_before - 1, eva_before + 1), "{}", s.context());
    s.prefer(&[(0, eva), (0, lyra)]);
    s.run(&[Activate(destroy), Chain(eva)]).unwrap();
    assert_eq!(s.count(0, "grave", eva), 1, "{}", s.context());
    assert_eq!(counters(&s, lyra), lyra_before + eva_before, "{}", s.context());
    clean(&s);
}

#[test]
fn shield_reflector_halves_battle_damage_and_deals_half_the_attackers_atk() {
    let [reflector, dragon] = ["Shield Reflector", "Blue-Eyes White Dragon"].map(card);
    let Some(mut s) = field(true, &[spawn(0, Hand, reflector), spawn(0, Monster, FILLER), spawn(1, Monster, dragon)]) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run_both([&[Activate(reflector), EndTurn], &[Attack(dragon)]]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (7150, 6500), "{}", s.context());
    clean(&s);
}

#[test]
fn summon_capture_normal_summons_a_monster_from_the_opponents_hand() {
    let [capture, knight] = ["Summon Capture", "Celtic Guardian"].map(card);
    let Some(mut s) = field(true, &[spawn(0, Hand, capture), spawn(1, Hand, knight)]) else { return };
    s.prefer(&[(1, knight)]);
    s.run(&[Activate(capture)]).unwrap();
    assert_eq!((s.count(1, "hand", knight), s.count(0, "mzone", knight)), (0, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn take_over_replaces_a_monster_special_summoned_this_turn_with_the_same_type() {
    let [take, reborn, old, replacement] = ["Take Over", "Monster Reborn", "Celtic Guardian", "Battle Warrior"].map(card);
    let spawns = [spawn(0, Hand, take), spawn(0, Hand, reborn), spawn(0, Grave, old), spawn(0, Hand, replacement)];
    let Some(mut s) = field(true, &spawns) else { return };
    s.prefer(&[(0, old), (0, replacement)]);
    s.run(&[Activate(reborn), Activate(take)]).unwrap();
    assert_eq!((s.count(0, "grave", old), s.count(0, "mzone", replacement)), (1, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn theft_whip_re_equips_an_opponents_equip_spell_to_your_monster() {
    let [whip, axe, opponent] = ["Theft Whip", "Axe of Despair", "Celtic Guardian"].map(card);
    let spawns = [spawn(0, SpellSet, whip), spawn(0, Monster, FILLER), spawn(1, Hand, axe), spawn(1, Monster, opponent)];
    let Some(mut s) = field(true, &spawns) else { return };
    s.prefer(&[(1, opponent), (0, FILLER)]);
    s.run_both([&[EndTurn, Activate(whip)], &[Activate(axe), EndTurn]]).unwrap();
    assert_eq!((s.count(0, "szone", axe), s.attack_of(0, FILLER), s.attack_of(1, opponent)), (1, Some(2300), Some(1400)), "{}", s.context());
    clean(&s);
}

#[test]
fn vaccination_re_equips_to_the_monster_tribute_summoned_using_the_vaccinated_monster() {
    let [vaccine, tribute] = ["Vaccination", "Summoned Skull"].map(card);
    let spawns = [spawn(0, Hand, vaccine), spawn(0, Hand, tribute), spawn(0, Monster, FILLER)];
    let Some(mut s) = field(true, &spawns) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run(&[Activate(vaccine), Summon(tribute), Chain(vaccine)]).unwrap();
    assert_eq!(s.count(0, "szone", vaccine), 1, "{}", s.context());
    assert_eq!(s.monster(0, tribute).unwrap()["counters"]["4360"].as_u64(), Some(1), "{}", s.context());
    clean(&s);
}

#[test]
fn dna_surgery_can_declare_yokai_without_a_yokai_script_on_the_field() {
    use serde_json::json;
    use yo3_server::ocg::{idle, msg};

    let dna = card("DNA Surgery");
    for anime in [false, true] {
        let Some(mut s) = field(anime, &[spawn(0, SpellSet, dna), spawn(0, Monster, FILLER)]) else { return };
        let locate = |s: &Scenario| {
            s.prompt()["activates"].as_array().and_then(|choices| choices.iter().position(|c| c["cid"] == dna))
        };
        for _ in 0..8 {
            if locate(&s).is_some() { break; }
            s.pass().unwrap();
        }
        let index = locate(&s).expect("DNA Surgery is set and ready");
        s.respond(json!({"type": 1, "action": idle::ACTIVATE, "index": index})).unwrap();
        for _ in 0..8 {
            if s.prompt()["type"] == msg::ANNOUNCE_RACE { break; }
            s.pass().unwrap();
        }
        assert_eq!(s.prompt()["type"], msg::ANNOUNCE_RACE, "{}", s.context());
        assert_eq!(s.prompt()["available"].as_u64().unwrap() & (1 << 62) != 0, anime);
        if anime {
            s.respond(json!({"type": 16, "races": [1u64 << 62]})).unwrap();
            s.run(&[]).unwrap();
            assert_eq!(s.monster(0, FILLER).unwrap()["race"].as_u64(), Some(1 << 62));
        }
        clean(&s);
    }
}

#[test]
fn enmas_judgment_negates_the_summon_and_banishes_five_yokai_for_red_ogre() {
    let [enma, nurikabe, ogre, cyber] = ["Enma's Judgment", "Nurikabe", "Red Ogre", "Cyber Dragon"].map(card);
    let mut spawns = vec![spawn(0, SpellSet, enma), spawn(0, Monster, FILLER), spawn(0, Hand, ogre), spawn(1, Hand, cyber)];
    spawns.extend([spawn(0, Grave, nurikabe); 5]);
    let Some(mut s) = field(true, &spawns) else { return };
    s.prefer(&[(0, FILLER), (0, nurikabe), (0, ogre)]);
    s.run_both([&[EndTurn, Chain(enma)], &[SpSummon(cyber)]]).unwrap();
    assert_eq!((s.count(1, "grave", cyber), s.count(0, "removed", nurikabe), s.count(0, "mzone", ogre)), (1, 5, 1), "{}", s.context());
    clean(&s);
}

#[test]
fn manga_horse_gains_attack_by_sending_a_yokai_not_a_zombie() {
    let [horse, nurikabe, skull] = ["Long-Tailed Black Horse", "Nurikabe", "Skull Servant"].map(card);
    let Some(mut s) = field(true, &[spawn(0, Monster, horse), spawn(0, Hand, nurikabe), spawn(0, Hand, skull)]) else { return };
    s.prefer(&[(0, skull), (0, nurikabe)]);
    s.run(&[Activate(horse)]).unwrap();
    assert_eq!((s.count(0, "grave", nurikabe), s.count(0, "hand", skull), s.attack_of(0, horse)), (1, 1, Some(1900)), "{}", s.context());
    clean(&s);
}

#[test]
fn manga_daidara_bocchi_counts_just_the_other_yokai() {
    let [daidara, nurikabe, skull] = ["Daidara-Bocchi", "Nurikabe", "Skull Servant"].map(card);
    let Some(s) = field(true, &[spawn(0, Monster, daidara), spawn(0, Monster, nurikabe), spawn(0, Monster, skull)]) else { return };
    assert_eq!(s.attack_of(0, daidara), Some(3100), "{}", s.context());
    clean(&s);
}

#[test]
fn manga_onmoraki_draws_when_revived() {
    let [onmoraki, reborn] = ["Onmoraki", "Monster Reborn"].map(card);
    let Some(mut s) = field(true, &[spawn(0, Hand, reborn), spawn(0, Grave, onmoraki)]) else { return };
    let before = s.count(0, "hand", FILLER);
    s.run(&[Activate(reborn)]).unwrap();
    assert_eq!(s.count(0, "mzone", onmoraki), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", FILLER), before + 1, "{}", s.context());
    clean(&s);
}

/// Shadow Guardsmen (manga R): "Activate during your opponent's Battle Phase: Special Summon Guard Tokens (Warrior/DARK/Level
/// 1/ATK 1/DEF 1) equal to the number of monsters your opponent controls. Destroy them at the end of the Battle Phase." The
/// Token's packed row holds 0/0 (tens only); the field shows the engine's 1/1, and the duel check compares the client's
/// record with the engine's after every step.
#[test]
fn shadow_guardsmen_summons_one_one_guard_tokens_for_each_opposing_monster() {
    let [guardsmen, token] = ["Shadow Guardsmen", "Guard Token"].map(card);
    let spawns = [spawn(0, Hand, guardsmen), spawn(1, Monster, FILLER), spawn(1, Monster, FILLER)];
    let Some(mut s) = field(true, &spawns) else { return };
    s.run_both([&[SetSpell(guardsmen), EndTurn, ChainOnAttack(guardsmen)], &[Attack(FILLER)]]).unwrap();
    let tokens: Vec<_> = s.state()[0]["mzone"].as_array().unwrap().iter().filter(|c| c["cid"] == token).collect();
    // Two Tokens (the opponent has two monsters); the attack, replayed, destroys one: 1300 - 1 = 1299 damage.
    assert_eq!((tokens.len(), s.lp(0)), (1, 8000 - 1299), "{}", s.context());
    for t in tokens {
        assert_eq!((t["attack"].as_i64(), t["defense"].as_i64()), (Some(1), Some(1)), "{}", s.context());
    }
    clean(&s);
}

/// Refracting Prism (manga R): "When you control only 1 monster on your side of the field, split that monster into a number of
/// identical monsters equal to the number of monsters your opponent controls. The ATK and DEF of the original monster is
/// divided equally among the split monsters." Feral Imp (1300/1400) against three monsters becomes three Feral Imps of
/// 433/467 (the core rounds 1300/3 and 1400/3 to the nearest): a split that doesn't divide evenly, the numbers on the field exact. The duel check compares each copy's record.
#[test]
fn refracting_prism_splits_a_monster_into_copies_with_divided_stats() {
    let prism = card("Refracting Prism");
    let Some(mut s) = field(true, &[spawn(0, Hand, prism), spawn(0, Monster, FILLER), spawn(1, Monster, FILLER),
        spawn(1, Monster, FILLER), spawn(1, Monster, FILLER)]) else { return };
    s.run(&[Activate(prism)]).unwrap();
    let copies: Vec<_> = s.state()[0]["mzone"].as_array().unwrap().iter().filter(|c| c["cid"] == FILLER).collect();
    assert_eq!(copies.len(), 3, "{}", s.context());
    for c in copies {
        assert_eq!((c["attack"].as_i64(), c["defense"].as_i64()), (Some(433), Some(467)), "{}", s.context());
    }
    clean(&s);
}
