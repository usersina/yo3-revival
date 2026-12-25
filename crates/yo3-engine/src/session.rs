//! One duel per process, spoken to in JSON lines: the protocol `engine/duelcore.ts` (the Node sidecar) set, answer for
//! answer. See main.rs for the requests.
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;

use serde_json::{Map, Value as Json, json};

use crate::bot::brain::Brain;
use crate::bot::knowledge::{Knowledge, Plan};
use crate::bot::{Pool, Setup, Style, Thinker};
use crate::cards::{Cards, Declarable, Library, Prints, is_card_script};
use crate::core::{Card, Duel, Host, Status};
use crate::decode::{self, Queried, Reader};
use yo3_ocg::{hint, msg};

const LOCATION_DECK: u32 = 0x01;
const LOCATION_HAND: u32 = 0x02;
const LOCATION_MZONE: u32 = 0x04;
const LOCATION_SZONE: u32 = 0x08;
const LOCATION_GRAVE: u32 = 0x10;
const LOCATION_REMOVED: u32 = 0x20;
const LOCATION_EXTRA: u32 = 0x40;
const POSITION_FACEDOWN_DEFENSE: u32 = 0x8;


const MONSTER_STATS: u32 = decode::QUERY_POSITION | decode::QUERY_LEVEL | decode::QUERY_ATTACK | decode::QUERY_DEFENSE
    | decode::QUERY_BASE_ATTACK | decode::QUERY_BASE_DEFENSE | decode::QUERY_ATTRIBUTE | decode::QUERY_RACE | decode::QUERY_TYPE;

/// What the core reports while a duel runs, besides its messages.
#[derive(Default)]
struct Log {
    /// `"<type>: <text>"`, as the sidecar listed the core's log.
    lines: Vec<String>,
    /// Card scripts (`c<passcode>.lua`) asked for and not found, when counting them (the card check).
    missing: Option<Vec<String>>,
}

struct DuelHost {
    library: Arc<Library>,
    log: Rc<RefCell<Log>>,
}

impl Host for DuelHost {
    fn card(&mut self, code: u32) -> Option<Card> {
        self.library.card(code)
    }
    fn script(&mut self, name: &str) -> Option<Arc<Vec<u8>>> {
        let text = self.library.script(name);
        if text.is_none() && is_card_script(name) && let Some(missing) = &mut self.log.borrow_mut().missing {
            missing.push(name.to_string());
        }
        text
    }
    fn log(&mut self, kind: i32, text: &str) {
        self.log.borrow_mut().lines.push(format!("{kind}: {text}"));
    }
}

pub struct Session {
    cards: Rc<RefCell<Cards>>,
    log: Rc<RefCell<Log>>,
    duel: Option<Duel>,
    prints: Prints,
    last_field: Option<Json>,
    /// How the duel began and every answer since, as the core read them: what the bot rebuilds copies from.
    setup: Arc<Setup>,
    history: Vec<Vec<u8>>,
    /// Copies of the duel kept in step for the bot.
    pool: Arc<Pool>,
    /// The prompt the duel awaits an answer to (as decoded, before Konami ids are added).
    pending: Option<Json>,
    /// Each player's last selection hint (HINT_SELECTMSG), and the ATK of the attacker the bot last declared.
    hints: [Option<u64>; 2],
    attacker: Option<i32>,
    /// The bot's last prompt and answer: the same prompt straight back means the answer went nowhere.
    thought: Option<(Json, Json)>,
    /// What each player's bot knows of its deck, for the plan its style named (bot::knowledge), made once a duel.
    knowledge: [Option<(Json, Arc<Knowledge>)>; 2],
    /// The chain's cards by link (MSG_CHAINING), and the one resolving now (MSG_CHAIN_SOLVING): which effect asks, the
    /// one resolving or else the last one activated.
    chain: Vec<u32>,
    solving: Option<u32>,
    /// The players whose Deck echoes its top card to The True Name (the `true_name_echo` skill): its card name
    /// declaration carries `echo`, that card's Konami id, and the bot names it.
    echo: [bool; 2],
}

/// The True Name: declares a card name, then excavates the top card of the Deck.
const THE_TRUE_NAME: u32 = 39913299;

type Answer = Result<Json, String>;

impl Session {
    pub fn new(cards: Cards) -> Session {
        Session {
            cards: Rc::new(RefCell::new(cards)),
            log: Default::default(),
            duel: None,
            prints: Prints::default(),
            last_field: None,
            setup: Arc::default(),
            history: vec![],
            pool: Arc::default(),
            pending: None,
            hints: [None; 2],
            attacker: None,
            thought: None,
            knowledge: [None, None],
            chain: vec![],
            solving: None,
            echo: [false; 2],
        }
    }

    fn make_duel(&self, seed: [u64; 4], lp: [u32; 2], draw: u32, log: Rc<RefCell<Log>>) -> Result<Duel, String> {
        let host = DuelHost { library: self.cards.borrow().library.clone(), log };
        let mut duel = Duel::new(seed, crate::bot::duel_mode(), lp, draw, Box::new(host)).ok_or("Error: the core refused the duel")?;
        for name in ["constant.lua", "utility.lua"] {
            let text = self.cards.borrow().script(name).unwrap_or_default();
            duel.load_script(name, &text);
        }
        crate::bot::load_house_rules(&mut duel);
        Ok(duel)
    }

    /// One request line, answered with one line.
    pub fn handle(&mut self, line: &str) -> String {
        self.log.borrow_mut().lines.clear();
        let answer = serde_json::from_str::<Json>(line).map_err(|e| format!("SyntaxError: {e}")).and_then(|req| self.request(&req));
        let errors = std::mem::take(&mut self.log.borrow_mut().lines);
        match answer {
            Ok(Json::Object(mut m)) => {
                // identity and cards answer bare, the others list the core's errors.
                if m.remove("_bare").is_none() {
                    m.insert("errors".into(), json!(errors));
                }
                Json::Object(m).to_string()
            }
            Ok(other) => other.to_string(),
            Err(e) => json!({ "messages": [], "status": "error", "error": e, "errors": errors }).to_string(),
        }
    }

    fn request(&mut self, req: &Json) -> Answer {
        match req["op"].as_str() {
            Some("identity") => Ok(with_bare(crate::identity(&self.cards.borrow().vendor))),
            Some("new") => {
                let answer = self.new_duel(req)?;
                Ok(self.with_cids_answer(answer))
            }
            Some("respond") => {
                let r = &req["response"];
                let cards = self.cards.borrow();
                let response = if r["type"] == 18 && r.get("cid").is_some() {
                    json!({ "type": 18, "card": self.prints.declared(&cards, r["cid"].as_u64().unwrap_or(0) as u32) })
                } else {
                    r.clone()
                };
                drop(cards);
                let duel = self.duel.as_mut().ok_or("TypeError: no duel")?;
                let bytes = crate::encode::response(&response);
                duel.respond(&bytes);
                self.history.push(bytes);
                let answer = self.run()?;
                Ok(self.with_cids_answer(answer))
            }
            Some("cards") => {
                let cards = self.check_cards(req)?;
                Ok(with_bare(json!({ "status": "cards", "cards": cards, "anime": !self.cards.borrow().anime_cards.is_empty() })))
            }
            Some("state") => self.state(),
            Some("think") => self.think(req),
            Some("played") => self.played(req),
            other => Err(format!("Error: unknown op {}", other.map_or_else(|| req["op"].to_string(), String::from))),
        }
    }

    fn with_cids_answer(&self, (messages, status): (Vec<Json>, &str)) -> Json {
        let cards = self.cards.borrow();
        let messages: Vec<Json> = messages.into_iter().map(|m| with_cids(m, &cards, &self.prints)).collect();
        json!({ "messages": messages, "status": status })
    }

    fn new_duel(&mut self, req: &Json) -> Result<(Vec<Json>, &'static str), String> {
        let seed = req["seed"].as_u64().or_else(|| req["seed"].as_f64().map(|f| f as u64)).unwrap_or(0);
        // One LP for both teams, or a list with each team's (a tag duel of one against two).
        let lp = [0, 1].map(|t| req["lp"].get(t).unwrap_or(&req["lp"]).as_u64().unwrap_or(8000) as u32);
        // A new duel replaces the old one.
        self.duel = None;
        let seeds = [seed | 1, seed ^ 0x9e3779b97f4a7c15, 2, 3];
        let duel = self.make_duel(seeds, lp, 5, self.log.clone())?;
        self.duel = Some(duel);
        self.last_field = None;
        self.prints = Prints::default();
        let mut setup = Setup { seed: seeds, lp, cards: vec![], partners: vec![], skills: vec![] };
        self.history.clear();
        self.pool.reset();
        self.knowledge = [None, None];
        self.chain.clear();
        self.solving = None;
        self.echo = [false; 2];
        self.hints = [None; 2];
        self.attacker = None;
        let names = &req["names"];
        for (t, deck) in req["decks"].as_array().into_iter().flatten().enumerate() {
            for (key, location) in [("main", LOCATION_DECK), ("extra", LOCATION_EXTRA)] {
                for cid in deck[key].as_array().into_iter().flatten() {
                    let cid = cid.as_u64().unwrap_or(0) as u32;
                    let code = self.prints.resolve(&self.cards.borrow(), cid, names[cid.to_string()].as_str());
                    match code {
                        Some(code) if code != 0 => {
                            let duel = self.duel.as_mut().unwrap();
                            duel.new_card(t as u8, 0, code, t as u8, location, 0, POSITION_FACEDOWN_DEFENSE);
                            setup.cards.push((t as u8, location, code));
                        }
                        _ => self.log.borrow_mut().lines.push(format!("no passcode for cid {cid}")),
                    }
                }
            }
        }
        // Tag duels: a deck's `partner` {main, extra} is its team's duelist 1. The core swaps the turn player's Deck, hand and
        // Extra Deck with the partner's at each new turn after the first (MSG_TAG_SWAP).
        for (t, deck) in req["decks"].as_array().into_iter().flatten().enumerate() {
            for (key, location) in [("main", LOCATION_DECK), ("extra", LOCATION_EXTRA)] {
                for cid in deck["partner"][key].as_array().into_iter().flatten() {
                    let cid = cid.as_u64().unwrap_or(0) as u32;
                    let code = self.prints.resolve(&self.cards.borrow(), cid, names[cid.to_string()].as_str());
                    if let Some(code) = code.filter(|&c| c != 0) {
                        self.duel.as_mut().unwrap().new_card(t as u8, 1, code, t as u8, location, 0, POSITION_FACEDOWN_DEFENSE);
                        setup.partners.push((t as u8, location, code));
                    }
                }
            }
        }
        // A testing aid: cards of the decks moved to the hand, a zone, the Graveyard or banished when the duel starts, or to
        // the top of the Deck in the order given (the first given ends on top; the Extra Deck's stay where they are)
        // ({"player", "location", "position", "cid"}, the core's own bits; YO3Skill.Spawn). The core reports each move like
        // any other, so the client is told where they went the usual way.
        for card in req["field"].as_array().into_iter().flatten() {
            let team = card["player"].as_u64().unwrap_or(0) as u8 & 1;
            let location = card["location"].as_u64().unwrap_or(0) as u32;
            if ![LOCATION_DECK, LOCATION_HAND, LOCATION_MZONE, LOCATION_SZONE, LOCATION_GRAVE, LOCATION_REMOVED, LOCATION_EXTRA].contains(&location) {
                return Err(format!("a field card's location {location} is not the Deck, the hand, a zone, the Graveyard, banished or the Extra Deck"));
            }
            let position = card["position"].as_u64().unwrap_or(1) as u32;
            let cid = card["cid"].as_u64().unwrap_or(0) as u32;
            match self.prints.resolve(&self.cards.borrow(), cid, names[cid.to_string()].as_str()) {
                Some(code) if code != 0 => setup.skills.push((team, format!("YO3Skill.Spawn({team},{code},{location},{position})"))),
                _ => return Err(format!("no passcode for the field card {cid}")),
            }
        }
        // Skills: {"player": team, "skill": name} (bot::skill_call). Destiny Draw with the player's Destiny cards:
        // `destiny_draw:CID,CID`, the Konami ids resolved as the decks' (a card in no deck resolves to nothing, and isn't there);
        // `destiny_draw_partner:` for the tag duelist whose cards are the deck's `partner`.
        for s in req["skills"].as_array().into_iter().flatten() {
            let team = s["player"].as_u64().unwrap_or(0) as u8 & 1;
            let skill = s["skill"].as_str().unwrap_or_default();
            if skill == "true_name_echo" {
                self.echo[team as usize] = true;
                continue;
            }
            let destiny = skill.strip_prefix("destiny_draw:").map(|cids| (cids, false))
                .or_else(|| skill.strip_prefix("destiny_draw_partner:").map(|cids| (cids, true)));
            if let Some((cids, waits)) = destiny {
                let codes: Vec<String> = cids.split(',').filter_map(|c| c.trim().parse::<u32>().ok())
                    .filter_map(|cid| self.prints.resolve(&self.cards.borrow(), cid, names[cid.to_string()].as_str()))
                    .filter(|&code| code != 0).map(|code| code.to_string()).collect();
                setup.skills.push((team, format!("YO3Skill.DestinyDraw({team},{{{}}},{waits})", codes.join(","))));
                continue;
            }
            match crate::bot::skill_call(skill, team) {
                Some(call) => setup.skills.push((team, call)),
                None => self.log.borrow_mut().lines.push(format!("no skill {}", s["skill"])),
            }
        }
        let spawning = setup.skills.iter().any(|(_, call)| call.starts_with("YO3Skill.Spawn("));
        crate::bot::give_skills(self.duel.as_mut().unwrap(), &setup);
        self.duel.as_mut().unwrap().start();
        self.setup = Arc::new(setup);
        let (mut messages, mut status) = self.run()?;
        // A spawned card's move to the field asks where it goes even with one free zone (MSG_SELECT_PLACE): before the
        // first turn, the first free zone of the mask is the answer, so the duel starts with the board in place.
        while spawning && status == "await" && messages.last().is_some_and(|m| m["type"] == 18) {
            let prompt = messages.last().unwrap().clone();
            let mask = prompt["field_mask"].as_u64().unwrap_or(u64::from(u32::MAX)) as u32;
            let Some(bit) = (0..16).find(|b| mask & (1 << b) == 0) else { break };
            let (location, sequence) = if bit < 8 { (LOCATION_MZONE, bit) } else { (LOCATION_SZONE, bit - 8) };
            let answer = json!({"type": 10, "places": [{"player": prompt["player"], "location": location, "sequence": sequence}]});
            let bytes = crate::encode::response(&answer);
            self.duel.as_mut().unwrap().respond(&bytes);
            // Kept with the answers: the bot's copies replay every answer from the start, and without these they
            // went out of step with the real duel (every option of the bot came out the same).
            self.history.push(bytes);
            messages.pop(); // the question answered here, never the server's
            if messages.last().is_some_and(|m| m["type"] == 2 && m["hint_type"] == 3) { messages.pop(); }
            let (more, next) = self.run()?;
            messages.extend(more);
            status = next;
        }
        Ok((messages, status))
    }

