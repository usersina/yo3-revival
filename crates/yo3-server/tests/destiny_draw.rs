//! Destiny Draw (#71), the host's `destiny-draw` option, the same against the computer and between players: once per duel,
//! at the start of the player's Draw Phase when they are in danger, they may draw one of the Destiny cards (the Destiny
//! tag) left in their Deck, at random. Played through the real core (the engine's `destiny_draw` skill, skills.lua) with the
//! client's model checked after every step (`duelcheck::scenario`); the question is the translator's window, with the
//! server's text (the connection DLL). In every duel here the Deck's top cards are Gene-Warped Warwolf.
use yo3_proto::{Message, Value};
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::Spawn;
use yo3_server::ocg::msg;

const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: no effect, 2000/100
const SPIRIT_REAPER: u16 = 5526;
const LOW: &str = "Destiny Draw: your LP are low. Draw one of your Destiny cards?";
const LETHAL: &str = "Destiny Draw: you could lose next turn. Draw one of your Destiny cards?";
const OUTMATCHED: &str = "Destiny Draw: your opponent has the upper hand. Draw one of your Destiny cards?";

/// The player's Deck: five Warwolf for the hand, five more drawn first, then Spirit Reapers (drawn from the end).
fn deck() -> Vec<u16> {
    let mut d = vec![SPIRIT_REAPER; 30];
    d.extend([WARWOLF; 10]);
    d
}

/// A duel at `lp` each, Spirit Reaper the player's Destiny card, with `field` (`TEAM:PLACE:CID`, as --duel-field) in place.
fn start(lp: u32, field: &str) -> Option<Scenario> { start_with(lp, &[(0, format!("destiny_draw:{SPIRIT_REAPER}"))], field) }

fn start_with(lp: u32, skills: &[(u32, String)], field: &str) -> Option<Scenario> {
    let dir = engine_dir()?;
    let field = Spawn::parse_list(field).expect("the field");
    Some(Scenario::start_skills_field(&dir, 7, lp, [(&deck(), &[]), (&[WARWOLF; 40], &[])], skills, &field).expect("the duel starts"))
}

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn asked(s: &Scenario) -> usize {
    s.prompts.iter().filter(|&&(team, k)| team == 0 && k == msg::SELECT_YESNO).count()
}

/// Passes (nobody attacks) until the player is asked, and what the question says; None if it isn't within some turns.
fn offer(s: &mut Scenario) -> Option<String> {
    for _ in 0..60 {
        if s.prompt()["type"] == msg::SELECT_YESNO && s.prompt()["player"] == 0 {
            return s.prompt()["description_text"].as_str().map(str::to_string);
        }
        s.pass().ok()?;
    }
    None
}

/// The offer in a duel at `lp` each with `field` in place.
fn offered(lp: u32, field: &str) -> Option<Option<String>> {
    let mut s = start(lp, field)?;
    let why = offer(&mut s);
    clean(&s);
    Some(why)
}

/// The server's own texts among `out` (the connection DLL shows them in the dialogs).
fn texts(out: &[Message]) -> Vec<String> {
    out.iter().filter(|m| m.get("duelRequestName") == Some(&Value::U32(0x7A12))).filter_map(|m| m.get("text")?.as_str()).collect()
}

fn reapers(s: &Scenario) -> usize { s.count(0, "hand", SPIRIT_REAPER) }

#[test]
fn at_1000_lp_a_destiny_card_is_drawn_at_random_once_per_duel() {
    let Some(mut s) = start(1000, "") else { return };
    assert_eq!(offer(&mut s).as_deref(), Some(LOW), "{}", s.context());
    let before = reapers(&s);
    let question = s.windows(0).expect("the question's window");
    assert!(texts(&question).iter().any(|t| t == LOW), "the question's text: {question:?}");
    // No: the draw is the Deck's top, and it is offered again at the next draw.
    s.answer_in_windows(0, &[], 0).unwrap();
    assert_eq!(offer(&mut s).as_deref(), Some(LOW), "not offered again: {}", s.context());
    assert_eq!(reapers(&s), before, "declined, the draw was the Deck's top (Warwolf)");
    // Yes: a Destiny card, with no list to pick from.
    s.windows(0).expect("the question again");
    s.answer_in_windows(0, &[], 1).unwrap();
    assert_ne!(s.prompt()["type"], msg::SELECT_CARD, "never a pick: {}", s.context());
    // The Deck was looked through, so it is shuffled before the card goes on top (MSG_SHUFFLE_DECK 32: the client plays it).
    let shuffles = s.messages().iter().filter(|m| m["type"] == 32 && m["player"] == 0).count();
    assert_eq!(shuffles, 1, "the Deck's shuffle: {}", s.context());
    // The engine's own hint 0xD0 comes right before that draw: the screens' Destiny Draw movie (translate::DESTINY).
    let hints: Vec<_> = s.messages().iter().filter(|m| m["type"] == 2 && m["hint_type"] == 0xD0).cloned().collect();
    assert_eq!(hints.len(), 1, "{}", s.context());
    assert_eq!(hints[0]["hint"], 0, "it names no card: both players' sides get it");
    s.run(&[EndTurn]).unwrap();
    assert_eq!(reapers(&s), before + 1, "a Destiny card drawn: {}", s.context());
    for _ in 0..3 { s.run(&[EndTurn]).unwrap(); }
    assert_eq!(asked(&s), 2, "the decline and the use, none after");
    clean(&s);
}

