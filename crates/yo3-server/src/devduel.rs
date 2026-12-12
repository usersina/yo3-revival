//! Debug duels (issue #104): an admin's `!dev` commands in a duel (against an NPC, or another player: `Table`). The
//! player's engine team has a hidden power
//! (the engine's skills.lua `YO3Dev`); at the player's next Main or Battle Phase choice the server activates it for them
//! and answers its questions (which command, which card, which digits) from the commands waiting here. The duel only
//! ever moves by answers, so the duel bot's copies and the recordings replay it like any duel. The client sees what the
//! commands do (cards arrive, LP change), never the power or its questions.
use std::collections::{HashMap, VecDeque};

use serde_json::{Value as Json, json};

/// The engine's text code of the power's questions (`SKILL_STRINGS << 20 | n`): 2 the command, 3 a card, 4 a digit.
const SKILL: u64 = 0x7FF0_0000 << 20;
pub const DESC: u64 = SKILL | 2;
const QUESTIONS: [u64; 3] = [SKILL | 2, SKILL | 3, SKILL | 4];
/// The digits' base (skills.lua `YO3Dev.BASE`).
const BASE: u64 = 200;
/// The LP the `lp` command can set: four digits, and the engine's ∞ (guards.lua) is within them.
pub const MAX_LP: u64 = BASE * BASE * BASE * BASE - 1;
pub const INFINITE_LP: u64 = 19_999_998;

/// Where `place` puts a card (skills.lua `YO3Dev.HAND` and on).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place { Hand = 1, DeckTop, DeckBottom, Extra, Grave, Banished, BanishedDown, Monster, SpellTrap, Field }

/// `place` and `move` without a zone: the first free one (one digit: at most `BASE - 1`).
pub const ANY_ZONE: u64 = BASE - 1;

/// A monster's or Spell/Trap's position (the core's POS_* bits).
pub const FACEUP_ATTACK: u64 = 1;
pub const FACEUP_DEFENSE: u64 = 4;
pub const FACEDOWN_DEFENSE: u64 = 8;
pub const FACEDOWN: u64 = 0xA;

/// How `summon` summons (skills.lua `YO3Dev.NORMAL` and on).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode { Normal, Set, Special, Free, Flip }

/// One command, for the player's side (`opp`: the opponent's).
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Place { cid: u16, opp: bool, place: Place, position: u64, zone: u64 },
    Summon { cid: u16, opp: bool, mode: Mode, position: u64 },
    Move { cid: u16, opp: bool, place: Place, position: u64, zone: u64 },
    Clear { opp: bool },
    Lp { opp: bool, value: u64 },
    Draw { opp: bool, count: u64 },
    Mill { opp: bool, count: u64 },
}

/// One answer to the power's questions.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Token { Number(u64), Card(u16) }

fn digits(n: u64, width: u32) -> impl Iterator<Item = Token> {
    (0..width).rev().map(move |i| Token::Number(n / BASE.pow(i) % BASE))
}

impl Command {
    fn tokens(&self) -> Vec<Token> {
        let side = |opp: bool| Token::Number(opp as u64);
        match *self {
            Command::Place { cid, opp, place, position, zone } => vec![Token::Number(1), Token::Card(cid), side(opp),
                Token::Number(place as u64), Token::Number(position), Token::Number(zone)],
            Command::Lp { opp, value } => [Token::Number(2), side(opp)].into_iter().chain(digits(value.min(MAX_LP), 4)).collect(),
            Command::Draw { opp, count } => vec![Token::Number(3), side(opp), Token::Number(count.min(BASE - 1))],
            Command::Mill { opp, count } => vec![Token::Number(4), side(opp), Token::Number(count.min(BASE - 1))],
            Command::Summon { cid, opp, mode, position } => vec![Token::Number(5), Token::Card(cid), side(opp), Token::Number(mode as u64), Token::Number(position)],
            Command::Move { cid, opp, place, position, zone } => vec![Token::Number(6), Token::Card(cid), side(opp),
                Token::Number(place as u64), Token::Number(position), Token::Number(zone)],
            Command::Clear { opp } => vec![Token::Number(7), side(opp)],
        }
    }
}