    fn query(&mut self, flags: u32, controller: u8, location: u32, sequence: u32) -> Result<Option<Queried>, String> {
        let bytes = self.duel.as_mut().unwrap().query(flags, controller, location, sequence, 0);
        decode::query(&mut Reader::new(&bytes)).map_err(|e| e.to_string())
    }

    fn query_location(&mut self, flags: u32, controller: u8, location: u32) -> Result<Vec<Option<Queried>>, String> {
        let bytes = self.duel.as_mut().ok_or("TypeError: no duel")?.query_location(flags, controller, location);
        decode::query_location(&bytes).map_err(|e| e.to_string())
    }

    /// Runs the duel until it needs an answer or ends. The core keeps prompting after a win, so a win ends it here.
    fn run(&mut self) -> Result<(Vec<Json>, &'static str), String> {
        let (messages, status) = self.run_steps()?;
        for m in &messages {
            if m["type"] == msg::HINT && m["hint_type"] == hint::SELECTMSG {
                self.hints[m["player"].as_u64().unwrap_or(0) as usize & 1] = m["hint"].as_u64();
            }
        }
        self.pending = (status == "await").then(|| messages.last().cloned()).flatten();
        Ok((messages, status))
    }

    fn run_steps(&mut self) -> Result<(Vec<Json>, &'static str), String> {
        let mut messages = vec![];
        loop {
            let duel = self.duel.as_mut().ok_or("TypeError: no duel")?;
            let status = duel.process();
            let bytes = duel.messages();
            let mut batch = decode::messages(&bytes).map_err(|e| e.to_string())?;
            self.add_reasons(&mut batch)?;
            self.fix_shuffles(&mut batch)?;
            self.fix_grave_swaps(&mut batch)?;
            self.add_tribute_positions(&mut batch)?;
            self.add_fits(&mut batch);
            self.add_echo(&mut batch)?;
            self.add_lp_beyond_the_client(&mut batch)?;
            let waiting = status == Status::Awaiting;
            // Before the prompt, which stays last.
            let field = if waiting && batch.is_empty() { None } else { self.field_report()? };
            if let Some(field) = field {
                // Before the prompt, which stays last, and before a win, after which the batch is cut: a change in the
                // same step as the win (a level that ends with the turn) still reaches the client.
                let win = batch.iter().position(|m| m["type"] == msg::WIN);
                let at = win.unwrap_or(if waiting { batch.len() - 1 } else { batch.len() });
                batch.insert(at, field);
            }
            if let Some(win) = batch.iter().position(|m| m["type"] == msg::WIN) {
                batch.truncate(win + 1);
                messages.extend(batch);
                return Ok((messages, "end"));
            }
            messages.extend(batch);
            match status {
                Status::End => return Ok((messages, "end")),
                Status::Awaiting => return Ok((messages, "await")),
                Status::Continue => {}
            }
        }
    }

    /// MSG_MOVE's `reason`, which the wrapper's parse drops: read back from the card at its new place, as the place
    /// reads (an Xyz material's is its Xyz Monster's: see decode::place); 0 when there is none to ask.
    fn add_reasons(&mut self, batch: &mut [Json]) -> Result<(), String> {
        for m in batch.iter_mut().filter(|m| m["type"] == msg::MOVE) {
            let to = &m["to"];
            let location = to["location"].as_u64().unwrap_or(0) as u32;
            let reason = if location != 0 && location & decode::LOCATION_OVERLAY == 0 {
                let (c, s) = (to["controller"].as_u64().unwrap_or(0) as u8, to["sequence"].as_u64().unwrap_or(0) as u32);
                self.query(decode::QUERY_REASON, c, location, s)?.and_then(|q| q.get(decode::QUERY_REASON)).unwrap_or(0)
            } else {
                0
            };
            m["reason"] = reason.into();
        }
        Ok(())
    }

    /// MSG_SHUFFLE_SET_CARD gets `places`: each shuffled zone and the card it holds now (the core's lists give only the
    /// old places; the wrapper's parse pairs them up as {from, to}).
    fn fix_shuffles(&mut self, batch: &mut [Json]) -> Result<(), String> {
        for m in batch.iter_mut().filter(|m| m["type"] == msg::SHUFFLE_SET_CARD) {
            let Some(cards) = m["cards"].as_array() else { continue };
            let zones: Vec<Json> = cards.iter().flat_map(|c| [c["from"].clone(), c["to"].clone()]).take(cards.len())
                .filter(|l| l["location"].as_u64().unwrap_or(0) != 0).collect();
            let mut places = vec![];
            for l in zones {
                let (c, loc, s) = (l["controller"].as_u64().unwrap_or(0), l["location"].as_u64().unwrap_or(0), l["sequence"].as_u64().unwrap_or(0));
                let q = self.query(decode::QUERY_CODE | decode::QUERY_POSITION, c as u8, loc as u32, s as u32)?;
                let get = |f| q.as_ref().and_then(|q| q.get(f)).unwrap_or(0);
                places.push(json!({ "controller": c, "location": loc, "sequence": s, "position": get(decode::QUERY_POSITION), "code": get(decode::QUERY_CODE) }));
            }
            m["places"] = Json::Array(places);
        }
        Ok(())
    }

    /// MSG_SELECT_TRIBUTE's field cards get their `position`: the core's message has none (other card prompts carry it),
    /// and a field card without one read as face down, so the opponent's face-up monster a Soul Exchange let the player
    /// Tribute showed as a card back.
    fn add_tribute_positions(&mut self, batch: &mut [Json]) -> Result<(), String> {
        for m in batch.iter_mut().filter(|m| m["type"] == msg::SELECT_TRIBUTE) {
            let Some(selects) = m["selects"].as_array_mut() else { continue };
            for c in selects.iter_mut() {
                let location = c["location"].as_u64().unwrap_or(0) as u32;
                if location & (LOCATION_MZONE | LOCATION_SZONE) == 0 {
                    continue;
                }
                let (controller, sequence) = (c["controller"].as_u64().unwrap_or(0) as u8, c["sequence"].as_u64().unwrap_or(0) as u32);
                if let Some(position) = self.query(decode::QUERY_POSITION, controller, location, sequence)?.and_then(|q| q.get(decode::QUERY_POSITION)) {
                    c["position"] = position.into();
                }
            }
        }
        Ok(())
    }

    /// MSG_SWAP_GRAVE_DECK gets the player's `grave` and `extra` as they are after the step, in sequence order.
    fn fix_grave_swaps(&mut self, batch: &mut [Json]) -> Result<(), String> {
        for m in batch.iter_mut().filter(|m| m["type"] == msg::SWAP_GRAVE_DECK) {
            let player = m["player"].as_u64().unwrap_or(0) as u8;
            for (key, location) in [("grave", LOCATION_GRAVE), ("extra", LOCATION_EXTRA)] {
                let codes: Vec<Json> = self.query_location(decode::QUERY_CODE, player, location)?.into_iter().flatten()
                    .map(|q| json!({ "code": q.get(decode::QUERY_CODE).unwrap_or(0) })).collect();
                m[key] = Json::Array(codes);
            }
        }
        Ok(())
    }

    /// ANNOUNCE_CARD gets `fits`: Konami ids of cards its filter allows, this duel's cards first, at most 30.
    /// The client keeps LP between 0 and 99,999: it clamps every change it is given (DuelCockpit 0x502EB0), so after a
    /// player goes past 99,999 (Mystik Wok on an infinite ATK) a later change would leave its LP wrong, 0 while the
    /// player still has LP. Where a step's LP changes leave a player above 99,999, or start from above it, the core's
    /// LP is added after that player's last change as an LP update (MSG_LPUPDATE, which the server sends as the
    /// player's LP, capped at 99,999). A duel that stays below 99,999 is unchanged.
    fn add_lp_beyond_the_client(&mut self, batch: &mut Vec<Json>) -> Result<(), String> {
        const CLIENT_MAX: i64 = 99_999;
        let changes = |p: u64| batch.iter().enumerate().filter(move |(_, m)| {
            [msg::DAMAGE, msg::RECOVER, msg::PAY_LPCOST].contains(&m["type"].as_u64().unwrap_or(0)) && m["player"] == p
        });
        if !(0..2).any(|p| changes(p).next().is_some()) {
            return Ok(());
        }
        let field = self.duel.as_mut().ok_or("TypeError: no duel")?.query_field();
        let players = decode::field(&mut Reader::new(&field)).map_err(|e| e.to_string())?.remove("players").unwrap_or_default();
        let mut inserts = vec![];
        for p in 0..2u64 {
            let Some((last, _)) = changes(p).next_back() else { continue };
            let after = i64::from(players[p as usize]["lp"].as_u64().unwrap_or(0) as u32 as i32).max(0);
            let net: i64 = changes(p).map(|(_, m)| {
                let amount = m["amount"].as_i64().unwrap_or(0);
                if m["type"] == msg::RECOVER { amount } else { -amount }
            }).sum();
            if after > CLIENT_MAX || after - net > CLIENT_MAX {
                inserts.push((last + 1, json!({ "type": msg::LPUPDATE, "player": p, "lp": after })));
            }
        }
        for (at, m) in inserts.into_iter().rev() {
            batch.insert(at, m);
        }
        Ok(())
    }

    /// Every card name declaration gets `by`, the Konami id of the card asking. The True Name's echo
    /// (`true_name_echo`): its card name declaration gets `echo`, the Konami id of the top card of
    /// the declaring player's Deck, the card it will excavate. Follows the chain to know which effect asks: The True Name
    /// declares in its activation, so the last link activated when none is resolving.
    fn add_echo(&mut self, batch: &mut [Json]) -> Result<(), String> {
        for m in batch.iter_mut() {
            let kind = m["type"].as_u64().unwrap_or(0);
            if kind == msg::CHAINING {
                let size = m["chain_size"].as_u64().unwrap_or(1).max(1) as usize;
                self.chain.truncate(size - 1);
                self.chain.push(m["code"].as_u64().unwrap_or(0) as u32);
            } else if kind == msg::CHAIN_SOLVING {
                let size = m["chain_size"].as_u64().unwrap_or(0) as usize;
                self.solving = size.checked_sub(1).and_then(|n| self.chain.get(n)).copied();
            } else if kind == msg::CHAIN_END {
                self.chain.clear();
                self.solving = None;
            } else if kind == msg::ANNOUNCE_NUMBER {
                // The card asking, as a card name declaration says it: `by` its Konami id, `by_code` the passcode it
                // plays as (Card Advance's question is answered for the player, the server's translator).
                let by = self.solving.or(self.chain.last().copied());
                let cards = self.cards.borrow();
                if let Some(code) = by {
                    if let Some(cid) = self.prints.cid(&cards, code).filter(|c| *c != 0) {
                        m["by"] = json!(cid);
                    }
                    m["by_code"] = json!(cards.alias(code).filter(|a| *a != 0).unwrap_or(code));
                }
            } else if kind == msg::ANNOUNCE_CARD {
                let player = m["player"].as_u64().unwrap_or(0) as u8 & 1;
                // The card resolving, else the one being activated (The True Name declares as it is activated): `by`,
                // its Konami id, names it in the declaration's window.
                let by = self.solving.or(self.chain.last().copied());
                if let Some(cid) = by.and_then(|code| self.prints.cid(&self.cards.borrow(), code)).filter(|c| *c != 0) {
                    m["by"] = json!(cid);
                }
                let asks = by.map(|code| self.cards.borrow().alias(code).filter(|a| *a != 0).unwrap_or(code));
                if !self.echo[player as usize] || asks != Some(THE_TRUE_NAME) {
                    continue;
                }
                // The top of the Deck is its last card.
                let deck = self.query_location(decode::QUERY_CODE, player, LOCATION_DECK)?;
                let Some(code) = deck.into_iter().flatten().last().and_then(|q| q.get(decode::QUERY_CODE)) else { continue };
                let cards = self.cards.borrow();
                if let Some(cid) = self.prints.cid(&cards, code).filter(|c| *c != 0) {
                    m["echo"] = json!(cid);
                    m["echo_code"] = json!(cards.alias(code).filter(|a| *a != 0).unwrap_or(code));
                }
            }
        }
        Ok(())
    }