#[test]
fn it_never_comes_without_danger_a_destiny_card_in_the_deck_or_the_setting() {
    let Some(why) = offered(1001, "") else { return };
    assert_eq!(why, None, "1001 LP, an empty field");
    // Dark Magician is tagged and not in this Deck.
    let mut s = start_with(1000, &[(0, "destiny_draw:4041".into())], "").unwrap();
    assert_eq!(offer(&mut s), None, "no Destiny card in the Deck");
    // The setting off gives the player no skill (duel.rs `destiny_draw_applies`, table.rs).
    let mut s = start_with(1000, &[], "").unwrap();
    assert_eq!(offer(&mut s), None, "no skill");
}

#[test]
fn it_comes_when_the_monsters_in_sight_could_win_next_turn() {
    let (dragon, skull) = (card("Blue-Eyes White Dragon"), card("Summoned Skull")); // 3000, 2500
    let Some(why) = offered(3000, &format!("1:mzone:{dragon}")) else { return };
    assert_eq!(why.as_deref(), Some(LETHAL), "3000 ATK directly at 3000 LP");
    assert_eq!(offered(3001, &format!("1:mzone:{dragon}")).unwrap(), None, "1 LP would be left");
    assert_eq!(offered(3000, &format!("1:mzone-def:{dragon}")).unwrap().as_deref(), Some(LETHAL), "it can be turned to attack");
    // The player's monsters take the attacks first: 1000 through a Warwolf in Attack Position, none through one in Defense.
    assert_eq!(offered(3000, &format!("1:mzone:{dragon},0:mzone:{WARWOLF}")).unwrap(), None);
    assert_eq!(offered(3000, &format!("1:mzone:{dragon},0:mzone-set:{WARWOLF}")).unwrap(), None);
    // Two attackers: one beats the Warwolf, the other attacks directly (1000 + 2500, the better order).
    let two = format!("1:mzone:{dragon},1:mzone:{skull},0:mzone:{WARWOLF}");
    assert_eq!(offered(3500, &two).unwrap().as_deref(), Some(LETHAL));
    assert_eq!(offered(3501, &two).unwrap(), None);
    // Behind a monster neither can beat, nothing gets through.
    assert_eq!(offered(2000, &format!("1:mzone:{skull},1:mzone:{skull},0:mzone:{dragon}")).unwrap(), None);
    // Spirit Reaper isn't destroyed by battle: it stops every direct attack while it is in Defense Position.
    assert_eq!(offered(2500, &format!("1:mzone:{skull},1:mzone:{skull},0:mzone-def:{SPIRIT_REAPER}")).unwrap(), None);
}

#[test]
fn it_never_gives_away_a_set_monster() {
    let dragon = card("Blue-Eyes White Dragon");
    let Some(why) = offered(3000, &format!("1:mzone-set:{dragon}")) else { return };
    assert_eq!(why, None, "the offer would tell the player what is Set");
}

#[test]
fn it_comes_when_the_opponent_has_the_upper_hand() {
    // 8000 LP each. The opponent's turn: 3000 + 1400 directly, so the player has 3600 against 8000.
    let (dragon, guardian) = (card("Blue-Eyes White Dragon"), card("Celtic Guardian"));
    let Some(mut s) = start(8000, &format!("1:mzone:{dragon},1:mzone:{guardian}")) else { return };
    let question = |p: &serde_json::Value| p["type"] == msg::SELECT_YESNO;
    s.run_both_to([&[EndTurn], &[Attack(dragon), Attack(guardian), EndTurn]], question).unwrap();
    assert_eq!(s.prompt()["description_text"], LETHAL, "another 4400 would win: {}", s.context());
    s.windows(0).expect("the question's window");
    s.answer_in_windows(0, &[], 0).unwrap();
    // A Warwolf in the way: 1000 + 1400 don't win any more, but nothing of the player's beats the dragon.
    s.run_to(&[Summon(WARWOLF), EndTurn, EndTurn], question).unwrap();
    assert_eq!(s.prompt()["description_text"], OUTMATCHED, "{}", s.context());
    assert_eq!(asked(&s), 1, "only the first question was answered so far");
    clean(&s);
}