/// The commands waiting for the player's next Main or Battle Phase choice, and the answers of the ones running now.
#[derive(Default)]
pub struct Runner {
    /// The player's engine team.
    pub team: u64,
    queue: VecDeque<Command>,
    feeding: Option<VecDeque<Token>>,
    /// The power's last question was answered: the core's echo of the answer (a declared number or card) is not shown.
    echo: bool,
    used: bool,
}

impl Runner {
    pub fn new(team: u64) -> Runner {
        Runner { team, ..Runner::default() }
    }

    pub fn push(&mut self, commands: Vec<Command>) {
        self.used |= !commands.is_empty();
        self.queue.extend(commands);
    }

    /// Whether any command was given in this duel (it then counts for nothing unless `debug-duels-count` is on).
    pub fn used(&self) -> bool {
        self.used
    }

    /// A command runs now: the cards arriving from no place are the ones it makes (`Translator::creating`).
    pub fn running(&self) -> bool {
        self.feeding.is_some()
    }

    pub fn waiting(&self) -> usize {
        self.queue.len()
    }

    /// Whether `prompt` is the player's Main or Battle Phase choice with the power in it: commands can run now.
    pub fn can_run_at(&self, prompt: &Json) -> bool {
        self.power_at(prompt).is_some()
    }

    fn power_at(&self, prompt: &Json) -> Option<Json> {
        if prompt["player"].as_u64() != Some(self.team) {
            return None;
        }
        let at = |key: &str| prompt[key].as_array()?.iter().position(|a| a["description"].as_u64() == Some(DESC));
        match prompt["type"].as_u64()? {
            t if t == yo3_ocg::msg::SELECT_IDLECMD => at("activates").map(|i| yo3_ocg::Response::IdleCmd { action: yo3_ocg::idle::ACTIVATE, index: Some(i) }.json()),
            t if t == yo3_ocg::msg::SELECT_BATTLECMD => at("chains").map(|i| yo3_ocg::Response::BattleCmd { action: yo3_ocg::battle::CHAIN, index: Some(i) }.json()),
            _ => None,
        }
    }

    /// The server's own answer to `prompt`, when it is the power's: its questions while commands run, the player's
    /// choice when commands wait, and no to the chances the core gives it at quieter moments. None: the player's.
    pub fn answer(&mut self, prompt: &Json) -> Option<Json> {
        let kind = prompt["type"].as_u64()?;
        if let Some(feeding) = self.feeding.as_mut() {
            if kind == yo3_ocg::msg::ANNOUNCE_NUMBER {
                let n = match feeding.pop_front() {
                    Some(Token::Number(n)) => n,
                    Some(Token::Card(_)) | None => 0,
                };
                if feeding.is_empty() { self.feeding = None }
                let index = prompt["options"].as_array()?.iter().position(|o| o.as_u64() == Some(n)).unwrap_or(0);
                self.echo = true;
                return Some(yo3_ocg::Response::Number(index as u64).json());
            }
            // Where a card put on the field goes: the core asks even when the command named the zone (its mask leaves only
            // that one free), as at a duel's start (`--duel-field`).
            if kind == yo3_ocg::msg::SELECT_PLACE {
                let mask = prompt["field_mask"].as_u64().unwrap_or(u64::from(u32::MAX)) as u32;
                let bit = (0..16).find(|b| mask & (1 << b) == 0)?;
                let (location, sequence) = if bit < 8 { (0x04, bit) } else { (0x08, bit - 8) };
                return Some(json!({"type": yo3_ocg::resp::PLACE, "places": [{"player": prompt["player"], "location": location, "sequence": sequence}]}));
            }
            if kind == yo3_ocg::msg::ANNOUNCE_CARD {
                let Some(Token::Card(cid)) = feeding.pop_front() else { return None };
                self.echo = true;
                return Some(json!({"type": yo3_ocg::resp::CARD_NAME, "cid": cid}));
            }
        }
        if kind == yo3_ocg::msg::SELECT_CHAIN && prompt["player"].as_u64() == Some(self.team) {
            let selects = prompt["selects"].as_array()?;
            if !selects.is_empty() && selects.iter().all(|s| s["description"].as_u64() == Some(DESC)) {
                if self.queue.is_empty() || self.feeding.is_some() {
                    return Some(yo3_ocg::Response::Chain(None).json());
                }
                self.start();
                return Some(yo3_ocg::Response::Chain(Some(0)).json());
            }
            return None;
        }
        if self.queue.is_empty() || self.feeding.is_some() {
            return None;
        }
        let response = self.power_at(prompt)?;
        self.start();
        Some(response)
    }