    fn add_fits(&mut self, batch: &mut [Json]) {
        for m in batch.iter_mut().filter(|m| m["type"] == msg::ANNOUNCE_CARD) {
            let Some(opcodes) = m["opcodes"].as_array() else { continue };
            let opcodes: Vec<u64> = opcodes.iter().map(|o| o.as_u64().unwrap_or(0)).collect();
            // This duel's cards by the name the filter knows them by: an anime version carries its game card's.
            let mut own = self.prints.own();
            own.extend(own.clone().into_iter().filter_map(|c| self.cards.borrow().alias(c)).filter(|a| *a != 0));
            let mut cards = self.cards.borrow_mut();
            let all = cards.declarables();
            let fit = |c: &&Declarable| declarable(c, &opcodes);
            let first: Vec<u32> = all.iter().filter(|c| own.contains(&c.code)).filter(fit).map(|c| c.code).collect();
            let room = 30usize.saturating_sub(first.len());
            let rest: Vec<u32> = all.iter().filter(|c| !own.contains(&c.code)).filter(fit).take(room).map(|c| c.code).collect();
            drop(cards);
            let cards = self.cards.borrow();
            let fits: Vec<u32> = first.into_iter().chain(rest).filter_map(|c| self.prints.cid(&cards, c)).filter(|c| *c != 0).collect();
            m["fits"] = json!(fits);
        }
    }

    /// Both players' monsters as they are now, `{type: "field", monsters: [...]}`, or None if nothing changed since
    /// the last report: effects change stats without a message of their own.
    fn field_report(&mut self) -> Result<Option<Json>, String> {
        let mut monsters = vec![];
        for controller in 0..2u8 {
            for (sequence, card) in self.query_location(MONSTER_STATS, controller, LOCATION_MZONE)?.into_iter().enumerate() {
                let Some(card) = card else { continue };
                let get = |f| card.get(f).map_or(Json::Null, Json::from);
                monsters.push(json!({ "controller": controller, "sequence": sequence, "position": get(decode::QUERY_POSITION),
                    "level": get(decode::QUERY_LEVEL), "attack": get(decode::QUERY_ATTACK), "defense": get(decode::QUERY_DEFENSE),
                    "base_attack": get(decode::QUERY_BASE_ATTACK), "base_defense": get(decode::QUERY_BASE_DEFENSE),
                    "attribute": get(decode::QUERY_ATTRIBUTE), "race": card.race, "type": get(decode::QUERY_TYPE) }));
            }
        }
        // What lasting effects of the field's cards apply to which monster, for the client's markers.
        let relations: Vec<Json> = self.duel.as_mut().ok_or("TypeError: no duel")?.relations().into_iter()
            .map(|[c, l, s, mc, ms, kind]| json!({ "from": { "controller": c, "location": l, "sequence": s }, "to": { "controller": mc, "sequence": ms }, "kind": kind }))
            .collect();
        // The cards' turn counts (Swords of Revealing Light, Wave-Motion Cannon, Final Countdown), which no message reports.
        let turn_counts: Vec<Json> = self.duel.as_mut().ok_or("TypeError: no duel")?.turn_counts().into_iter()
            .map(|[c, l, s, count]| json!({ "controller": c, "location": l, "sequence": s, "count": count }))
            .collect();
        // The cards an effect keeps revealed (The Eye of Truth, Mind Scan), which no message reports either.
        let public: Vec<Json> = self.duel.as_mut().ok_or("TypeError: no duel")?.public().into_iter()
            .map(|[c, l, s]| json!({ "controller": c, "location": l, "sequence": s }))
            .collect();
        let report = json!({ "monsters": monsters, "relations": relations, "turn_counts": turn_counts, "public": public });
        if self.last_field.as_ref() == Some(&report) {
            return Ok(None);
        }
        self.last_field = Some(report.clone());
        Ok(Some(json!({ "type": "field", "monsters": report["monsters"], "relations": report["relations"],
            "turn_counts": report["turn_counts"], "public": report["public"] })))
    }

    /// The bot's answer to the pending prompt (`{"op":"think","style":{…}}`, see bot::Style and its brain), for the
    /// server to give with `respond`. `"policy":"simple"` is the placeholder brain (a baseline to measure by).
    fn think(&mut self, req: &Json) -> Answer {
        let prompt = self.pending.clone().ok_or("Error: no prompt to answer")?;
        let me = prompt["player"].as_u64().unwrap_or(0) as usize & 1;
        let started = std::time::Instant::now();
        let mut style = Style::from_json(&req["style"]);
        if req["policy"] == "simple" {
            style.brain = crate::bot::brain::Placeholder.name();
        }
        let mut explained = None;
        // The True Name's echo: the bot names the card its Deck echoes, the one on top.
        if prompt["type"] == msg::ANNOUNCE_CARD && let Some(code) = prompt["echo_code"].as_u64() {
            let response = json!({ "type": yo3_ocg::resp::CARD_NAME, "card": code });
            return Ok(json!({ "status": "thought", "response": response, "ms": started.elapsed().as_millis() as u64 }));
        }
        let response = if style.brain == crate::bot::brain::Placeholder.name() {
            crate::bot::policy::simple(&prompt)
        } else {
            let library = self.cards.borrow().library.clone();
            let deadline = std::time::Instant::now() + crate::bot::budget();
            let knowledge = if req["style"]["knowledge"] == false { Knowledge::none() } else { self.knowledge_of(me, &req["style"]["plan"]) };
            let thinker = Thinker { library: &library, setup: &self.setup, history: &self.history, pool: &self.pool, style, knowledge, deadline,
                explain: (req["explain"] == true).then(Default::default) };
            let duel = self.duel.as_mut().ok_or("TypeError: no duel")?;
            let (response, declared) = thinker.think(duel, &prompt, self.hints[me], self.attacker);
            // Copies for the next decision, built while the duel goes on.
            if crate::bot::brain::by_name(style.brain).name() == crate::bot::brain::Search.name() {
                self.pool.refill(&library, &self.setup, &self.history);
            }
            self.attacker = declared.or(self.attacker.filter(|_| prompt["type"] != msg::SELECT_BATTLECMD));
            // The same prompt straight back after the same answer (an attack cancelled, an activation that came to
            // nothing): move on instead of trying it forever.
            let response = match &self.thought {
                Some((last, answer)) if *last == prompt && *answer == response => crate::bot::policy::move_on(&prompt),
                _ => response,
            };
            self.thought = Some((prompt, response.clone()));
            explained = thinker.explain.as_ref().map(|e| e.lock().unwrap_or_else(|e| e.into_inner()).json());
            response
        };
        let mut thought = json!({ "status": "thought", "response": response, "ms": started.elapsed().as_millis() as u64 });
        // `"explain": true` adds what the look-ahead tried (`{"now", "options": [{"response", "value"}]}`: no options
        // when the rules decided, or the brain doesn't look ahead). Without it the reply is as it always was.
        if req["explain"] == true {
            thought["explain"] = explained.unwrap_or_else(|| json!({ "now": null, "options": [] }));
        }
        Ok(thought)
    }

    /// Tells the bot what was played at the pending prompt when it was not the bot's own answer (a language model's
    /// choice, `{"op":"played","response":{…}}`): the bot's memory of its last decision follows the duel as it went. The
    /// attacker it remembers for the target's choice is the one that declared this attack (and none after another
    /// battle command), and the prompt-and-answer it compares a prompt straight back with is this one. Nothing is
    /// played: the server gives the answer with `respond` as always.
    fn played(&mut self, req: &Json) -> Answer {
        let prompt = self.pending.clone().ok_or("Error: no prompt to answer")?;
        let response = req["response"].clone();
        let me = prompt["player"].as_u64().unwrap_or(0) as u8 & 1;
        let declared = if prompt["type"] == msg::SELECT_BATTLECMD {
            let library = self.cards.borrow().library.clone();
            let duel = self.duel.as_mut().ok_or("TypeError: no duel")?;
            let hidden = crate::bot::board::Board::hidden_monsters(duel, me);
            let board = crate::bot::board::Board::observe(duel, me, &library, &hidden, Style::default(), &Knowledge::none());
            crate::bot::policy::declared_attacker(&prompt, &response, me, &board)
        } else {
            None
        };
        self.attacker = declared.or(self.attacker.filter(|_| prompt["type"] != msg::SELECT_BATTLECMD));
        self.thought = Some((prompt, response));
        Ok(json!({ "status": "played" }))
    }

    /// What player `team`'s bot knows of its deck with the game plan `plan` (`{"bosses": [names], "pieces": [names]}`,
    /// matched against the names of the cards it began with, so an anime version counts as its card).
    fn knowledge_of(&mut self, team: usize, plan: &Json) -> Arc<Knowledge> {
        if let Some((known, k)) = &self.knowledge[team] && known == plan {
            return k.clone();
        }
        let cards = self.cards.borrow();
        // A tag duel's team plays both its duelists' cards (#97): its bot knows them all.
        let all: Vec<(u8, u32, u32)> = self.setup.cards.iter().chain(&self.setup.partners).copied().collect();
        let named = |key: &str| -> Vec<u32> {
            let wanted: Vec<String> = plan[key].as_array().into_iter().flatten().filter_map(Json::as_str).map(str::to_lowercase).collect();
            let mut codes: Vec<u32> = all.iter().filter(|(t, ..)| *t as usize == team).map(|&(.., c)| c)
                .filter(|&c| cards.name(c).is_some_and(|n| wanted.contains(&n.to_lowercase()))).collect();
            codes.sort_unstable();
            codes.dedup();
            codes
        };
        let plan_codes = Plan { bosses: named("bosses"), pieces: named("pieces") };
        let k = Arc::new(Knowledge::of_deck(&cards.library, &all, team as u8, &plan_codes));
        drop(cards);
        self.knowledge[team] = Some((plan.clone(), k.clone()));
        k
    }

    /// Where every card is, by team (see the sidecar's `state()`).
    fn state(&mut self) -> Answer {
        let flags = decode::QUERY_CODE | MONSTER_STATS | decode::QUERY_COUNTERS;
        let field = self.duel.as_mut().ok_or("TypeError: no duel")?.query_field();
        // The core's LP is signed; a lethal attack may leave it negative before WIN.
        let players = decode::field(&mut Reader::new(&field)).map_err(|e| e.to_string())?.remove("players").unwrap_or_default();
        let lps: Vec<i32> = (0..2).map(|t| players[t]["lp"].as_u64().unwrap_or(0) as u32 as i32).collect();
        let public = self.duel.as_mut().ok_or("TypeError: no duel")?.public();
        let mut teams = vec![];
        for t in 0..2u8 {
            let mut at = |location| -> Result<Vec<Json>, String> {
                Ok(self.query_location(flags, t, location)?.into_iter().map(|c| c.map_or(Json::Null, |c| {
                    let get = |f| c.get(f).unwrap_or(0);
                    let counters: Map<String, Json> = counter_counts(&c.counters).into_iter().map(|(k, v)| (k.to_string(), v.into())).collect();
                    json!({ "code": get(decode::QUERY_CODE), "position": get(decode::QUERY_POSITION), "level": get(decode::QUERY_LEVEL),
                        "attack": get(decode::QUERY_ATTACK), "defense": get(decode::QUERY_DEFENSE), "base_attack": get(decode::QUERY_BASE_ATTACK),
                        "base_defense": get(decode::QUERY_BASE_DEFENSE), "attribute": get(decode::QUERY_ATTRIBUTE),
                        "race": c.race.unwrap_or(0), "counters": counters })
                })).collect())
            };
            let list = |v: Vec<Json>| -> Vec<Json> { v.into_iter().filter(|c| !c.is_null()).collect() };
            let mut hand = list(at(LOCATION_HAND)?);
            let mut mzone = at(LOCATION_MZONE)?;
            let mut szone = at(LOCATION_SZONE)?;
            // The cards an effect keeps revealed, for the duel check.
            for (cards, location) in [(&mut hand, LOCATION_HAND), (&mut mzone, LOCATION_MZONE), (&mut szone, LOCATION_SZONE)] {
                for &[_, _, sequence] in public.iter().filter(|p| p[0] == t && u32::from(p[1]) == location) {
                    if let Some(card) = cards.get_mut(sequence as usize).filter(|c| !c.is_null()) {
                        card["public"] = json!(true);
                    }
                }
            }
            let grave = list(at(LOCATION_GRAVE)?);
            let removed = list(at(LOCATION_REMOVED)?);
            let extra = list(at(LOCATION_EXTRA)?);
            // The Deck's cards from the top (the core keeps the top last), for the server's `!dev field`.
            let mut deck_cards = list(at(LOCATION_DECK)?);
            deck_cards.reverse();
            let deck = self.duel.as_mut().unwrap().count(t, LOCATION_DECK);
            teams.push(json!({ "lp": lps[t as usize].max(0), "hand": hand, "mzone": mzone, "szone": szone, "grave": grave,
                "removed": removed, "extra": extra, "deck": deck, "deck_cards": deck_cards }));
        }
        let cards = self.cards.borrow();
        let teams = with_cids(Json::Array(teams), &cards, &self.prints);
        Ok(json!({ "status": "state", "teams": teams }))
    }