// The True Name's echo comes with Destiny Draw (the engine's `true_name_echo` skill): when The True Name asks its player
// to declare a card name, the declaration carries the top card of their Deck. The player's chat window gives it as a
// riddle, each word's first letter and x for the rest; the computer names it outright.

/// A duel where team 0 has The True Name in hand and Obelisk the Tormentor on top of its Deck, with `skills`, run to the
/// card name declaration.
fn true_name(skills: &[(u32, String)]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let (name, obelisk) = (card("The True Name"), card("Obelisk the Tormentor"));
    // The opening hand and the first draw take the Deck's six top cards: six plain monsters above Obelisk.
    let drawn: Vec<String> = ["Mystical Elf", "Celtic Guardian", "Giant Soldier of Stone", "Summoned Skull", "Battle Ox", "Gaia The Fierce Knight"]
        .iter().map(|n| format!("0:deck:{}", card(n))).collect();
    let field = Spawn::parse_list(&format!("0:hand:{name},{},0:deck:{obelisk}", drawn.join(","))).expect("the field");
    let mut s = Scenario::start_skills_field(&dir, 7, 8000, [(&[WARWOLF; 40], &[]), (&[WARWOLF; 40], &[])], skills, &field)
        .expect("the duel starts");
    s.name_cards();
    s.run_to(&[Activate(name)], |p| p["type"] == msg::ANNOUNCE_CARD).expect("The True Name resolves");
    assert_eq!(s.prompt()["type"], msg::ANNOUNCE_CARD, "{}", s.context());
    Some(s)
}

#[test]
fn the_true_name_echoes_the_top_card_as_a_riddle_in_the_chat() {
    let Some(mut s) = true_name(&[(0, "true_name_echo".into())]) else { return };
    let obelisk = card("Obelisk the Tormentor");
    assert_eq!(s.prompt()["echo"], obelisk, "the declaration carries the top card: {}", s.prompt());
    s.notes(0);
    let search = s.windows(0).expect("the card name search");
    assert_eq!(s.notes(0), ["My deck is echoing Oxxxxxx txx Txxxxxxxx"]);
    // The search window's message line names the card asking (its name is the client's, for `%s`).
    assert!(texts(&search).iter().any(|t| t == "\"%s\": declare 1 card name."), "the window's line: {search:?}");
    clean(&s);
}

#[test]
fn without_the_echo_the_true_name_asks_blind() {
    let Some(mut s) = true_name(&[]) else { return };
    assert!(s.prompt().get("echo").is_none(), "no echo without Destiny Draw: {}", s.prompt());
    s.notes(0);
    s.windows(0).expect("the card name search");
    assert!(s.notes(0).iter().all(|n| !n.contains("echoing")), "no riddle");
}

#[test]
fn the_bot_names_the_card_its_deck_echoes() {
    let Some(mut s) = true_name(&[(0, "true_name_echo".into())]) else { return };
    let obelisk = card("Obelisk the Tormentor");
    assert_eq!(s.count(0, "hand", obelisk), 0, "Obelisk waits on top of the Deck: {}", s.context());
    let answer = s.think(serde_json::json!({})).expect("the bot thinks");
    assert_eq!(answer["card"], 10000000, "the bot names Obelisk (its passcode): {answer}");
    s.respond(answer).expect("the bot's name is taken");
    for _ in 0..8 {
        if s.count(0, "hand", obelisk) > 0 { break }
        // The True Name's second part (a DIVINE monster from the Deck) may ask; any answer will do.
        s.pass().expect("the duel goes on");
    }
    assert_eq!(s.count(0, "hand", obelisk), 1, "the right name adds the top card: {}", s.context());
    clean(&s);
}

#[test]
fn the_echo_riddle_keeps_first_letters_digits_and_punctuation() {
    use yo3_server::translate::echo_line;
    assert_eq!(echo_line("My Card Name"), "My deck is echoing Mx Cxxx Nxxx");
    assert_eq!(echo_line("Soul Energy MAX!!!"), "My deck is echoing Sxxx Exxxxx MXX!!!");
    assert_eq!(echo_line("The Winged Dragon of Ra's"), "My deck is echoing Txx Wxxxxx Dxxxxx ox Rx'x");
    assert_eq!(echo_line("Cyber-Stein"), "My deck is echoing Cxxxx-Sxxxx");
    assert_eq!(echo_line("Elemental HERO Neos 2"), "My deck is echoing Exxxxxxxx HXXX Nxxx 2");
}