    fn start(&mut self) {
        let mut tokens: VecDeque<Token> = self.queue.drain(..).flat_map(|c| c.tokens()).collect();
        tokens.push_back(Token::Number(0));
        self.feeding = Some(tokens);
    }

    /// The engine's messages without the power's own: the hints naming its questions, and the core's echo of each
    /// answer (shown to the opponent as a declaration otherwise).
    pub fn filter(&mut self, messages: &[Json]) -> Vec<Json> {
        let mut out = Vec::with_capacity(messages.len());
        for m in messages {
            if m["type"] == yo3_ocg::msg::HINT {
                let hint = m["hint"].as_u64().unwrap_or(0);
                if m["hint_type"] == yo3_ocg::hint::SELECTMSG && QUESTIONS.contains(&hint) {
                    continue;
                }
                // HINT_CODE (8) and HINT_NUMBER (9): what was declared.
                if self.echo && (m["hint_type"] == 8 || m["hint_type"] == 9) {
                    self.echo = false;
                    continue;
                }
            }
            // A chance listing the power beside real effects (an End Phase's forced list with Swords of Revealing Light's
            // count): the player sees only theirs. The power, a continuous free-chain effect, is the core's last, so the
            // indexes before it stay the engine's; anywhere else the list is left whole. Alone it is `answer`'s.
            if m["type"] == yo3_ocg::msg::SELECT_CHAIN && m["player"].as_u64() == Some(self.team) {
                let power = |s: &Json| s["description"].as_u64() == Some(DESC);
                if let Some(selects) = m["selects"].as_array()
                    && selects.len() > 1 && selects.last().is_some_and(power) && !selects[..selects.len() - 1].iter().any(power) {
                    let mut m = m.clone();
                    m["selects"] = Json::Array(selects[..selects.len() - 1].to_vec());
                    out.push(m);
                    continue;
                }
            }
            out.push(m.clone());
        }
        out
    }
}

/// What a `!dev` line asks for: the commands, or why it can't be done. `names` are the cards by Konami id.
pub fn parse(text: &str, names: &HashMap<u16, String>) -> Result<Vec<Command>, String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let Some((&verb, rest)) = words.split_first() else { return Err(usage()) };
    let opp = rest.iter().any(|w| w.eq_ignore_ascii_case("opp"));
    let numbers: Vec<&str> = rest.iter().copied().filter(|w| !w.eq_ignore_ascii_case("opp") && !w.eq_ignore_ascii_case("me")).collect();
    let count = |default: u64| -> Result<u64, String> {
        match numbers.first() {
            None => Ok(default),
            Some(w) => w.parse::<u64>().ok().filter(|n| (1..BASE).contains(n)).ok_or_else(|| format!("{w}: a number from 1 to {}", BASE - 1)),
        }
    };
    match verb.to_lowercase().as_str() {
        "lp" => {
            let value = match numbers.first().map(|w| w.to_lowercase()) {
                Some(w) if w == "inf" || w == "∞" => INFINITE_LP,
                Some(w) => w.replace(',', "").parse::<u64>().ok().filter(|&n| n <= MAX_LP).ok_or_else(|| format!("{w}: LP from 0 to {MAX_LP}, or inf"))?,
                None => return Err("Usage: !dev lp N [opp] (N up to 1,599,999,999, or inf)".into()),
            };
            Ok(vec![Command::Lp { opp, value }])
        }
        "draw" => Ok(vec![Command::Draw { opp, count: count(1)? }]),
        "mill" => Ok(vec![Command::Mill { opp, count: count(1)? }]),
        "place" | "add" => place(rest, names),
        "summon" => summon(rest, names),
        "move" => move_card(rest, names),
        "clear" => Ok(vec![Command::Clear { opp }]),
        _ => Err(usage()),
    }
}