    /// What the core makes of each card `{cid, name}` (the server's card check): its passcode (null when the engine
    /// has no such card), the card data it reads, and the errors and missing scripts loading it reported. The cards
    /// are made in one throwaway duel; the running duel, if any, is left alone.
    fn check_cards(&mut self, req: &Json) -> Result<Json, String> {
        let log: Rc<RefCell<Log>> = Default::default();
        log.borrow_mut().missing = Some(vec![]);
        let mut scratch = self.make_duel([1, 2, 3, 4], [8000; 2], 0, log.clone())?;
        let mut out = vec![];
        for card in req["cards"].as_array().into_iter().flatten() {
            let cid = card["cid"].as_u64().unwrap_or(0) as u32;
            let mut prints = Prints::default();
            let cards = self.cards.borrow();
            let Some(code) = prints.resolve(&cards, cid, card["name"].as_str()) else {
                out.push(json!({ "cid": cid, "passcode": null }));
                continue;
            };
            drop(cards);
            log.borrow_mut().lines.clear();
            log.borrow_mut().missing = Some(vec![]);
            scratch.new_card(0, 0, code, 0, LOCATION_DECK, 0, POSITION_FACEDOWN_DEFENSE);
            let cards = self.cards.borrow();
            let data = cards.data(code).map_or(Json::Null, |[kind, level, attack, defense, attribute, race, alias]| {
                let mut d = json!({ "type": kind, "level": level, "attack": attack, "defense": defense, "attribute": attribute, "race": race, "alias": alias });
                if let Some(name) = cards.name(code) {
                    d["name"] = name.into();
                }
                d
            });
            let mut log = log.borrow_mut();
            out.push(json!({ "cid": cid, "passcode": code, "data": data, "missing_scripts": log.missing.take().unwrap_or_default(),
                "errors": std::mem::take(&mut log.lines), "anime": cards.anime_cards.get(&cid) == Some(&code) }));
        }
        drop(scratch);
        Ok(Json::Array(out))
    }
}

fn with_bare(v: Json) -> Json {
    let mut v = v;
    v["_bare"] = true.into();
    v
}

/// A card's counters as {counter type: count}, the types with none dropped.
fn counter_counts(counters: &[(u16, u16)]) -> BTreeMap<u16, u16> {
    counters.iter().filter(|(_, n)| *n != 0).map(|(t, n)| (*t, *n)).collect()
}

/// Adds `cid` next to every numeric `code` (or `card`, as MOVE names it) and `cids` next to a list of codes, so the
/// server never sees passcodes (and `name` when there is no Konami id, as for tokens), `description_cid` next to a
/// `description` that is a card's script string (code << 20 | n), and `option_cids` next to a list of `options`.
pub fn with_cids(value: Json, cards: &Cards, prints: &Prints) -> Json {
    match value {
        Json::Array(items) => Json::Array(items.into_iter().map(|v| with_cids(v, cards, prints)).collect()),
        Json::Object(m) => {
            let mut out: Map<String, Json> = m.into_iter().map(|(k, v)| (k, with_cids(v, cards, prints))).collect();
            let code = out.get("code").filter(|c| c.is_number()).or_else(|| out.get("card")).and_then(Json::as_u64);
            if let Some(code) = code {
                let cid = prints.cid(cards, code as u32).unwrap_or(0);
                out.insert("cid".into(), cid.into());
                if code != 0 && cid == 0 && let Some(name) = cards.name(code as u32) {
                    out.insert("name".into(), name.into());
                }
            }
            let cids = out.get("cards").and_then(Json::as_array).filter(|c| c.iter().all(Json::is_number))
                .map(|c| c.iter().map(|c| prints.cid(cards, c.as_u64().unwrap_or(0) as u32).unwrap_or(0)).collect::<Vec<_>>());
            if let Some(cids) = cids {
                out.insert("cids".into(), json!(cids));
            }
            if let Some(owner) = out.get("description").and_then(Json::as_u64).and_then(|d| cards.cid_of.get(&((d >> 20) as u32))) {
                out.insert("description_cid".into(), (*owner).into());
            }
            // What a card's own string says where a question or a selection hint names one (code << 20 | n), for the
            // dialogs the connection DLL lets the server word (`description_text`, `hint_text`).
            for key in ["description", "hint"] {
                let text = out.get(key).and_then(Json::as_u64).filter(|d| d >> 20 != 0)
                    .and_then(|d| cards.string((d >> 20) as u32, (d & 0xF_FFFF) as u32)).filter(|t| !t.is_empty());
                if let Some(text) = text {
                    out.insert(format!("{key}_text"), text.into());
                }
            }
            let options = out.get("options").and_then(Json::as_array).filter(|o| o.iter().all(Json::is_number))
                .map(|o| o.iter().map(|o| cards.cid_of.get(&((o.as_u64().unwrap_or(0) >> 20) as u32)).copied().unwrap_or(0)).collect::<Vec<_>>());
            if let Some(options) = options {
                out.insert("option_cids".into(), json!(options));
                // What each option says (the card's string; empty for the core's own descriptions).
                let texts: Vec<String> = out["options"].as_array().into_iter().flatten()
                    .map(|o| o.as_u64().unwrap_or(0))
                    .map(|d| cards.string((d >> 20) as u32, (d & 0xF_FFFF) as u32).filter(|_| d >> 20 != 0).unwrap_or_default())
                    .collect();
                out.insert("option_texts".into(), json!(texts));
            }
            Json::Object(out)
        }
        v => v,
    }
}

const OP: u64 = 0x4000000000000000;
const fn op(n: u64) -> u64 {
    OP | n << 32
}
const TYPE_MONSTER: i128 = 0x1;
const TYPE_TOKEN: i128 = 0x4000;
const MARINE_DOLPHIN: u32 = 78734254;
const TWINKLE_MOSS: u32 = 13857930;

/// EDOPro's card-name filter (ANNOUNCE_CARD's `opcodes`, card_data::is_declarable): a stack program over a card.
pub fn declarable(card: &Declarable, opcodes: &[u64]) -> bool {
    let mut stack: Vec<i128> = vec![];
    let (mut aliases, mut tokens) = (false, false);
    let two = |s: &mut Vec<i128>, f: &dyn Fn(i128, i128) -> i128| {
        if s.len() >= 2 {
            let r = s.pop().unwrap();
            let l = s.pop().unwrap();
            s.push(f(l, r));
        }
    };
    let one = |s: &mut Vec<i128>, f: &dyn Fn(i128) -> i128| {
        if let Some(v) = s.pop() {
            s.push(f(v));
        }
    };
    let b = |x: bool| x as i128;
    let setcard = |set: i128| card.setcodes.iter().any(|s| (*s as i128 & 0xfff) == (set & 0xfff) && (*s as i128 & 0xf000 & set) == (set & 0xf000));
    let shift = |r: i128| if (0..128).contains(&r) { r as u32 } else { 127 };
    for &o in opcodes {
        match o {
            x if x == op(0x0) => two(&mut stack, &|l, r| l.wrapping_add(r)),
            x if x == op(0x1) => two(&mut stack, &|l, r| l.wrapping_sub(r)),
            x if x == op(0x2) => two(&mut stack, &|l, r| l.wrapping_mul(r)),
            x if x == op(0x3) => two(&mut stack, &|l, r| if r != 0 { l.wrapping_div(r) } else { 0 }),
            x if x == op(0x4) => two(&mut stack, &|l, r| b(l != 0 && r != 0)),
            x if x == op(0x5) => two(&mut stack, &|l, r| b(l != 0 || r != 0)),
            x if x == op(0x6) => one(&mut stack, &|v| v.wrapping_neg()),
            x if x == op(0x7) => one(&mut stack, &|v| b(v == 0)),
            x if x == op(0x8) => two(&mut stack, &|l, r| l & r),
            x if x == op(0x9) => two(&mut stack, &|l, r| l | r),
            x if x == op(0x10) => one(&mut stack, &|v| !v),
            x if x == op(0x11) => two(&mut stack, &|l, r| l ^ r),
            x if x == op(0x12) => two(&mut stack, &|l, r| l.checked_shl(shift(r)).unwrap_or(0)),
            x if x == op(0x13) => two(&mut stack, &|l, r| l >> shift(r)),
            x if x == op(0x14) => aliases = true,
            x if x == op(0x15) => tokens = true,
            x if x == op(0x100) => one(&mut stack, &|v| b(card.code as i128 == v)),
            x if x == op(0x101) => one(&mut stack, &|v| b(setcard(v))),
            x if x == op(0x102) => one(&mut stack, &|v| card.kind as i128 & v),
            x if x == op(0x103) => one(&mut stack, &|v| card.race as i128 & v),
            x if x == op(0x104) => one(&mut stack, &|v| card.attribute as i128 & v),
            x if x == op(0x105) => stack.push(card.code as i128),
            x if x == op(0x107) => stack.push(card.kind as i128),
            x if x == op(0x108) => stack.push(card.race as i128),
            x if x == op(0x109) => stack.push(card.attribute as i128),
            x => stack.push(x as i128),
        }
    }
    if stack.len() != 1 || stack[0] == 0 {
        return false;
    }
    let token = (card.kind as i128 & (TYPE_MONSTER | TYPE_TOKEN)) == (TYPE_MONSTER | TYPE_TOKEN);
    card.code == MARINE_DOLPHIN || card.code == TWINKLE_MOSS || ((aliases || card.alias == 0) && (tokens || !token))
}