const PLACES: [&str; 18] = ["hand", "deck", "top", "bottom", "extra", "grave", "graveyard", "gy", "banished", "banished-down",
    "monster", "atk", "def", "set", "spell", "trap", "st", "field"];
const MODES: [&str; 5] = ["normal", "set", "special", "free", "flip"];

/// The card a command names first and the words after it: the longest run of words that is a card's whole name
/// (Monster Reborn, not the place word "monster"), else the words up to the first of `keywords` or "opp".
fn named<'a>(rest: &'a [&'a str], names: &HashMap<u16, String>, keywords: &[&str], usage: &str) -> Result<(u16, &'a [&'a str]), String> {
    let exact = |n: usize| { let name = rest[..n].join(" "); names.values().any(|v| same(&name, v)) };
    let split = (1..=rest.len()).rev().find(|&n| exact(n)).unwrap_or_else(|| {
        rest.iter().position(|w| keywords.contains(&w.to_lowercase().as_str()) || w.eq_ignore_ascii_case("opp")).unwrap_or(rest.len())
    });
    let (name, after) = rest.split_at(split);
    if name.is_empty() {
        return Err(usage.into());
    }
    Ok((card(&name.join(" "), names)?, after))
}

/// Where a `place` or `move` puts its card, from the words after the name: a place word (default the hand), `opp`, a
/// zone 1-5; `spell set` is a Spell or Trap Set face-down.
fn target(after: &[&str]) -> Result<(bool, Place, u64, u64), String> {
    let opp = after.iter().any(|w| w.eq_ignore_ascii_case("opp"));
    let zone = after.iter().filter_map(|w| w.parse::<u64>().ok()).next().map_or(Ok(ANY_ZONE), |z| {
        (1..=5).contains(&z).then_some(z - 1).ok_or_else(|| format!("zone {z}: 1 to 5, left to right"))
    })?;
    let word = after.iter().map(|w| w.to_lowercase()).find(|w| PLACES.contains(&w.as_str())).unwrap_or_else(|| "hand".into());
    let (place, position) = match word.as_str() {
        "hand" => (Place::Hand, FACEUP_ATTACK),
        "deck" | "top" => (Place::DeckTop, FACEUP_ATTACK),
        "bottom" => (Place::DeckBottom, FACEUP_ATTACK),
        "extra" => (Place::Extra, FACEUP_ATTACK),
        "grave" | "graveyard" | "gy" => (Place::Grave, FACEUP_ATTACK),
        "banished" => (Place::Banished, FACEUP_ATTACK),
        "banished-down" => (Place::BanishedDown, FACEUP_ATTACK),
        "monster" | "atk" => (Place::Monster, FACEUP_ATTACK),
        "def" => (Place::Monster, FACEUP_DEFENSE),
        "set" => (Place::Monster, FACEDOWN_DEFENSE),
        "spell" | "trap" | "st" => (Place::SpellTrap, FACEUP_ATTACK),
        _ => (Place::Field, FACEUP_ATTACK),
    };
    let position = if place == Place::SpellTrap && after.iter().any(|w| w.eq_ignore_ascii_case("set")) { FACEDOWN } else { position };
    Ok((opp, place, position, zone))
}

/// `place CARD [PLACE] [opp] [zone]`: a new card of that name.
fn place(rest: &[&str], names: &HashMap<u16, String>) -> Result<Vec<Command>, String> {
    let (cid, after) = named(rest, names, &PLACES, "Usage: !dev place CARD [hand|deck|bottom|extra|grave|banished|atk|def|set|spell|field] [opp] [zone 1-5]")?;
    let (opp, place, position, zone) = target(after)?;
    Ok(vec![Command::Place { cid, opp, place, position, zone }])
}

/// `move CARD PLACE [opp] [zone]`: the side's card of that name already in the duel (the field's first).
fn move_card(rest: &[&str], names: &HashMap<u16, String>) -> Result<Vec<Command>, String> {
    let (cid, after) = named(rest, names, &PLACES, "Usage: !dev move CARD hand|deck|bottom|extra|grave|banished|atk|def|set|spell|field [opp] [zone 1-5]")?;
    let (opp, place, position, zone) = target(after)?;
    Ok(vec![Command::Move { cid, opp, place, position, zone }])
}

/// `summon CARD [normal|set|special|free|flip] [def] [opp]`: special by default.
fn summon(rest: &[&str], names: &HashMap<u16, String>) -> Result<Vec<Command>, String> {
    let (cid, after) = named(rest, names, &[&MODES[..], &["def", "atk"]].concat(), "Usage: !dev summon CARD [normal|set|special|free|flip] [def] [opp]")?;
    let opp = after.iter().any(|w| w.eq_ignore_ascii_case("opp"));
    let word = after.iter().map(|w| w.to_lowercase()).find(|w| MODES.contains(&w.as_str())).unwrap_or_else(|| "special".into());
    let mode = match word.as_str() {
        "normal" => Mode::Normal,
        "set" => Mode::Set,
        "free" => Mode::Free,
        "flip" => Mode::Flip,
        _ => Mode::Special,
    };
    let position = if after.iter().any(|w| w.eq_ignore_ascii_case("def")) { FACEUP_DEFENSE } else { FACEUP_ATTACK };
    Ok(vec![Command::Summon { cid, opp, mode, position }])
}

/// `query` is `name`, ignoring case, each `*` any one character: the game's chat stars the words it filters out of what
/// a player sends ("Blue-Eyes White ****on"), so a card's name can arrive that way.
fn same(query: &str, name: &str) -> bool {
    let (q, n): (Vec<char>, Vec<char>) = (query.trim().to_lowercase().chars().collect(), name.to_lowercase().chars().collect());
    q.len() == n.len() && q.iter().zip(&n).all(|(a, b)| a == b || *a == '*')
}

/// `query` within `name`, as in [`same`].
fn within(query: &str, name: &str) -> bool {
    let (q, n): (Vec<char>, Vec<char>) = (query.trim().to_lowercase().chars().collect(), name.to_lowercase().chars().collect());
    q.len() <= n.len() && (0..=n.len() - q.len()).any(|at| q.iter().zip(&n[at..]).all(|(a, b)| a == b || *a == '*'))
}

/// A card by its name: the exact name (any case; a `*` stands for any letter, as the chat stars filtered words), else
/// the one name containing it; several: they are listed. A Konami id works too.
pub fn card(name: &str, names: &HashMap<u16, String>) -> Result<u16, String> {
    let wanted = name.trim().to_lowercase();
    if let Ok(cid) = wanted.parse::<u16>() && names.contains_key(&cid) {
        return Ok(cid);
    }
    if let Some((&cid, _)) = names.iter().filter(|(_, n)| same(&wanted, n)).min_by_key(|(c, _)| **c) {
        return Ok(cid);
    }
    let mut found: Vec<(&u16, &String)> = names.iter().filter(|(_, n)| within(&wanted, n)).collect();
    found.sort_by(|a, b| a.1.len().cmp(&b.1.len()).then(a.1.cmp(b.1)));
    found.dedup_by(|a, b| a.1 == b.1);
    match found.len() {
        0 => Err(format!("No card named like \"{name}\".")),
        1 => Ok(*found[0].0),
        n => Err(format!("{n} cards match \"{name}\": {}{}", found.iter().take(6).map(|(_, n)| n.as_str()).collect::<Vec<_>>().join(", "),
            if n > 6 { ", ..." } else { "" })),
    }
}

/// The board as `--duel-field` takes it (team 0 the player, whose engine team is `team`): hands, zones (face, position),
/// Graveyards and banished cards, from the engine's state (`Engine::state`), and the LP. Chat lines of at most 100
/// characters; the whole line, with both Extra Decks and Decks (from the top), for the log and the command line.
pub fn field_lines(state: &Json, team: usize) -> (Vec<String>, String) {
    let mut items = vec![];
    // Both Extra Decks and Decks (from the top), for the whole line only: too long for the chat.
    let mut piles = vec![];
    for (who, t) in [(0, team), (1, 1 - team)] {
        let cards = |key: &str| state[t][key].as_array().cloned().unwrap_or_default().into_iter().filter(|c| !c.is_null());
        let cid = |c: &Json| c["cid"].as_u64().unwrap_or(0);
        let position = |c: &Json| c["position"].as_u64().unwrap_or(0);
        for c in cards("hand") { items.push(format!("{who}:hand:{}", cid(&c))) }
        for c in cards("mzone") {
            let place = if position(&c) & 0xA != 0 { "mzone-set" } else if position(&c) & FACEUP_DEFENSE != 0 { "mzone-def" } else { "mzone" };
            items.push(format!("{who}:{place}:{}", cid(&c)));
        }
        for c in cards("szone") { items.push(format!("{who}:{}:{}", if position(&c) & 0xA != 0 { "szone-set" } else { "szone" }, cid(&c))) }
        for c in cards("grave") { items.push(format!("{who}:grave:{}", cid(&c))) }
        for c in cards("removed") { items.push(format!("{who}:banished:{}", cid(&c))) }
        for c in cards("extra") { piles.push(format!("{who}:extra:{}", cid(&c))) }
        for c in cards("deck_cards") { piles.push(format!("{who}:deck:{}", cid(&c))) }
    }
    let lp = |t: usize| match state[t]["lp"].as_u64().unwrap_or(0) {
        INFINITE_LP => "inf".to_string(),
        n => n.to_string(),
    };
    let whole = format!("--duel-field {}", items.iter().chain(&piles).cloned().collect::<Vec<_>>().join(","));
    let mut lines = vec![format!("LP {} (you) / {} (opponent). The board, for --duel-field (0 you, 1 the opponent):", lp(team), lp(1 - team))];
    let mut line = String::new();
    for item in &items {
        if line.len() + item.len() + 1 > 100 {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() { line.push(',') }
        line.push_str(item);
    }
    if !line.is_empty() { lines.push(line) }
    if !piles.is_empty() {
        lines.push("Both Decks (from the top) and Extra Decks: the log's [dev] field line, `yo3-server dev NAME field`.".into());
    }
    (lines, whole)
}

pub fn usage() -> String {
    "Debug commands: place, summon, move, clear, lp, draw, mill, field (!dev help says how). They run at your next Main \
     or Battle Phase choice.".into()
}

pub fn help() -> Vec<String> {
    vec![
        "Debug commands (admins, with the server's debug-duels on; in a duel against an NPC or a player):".into(),
        "!dev place CARD [hand|deck|bottom|extra|grave|banished|banished-down|atk|def|set|spell [set]|field] [opp] [zone 1-5]".into(),
        "!dev summon CARD [normal|set|special|free|flip] [def] [opp]: free ignores its conditions".into(),
        "!dev move CARD PLACE [opp] [zone 1-5]   !dev clear [opp]: the field to the Graveyard".into(),
        "!dev lp N|inf [opp]   !dev draw [N] [opp]   !dev mill [N] [opp]   !dev field: the board as a --duel-field line".into(),
        "Any card by name, mine unless opp. They run at your next Main or Battle Phase choice; while a chain resolves Enter \
         does nothing: send the line again once it is over.".into(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names() -> HashMap<u16, String> {
        [(4007, "Blue-Eyes White Dragon"), (4041, "Dark Magician"), (5000, "Dark Magician Girl"), (4380, "Monster Reborn")]
            .into_iter().map(|(c, n)| (c, n.to_string())).collect()
    }

    #[test]
    fn a_line_becomes_commands_and_a_mistake_says_why() {
        let n = names();
        assert_eq!(parse("place blue-eyes white dragon set opp 3", &n), Ok(vec![Command::Place { cid: 4007, opp: true, place: Place::Monster, position: FACEDOWN_DEFENSE, zone: 2 }]));
        assert_eq!(parse("place Monster Reborn", &n), Ok(vec![Command::Place { cid: 4380, opp: false, place: Place::Hand, position: FACEUP_ATTACK, zone: ANY_ZONE }]));
        assert_eq!(parse("place monster reborn spell set", &n), Ok(vec![Command::Place { cid: 4380, opp: false, place: Place::SpellTrap, position: FACEDOWN, zone: ANY_ZONE }]));
        assert_eq!(parse("place dark magician gy", &n).unwrap(), vec![Command::Place { cid: 4041, opp: false, place: Place::Grave, position: FACEUP_ATTACK, zone: ANY_ZONE }]);
        assert!(parse("place magician", &n).unwrap_err().contains("2 cards match"));
        // the game's chat stars filtered words in what a player sends
        assert_eq!(parse("place blue-eyes white ****on grave", &n).unwrap(), vec![Command::Place { cid: 4007, opp: false, place: Place::Grave, position: FACEUP_ATTACK, zone: ANY_ZONE }]);
        assert_eq!(parse("place 4007", &n).unwrap(), vec![Command::Place { cid: 4007, opp: false, place: Place::Hand, position: FACEUP_ATTACK, zone: ANY_ZONE }]);
        assert!(parse("place nothing at all", &n).unwrap_err().contains("No card"));
        assert_eq!(parse("lp inf", &n), Ok(vec![Command::Lp { opp: false, value: INFINITE_LP }]));
        assert_eq!(parse("lp 1,234 opp", &n), Ok(vec![Command::Lp { opp: true, value: 1234 }]));
        assert_eq!(parse("draw", &n), Ok(vec![Command::Draw { opp: false, count: 1 }]));
        assert_eq!(parse("mill 5 opp", &n), Ok(vec![Command::Mill { opp: true, count: 5 }]));
        assert!(parse("mill 500", &n).is_err());
        assert!(parse("teleport", &n).unwrap_err().starts_with("Debug commands"));
        assert_eq!(parse("summon dark magician girl free def opp", &n), Ok(vec![Command::Summon { cid: 5000, opp: true, mode: Mode::Free, position: FACEUP_DEFENSE }]));
        assert_eq!(parse("summon blue-eyes white dragon", &n), Ok(vec![Command::Summon { cid: 4007, opp: false, mode: Mode::Special, position: FACEUP_ATTACK }]));
        assert_eq!(parse("move monster reborn gy opp", &n), Ok(vec![Command::Move { cid: 4380, opp: true, place: Place::Grave, position: FACEUP_ATTACK, zone: ANY_ZONE }]));
        assert_eq!(parse("clear opp", &n), Ok(vec![Command::Clear { opp: true }]));
    }

    #[test]
    fn the_board_reads_as_a_duel_field_line() {
        let state = json!([
            {"lp": 1234, "hand": [{"cid": 4007}], "mzone": [null, {"cid": 4041, "position": 8}, {"cid": 5000, "position": 4}],
             "szone": [{"cid": 4380, "position": 10}], "grave": [{"cid": 4064}], "removed": []},
            {"lp": INFINITE_LP, "hand": [], "mzone": [{"cid": 4028, "position": 1}], "szone": [], "grave": [], "removed": [{"cid": 4064}],
             "extra": [{"cid": 3359}], "deck_cards": [{"cid": 4041}, {"cid": 4007}]},
        ]);
        let (lines, whole) = field_lines(&state, 1);
        assert_eq!(whole, "--duel-field 0:mzone:4028,0:banished:4064,1:hand:4007,1:mzone-set:4041,1:mzone-def:5000,1:szone-set:4380,\
                           1:grave:4064,0:extra:3359,0:deck:4041,0:deck:4007");
        assert!(lines.last().unwrap().contains("Decks"), "the chat says where the Decks are: {lines:?}");
        assert!(!lines.iter().any(|l| l.contains(":deck:")), "{lines:?}");
        assert!(lines[0].starts_with("LP inf (you) / 1234 (opponent)"), "{lines:?}");
        assert!(lines.iter().all(|l| l.len() <= 110));
        assert!(crate::engine::Spawn::parse_list(whole.trim_start_matches("--duel-field ")).is_ok());
    }

    #[test]
    fn the_runner_activates_the_power_answers_its_questions_and_hides_them() {
        let idle = json!({"type": 11, "player": 1, "activates": [{"code": 4007, "description": 0}, {"code": 0, "description": DESC}]});
        let mut r = Runner::new(1);
        assert_eq!(r.answer(&idle), None, "nothing waits: the player's own choice");
        assert!(r.can_run_at(&idle) && !r.can_run_at(&json!({"type": 11, "player": 0, "activates": [{"description": DESC}]})));
        r.push(vec![Command::Lp { opp: true, value: 1234 }]);
        assert_eq!(r.answer(&idle), Some(json!({"type": 1, "action": 5, "index": 1})));
        let ask = json!({"type": 143, "player": 1, "options": (0..200).collect::<Vec<u64>>()});
        let mut asked = vec![];
        while let Some(a) = r.answer(&ask) {
            asked.push(a["value"].as_u64().unwrap());
            if asked.len() > 10 { break }
        }
        assert_eq!(asked, vec![2, 1, 0, 0, 6, 34, 0], "lp, the opponent, 1234 in base 200, done");
        let shown = r.filter(&[json!({"type": 2, "hint_type": 3, "hint": DESC}), json!({"type": 2, "hint_type": 9, "hint": 34}),
            json!({"type": 94, "player": 0, "lp": 1234})]);
        assert_eq!(shown, vec![json!({"type": 94, "player": 0, "lp": 1234})]);
        // the quieter moments' chance: no, unless commands wait
        let chance = json!({"type": 16, "player": 1, "selects": [{"description": DESC}]});
        assert_eq!(r.answer(&chance), Some(json!({"type": 8, "index": null})));
        r.push(vec![Command::Draw { opp: false, count: 2 }]);
        assert_eq!(r.answer(&chance), Some(json!({"type": 8, "index": 0})));
        assert_eq!(r.answer(&json!({"type": 16, "player": 1, "selects": [{"description": 5}]})), None, "a card's chain: the player's");
    }

    /// An End Phase's forced list holds Swords of Revealing Light's count and the power (a continuous free-chain effect,
    /// the core's last): the player saw a face-down card beside Swords and had to pick one (2026-12-12). Without the
    /// power the list is Swords alone, which needs no choice; the indexes before it stay the engine's.
    #[test]
    fn the_power_leaves_a_list_of_real_effects() {
        let mut r = Runner::new(1);
        let mixed = json!({"type": 16, "player": 1, "forced": true, "selects": [{"code": 72302403, "description": 0}, {"code": 0, "description": DESC}]});
        let shown = r.filter(std::slice::from_ref(&mixed));
        assert_eq!(shown[0]["selects"], json!([{"code": 72302403, "description": 0}]));
        assert_eq!(shown[0]["forced"], true);
        let alone = json!({"type": 16, "player": 1, "selects": [{"description": DESC}]});
        assert_eq!(r.filter(std::slice::from_ref(&alone)), vec![alone.clone()], "the power alone: its own answer (`answer`)");
        let theirs = json!({"type": 16, "player": 0, "selects": [{"description": 5}, {"description": DESC}]});
        assert_eq!(r.filter(std::slice::from_ref(&theirs)), vec![theirs.clone()], "another team's list is left as it is");
        let first = json!({"type": 16, "player": 1, "selects": [{"description": DESC}, {"description": 5}]});
        assert_eq!(r.filter(std::slice::from_ref(&first)), vec![first.clone()], "not last: the indexes would move");
    }
}