#[cfg(test)]
mod errata;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_drop_the_empty_types_and_keep_two_types_with_the_same_count() {
        assert_eq!(counter_counts(&[(0x1, 2), (0x2, 2), (0x3, 0)]), BTreeMap::from([(1, 2), (2, 2)]));
    }

    #[test]
    fn a_cards_own_string_as_a_hint_or_question_comes_with_its_text() {
        // Issue #10: the server words the dialogs these name through the connection DLL. A description or hint that is
        // a card's string (code << 20 | n) gets what it says as `description_text` / `hint_text`; the core's own
        // numbers (a HINTMSG, a system string) get none.
        let vendor = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/vendor");
        if !vendor.join("BabelCDB/cards.cdb").is_file() {
            return; // engine/fetch.sh not run
        }
        let cards = Cards::open(&vendor).expect("the card data");
        const ALLURE_QUEEN_LV3: u64 = 87257460;
        let hint = with_cids(json!({ "type": 2, "hint_type": 3, "hint": ALLURE_QUEEN_LV3 << 20 | 1 }), &cards, &Prints::default());
        assert_eq!(hint["hint_text"], "Special Summon 1 \"Allure Queen LV5\"");
        let ask = with_cids(json!({ "type": 13, "description": ALLURE_QUEEN_LV3 << 20 }), &cards, &Prints::default());
        assert_eq!(ask["description_text"], "Equip 1 opponent's Level 3 or lower monster to this card");
        let core = with_cids(json!({ "type": 2, "hint_type": 3, "hint": 512, "description": 31 }), &cards, &Prints::default());
        assert!(core.get("hint_text").is_none() && core.get("description_text").is_none());
    }

    #[test]
    fn a_name_filter_allows_the_cards_it_names() {
        let card = Declarable { code: 89631139, alias: 0, setcodes: vec![0xdd], kind: 0x11, race: 0x2000, attribute: 0x10 };
        assert!(declarable(&card, &[89631139, op(0x100)]));
        assert!(!declarable(&card, &[46986414, op(0x100)]));
        // A Dragon (race 0x2000) that is a Monster.
        assert!(declarable(&card, &[0x2000, op(0x103), 0x1, op(0x102), op(0x4)]));
        assert!(declarable(&card, &[0xdd, op(0x101)]));
    }

    #[test]
    fn the_steps_queries_leave_the_cores_pending_arguments_alone() {
        // Brain Research Lab (issue #9): a Psychic's extra Normal Summon hints the Lab, then queues its operation with
        // the summoned card as its argument, and the core stops after the hint. The step loop's field report queried
        // the monsters' stats there, and a stat effect's call took that argument, so the Lab's operation got no card.
        let vendor = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/vendor");
        if !vendor.join("BabelCDB/cards.cdb").is_file() {
            return; // engine/fetch.sh not run
        }
        const BRAIN_RESEARCH_LAB: u32 = 85668449;
        const CHOSEN_BY_THE_WORLD_CHALICE: u32 = 22916281; // a Level 3 Psychic Normal Monster
        const INSECT_QUEEN: u32 = 91512835; // its ATK is a Lua function's, called with (effect, card)
        let mut session = Session::new(Cards::open(&vendor).expect("the card data"));
        let mut duel = session.make_duel([1, 2, 3, 4], [8000; 2], 0, session.log.clone()).unwrap();
        duel.new_card(0, 0, BRAIN_RESEARCH_LAB, 0, LOCATION_SZONE, 5, decode::POSITION_FACEUP_ATTACK);
        duel.new_card(1, 0, INSECT_QUEEN, 1, LOCATION_MZONE, 0, decode::POSITION_FACEUP_ATTACK);
        for _ in 0..2 {
            duel.new_card(0, 0, CHOSEN_BY_THE_WORLD_CHALICE, 0, LOCATION_HAND, 0, decode::POSITION_FACEUP_ATTACK);
        }
        for team in 0..2 {
            for _ in 0..10 {
                duel.new_card(team, 0, CHOSEN_BY_THE_WORLD_CHALICE, team, LOCATION_DECK, 0, POSITION_FACEDOWN_DEFENSE);
            }
        }
        duel.start();
        session.duel = Some(duel);
        // Pass every chain chance; at each idle prompt summon the first Psychic in hand, the first time with the Lab's
        // extra summon.
        let (mut messages, mut status) = session.run().unwrap();
        let mut summons = 0;
        while status == "await" && summons < 3 {
            let prompt = messages.last().unwrap().clone();
            let response = match prompt["type"].as_u64() {
                Some(16) => json!({"type": 8, "index": null}),
                Some(11) if summons < 2 && !prompt["summons"].as_array().unwrap().is_empty() => {
                    summons += 1;
                    json!({"type": 1, "action": 0, "index": 0})
                }
                // Which summon to use, when both can: the Lab's (its description, code << 20).
                Some(14) => {
                    let lab = prompt["options"].as_array().unwrap().iter().position(|o| o.as_u64() == Some((BRAIN_RESEARCH_LAB as u64) << 20));
                    json!({"type": 4, "index": lab.expect("the Lab's extra summon offered")})
                }
                // Where: the first free Main Monster Zone (a set bit of the mask is a zone that can't be used).
                Some(18) => {
                    let mask = prompt["field_mask"].as_u64().unwrap();
                    let free = (0..5).find(|z| mask & 1 << z == 0).unwrap();
                    json!({"type": 10, "places": [{"player": 0, "location": LOCATION_MZONE, "sequence": free}]})
                }
                _ => break,
            };
            session.duel.as_mut().unwrap().respond(&crate::encode::response(&response));
            (messages, status) = session.run().unwrap();
            assert!(messages.iter().all(|m| m["type"] != 1), "the core refused {response}: {prompt}");
        }
        assert_eq!(summons, 2, "both Psychics were summoned");
        assert_eq!(session.log.borrow().lines, Vec::<String>::new());
        let lab = session.query(decode::QUERY_COUNTERS, 0, LOCATION_SZONE, 5).unwrap().expect("the Lab");
        assert_eq!(lab.counters, vec![(0x4, 1)], "the extra summon gave the Lab a Psychic Counter");
    }
    /// A duel from `cards` (team, code, location, sequence, position) with ten Giant Orcs in each Deck, run to team 0's
    /// first idle prompt, passing every chain chance: that prompt and what the core logged.
    fn first_idle(cards: &[(u8, u32, u32, u32, u32)]) -> Option<(Json, Vec<String>)> {
        let vendor = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/vendor");
        if !vendor.join("BabelCDB/cards.cdb").is_file() {
            return None; // engine/fetch.sh not run
        }
        const GIANT_ORC: u32 = 73698349;
        let mut session = Session::new(Cards::open(&vendor).expect("the card data"));
        let mut duel = session.make_duel([1, 2, 3, 4], [8000; 2], 0, session.log.clone()).unwrap();
        for &(team, code, location, sequence, position) in cards {
            duel.new_card(team, 0, code, team, location, sequence, position);
        }
        for team in 0..2 {
            for _ in 0..10 {
                duel.new_card(team, 0, GIANT_ORC, team, LOCATION_DECK, 0, POSITION_FACEDOWN_DEFENSE);
            }
        }
        duel.start();
        session.duel = Some(duel);
        let (mut messages, mut status) = session.run().unwrap();
        while status == "await" {
            let prompt = messages.last().unwrap().clone();
            match prompt["type"].as_u64() {
                Some(16) => session.duel.as_mut().unwrap().respond(&crate::encode::response(&json!({"type": 8, "index": null}))),
                Some(11) => return Some((prompt, std::mem::take(&mut session.log.borrow_mut().lines))),
                _ => panic!("unexpected prompt before the first idle one: {prompt}"),
            }
            (messages, status) = session.run().unwrap();
        }
        panic!("the duel ended before an idle prompt");
    }

    /// Debug duels (#104, skills.lua `YO3Dev`): at the player's first idle prompt the hidden power is among the
    /// activations; activated, its questions answered with "place Blue-Eyes in my hand, set my LP to 1234", the core
    /// makes the card (any card, not one of the deck's), moves it to the hand and sets the LP, and the player chooses again.
    #[test]
    fn a_debug_command_places_any_card_and_sets_the_lp_through_answers() {
        let vendor = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/vendor");
        if !vendor.join("BabelCDB/cards.cdb").is_file() {
            return; // engine/fetch.sh not run
        }
        const GIANT_ORC: u32 = 73698349;
        const BLUE_EYES: u32 = 89631139;
        const DESC: u64 = (0x7FF0_0000u64 << 20) | 2;
        let mut session = Session::new(Cards::open(&vendor).expect("the card data"));
        let mut duel = session.make_duel([1, 2, 3, 4], [8000; 2], 5, session.log.clone()).unwrap();
        let mut setup = Setup { seed: [1, 2, 3, 4], lp: [8000; 2], cards: vec![], partners: vec![], skills: vec![(0, crate::bot::skill_call("dev", 0).unwrap())] };
        for team in 0..2u8 {
            for _ in 0..10 {
                duel.new_card(team, 0, GIANT_ORC, team, LOCATION_DECK, 0, POSITION_FACEDOWN_DEFENSE);
                setup.cards.push((team, LOCATION_DECK, GIANT_ORC));
            }
        }
        crate::bot::give_skills(&mut duel, &setup);
        duel.start();
        session.duel = Some(duel);
        let respond = |session: &mut Session, r: Json| {
            session.duel.as_mut().unwrap().respond(&crate::encode::response(&r));
            session.run().unwrap()
        };
        let (mut messages, mut status) = session.run().unwrap();
        // to team 0's first idle prompt, declining the chances the hidden power gives at quieter moments
        let idle = loop {
            assert_eq!(status, "await");
            let prompt = messages.last().unwrap().clone();
            match prompt["type"].as_u64() {
                Some(16) => (messages, status) = respond(&mut session, json!({"type": 8, "index": null})),
                Some(11) if prompt["player"] == 0 => break prompt,
                _ => panic!("unexpected prompt before the first idle one: {prompt}"),
            }
        };
        let at = idle["activates"].as_array().unwrap().iter().position(|a| a["description"].as_u64() == Some(DESC))
            .unwrap_or_else(|| panic!("the debug power among the activations: {idle}"));
        // place (1) Blue-Eyes, mine (0), in the hand (1), position 1, zone 255; lp (2) mine (0) 1234 in four base-200
        // digits; done (0).
        let numbers = [1u64, 0, 1, 1, 199, 2, 0, 0, 0, 6, 34, 0];
        let mut numbers = numbers.iter();
        (messages, status) = respond(&mut session, json!({"type": 0, "action": 5, "index": at}));
        let mut seen = vec![];
        loop {
            assert_eq!(status, "await", "{messages:?}");
            seen.extend(messages.iter().cloned());
            let prompt = messages.last().unwrap().clone();
            match prompt["type"].as_u64() {
                Some(143) => {
                    let n = *numbers.next().expect("no more numbers asked");
                    let index = prompt["options"].as_array().unwrap().iter().position(|o| o.as_u64() == Some(n)).unwrap();
                    (messages, status) = respond(&mut session, json!({"type": 19, "value": index}));
                }
                Some(142) => (messages, status) = respond(&mut session, json!({"type": 18, "card": BLUE_EYES})),
                Some(16) => (messages, status) = respond(&mut session, json!({"type": 8, "index": null})),
                Some(11) => break,
                _ => panic!("unexpected prompt in the debug command: {prompt}"),
            }
        }
        assert!(numbers.next().is_none(), "every number was asked");
        assert!(seen.iter().all(|m| m["type"] != 1), "the core refused nothing: {seen:?}");
        let moved = seen.iter().find(|m| m["type"] == msg::MOVE && m["card"] == BLUE_EYES).unwrap_or_else(|| panic!("Blue-Eyes moved: {seen:?}"));
        assert_eq!(moved["to"]["location"], LOCATION_HAND, "{moved}");
        assert!(seen.iter().any(|m| m["type"] == msg::LPUPDATE && m["player"] == 0 && m["lp"] == 1234), "{seen:?}");
        assert_eq!(messages.last().unwrap()["player"], 0, "the player chooses again");
        assert_eq!(session.log.borrow().lines, Vec::<String>::new());
    }

    #[test]
    fn goyo_guardian_takes_any_tuner_as_its_2010_text_says() {
        // engine/overrides/c7391448.lua: the client's text is "1 Tuner + 1 or more non-Tuner monsters"; ProjectIgnis'
        // script (today's text) wants an EARTH Tuner, and Krebons is DARK.
        const GOYO_GUARDIAN: u32 = 7391448; // Level 6
        const KREBONS: u32 = 59575539; // a Level 2 DARK Tuner
        const GIANT_ORC: u32 = 73698349; // a Level 4 DARK non-Tuner
        let up = decode::POSITION_FACEUP_ATTACK;
        let Some((idle, log)) = first_idle(&[
            (0, KREBONS, LOCATION_MZONE, 0, up),
            (0, GIANT_ORC, LOCATION_MZONE, 1, up),
            (0, GOYO_GUARDIAN, LOCATION_EXTRA, 0, POSITION_FACEDOWN_DEFENSE),
        ]) else {
            return;
        };
        assert_eq!(log, Vec::<String>::new());
        let summons = idle["special_summons"].as_array().unwrap();
        assert!(
            summons.iter().any(|m| m["code"] == GOYO_GUARDIAN && m["location"] == LOCATION_EXTRA),
            "Goyo Guardian can be Synchro Summoned with Krebons: {idle}"
        );
    }

    #[test]
    fn double_spells_in_the_graveyard_dont_check_each_other_forever() {
        // engine/overrides/c24096228.lua: with two Double Spells in the opponent's Graveyard, each one's activation
        // check asked whether the other could be used, whose check asked the same of the first (a Lua stack overflow).
        const DOUBLE_SPELL: u32 = 24096228;
        const MYSTICAL_SPACE_TYPHOON: u32 = 5318639; // a Spell to discard, with nothing to target
        const DIAN_KETO: u32 = 84257639; // a Spell Double Spell can use
        let up = decode::POSITION_FACEUP_ATTACK;
        let mut cards: Vec<(u8, u32, u32, u32, u32)> = vec![
            (0, DOUBLE_SPELL, LOCATION_HAND, 0, up),
            (0, MYSTICAL_SPACE_TYPHOON, LOCATION_HAND, 0, up),
            (1, DOUBLE_SPELL, LOCATION_GRAVE, 0, up),
            (1, DOUBLE_SPELL, LOCATION_GRAVE, 0, up),
        ];
        let can_activate = |idle: &Json| idle["activates"].as_array().unwrap().iter().any(|a| a["code"] == DOUBLE_SPELL && a["location"] == LOCATION_HAND);
        // Without the override this position doesn't reach its idle prompt in ten minutes: give up after one.
        let within_a_minute = |cards: Vec<(u8, u32, u32, u32, u32)>| {
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || tx.send(first_idle(&cards)));
            rx.recv_timeout(std::time::Duration::from_secs(60)).expect("the idle prompt within a minute")
        };
        let Some((idle, log)) = within_a_minute(cards.clone()) else { return };
        assert_eq!(log, Vec::<String>::new());
        assert!(!can_activate(&idle), "only Double Spells to use, and each of those has only the other to use: {idle}");
        cards.push((1, DIAN_KETO, LOCATION_GRAVE, 0, up));
        let (idle, log) = within_a_minute(cards).unwrap();
        assert_eq!(log, Vec::<String>::new());
        assert!(can_activate(&idle), "Dian Keto can be used: {idle}");
    }

    fn fetched_vendor() -> Option<std::path::PathBuf> {
        let vendor = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/vendor");
        (vendor.join("BabelCDB/cards-unofficial.cdb").is_file() && vendor.join("CardScripts/unofficial").is_dir()).then_some(vendor)
    }

    /// The `cards` op's answer for each of `cids` in a session with the anime versions `anime`.
    fn check(vendor: &std::path::Path, anime: bool, cids: &[u32]) -> Vec<Json> {
        let mut session = Session::new(Cards::open_with(vendor, anime).expect("the card data"));
        let cards: Vec<Json> = cids.iter().map(|c| json!({ "cid": c, "name": "" })).collect();
        let line = session.handle(&json!({ "op": "cards", "cards": cards }).to_string());
        serde_json::from_str::<Json>(&line).unwrap()["cards"].as_array().unwrap().clone()
    }

    #[test]
    fn a_mapped_card_plays_as_its_anime_version_only_with_the_setting_on() {
        let Some(vendor) = fetched_vendor() else { return };
        const JUNK_WARRIOR: u32 = 7696;
        let off = &check(&vendor, false, &[JUNK_WARRIOR])[0];
        assert_eq!((off["passcode"].as_u64(), off["anime"].as_bool()), (Some(60800381), Some(false)));
        let on = &check(&vendor, true, &[JUNK_WARRIOR])[0];
        assert_eq!((on["passcode"].as_u64(), on["anime"].as_bool()), (Some(511009416), Some(true)));
        assert_eq!(on["data"]["name"], "Junk Warrior (Anime)");
        assert_eq!(on["data"]["alias"], 60800381, "its name is the game card's");
        assert_eq!((on["errors"].as_array().unwrap().len(), on["missing_scripts"].as_array().unwrap().len()), (0, 0), "{on}");
    }

    #[test]
    fn a_retained_card_keeps_its_current_behaviour_with_the_setting_on() {
        let Some(vendor) = fetched_vendor() else { return };
        // Thousand Dragon and Time Wizard keep the game's version on purpose (`DEFAULT_RETAINED` in tools/engine/anime-map.py).
        let held = [4075, 4022];
        let off = check(&vendor, false, &held);
        let on = check(&vendor, true, &held);
        for (a, b) in off.iter().zip(&on) {
            assert_eq!(a["passcode"], b["passcode"], "{b}");
            assert_eq!(b["anime"], false);
        }
        assert_eq!(on[0]["passcode"], 41462083, "Thousand Dragon's own passcode");
        assert_eq!(on[1]["passcode"], 71625222, "Time Wizard's own passcode");
    }

    #[test]
    fn every_mapped_script_loads_without_a_lua_error() {
        let Some(vendor) = fetched_vendor() else { return };
        let mapped = crate::cards::read_anime_map(&crate::cards::anime_map_file(&vendor)).expect("the reviewed map");
        assert!(mapped.len() > 250, "{} mapped cards", mapped.len());
        let cids: Vec<u32> = mapped.iter().map(|(cid, _)| *cid).collect();
        let answers: Vec<Json> = cids.chunks(100).flat_map(|chunk| check(&vendor, true, chunk)).collect();
        let mut problems = vec![];
        for ((cid, code), a) in mapped.iter().zip(&answers) {
            if a["passcode"].as_u64() != Some(*code as u64) {
                problems.push(format!("{cid}: plays as {} instead of {code}", a["passcode"]));
            }
            if !a["errors"].as_array().unwrap().is_empty() {
                problems.push(format!("{cid} ({code}): {}", a["errors"]));
            }
            // A script is missing only for a Normal Monster (and c0.lua is asked for by every duel).
            let kind = a["data"]["type"].as_i64().unwrap_or(0);
            let missing: Vec<&str> = a["missing_scripts"].as_array().unwrap().iter().filter_map(Json::as_str).filter(|s| *s != "c0.lua").collect();
            if !missing.is_empty() && !(kind & 0x10 != 0 && kind & 0x20 == 0) {
                problems.push(format!("{cid} ({code}): no script {missing:?}"));
            }
        }
        assert!(problems.is_empty(), "{} mapped card(s) that don't load:\n{}", problems.len(), problems.join("\n"));
    }

    #[test]
    fn an_anime_code_answers_to_its_game_cards_konami_id_and_strings() {
        let Some(vendor) = fetched_vendor() else { return };
        let cards = Cards::open_with(&vendor, true).expect("the card data");
        let mut prints = Prints::default();
        assert_eq!(prints.resolve(&cards, 7696, None), Some(511009416));
        assert_eq!(prints.cid(&cards, 511009416), Some(7696));
        // A description naming the anime card (code << 20 | n) names the game card and has the anime card's string.
        let ask = with_cids(json!({ "type": 13, "description": 511009416u64 << 20 }), &cards, &prints);
        assert_eq!(ask["description_cid"], 7696);
        assert!(cards.name(511009416).is_some_and(|n| n.contains("Anime")));
        // The name a card is declared by is the game's card's, whichever version plays.
        assert_eq!(prints.declared(&cards, 7696), 60800381);
        // With the setting off the anime codes are unknown.
        let plain = Cards::open(&vendor).expect("the card data");
        assert!(plain.name(511009416).is_none() && plain.library.card(511009416).is_none());
        // The anime data without the anime effects (an Episodes group on, `anime-effects` off): the anime cards are known,
        // the game's card plays its own version.
        let episodes = Cards::open_versions(&vendor, true, false).expect("the card data");
        assert_eq!(Prints::default().resolve(&episodes, 7696, None), Some(60800381));
        assert!(episodes.name(511009416).is_some() && episodes.anime_cards.is_empty());
    }

    /// A bot scenario: team 0 (a player who passes every turn and never attacks) goes first, team 1 is the bot with
    /// `style`, both with the board `field` in place (spawned from their Decks) at `lp` each. Plays until the bot's first
    /// turn is over: the state then, and whether the bot won.
    fn bot_scenario(vendor: &std::path::Path, lp: u32, decks: [&[u32]; 2], field: &[Json], style: Json) -> (Json, bool) {
        let mut session = Session::new(Cards::open(vendor).expect("the card data"));
        let decks: Vec<Json> = decks.iter().map(|d| json!({ "main": d, "extra": [] })).collect();
        let new = json!({ "op": "new", "seed": 11, "lp": lp, "decks": decks, "names": {}, "field": field });
        let mut answer: Json = serde_json::from_str(&session.handle(&new.to_string())).unwrap();
        let mut bot_turns = 0;
        for _ in 0..400 {
            assert_eq!(answer["errors"], json!([]), "{answer}");
            let messages = answer["messages"].as_array().cloned().unwrap_or_default();
            if messages.iter().any(|m| m["type"] == msg::WIN && m["player"] == 1) {
                let state: Json = serde_json::from_str(&session.handle(&json!({ "op": "state" }).to_string())).unwrap();
                return (state["teams"].clone(), true);
            }
            bot_turns += messages.iter().filter(|m| m["type"] == msg::NEW_TURN && m["player"] == 1).count();
            let back_to_them = messages.iter().any(|m| m["type"] == msg::NEW_TURN && m["player"] == 0);
            if bot_turns > 0 && back_to_them || answer["status"] != "await" {
                break;
            }
            let prompt = messages.last().cloned().unwrap_or_default();
            let response = if prompt["player"] == 1 {
                let thought: Json = serde_json::from_str(&session.handle(&json!({ "op": "think", "style": style }).to_string())).unwrap();
                thought["response"].clone()
            } else if prompt["type"] == msg::SELECT_IDLECMD {
                yo3_ocg::Response::IdleCmd { action: yo3_ocg::idle::TO_EP, index: None }.json()
            } else if prompt["type"] == msg::SELECT_BATTLECMD {
                yo3_ocg::Response::BattleCmd { action: yo3_ocg::battle::TO_EP, index: None }.json()
            } else {
                crate::bot::policy::passive(&prompt)
            };
            answer = serde_json::from_str(&session.handle(&json!({ "op": "respond", "response": response }).to_string())).unwrap();
        }
        let state: Json = serde_json::from_str(&session.handle(&json!({ "op": "state" }).to_string())).unwrap();
        (state["teams"].clone(), false)
    }

    /// The codes of a team's cards at `place` in a state.
    fn codes(teams: &Json, team: usize, place: &str) -> Vec<u64> {
        teams[team][place].as_array().into_iter().flatten().filter_map(|c| c["code"].as_u64()).collect()
    }

    const BLUE_EYES: u32 = 4007;
    const SUMMONED_SKULL: u32 = 4028;
    const CELTIC_GUARDIAN: u32 = 4047;
    const KURIBOH: u32 = 4064;
    const SPAWN_MONSTER: u64 = 4;
    const SPAWN_HAND: u64 = 2;
    const SPAWN_SZONE: u64 = 8;

    /// Issue #103: Paradox Special Summoned his Malefics one by one with no Field Spell out, each destroyed at once ("If
    /// there is no face-up Field Spell on the field, destroy this card"). The bot keeps a Malefic in hand then, and summons
    /// it with a Field Spell face-up.
    #[test]
    fn the_bot_summons_a_malefic_only_with_a_field_spell_out() {
        let Some(vendor) = fetched_vendor() else { return };
        const MALEFIC_BLUE_EYES: u32 = 8864;
        const MYSTIC_PLASMA_ZONE: u32 = 4937;
        const MALEFIC_CODE: u64 = 9433350;
        let mut bot_deck = vec![KURIBOH; 40];
        bot_deck[0] = MALEFIC_BLUE_EYES;
        bot_deck[4] = CELTIC_GUARDIAN;
        bot_deck[5] = CELTIC_GUARDIAN;
        const WARWOLF: u32 = 6960;
        const VORSE_RAIDER: u32 = 5004;
        bot_deck[6] = WARWOLF;
        bot_deck[7] = VORSE_RAIDER;
        bot_deck[8] = SUMMONED_SKULL;
        bot_deck[1] = BLUE_EYES;
        bot_deck[2] = BLUE_EYES;
        // No Field Spell to draw in the first part: with one the bot rightly plays it first.
        let mut with_field = bot_deck.clone();
        with_field[3] = MYSTIC_PLASMA_ZONE;
        let in_hand = json!({ "player": 1, "location": SPAWN_HAND, "position": 10, "cid": MALEFIC_BLUE_EYES });
        // Kaiba's style (npc_characters.json), facing Summoned Skull, as live.
        let kaiba = json!({ "aggression": 0.9, "caution": 0.0 });
        let skull = json!({ "player": 0, "location": SPAWN_MONSTER, "position": 1, "cid": SUMMONED_SKULL });
        // and as live, the bot's own monsters facing an empty field.
        let vorse = json!({ "player": 1, "location": SPAWN_MONSTER, "position": 1, "cid": CELTIC_GUARDIAN });
        let at = |cid: u32, position: u64| json!({ "player": 1, "location": SPAWN_MONSTER, "position": position, "cid": cid });
        // The live board (2026-11-30): Gene-Warped Warwolf and Summoned Skull in Defense Position, Vorse Raider and
        // Blue-Eyes in Attack Position, the opponent's field empty.
        let live = vec![in_hand.clone(), at(WARWOLF, 4), at(VORSE_RAIDER, 1), at(BLUE_EYES, 1), at(SUMMONED_SKULL, 4)];
        let boards = [vec![in_hand.clone(), skull], vec![in_hand.clone(), vorse.clone(), vorse], live];
        for (style, board) in [json!(null), kaiba].iter().flat_map(|s| boards.iter().map(move |b| (s.clone(), b))) {
            let (teams, _) = bot_scenario(&vendor, 8000, [&[KURIBOH; 40], &bot_deck], board, style.clone());
            assert!(!codes(&teams, 1, "grave").contains(&MALEFIC_CODE) && !codes(&teams, 1, "mzone").contains(&MALEFIC_CODE),
                "kept, not summoned to its destruction ({style}): {}", teams[1]);
        }
        let field = json!({ "player": 1, "location": SPAWN_SZONE, "position": 1, "cid": MYSTIC_PLASMA_ZONE });
        let (teams, _) = bot_scenario(&vendor, 8000, [&[KURIBOH; 40], &with_field], &[in_hand, field], json!(null));
        assert!(codes(&teams, 1, "mzone").contains(&MALEFIC_CODE), "with a Field Spell out it summons it: {}", teams[1]);
    }

    #[test]
    fn the_bot_attacks_for_the_win() {
        let Some(vendor) = fetched_vendor() else { return };
        // 1000 LP each, the bot's Celtic Guardian (1400) faces an empty field: one attack wins.
        let field = [json!({ "player": 1, "location": SPAWN_MONSTER, "position": 1, "cid": CELTIC_GUARDIAN })];
        for style in [json!(null), json!({ "aggression": -1.0, "caution": 1.0 })] {
            let (_, won) = bot_scenario(&vendor, 1000, [&[KURIBOH; 40], &[CELTIC_GUARDIAN; 40]], &field, style.clone());
            assert!(won, "the bot ({style}) attacks for the win");
        }
    }

    #[test]
    fn the_bot_attacks_directly_past_a_stronger_monster_for_the_win() {
        let Some(vendor) = fetched_vendor() else { return };
        // 500 LP each; Jinzo #7 (500, attacks directly) and Celtic Guardian face Summoned Skull: only the direct attack wins.
        // In AI benchmark duels the bot sent its strongest into a monster with the win on the field.
        const JINZO_7: u32 = 4428;
        let field = [
            json!({ "player": 1, "location": SPAWN_MONSTER, "position": 1, "cid": JINZO_7 }),
            json!({ "player": 1, "location": SPAWN_MONSTER, "position": 1, "cid": CELTIC_GUARDIAN }),
            json!({ "player": 0, "location": SPAWN_MONSTER, "position": 1, "cid": SUMMONED_SKULL }),
        ];
        let (mut wall, mut deck) = (vec![KURIBOH; 40], vec![CELTIC_GUARDIAN; 40]);
        (wall[0], deck[0]) = (SUMMONED_SKULL, JINZO_7);
        let (teams, won) = bot_scenario(&vendor, 500, [&wall, &deck], &field, json!(null));
        assert!(won, "the bot attacks directly for the win: {teams}");
    }

    /// The phases in which the bot (team 1) activated a card during team 0's first turn, its Set cards `set` (Konami ids)
    /// ready and team 0 only ending its turn.
    fn activated_in(vendor: &std::path::Path, set: &[u32], style: &Json) -> Vec<u64> {
        let mut session = Session::new(Cards::open(vendor).expect("the card data"));
        let mut deck = vec![KURIBOH; 40];
        deck[..set.len()].copy_from_slice(set);
        let field: Vec<Json> = set.iter().map(|cid| json!({ "player": 1, "location": SPAWN_SZONE, "position": 10, "cid": cid })).collect();
        let decks = json!([{ "main": vec![CELTIC_GUARDIAN; 40], "extra": [] }, { "main": deck, "extra": [] }]);
        let new = json!({ "op": "new", "seed": 11, "lp": 8000, "decks": decks, "names": {}, "field": field });
        let mut answer: Json = serde_json::from_str(&session.handle(&new.to_string())).unwrap();
        let (mut phase, mut activated) = (0, vec![]);
        for _ in 0..200 {
            assert_eq!(answer["errors"], json!([]), "{answer}");
            let messages = answer["messages"].as_array().cloned().unwrap_or_default();
            for m in &messages {
                if m["type"] == msg::NEW_TURN && m["player"] == 1 {
                    return activated;
                }
                if m["type"] == msg::NEW_PHASE {
                    phase = m["phase"].as_u64().unwrap();
                }
                if m["type"] == msg::CHAINING {
                    activated.push(phase);
                }
            }
            let prompt = messages.last().cloned().unwrap_or_default();
            let response = if prompt["player"] == 1 {
                let thought: Json = serde_json::from_str(&session.handle(&json!({ "op": "think", "style": style }).to_string())).unwrap();
                thought["response"].clone()
            } else if prompt["type"] == msg::SELECT_IDLECMD {
                yo3_ocg::Response::IdleCmd { action: yo3_ocg::idle::TO_EP, index: None }.json()
            } else {
                crate::bot::policy::passive(&prompt)
            };
            answer = serde_json::from_str(&session.handle(&json!({ "op": "respond", "response": response }).to_string())).unwrap();
        }
        panic!("team 0's turn never ended");
    }

    #[test]
    fn the_bot_holds_a_set_card_until_an_attack_or_the_end_of_the_turn() {
        let Some(vendor) = fetched_vendor() else { return };
        const METAL_REFLECT_SLIME: u32 = 5686;
        const SCAPEGOAT: u32 = 4818;
        const END_PHASE: u64 = 0x200;
        // Nothing attacks and nothing is in the way: "don't activate now" counted as never using the card, so it went off
        // in the first window (the opponent's Draw Phase), before the opponent had shown anything.
        for card in [METAL_REFLECT_SLIME, SCAPEGOAT] {
            assert_eq!(activated_in(&vendor, &[card], &json!({ "patient": false }))[0], 1, "the bot without patience: at once ({card})");
            let phases = activated_in(&vendor, &[card], &json!(null));
            assert!(phases.iter().all(|&p| p == END_PHASE), "held to the End Phase ({card}): {phases:?}");
        }
    }

    /// The first card (passcode) the bot (team 1) Sets in its Spell & Trap Zones on its first turn, team 0 only ending its own.
    fn first_set(vendor: &std::path::Path, decks: [&[u32]; 2], field: &[Json], style: Json) -> Option<u64> {
        let mut session = Session::new(Cards::open(vendor).expect("the card data"));
        let decks: Vec<Json> = decks.iter().map(|d| json!({ "main": d, "extra": [] })).collect();
        let new = json!({ "op": "new", "seed": 11, "lp": 8000, "decks": decks, "names": {}, "field": field });
        let mut answer: Json = serde_json::from_str(&session.handle(&new.to_string())).unwrap();
        for _ in 0..200 {
            assert_eq!(answer["errors"], json!([]), "{answer}");
            let prompt = answer["messages"].as_array().and_then(|m| m.last().cloned()).unwrap_or_default();
            let response = if prompt["player"] == 1 {
                let thought: Json = serde_json::from_str(&session.handle(&json!({ "op": "think", "style": style }).to_string())).unwrap();
                let r = thought["response"].clone();
                if prompt["type"] == msg::SELECT_IDLECMD {
                    if r["action"] == yo3_ocg::idle::SPELL_SET {
                        return prompt["spell_sets"][r["index"].as_u64()? as usize]["code"].as_u64();
                    }
                    if r["action"] == yo3_ocg::idle::TO_EP || r["action"] == yo3_ocg::idle::TO_BP {
                        return None;
                    }
                }
                r
            } else if prompt["type"] == msg::SELECT_IDLECMD {
                yo3_ocg::Response::IdleCmd { action: yo3_ocg::idle::TO_EP, index: None }.json()
            } else {
                crate::bot::policy::passive(&prompt)
            };
            answer = serde_json::from_str(&session.handle(&json!({ "op": "respond", "response": response }).to_string())).unwrap();
        }
        None
    }

    #[test]
    fn the_bot_sets_the_trap_that_stops_the_attack() {
        let Some(vendor) = fetched_vendor() else { return };
        // Facing Summoned Skull with nothing on its field, Sakuretsu Armor and Dust Tornado in hand
        // (and Blue-Eyes it can't Summon): Sakuretsu Armor stops the attack. Every Set Trap counted the same, so the first offered was Set.
        const SAKURETSU_ARMOR: u32 = 5799;
        const DUST_TORNADO: u32 = 4988;
        let (mut wall, mut deck) = (vec![KURIBOH; 40], vec![BLUE_EYES; 40]);
        wall[0] = SUMMONED_SKULL;
        deck[..2].copy_from_slice(&[DUST_TORNADO, SAKURETSU_ARMOR]);
        let field = [
            json!({ "player": 0, "location": SPAWN_MONSTER, "position": 1, "cid": SUMMONED_SKULL }),
            json!({ "player": 1, "location": SPAWN_HAND, "position": 10, "cid": SAKURETSU_ARMOR }),
            json!({ "player": 1, "location": SPAWN_HAND, "position": 10, "cid": DUST_TORNADO }),
        ];
        let first = |style: Json| first_set(&vendor, [&wall, &deck], &field, style);
        let cards = Cards::open(&vendor).unwrap();
        assert_eq!(first(json!(null)), cards.passcode(SAKURETSU_ARMOR).map(u64::from), "Sakuretsu Armor Set first");
        assert_eq!(first(json!({ "springs": false })), cards.passcode(DUST_TORNADO).map(u64::from), "without springing them: the first offered");
    }

    #[test]
    fn the_bot_does_not_waste_its_quick_play_spells_on_its_own_cards() {
        let Some(vendor) = fetched_vendor() else { return };
        // Live, 2026-12-25: with nothing on the opponent's field, Kaiba used Shrink on his own Metal Reflect Slime and then
        // Mystical Space Typhoon on his own Shrink. The copies would have used Shrink on his Blue-Eyes later that turn.
        const SHRINK: u32 = 5355;
        const MYSTICAL_SPACE_TYPHOON: u32 = 4909;
        let mut deck = vec![BLUE_EYES; 40];
        (deck[0], deck[1]) = (SHRINK, MYSTICAL_SPACE_TYPHOON);
        let set = |cid: u32| json!({ "player": 1, "location": SPAWN_SZONE, "position": 10, "cid": cid });
        let field = [json!({ "player": 1, "location": SPAWN_MONSTER, "position": 1, "cid": BLUE_EYES }), set(SHRINK), set(MYSTICAL_SPACE_TYPHOON)];
        let kaiba = json!({ "aggression": 0.9, "caution": 0.0 });
        let (teams, _) = bot_scenario(&vendor, 8000, [&[KURIBOH; 40], &deck], &field, kaiba);
        assert_eq!(codes(&teams, 1, "grave"), Vec::<u64>::new(), "nothing wasted: {}", teams[1]);
        assert_eq!(teams[0]["lp"], 5000, "Blue-Eyes attacked at full strength: {}", teams[0]);
    }

    #[test]
    fn the_bot_keeps_heavy_storm_while_only_its_own_cards_are_set() {
        let Some(vendor) = fetched_vendor() else { return };
        // Live, 2026-12-25: Kaiba's Heavy Storm destroyed his own three Set cards, nothing of the opponent's on the field.
        // He could Set one more: every line fired the Storm sooner or later, and firing it first kept that one.
        const HEAVY_STORM: u32 = 4891;
        const SAKURETSU_ARMOR: u32 = 5799;
        let mut deck = vec![BLUE_EYES; 40];
        deck[..4].copy_from_slice(&[HEAVY_STORM, SAKURETSU_ARMOR, SAKURETSU_ARMOR, SAKURETSU_ARMOR]);
        let put = |location: u64, position: u64, cid: u32| json!({ "player": 1, "location": location, "position": position, "cid": cid });
        let field = [put(SPAWN_MONSTER, 1, BLUE_EYES), put(SPAWN_SZONE, 10, SAKURETSU_ARMOR), put(SPAWN_SZONE, 10, SAKURETSU_ARMOR),
            put(SPAWN_HAND, 10, HEAVY_STORM), put(SPAWN_HAND, 10, SAKURETSU_ARMOR)];
        let armor = Cards::open(&vendor).unwrap().passcode(SAKURETSU_ARMOR).map(u64::from).unwrap();
        for (style, lost) in [(json!({ "aggression": 0.9 }), 0), (json!({ "aggression": 0.9, "quiet": false }), 2)] {
            let (teams, _) = bot_scenario(&vendor, 8000, [&[KURIBOH; 40], &deck], &field, style.clone());
            let grave = codes(&teams, 1, "grave");
            assert_eq!(grave.iter().filter(|c| **c == armor).count(), lost, "{style}: {grave:?}");
        }
    }

    #[test]
    fn the_bot_keeps_scapegoat_for_when_it_needs_it() {
        let Some(vendor) = fetched_vendor() else { return };
        // Vorse Raider and Scapegoat in hand, both fields empty. Four Tokens counted as four cards: the bot activated
        // Scapegoat at once, and could not Summon that turn.
        const VORSE_RAIDER: u32 = 5004;
        const SCAPEGOAT: u32 = 4818;
        let mut deck = vec![KURIBOH; 40];
        (deck[0], deck[1]) = (VORSE_RAIDER, SCAPEGOAT);
        let hand = [VORSE_RAIDER, SCAPEGOAT].map(|cid| json!({ "player": 1, "location": SPAWN_HAND, "position": 10, "cid": cid }));
        let (teams, _) = bot_scenario(&vendor, 8000, [&[KURIBOH; 40], &deck], &hand, json!(null));
        let vorse = Cards::open(&vendor).unwrap().passcode(VORSE_RAIDER).unwrap() as u64;
        assert_eq!(codes(&teams, 1, "mzone"), [vorse], "Vorse Raider Summoned, no Tokens: {}", teams[1]);
    }

    #[test]
    fn the_bot_tributes_two_weak_monsters_for_blue_eyes_to_beat_summoned_skull() {
        let Some(vendor) = fetched_vendor() else { return };
        // Two Celtic Guardians (1400) can't pass Summoned Skull (2500); Blue-Eyes (3000) in hand can, for both of them.
        let mut bot_deck = vec![CELTIC_GUARDIAN; 40];
        bot_deck[0] = BLUE_EYES;
        let field = [
            json!({ "player": 1, "location": SPAWN_MONSTER, "position": 1, "cid": CELTIC_GUARDIAN }),
            json!({ "player": 1, "location": SPAWN_MONSTER, "position": 1, "cid": CELTIC_GUARDIAN }),
            json!({ "player": 1, "location": SPAWN_HAND, "position": 10, "cid": BLUE_EYES }),
            json!({ "player": 0, "location": SPAWN_MONSTER, "position": 1, "cid": SUMMONED_SKULL }),
        ];
        let mut wall = vec![KURIBOH; 40];
        wall[0] = SUMMONED_SKULL;
        let (teams, _) = bot_scenario(&vendor, 8000, [&wall, &bot_deck], &field, json!({ "aggression": 0.9 }));
        let cards = Cards::open(&vendor).unwrap();
        let passcode = |cid: u32| cards.passcode(cid).unwrap_or(0) as u64;
        assert!(codes(&teams, 1, "mzone").contains(&passcode(BLUE_EYES)), "Blue-Eyes on the bot's field: {teams}");
        assert!(codes(&teams, 0, "grave").contains(&passcode(SUMMONED_SKULL)), "Summoned Skull destroyed: {teams}");
    }

    #[test]
    fn a_tag_duel_swaps_the_turn_players_deck_and_hand_issue_97() {
        let Some(vendor) = fetched_vendor() else { return };
        // Each team: duelist 0 and a partner (duelist 1) with a Deck of their own, all four played by the bot.
        let mut session = Session::new(Cards::open(&vendor).expect("the card data"));
        let deck = |cid: u32| json!(vec![cid; 40]);
        let decks = json!([
            { "main": deck(CELTIC_GUARDIAN), "extra": [], "partner": { "main": deck(KURIBOH), "extra": [] } },
            { "main": deck(SUMMONED_SKULL), "extra": [], "partner": { "main": deck(BLUE_EYES), "extra": [] } },
        ]);
        let new = json!({ "op": "new", "seed": 5, "lp": 8000, "decks": decks, "names": {} });
        let mut answer: Json = serde_json::from_str(&session.handle(&new.to_string())).unwrap();
        let (mut turns, mut swaps, mut copies_agree) = (vec![], 0, true);
        for _ in 0..600 {
            assert_eq!(answer["errors"], json!([]), "{answer}");
            for m in answer["messages"].as_array().into_iter().flatten() {
                if m["type"] == msg::NEW_TURN {
                    turns.push(m["player"].as_u64().unwrap());
                }
                if m["type"] == msg::TAG_SWAP {
                    swaps += 1;
                    let hand: Vec<u64> = m["hand"].as_array().unwrap().iter().map(|c| c["code"].as_u64().unwrap()).collect();
                    eprintln!("turn {} swap: player {} deck {} hand {:?}", turns.len(), m["player"], m["deck_size"], hand);
                }
            }
            if answer["status"] != "await" || turns.len() > 9 {
                break;
            }
            let thought: Json = serde_json::from_str(&session.handle(&json!({ "op": "think" }).to_string())).unwrap();
            answer = serde_json::from_str(&session.handle(&json!({ "op": "respond", "response": thought["response"] }).to_string())).unwrap();
            if turns.len() == 5 && copies_agree {
                let library = session.cards.borrow().library.clone();
                let crate::bot::Copy(mut copy) = crate::bot::build(&library, &session.setup, &session.history).expect("a copy");
                copies_agree = copy.query_field() == session.duel.as_mut().unwrap().query_field();
                assert!(copies_agree, "the bot's copy of a tag duel is the duel");
            }
        }
        eprintln!("turns {turns:?}, swaps {swaps}");
        assert!(turns.len() >= 6, "the duel went on: {turns:?}");
        assert_eq!(swaps, turns.len() - 1, "one swap each new turn after the first");
    }

    #[test]
    fn the_bots_copy_of_a_duel_that_starts_with_spawned_cards_is_the_duel() {
        let Some(vendor) = fetched_vendor() else { return };
        // A spawned card's zone question was answered without keeping the answer, so the copies the bot thinks in,
        // which replay every answer from the start, went out of step: every option came out the same.
        let mut session = Session::new(Cards::open(&vendor).expect("the card data"));
        let deck: Vec<u32> = vec![4007; 40]; // Blue-Eyes White Dragon
        let field = [json!({ "player": 0, "location": 4, "position": 1, "cid": 4007 }), json!({ "player": 1, "location": 4, "position": 8, "cid": 4007 })];
        let new = json!({ "op": "new", "seed": 7, "lp": 8000, "decks": [{ "main": deck, "extra": [] }, { "main": deck, "extra": [] }], "names": {}, "field": field });
        let answer: Json = serde_json::from_str(&session.handle(&new.to_string())).unwrap();
        assert_eq!(answer["errors"], json!([]), "{answer}");
        let library = session.cards.borrow().library.clone();
        let crate::bot::Copy(mut copy) = crate::bot::build(&library, &session.setup, &session.history).expect("a copy");
        let real = session.duel.as_mut().unwrap().query_field();
        assert_eq!(copy.query_field(), real, "the copy's field is the duel's");
    }

    #[test]
    fn the_bot_sets_a_flip_monster_instead_of_summoning_it_issue_80() {
        let Some(vendor) = fetched_vendor() else { return };
        // A player saw the computer summon its Jars in Attack Position: a Flip effect works only when the card is Set
        // and flipped. With Decks of Morphing Jar (4597, 700/600, Flip: both players discard their hands and draw 5),
        // each side's first monster is Set face down.
        let mut session = Session::new(Cards::open(&vendor).expect("the card data"));
        let deck: Vec<u32> = vec![4597; 40];
        let new = json!({ "op": "new", "seed": 3, "lp": 8000, "decks": [{ "main": deck, "extra": [] }, { "main": deck, "extra": [] }], "names": {} });
        let mut answer: Json = serde_json::from_str(&session.handle(&new.to_string())).unwrap();
        let mut first: [Option<u64>; 2] = [None; 2];
        for _ in 0..200 {
            assert_eq!(answer["errors"], json!([]), "{answer}");
            if answer["status"] != "await" || first.iter().all(Option::is_some) {
                break;
            }
            let thought: Json = serde_json::from_str(&session.handle(&json!({ "op": "think" }).to_string())).unwrap();
            answer = serde_json::from_str(&session.handle(&json!({ "op": "respond", "response": thought["response"] }).to_string())).unwrap();
            let state: Json = serde_json::from_str(&session.handle(&json!({ "op": "state" }).to_string())).unwrap();
            for (t, team) in state["teams"].as_array().unwrap().iter().enumerate() {
                let jar = team["mzone"].as_array().into_iter().flatten().find(|c| c["code"] == 33508719);
                if first[t].is_none() && let Some(jar) = jar {
                    first[t] = jar["position"].as_u64();
                }
            }
        }
        assert_eq!(first, [Some(8), Some(8)], "each side's first Morphing Jar, face-down Defense (8), not face-up Attack (1)");
    }

    #[test]
    fn think_explains_what_it_tried_only_when_asked() {
        let Some(vendor) = fetched_vendor() else { return };
        // Team 0's first prompts: the empty chain window (rules), then the Main Phase (look-ahead over Warwolf and Mirror Force).
        let deck: Vec<u32> = [6960u32, 4887].iter().copied().cycle().take(40).collect();
        let new = json!({ "op": "new", "seed": 5, "lp": 8000, "decks": [{ "main": deck, "extra": [] }, { "main": deck, "extra": [] }], "names": {} });
        let start = |session: &mut Session| -> Json {
            let mut answer: Json = serde_json::from_str(&session.handle(&new.to_string())).unwrap();
            while answer["messages"].as_array().and_then(|m| m.last()).is_some_and(|p| p["type"] != msg::SELECT_IDLECMD) {
                let thought: Json = serde_json::from_str(&session.handle(&json!({ "op": "think" }).to_string())).unwrap();
                answer = serde_json::from_str(&session.handle(&json!({ "op": "respond", "response": thought["response"] }).to_string())).unwrap();
            }
            answer
        };
        let (mut plain, mut explaining) = (Session::new(Cards::open(&vendor).expect("the card data")), Session::new(Cards::open(&vendor).expect("the card data")));
        start(&mut plain);
        start(&mut explaining);
        let think = |session: &mut Session, request: Json| -> Json { serde_json::from_str(&session.handle(&request.to_string())).unwrap() };
        let mut without = think(&mut plain, json!({ "op": "think" }));
        let with = think(&mut explaining, json!({ "op": "think", "explain": true }));
        // Without the flag the reply is what it always was: no `explain`; with it, only that is added.
        assert!(without.get("explain").is_none(), "{without}");
        let mut with_stripped = with.clone();
        let explain = with_stripped.as_object_mut().unwrap().remove("explain").expect("an explanation");
        for reply in [&mut without, &mut with_stripped] {
            reply.as_object_mut().unwrap().remove("ms");
        }
        assert_eq!(without, with_stripped);
        let options = explain["options"].as_array().unwrap();
        assert!(options.len() >= 3 && explain["now"].is_number(), "{explain}");
        assert!(options.iter().all(|o| o["response"]["type"] == yo3_ocg::resp::IDLECMD && o["value"].is_number()), "{explain}");
        // Doing nothing more is the last option, and the answer given is one of the options.
        assert!(options.iter().any(|o| o["response"] == with["response"]), "{explain} vs {}", with["response"]);
    }

    #[test]
    fn what_was_played_instead_of_the_bots_answer_is_what_the_bot_remembers() {
        let Some(vendor) = fetched_vendor() else { return };
        // Team 1's Battle Phase with two attackers (different ATK) against an empty field: whichever the bot's
        // `think` chose, `played` says the other one attacked, and the bot's attacker follows.
        let mut session = Session::new(Cards::open(&vendor).expect("the card data"));
        let deck: Vec<u32> = [BLUE_EYES, SUMMONED_SKULL].iter().copied().cycle().take(40).collect();
        let field = [json!({ "player": 1, "location": 4, "position": 1, "cid": BLUE_EYES }), json!({ "player": 1, "location": 4, "position": 1, "cid": SUMMONED_SKULL })];
        let new = json!({ "op": "new", "seed": 7, "lp": 8000, "decks": [{ "main": deck, "extra": [] }, { "main": deck, "extra": [] }], "names": {}, "field": field });
        let mut answer: Json = serde_json::from_str(&session.handle(&new.to_string())).unwrap();
        let mut found = None;
        for _ in 0..200 {
            let prompt = answer["messages"].as_array().and_then(|m| m.last()).cloned().unwrap_or_default();
            if prompt["type"] == msg::SELECT_BATTLECMD && prompt["player"] == 1 && prompt["attacks"].as_array().is_some_and(|a| a.len() == 2) {
                found = Some(prompt);
                break;
            }
            if answer["status"] != "await" {
                break;
            }
            let thought: Json = serde_json::from_str(&session.handle(&json!({ "op": "think" }).to_string())).unwrap();
            answer = serde_json::from_str(&session.handle(&json!({ "op": "respond", "response": thought["response"] }).to_string())).unwrap();
        }
        let prompt = found.expect("team 1's Battle Phase with both monsters able to attack");
        let mut atk_of = |i: usize| -> i32 {
            let state: Json = serde_json::from_str(&session.handle(&json!({ "op": "state" }).to_string())).unwrap();
            let seq = prompt["attacks"][i]["sequence"].as_u64().unwrap() as usize;
            state["teams"][1]["mzone"][seq]["attack"].as_i64().unwrap() as i32
        };
        let (a0, a1) = (atk_of(0), atk_of(1));
        assert_ne!(a0, a1);
        let attack = |i: usize| json!({ "type": yo3_ocg::resp::BATTLECMD, "action": yo3_ocg::battle::ATTACK, "index": i });
        for (i, atk) in [(1, a1), (0, a0)] {
            let reply: Json = serde_json::from_str(&session.handle(&json!({ "op": "played", "response": attack(i) }).to_string())).unwrap();
            assert_eq!(reply["status"], "played", "{reply}");
            assert_eq!(session.attacker, Some(atk));
            assert_eq!(session.thought.as_ref().map(|(p, r)| (p["type"].clone(), r.clone())), Some((prompt["type"].clone(), attack(i))));
        }
        // A move on the model's own that is no attack forgets the attacker.
        let end = json!({ "type": yo3_ocg::resp::BATTLECMD, "action": yo3_ocg::battle::TO_EP });
        session.handle(&json!({ "op": "played", "response": end }).to_string());
        assert_eq!(session.attacker, None);
        let none: Json = serde_json::from_str(&Session::new(Cards::open(&vendor).unwrap()).handle(&json!({ "op": "played", "response": end }).to_string())).unwrap();
        assert_eq!(none["status"], "error", "no prompt, nothing to say was played");
    }

    #[test]
    fn the_bots_look_ahead_copies_play_the_anime_versions_too() {
        let Some(vendor) = fetched_vendor() else { return };
        // Anime Card of Sanctity (5479), Mirror Force (4887) and Junk Warrior's Level 2 friends: both sides think and
        // answer for a while; the copies the bot makes of the duel are built from the same passcodes, so they load the
        // same scripts and never report a missing card.
        let mut session = Session::new(Cards::open_with(&vendor, true).expect("the card data"));
        let deck: Vec<u32> = [5479u32, 4887, 7701, 6960].iter().copied().cycle().take(40).collect();
        let new = json!({ "op": "new", "seed": 5, "lp": 8000, "decks": [{ "main": deck, "extra": [] }, { "main": deck, "extra": [] }], "names": {} });
        let mut answer: Json = serde_json::from_str(&session.handle(&new.to_string())).unwrap();
        for _ in 0..60 {
            assert_eq!(answer["errors"], json!([]), "{answer}");
            if answer["status"] != "await" {
                break;
            }
            let thought: Json = serde_json::from_str(&session.handle(&json!({ "op": "think" }).to_string())).unwrap();
            assert_eq!(thought["status"], "thought", "{thought}");
            answer = serde_json::from_str(&session.handle(&json!({ "op": "respond", "response": thought["response"] }).to_string())).unwrap();
        }
        let state: Json = serde_json::from_str(&session.handle(&json!({ "op": "state" }).to_string())).unwrap();
        let codes: Vec<u64> = state["teams"].as_array().unwrap().iter().flat_map(|t| ["hand", "mzone", "szone", "grave"].map(|k| t[k].clone()))
            .flat_map(|l| l.as_array().cloned().unwrap_or_default()).filter_map(|c| c["code"].as_u64()).collect();
        assert!(codes.contains(&511001126) || codes.contains(&513000001), "anime cards in play: {codes:?}");
        assert!(!codes.contains(&42664989) && !codes.contains(&44095762), "the game's versions are not: {codes:?}");
    }
}
