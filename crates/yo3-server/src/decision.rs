//! What an NPC decides and what it sees (#119, groundwork for #121): the engine's prompt for the NPC's seat as a
//! [`Decision`], a kind and a list of named options each with the exact engine answer that plays it, and a [`View`], the
//! position as that seat may see it, as compact JSON for a prompt. Only the decisions that matter are one (a Main Phase
//! action, a battle command, a chain, a yes or no, an effect's option, one target); every other prompt (zones,
//! positions, cost picks, sums, counters, many-card selections) stays the duel bot's alone: [`Decision::of`] gives None.
//!
//! Names are the client's card names (`World::card_names`), never a passcode. A card the seat can't see is a "face-down
//! monster", whatever its name: the opponent's face-down cards and hand are hidden unless the NPC sees them (Pegasus'
//! Millennium Eye, `style["sees"]`, which [`crate::npc::against`] has already turned off for a player wearing the
//! Eye). The engine's `think` with `"explain": true` says what the bot's look-ahead made of each option
//! ([`crate::engine::Explained`]): [`Decision::explained`] puts a value next to each.
use std::collections::{HashMap, VecDeque};
use std::io;
use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::engine::{Engine, Explained};
use crate::mind::{Brain, Dice};
use crate::ocg::message::{Ask, Event, Loc};
use crate::ocg::{Response, battle, hint, hintmsg, idle, loc, pos};

/// The kind of a decision the NPC may make with more than the bot's rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    /// MSG_SELECT_IDLECMD: summon, Set, activate, change a position, or move on.
    MainPhase,
    /// MSG_SELECT_BATTLECMD: attack, activate, or move on.
    Battle,
    /// MSG_SELECT_CHAIN: chain a card, or don't.
    Chain,
    /// MSG_SELECT_EFFECTYN and MSG_SELECT_YESNO.
    YesNo,
    /// MSG_SELECT_OPTION: one of an effect's options.
    EffectOption,
    /// MSG_SELECT_CARD for exactly one card among several: a target, an attack target.
    Target,
}

impl Kind {
    pub const ALL: [Kind; 6] = [Kind::MainPhase, Kind::Battle, Kind::Chain, Kind::YesNo, Kind::EffectOption, Kind::Target];

    /// The kind's name in a prompt.
    pub fn name(self) -> &'static str {
        match self {
            Kind::MainPhase => "main_phase",
            Kind::Battle => "battle",
            Kind::Chain => "chain",
            Kind::YesNo => "yes_no",
            Kind::EffectOption => "effect_option",
            Kind::Target => "target",
        }
    }
}

/// One thing the NPC may answer: its name, the engine answer that plays it, and the value the bot's look-ahead gave it
/// (None: not tried, or cut off).
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub name: String,
    pub response: Response,
    pub value: Option<f64>,
}

impl Choice {
    /// Whether this answer does nothing more: moving on to the next phase or ending the turn, not chaining, choosing
    /// nothing or cancelling (what a guided model may always pick, #121).
    pub fn is_pass(&self) -> bool {
        match &self.response {
            Response::IdleCmd { action, .. } => *action == idle::TO_BP || *action == idle::TO_EP,
            Response::BattleCmd { action, .. } => *action == battle::TO_M2 || *action == battle::TO_EP,
            Response::Chain(None) | Response::Card(None) => true,
            _ => false,
        }
    }
}

/// A decision at the NPC's seat: every legal answer of its kind, named.
#[derive(Clone, Debug, PartialEq)]
pub struct Decision {
    pub kind: Kind,
    pub question: String,
    pub options: Vec<Choice>,
    /// The option the bot answered (see [`Decision::explained`]).
    pub bot: Option<usize>,
    /// What the bot's look-ahead made of the position as it stands.
    pub now: Option<f64>,
}

/// A card as its seat sees it: `name` is None when it is hidden from the viewer.
#[derive(Clone, Debug, PartialEq)]
pub struct CardView {
    pub name: Option<String>,
    /// Its place in its list (a field zone's index: Monster Zones 0-4 and the Extra Monster Zones, Spell and Trap Zones
    /// 0-4, the Field Zone 5, the Pendulum Zones 6 and 7).
    pub zone: usize,
    /// The engine's position bits ([`pos`]); 0 for a card in the hand or the Graveyard.
    pub position: u64,
    pub atk: Option<i64>,
    pub def: Option<i64>,
    pub level: u64,
}

impl CardView {
    fn face_down(&self) -> bool {
        self.position & (pos::FACEDOWN_ATTACK | pos::FACEDOWN_DEFENSE) != 0
    }

    fn defense(&self) -> bool {
        self.position & (pos::FACEUP_DEFENSE | pos::FACEDOWN_DEFENSE) != 0
    }
}

/// One side of the table.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Side {
    pub lp: i64,
    pub hand: Vec<CardView>,
    pub monsters: Vec<CardView>,
    pub spells: Vec<CardView>,
    pub grave: Vec<CardView>,
    pub banished: Vec<CardView>,
    pub extra: Vec<CardView>,
    pub deck: u64,
}

/// A chain link: who activated which card.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub controller: u64,
    pub cid: u16,
}

/// What an NPC seat may see of the duel: both sides, the chain, and where the turn is. `sides` are by engine team.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub me: usize,
    pub sees: bool,
    pub turn: u32,
    pub turn_player: Option<usize>,
    pub phase: Option<u64>,
    pub chain: Vec<Link>,
    pub sides: [Side; 2],
    /// What the next selection is for (the last MSG_HINT's HINTMSG for this seat) and the monster that declared the
    /// attack whose target is being chosen.
    pub hint: Option<u64>,
    pub attacker: Option<Loc>,
    names: Arc<HashMap<u16, String>>,
}

/// Follows the engine's messages for what its state query doesn't say: the turn, the phase, the chain, what the next
/// selection is for, the attack being declared. Feed it every step's messages with [`Track::observe`] (the duel's
/// `Brain::observe` does).
#[derive(Clone, Debug, Default)]
pub struct Track {
    pub turn: u32,
    pub turn_player: Option<usize>,
    pub phase: Option<u64>,
    pub chain: Vec<Link>,
    hints: [Option<u64>; 2],
    attacker: Option<Loc>,
    /// What happened in the duel, the last [`LOG_CAP`] facts (#129): [`Track::told`] writes them out for one seat.
    pub log: VecDeque<Fact>,
}

/// How many facts the duel's log keeps (a guess, docs/guesses.md: a few turns of an ordinary duel).
pub const LOG_CAP: usize = 80;

/// One thing that happened in the duel, as the engine reported it (#129). Player numbers are engine teams; what a seat
/// may not see (the opponent's Set cards, its searches, a card banished face-down) is hidden when it is written out.
#[derive(Clone, Debug, PartialEq)]
pub enum Fact {
    Turn { turn: u32, player: usize },
    Summon { player: usize, cid: u16, how: &'static str },
    Set { player: usize, cid: u16, monster: bool },
    Activate { player: usize, cid: u16 },
    /// The attacker, and its target: (controller, card, face-down), none for a direct attack.
    Attack { player: usize, cid: u16, target: Option<(usize, u16, bool)> },
    /// A card moved between places other than the field (or off it): `player` is the side it ends on, `hidden` whether
    /// only that side may know which card it was.
    Moved { player: usize, cid: u16, from: u64, to: u64, hidden: bool },
    Life { player: usize, amount: u64, how: &'static str },
}

impl Track {
    fn note(&mut self, fact: Fact) {
        if self.log.len() == LOG_CAP {
            self.log.pop_front();
        }
        self.log.push_back(fact);
    }

    /// The log as sentences for seat `me` (an engine team): its own cards by name, the other side's as far as it may see
    /// them (all if it `sees`), `names` the client's card names.
    pub fn told(&self, me: usize, sees: bool, names: &HashMap<u16, String>) -> Vec<String> {
        let me = me & 1;
        let who = |p: usize| if p & 1 == me { "You" } else { "The opponent" };
        let whose = |p: usize| if p & 1 == me { "Your" } else { "The opponent's" };
        let name = |cid: u16| names.get(&cid).cloned().unwrap_or_else(|| "a card".into());
        let place = |l: u64| match l & !loc::OVERLAY {
            loc::GRAVE => "Graveyard",
            loc::REMOVED => "banished cards",
            loc::HAND => "hand",
            loc::DECK => "Deck",
            loc::EXTRA => "Extra Deck",
            _ => "field",
        };
        self.log.iter().map(|fact| match *fact {
            Fact::Turn { turn, player } => format!("Turn {turn}: {} turn", if player & 1 == me { "your" } else { "the opponent's" }),
            Fact::Summon { player, cid, how } => format!("{} {how} {}", who(player), name(cid)),
            Fact::Set { player, cid, monster } => match (player & 1 == me || sees, monster) {
                (true, _) => format!("{} Set {}", who(player), name(cid)),
                (false, true) => "The opponent Set a monster".into(),
                (false, false) => "The opponent Set a Spell or Trap card".into(),
            },
            Fact::Activate { player, cid } => format!("{} activated {}", who(player), name(cid)),
            Fact::Attack { player, cid, target } => match target {
                None => format!("{} {} attacked directly", whose(player), name(cid)),
                Some((side, target, face_down)) => {
                    let target = if face_down && side & 1 != me && !sees {
                        "a face-down monster".to_string()
                    } else {
                        format!("{} {}", if side & 1 == me { "your" } else { "the opponent's" }, name(target))
                    };
                    format!("{} {} attacked {target}", whose(player), name(cid))
                }
            },
            Fact::Moved { player, cid, from, to, hidden } => {
                let card = if hidden && player & 1 != me && !sees { "a card".to_string() } else { name(cid) };
                match (to & !loc::OVERLAY, from & !loc::OVERLAY) {
                    (loc::HAND, loc::DECK) => format!("{} added {card} from the Deck to the hand", who(player)),
                    (loc::GRAVE, from) => format!("{} {card} went from the {} to the Graveyard", whose(player), place(from)),
                    (loc::REMOVED, from) => format!("{} {card} was banished from the {}", whose(player), place(from)),
                    (to, from) => format!("{} {card} returned from the {} to the {}", whose(player), place(from), place(to)),
                }
            }
            Fact::Life { player, amount, how } => format!("{} {how} {amount}", who(player)),
        }).collect()
    }

    /// One step's messages, in order.
    pub fn observe(&mut self, messages: &[Json]) {
        self.hints = [None; 2];
        for m in messages {
            match Event::lenient(m) {
                Ok(Some(Event::NewTurn(t))) => {
                    self.turn += 1;
                    self.turn_player = Some(t.player as usize & 1);
                    self.chain.clear();
                    self.attacker = None;
                    self.note(Fact::Turn { turn: self.turn, player: t.player as usize & 1 });
                }
                Ok(Some(Event::NewPhase(p))) => {
                    self.phase = Some(p.phase);
                    self.attacker = None;
                }
                Ok(Some(Event::Chaining(c))) => {
                    self.chain.push(Link { controller: c.loc.controller, cid: c.loc.cid.unwrap_or(0) as u16 });
                    self.note(Fact::Activate { player: c.loc.controller as usize, cid: c.loc.cid.unwrap_or(0) as u16 });
                }
                Ok(Some(Event::Summoning(a))) => self.note(Fact::Summon { player: a.loc.controller as usize, cid: a.loc.cid.unwrap_or(0) as u16, how: "Normal Summoned" }),
                Ok(Some(Event::SpSummoning(a))) => self.note(Fact::Summon { player: a.loc.controller as usize, cid: a.loc.cid.unwrap_or(0) as u16, how: "Special Summoned" }),
                Ok(Some(Event::FlipSummoning(a))) => self.note(Fact::Summon { player: a.loc.controller as usize, cid: a.loc.cid.unwrap_or(0) as u16, how: "Flip Summoned" }),
                Ok(Some(Event::Set(a))) => self.note(Fact::Set { player: a.loc.controller as usize, cid: a.loc.cid.unwrap_or(0) as u16,
                    monster: a.loc.location & loc::MZONE != 0 }),
                Ok(Some(Event::Move(m))) => {
                    let (from, to) = (m.from.location & !loc::OVERLAY, m.to.location & !loc::OVERLAY);
                    let face_down = |p: Option<u64>| p.is_some_and(|p| p & (pos::FACEDOWN_ATTACK | pos::FACEDOWN_DEFENSE) != 0);
                    // Onto the field is a summon or a Set (their own facts); a card off the table's places is not one.
                    let logged = from != to && matches!(to, loc::GRAVE | loc::REMOVED | loc::HAND | loc::DECK | loc::EXTRA)
                        && matches!(from, loc::MZONE | loc::SZONE | loc::HAND | loc::GRAVE | loc::REMOVED | loc::DECK | loc::EXTRA);
                    if logged {
                        let hidden = matches!((from, to), (loc::DECK | loc::HAND | loc::EXTRA, loc::HAND | loc::DECK | loc::EXTRA))
                            || to == loc::REMOVED && face_down(m.to.position)
                            || matches!(to, loc::HAND | loc::DECK | loc::EXTRA) && face_down(m.from.position);
                        let cid = m.cid.or(m.to.cid).or(m.from.cid).unwrap_or(0) as u16;
                        self.note(Fact::Moved { player: m.to.controller as usize, cid, from, to, hidden });
                    }
                }
                Ok(Some(Event::Damage(l))) => self.note(Fact::Life { player: l.player as usize, amount: l.amount, how: "took damage:" }),
                Ok(Some(Event::Recover(l))) => self.note(Fact::Life { player: l.player as usize, amount: l.amount, how: "gained LP:" }),
                Ok(Some(Event::PayLpCost(l))) => self.note(Fact::Life { player: l.player as usize, amount: l.amount, how: "paid LP:" }),
                Ok(Some(Event::ChainSolved(c))) => self.chain.truncate((c.chain_size as usize).saturating_sub(1)),
                Ok(Some(Event::ChainEnd)) => self.chain.clear(),
                Ok(Some(Event::Hint(h))) if h.hint_type == hint::SELECTMSG => self.hints[h.player as usize & 1] = Some(h.hint),
                Ok(Some(Event::Attack(a))) => {
                    self.attacker = None;
                    let target = a.target.as_ref().map(|t| (t.controller as usize, t.cid.unwrap_or(0) as u16,
                        t.position.is_some_and(|p| p & (pos::FACEDOWN_ATTACK | pos::FACEDOWN_DEFENSE) != 0)));
                    self.note(Fact::Attack { player: a.card.controller as usize, cid: a.card.cid.unwrap_or(0) as u16, target });
                }
                Ok(Some(Event::AttackDisabled)) => self.attacker = None,
                _ => {}
            }
        }
    }

    /// The answer given to `prompt`: an attack declared remembers its attacker, for the target's decision that follows.
    pub fn answered(&mut self, prompt: &Json, response: &Response) {
        if let (Ok(Some(Ask::BattleCmd(p))), Response::BattleCmd { action, index: Some(i) }) = (Ask::lenient(prompt), response)
            && *action == battle::ATTACK
        {
            self.attacker = p.attacks.get(*i).map(|a| a.loc.clone());
        }
    }
}

/// The phase's name for a prompt.
pub fn phase_name(phase: u64) -> &'static str {
    match phase {
        0x01 => "Draw Phase",
        0x02 => "Standby Phase",
        0x04 => "Main Phase 1",
        0x08..=0x80 => "Battle Phase",
        0x100 => "Main Phase 2",
        0x200 => "End Phase",
        _ => "unknown phase",
    }
}

fn position_name(position: u64) -> &'static str {
    match position {
        pos::FACEUP_ATTACK => "face-up attack",
        pos::FACEDOWN_ATTACK => "face-down attack",
        pos::FACEUP_DEFENSE => "face-up defense",
        pos::FACEDOWN_DEFENSE => "face-down defense",
        _ => "",
    }
}

impl View {
    /// The duel as seat `me` (an engine team) may see it: `state` is the engine's state query (`Engine::state`, per
    /// team), `sees` whether the NPC sees the opponent's hand and face-down cards, `track` what the messages said.
    pub fn of(state: &Json, me: usize, sees: bool, track: &Track, names: &Arc<HashMap<u16, String>>) -> View {
        let me = me & 1;
        let name = |c: &Json| -> String {
            let cid = c["cid"].as_u64().unwrap_or(0) as u16;
            names.get(&cid).cloned().or_else(|| c["name"].as_str().map(str::to_string)).unwrap_or_else(|| format!("card {cid}"))
        };
        let side = |team: usize| -> Side {
            let mine = team == me;
            let t = &state[team];
            let cards = |key: &str, public: bool| -> Vec<CardView> {
                t[key].as_array().into_iter().flatten().enumerate().filter(|(_, c)| !c.is_null()).map(|(zone, c)| {
                    let position = c["position"].as_u64().unwrap_or(0);
                    let face_down = position & (pos::FACEDOWN_ATTACK | pos::FACEDOWN_DEFENSE) != 0;
                    // What the viewer knows: their own cards, what is face up in public places, all if it sees.
                    let known = mine || sees || public && !face_down;
                    CardView {
                        name: known.then(|| name(c)),
                        zone,
                        position,
                        atk: (known || position & pos::FACEUP != 0).then(|| c["attack"].as_i64()).flatten(),
                        def: (known || position & pos::FACEUP != 0).then(|| c["defense"].as_i64()).flatten(),
                        level: c["level"].as_u64().unwrap_or(0),
                    }
                }).collect()
            };
            Side {
                lp: t["lp"].as_i64().unwrap_or(0),
                hand: cards("hand", false),
                monsters: cards("mzone", true),
                spells: cards("szone", true),
                grave: cards("grave", true),
                banished: cards("removed", true),
                extra: cards("extra", false),
                deck: t["deck"].as_u64().unwrap_or(0),
            }
        };
        View {
            me,
            sees,
            turn: track.turn,
            turn_player: track.turn_player,
            phase: track.phase,
            chain: track.chain.clone(),
            sides: [side(0), side(1)],
            hint: track.hints[me],
            attacker: track.attacker.clone(),
            names: names.clone(),
        }
    }

    /// The card at a place of the prompt, as the viewer knows it; None for a place the view doesn't list (a Deck).
    pub fn card_at(&self, l: &Loc) -> Option<&CardView> {
        let side = &self.sides[l.controller as usize & 1];
        let (list, by_zone) = match l.location & !loc::OVERLAY {
            loc::HAND => (&side.hand, false),
            loc::MZONE => (&side.monsters, true),
            loc::SZONE => (&side.spells, true),
            loc::GRAVE => (&side.grave, false),
            loc::REMOVED => (&side.banished, false),
            loc::EXTRA => (&side.extra, false),
            _ => return None,
        };
        if by_zone { list.iter().find(|c| c.zone as u64 == l.sequence) } else { list.get(l.sequence as usize) }
    }

    /// A card's name for the viewer: the card at the place if it knows it, a description of what it is if it is hidden.
    fn label(&self, l: &Loc) -> String {
        if let Some(card) = self.card_at(l) {
            return match &card.name {
                Some(name) => name.clone(),
                None => match l.location & !loc::OVERLAY {
                    loc::MZONE => "a face-down monster".into(),
                    loc::SZONE => "a face-down card".into(),
                    loc::HAND => "a card from the hand".into(),
                    _ => "a card".into(),
                },
            };
        }
        // The Deck's cards, and cards off the table's lists: the owner's name, the other side's hidden.
        let named = l.cid.and_then(|cid| self.names.get(&(cid as u16)));
        match named {
            Some(name) if l.controller as usize & 1 == self.me || self.sees => name.clone(),
            _ => "a card".into(),
        }
    }

    /// `label` and the card's strength: "Dark Magician (2500 ATK)", "Mirror Force", "a face-down monster".
    fn stats(&self, l: &Loc) -> String {
        let label = self.label(l);
        let Some(card) = self.card_at(l).filter(|_| l.location & !loc::OVERLAY == loc::MZONE) else { return label };
        let strength = if card.defense() { card.def.map(|d| format!("{d} DEF")) } else { card.atk.map(|a| format!("{a} ATK")) };
        match (strength, card.face_down() && card.name.is_some()) {
            (Some(s), true) => format!("{label} (face-down, {s})"),
            (Some(s), false) => format!("{label} ({s})"),
            (None, _) => label,
        }
    }

    /// Where a card is, for a target's name: "your field", "the opponent's Graveyard".
    fn place(&self, l: &Loc) -> String {
        let whose = if l.controller as usize & 1 == self.me { "your" } else { "the opponent's" };
        let what = match l.location & !loc::OVERLAY {
            loc::HAND => "hand",
            loc::DECK => "Deck",
            loc::MZONE | loc::SZONE => "field",
            loc::GRAVE => "Graveyard",
            loc::REMOVED => "banished cards",
            loc::EXTRA => "Extra Deck",
            _ => "side",
        };
        format!("{whose} {what}")
    }

    /// The table at a glance, for a chat line rather than a move (#124): both LPs and who leads, the turn, whose it is and
    /// the phase, each side's monsters (face up: name, ATK, DEF, position; face-down ones counted), Spells and Traps,
    /// hand and Graveyard sizes, and the chain. It shows what the viewer's seat may see and no more: the other side's hand
    /// is a count (its cards by name only when the seat `sees`), its face-down cards are "face-down".
    pub fn glance(&self) -> Json {
        let (me, them) = (&self.sides[self.me], &self.sides[1 - self.me]);
        let monster = |c: &CardView| match &c.name {
            Some(name) => {
                let mut v = json!({ "card": name, "position": position_name(c.position) });
                if let Some(a) = c.atk { v["atk"] = json!(a); }
                if let Some(d) = c.def { v["def"] = json!(d); }
                if c.face_down() { v["face_down"] = json!(true); }
                v
            }
            None => json!("a face-down monster"),
        };
        let spell = |c: &CardView| match &c.name {
            Some(name) if c.face_down() => json!(format!("{name} (face-down)")),
            Some(name) => json!(name),
            None => json!("a face-down card"),
        };
        let side = |s: &Side, own: bool| {
            let mut v = json!({
                "lp": s.lp,
                "monsters": s.monsters.iter().map(monster).collect::<Vec<_>>(),
                "spells_traps": s.spells.iter().map(spell).collect::<Vec<_>>(),
                "cards_in_hand": s.hand.len(),
                "graveyard": s.grave.len(),
                "banished": s.banished.len(),
                "deck": s.deck,
            });
            if own || self.sees {
                v["hand"] = json!(s.hand.iter().filter_map(|c| c.name.clone()).collect::<Vec<_>>());
            }
            v
        };
        let who = |p: usize| if p == self.me { "you" } else { "opponent" };
        let gap = me.lp - them.lp;
        json!({
            "turn": self.turn,
            "turn_player": self.turn_player.map(who),
            "phase": self.phase.map(phase_name),
            "lp_standing": match gap { 0 => "even".to_string(), g if g > 0 => format!("you lead by {g}"), g => format!("you trail by {}", -g) },
            "you": side(me, true),
            "opponent": side(them, false),
            "chain": self.chain.iter().map(|l| json!({ "by": who(l.controller as usize & 1),
                "card": self.names.get(&l.cid).cloned().unwrap_or_else(|| "a card".into()) })).collect::<Vec<_>>(),
        })
    }

    /// The position as compact JSON for a prompt: the viewer's own side in full, the other side as far as it is seen.
    pub fn json(&self) -> Json {
        let (me, them) = (&self.sides[self.me], &self.sides[1 - self.me]);
        let names = |cards: &[CardView]| -> Vec<Json> { cards.iter().map(|c| json!(c.name.as_deref().unwrap_or("a face-down card"))).collect() };
        let card = |c: &CardView, monster: bool| -> Json {
            let mut v = json!({ "zone": c.zone + 1 });
            if let Some(name) = &c.name {
                v["card"] = json!(name);
            }
            if c.face_down() {
                v["face_down"] = json!(true);
            }
            if monster {
                if c.name.is_some() || !c.face_down() {
                    v["level"] = json!(c.level);
                }
                v["position"] = json!(position_name(c.position));
                if let Some(a) = c.atk {
                    v["atk"] = json!(a);
                }
                if let Some(d) = c.def {
                    v["def"] = json!(d);
                }
            }
            v
        };
        let side = |s: &Side| json!({
            "monsters": s.monsters.iter().map(|c| card(c, true)).collect::<Vec<_>>(),
            "spells_traps": s.spells.iter().map(|c| card(c, false)).collect::<Vec<_>>(),
            "graveyard": names(&s.grave),
            "banished": names(&s.banished),
            "deck": s.deck,
            "extra_deck": s.extra.len(),
        });
        let who = |p: usize| if p == self.me { "you" } else { "opponent" };
        let mut out = json!({
            "turn": self.turn,
            "turn_player": self.turn_player.map(who),
            "phase": self.phase.map(phase_name),
            "lp": { "you": me.lp, "opponent": them.lp },
            "your_hand": names(&me.hand),
            "opponent_hand": them.hand.len(),
            "you": side(me),
            "opponent": side(them),
            "chain": self.chain.iter().map(|l| json!({ "by": who(l.controller as usize & 1),
                "card": self.names.get(&l.cid).cloned().unwrap_or_else(|| format!("card {}", l.cid)) })).collect::<Vec<_>>(),
        });
        out["your_extra_deck"] = json!(names(&me.extra));
        if self.sees {
            out["opponent_hand_cards"] = json!(names(&them.hand));
        }
        out
    }
}

fn choice(name: impl Into<String>, response: Response) -> Choice {
    Choice { name: name.into(), response, value: None }
}

/// "name: text" for an effect that has its own description.
fn with_text(name: String, text: &Option<String>) -> String {
    match text.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        Some(t) => {
            let short: String = t.chars().take(90).collect();
            format!("{name}: {short}{}", if t.chars().count() > 90 { "…" } else { "" })
        }
        None => name,
    }
}

impl Decision {
    /// The decision `prompt` is for the NPC's seat, or None for a prompt that is the bot's alone, and for a prompt with
    /// nothing to decide (one legal answer).
    pub fn of(prompt: &Json, view: &View) -> Option<Decision> {
        let ask = Ask::lenient(prompt).ok().flatten()?;
        let (kind, question, options) = match &ask {
            Ask::IdleCmd(p) => {
                let mut o = vec![];
                for (i, l) in p.summons.iter().enumerate() {
                    let tribute = view.card_at(l).is_some_and(|c| c.level >= 5);
                    o.push(choice(format!("{} {}", if tribute { "Tribute Summon" } else { "Normal Summon" }, view.label(l)),
                        Response::IdleCmd { action: idle::SUMMON, index: Some(i) }));
                }
                for (i, l) in p.special_summons.iter().enumerate() {
                    let from = match l.location & !loc::OVERLAY {
                        loc::EXTRA => " from the Extra Deck",
                        loc::GRAVE => " from the Graveyard",
                        loc::REMOVED => " from among the banished cards",
                        loc::DECK => " from the Deck",
                        _ => "",
                    };
                    o.push(choice(format!("Special Summon {}{from}", view.label(l)), Response::IdleCmd { action: idle::SPSUMMON, index: Some(i) }));
                }
                for (i, l) in p.pos_changes.iter().enumerate() {
                    let card = view.card_at(l);
                    let name = view.label(l);
                    let text = match card {
                        Some(c) if c.position == pos::FACEDOWN_DEFENSE => format!("Flip Summon {name}"),
                        Some(c) if c.defense() => format!("Change {name} to Attack Position"),
                        _ => format!("Change {name} to Defense Position"),
                    };
                    o.push(choice(text, Response::IdleCmd { action: idle::REPOS, index: Some(i) }));
                }
                for (i, l) in p.monster_sets.iter().enumerate() {
                    o.push(choice(format!("Set {} face-down", view.label(l)), Response::IdleCmd { action: idle::MONSTER_SET, index: Some(i) }));
                }
                for (i, l) in p.spell_sets.iter().enumerate() {
                    o.push(choice(format!("Set {}", view.label(l)), Response::IdleCmd { action: idle::SPELL_SET, index: Some(i) }));
                }
                for (i, e) in p.activates.iter().enumerate() {
                    o.push(choice(with_text(format!("Activate {}", view.label(&e.loc)), &e.description_text),
                        Response::IdleCmd { action: idle::ACTIVATE, index: Some(i) }));
                }
                if p.to_bp {
                    o.push(choice("Go to the Battle Phase", Response::IdleCmd { action: idle::TO_BP, index: None }));
                }
                if p.to_ep {
                    o.push(choice("End the turn", Response::IdleCmd { action: idle::TO_EP, index: None }));
                }
                (Kind::MainPhase, "Main Phase: choose your next action".to_string(), o)
            }
            Ask::BattleCmd(p) => {
                let mut o = vec![];
                for (i, a) in p.attacks.iter().enumerate() {
                    let with = view.stats(&a.loc);
                    let text = if a.can_direct { format!("Attack directly with {with}") } else { format!("Attack with {with}") };
                    o.push(choice(text, Response::BattleCmd { action: battle::ATTACK, index: Some(i) }));
                }
                for (i, e) in p.chains.iter().enumerate() {
                    o.push(choice(with_text(format!("Activate {}", view.label(&e.loc)), &e.description_text),
                        Response::BattleCmd { action: battle::CHAIN, index: Some(i) }));
                }
                if p.to_m2 {
                    o.push(choice("Go to Main Phase 2", Response::BattleCmd { action: battle::TO_M2, index: None }));
                }
                if p.to_ep {
                    o.push(choice("End the turn", Response::BattleCmd { action: battle::TO_EP, index: None }));
                }
                (Kind::Battle, "Battle Phase: attack, activate a card, or move on".to_string(), o)
            }
            Ask::Chain(p) => {
                let mut o = vec![];
                if !p.forced {
                    o.push(choice("Don't chain", Response::Chain(None)));
                }
                for (i, e) in p.selects.iter().enumerate() {
                    o.push(choice(with_text(format!("Activate {}", view.label(&e.loc)), &e.description_text), Response::Chain(Some(i))));
                }
                let question = match view.chain.last() {
                    Some(link) => format!("Chain: respond to {}'s activation?",
                        view.names.get(&link.cid).map_or("the last card", String::as_str)),
                    None => "Chain: activate a card now?".to_string(),
                };
                (Kind::Chain, question, o)
            }
            Ask::EffectYn(p) => {
                let text = with_text(format!("Activate the effect of {}?", view.label(&p.effect.loc)), &p.effect.description_text);
                (Kind::YesNo, text, yes_no(true))
            }
            Ask::YesNo(p) => {
                let text = p.description_text.clone().filter(|t| !t.trim().is_empty()).unwrap_or_else(|| "Yes or no?".into());
                (Kind::YesNo, text, yes_no(false))
            }
            Ask::Option(p) => {
                let o = (0..p.options.len()).map(|i| {
                    let text = p.option_texts.get(i).cloned().flatten().filter(|t| !t.trim().is_empty());
                    let card = p.option_cids.get(i).filter(|c| **c != 0).and_then(|c| view.names.get(&(*c as u16)));
                    let name = match (text, card) {
                        (Some(t), _) => t,
                        (None, Some(card)) => format!("Option {} of {card}", i + 1),
                        (None, None) => format!("Option {}", i + 1),
                    };
                    choice(name, Response::Option(i))
                }).collect();
                let card = p.option_cids.iter().find(|c| **c != 0).and_then(|c| view.names.get(&(*c as u16)));
                (Kind::EffectOption, card.map_or("Choose an effect".to_string(), |c| format!("Choose an effect of {c}")), o)
            }
            Ask::Card(p) if p.min == 1 && p.max == 1 => {
                let attack = view.hint == Some(hintmsg::ATTACKTARGET);
                let mut o: Vec<Choice> = p.selects.iter().enumerate().map(|(i, l)| {
                    let text = if attack {
                        match &view.attacker {
                            Some(a) => format!("Attack {} with {}", view.stats(l), view.label(a)),
                            None => format!("Attack {}", view.stats(l)),
                        }
                    } else {
                        format!("Target {} [{}]", view.stats(l), view.place(l))
                    };
                    choice(text, Response::Card(Some(vec![i])))
                }).collect();
                if p.can_cancel {
                    o.push(choice(if attack { "Cancel the attack" } else { "Choose nothing" }, Response::Card(None)));
                }
                (Kind::Target, if attack { "Choose the monster to attack".to_string() } else { "Choose one card".to_string() }, o)
            }
            _ => return None,
        };
        // A prompt with one legal answer has nothing to decide.
        (options.len() > 1).then_some(Decision { kind, question, options, bot: None, now: None })
    }

    /// The bot's reading of this decision: `explained` (the look-ahead's values by option) and `answer`, the answer the
    /// bot gave, whose option is marked.
    pub fn explained(mut self, explained: &Explained, answer: &Json) -> Decision {
        self.now = explained.now;
        for o in &mut self.options {
            o.value = explained.value_of(&o.response.json());
        }
        self.bot = self.options.iter().position(|o| &o.response.json() == answer);
        self
    }

    /// The option that answers `response`.
    pub fn index_of(&self, response: &Json) -> Option<usize> {
        self.options.iter().position(|o| &o.response.json() == response)
    }

    /// The decision as compact JSON for a prompt: its kind, the question, the options numbered from 1 with their names
    /// and (where the look-ahead tried them) values, and the bot's own pick.
    pub fn json(&self) -> Json {
        let options: Vec<Json> = self.options.iter().enumerate().map(|(i, o)| {
            let mut v = json!({ "n": i + 1, "name": o.name });
            if let Some(value) = o.value.filter(|v| v.is_finite()) {
                v["value"] = json!(value.round());
            }
            v
        }).collect();
        let mut out = json!({ "kind": self.kind.name(), "question": self.question, "options": options });
        if let Some(bot) = self.bot {
            out["bot"] = json!(bot + 1);
        }
        if let Some(now) = self.now.filter(|v| v.is_finite()) {
            out["position_value"] = json!(now.round());
        }
        out
    }
}

fn yes_no(effect: bool) -> Vec<Choice> {
    let answer = |yes| if effect { Response::EffectYn(yes) } else { Response::YesNo(yes) };
    vec![choice("Yes", answer(true)), choice("No", answer(false))]
}

/// The test brain (#119): at every decision of the kinds above it plays a random one of the options offered, by the
/// duel's dice; every other prompt is the duel bot's (`think` with its style). Run through the duel check
/// (`tests/duel_check.rs`), it shows every named option is an answer the engine accepts. `tally` counts the decisions
/// it made by kind.
pub struct RandomBrain {
    style: Json,
    names: Arc<HashMap<u16, String>>,
    dice: Dice,
    track: Track,
    pub tally: HashMap<Kind, u32>,
    /// Prompts it left to the bot.
    pub bot_prompts: u32,
}

impl RandomBrain {
    pub fn new(style: Json, names: Arc<HashMap<u16, String>>, seed: u64) -> RandomBrain {
        RandomBrain { style, names, dice: Dice::new(seed), track: Track::default(), tally: HashMap::new(), bot_prompts: 0 }
    }
}

impl Brain for RandomBrain {
    fn name(&self) -> &'static str {
        "random"
    }

    fn observe(&mut self, messages: &[Json]) {
        self.track.observe(messages);
    }

    fn decide(&mut self, engine: &mut Engine, prompt: &Json) -> io::Result<Json> {
        if Ask::lenient(prompt).ok().flatten().is_some_and(|a| !matches!(a, Ask::IdleCmd(_) | Ask::BattleCmd(_) | Ask::Chain(_) | Ask::EffectYn(_) | Ask::YesNo(_) | Ask::Option(_) | Ask::Card(_))) {
            self.bot_prompts += 1;
            return engine.think(self.style.clone());
        }
        let me = prompt["player"].as_u64().unwrap_or(0) as usize & 1;
        let state = engine.state()?;
        let view = View::of(&state, me, self.style["sees"] == true, &self.track, &self.names);
        match Decision::of(prompt, &view) {
            Some(d) => {
                let pick = &d.options[self.dice.roll() as usize % d.options.len()];
                *self.tally.entry(d.kind).or_default() += 1;
                self.track.answered(prompt, &pick.response);
                Ok(pick.response.json())
            }
            None => {
                self.bot_prompts += 1;
                let answer = engine.think(self.style.clone())?;
                // The bot's own attack is remembered too: its target comes next.
                if answer["type"].as_u64() == Some(crate::ocg::resp::BATTLECMD)
                    && let Some(action) = answer["action"].as_u64()
                {
                    self.track.answered(prompt, &Response::BattleCmd { action, index: answer["index"].as_u64().map(|i| i as usize) });
                }
                Ok(answer)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ocg::msg;

    fn names() -> Arc<HashMap<u16, String>> {
        Arc::new(HashMap::from([(1, "Dark Magician".to_string()), (2, "Blue-Eyes White Dragon".into()), (3, "Mirror Force".into()),
            (4, "Gene-Warped Warwolf".into()), (5, "Pot of Greed".into())]))
    }

    #[test]
    fn the_duel_log_hides_what_the_seat_may_not_see() {
        let mut t = Track::default();
        t.observe(&[json!({ "type": msg::NEW_TURN, "player": 1 })]);
        for fact in [
            Fact::Set { player: 1, cid: 3, monster: false },
            Fact::Set { player: 1, cid: 2, monster: true },
            Fact::Set { player: 0, cid: 4, monster: true },
            Fact::Moved { player: 1, cid: 5, from: loc::DECK, to: loc::HAND, hidden: true },
            Fact::Moved { player: 0, cid: 5, from: loc::DECK, to: loc::HAND, hidden: true },
            Fact::Attack { player: 0, cid: 4, target: Some((1, 2, true)) },
            Fact::Moved { player: 1, cid: 2, from: loc::MZONE, to: loc::GRAVE, hidden: false },
            Fact::Activate { player: 1, cid: 3 },
            Fact::Life { player: 0, amount: 1000, how: "paid LP:" },
        ] {
            t.note(fact);
        }
        let names = names();
        assert_eq!(t.told(0, false, &names), [
            "Turn 1: the opponent's turn",
            "The opponent Set a Spell or Trap card",
            "The opponent Set a monster",
            "You Set Gene-Warped Warwolf",
            "The opponent added a card from the Deck to the hand",
            "You added Pot of Greed from the Deck to the hand",
            "Your Gene-Warped Warwolf attacked a face-down monster",
            "The opponent's Blue-Eyes White Dragon went from the field to the Graveyard",
            "The opponent activated Mirror Force",
            "You paid LP: 1000",
        ]);
        // Pegasus' sight: the opponent's Sets and searches by name.
        let seen = t.told(0, true, &names);
        assert_eq!(seen[1], "The opponent Set Mirror Force");
        assert_eq!(seen[4], "The opponent added Pot of Greed from the Deck to the hand");
        // The other seat sees its own cards and not ours.
        let theirs = t.told(1, false, &names);
        assert_eq!((theirs[0].as_str(), theirs[1].as_str(), theirs[3].as_str()), ("Turn 1: your turn", "You Set Mirror Force", "The opponent Set a monster"));
        // The log keeps the last LOG_CAP facts.
        for _ in 0..LOG_CAP {
            t.note(Fact::Activate { player: 0, cid: 5 });
        }
        assert_eq!(t.log.len(), LOG_CAP);
        assert!(t.told(0, false, &names).iter().all(|l| l == "You activated Pot of Greed"));
    }

    fn card(cid: u64, position: u64, attack: i64, level: u64) -> Json {
        json!({ "cid": cid, "code": cid, "position": position, "attack": attack, "defense": 1000, "level": level })
    }

    /// Team 0 (the NPC): Dark Magician face-up in zone 0, Mirror Force Set, Warwolf and Pot of Greed in hand. Team 1: Blue-Eyes
    /// face-up in zone 1 (zone 0 empty), a Set monster in zone 2, a Set card, two cards in hand, one in the Graveyard.
    fn state() -> Json {
        json!([
            { "lp": 8000, "hand": [card(4, 1, 2000, 4), card(5, 1, 0, 0)], "mzone": [card(1, 1, 2500, 7), null, null],
              "szone": [card(3, 0xA, 0, 0)], "grave": [], "removed": [], "extra": [], "deck": 30 },
            { "lp": 6500, "hand": [card(2, 1, 3000, 8), card(3, 1, 0, 0)], "mzone": [null, card(2, 1, 3000, 8), card(4, 8, 2000, 4)],
              "szone": [null, card(3, 0xA, 0, 0)], "grave": [card(1, 1, 2500, 7)], "removed": [], "extra": [], "deck": 33 },
        ])
    }

    fn loc(controller: u64, location: u64, sequence: u64, cid: u64) -> Json {
        json!({ "controller": controller, "location": location, "sequence": sequence, "position": 1, "code": cid, "cid": cid })
    }

    fn view(sees: bool, track: &Track) -> View {
        View::of(&state(), 0, sees, track, &names())
    }

    fn named(d: &Decision) -> Vec<&str> {
        d.options.iter().map(|o| o.name.as_str()).collect()
    }

    #[test]
    fn a_main_phase_is_named_by_the_clients_card_names() {
        let prompt = json!({ "type": msg::SELECT_IDLECMD, "player": 0, "summons": [loc(0, 2, 0, 4)], "special_summons": [],
            "pos_changes": [loc(0, 4, 0, 1)], "monster_sets": [loc(0, 2, 0, 4)], "spell_sets": [loc(0, 2, 1, 5)],
            "activates": [{ "controller": 0, "location": 2, "sequence": 1, "code": 5, "cid": 5, "description": 0 }], "to_bp": true, "to_ep": true });
        let d = Decision::of(&prompt, &view(false, &Track::default())).expect("a decision");
        assert_eq!(d.kind, Kind::MainPhase);
        assert_eq!(named(&d), ["Normal Summon Gene-Warped Warwolf", "Change Dark Magician to Defense Position",
            "Set Gene-Warped Warwolf face-down", "Set Pot of Greed", "Activate Pot of Greed", "Go to the Battle Phase", "End the turn"]);
        assert_eq!(d.options[0].response, Response::IdleCmd { action: idle::SUMMON, index: Some(0) });
        assert_eq!(d.options[5].response, Response::IdleCmd { action: idle::TO_BP, index: None });
        // A Level 7 monster needs Tributes.
        let prompt = json!({ "type": msg::SELECT_IDLECMD, "player": 0, "summons": [loc(0, 2, 0, 1)], "special_summons": [loc(0, 64, 0, 2)],
            "pos_changes": [], "monster_sets": [], "spell_sets": [], "activates": [], "to_bp": false, "to_ep": true });
        let mut v = view(false, &Track::default());
        v.sides[0].hand[0].level = 7;
        assert_eq!(named(&Decision::of(&prompt, &v).unwrap()), ["Tribute Summon Gene-Warped Warwolf", "Special Summon Blue-Eyes White Dragon from the Extra Deck", "End the turn"]);
    }

    #[test]
    fn a_battle_command_names_the_attacker_and_a_direct_attack() {
        let prompt = json!({ "type": msg::SELECT_BATTLECMD, "player": 0, "chains": [],
            "attacks": [{ "controller": 0, "location": 4, "sequence": 0, "code": 1, "cid": 1, "can_direct": false },
                        { "controller": 0, "location": 4, "sequence": 0, "code": 1, "cid": 1, "can_direct": true }], "to_m2": true, "to_ep": true });
        let d = Decision::of(&prompt, &view(false, &Track::default())).unwrap();
        assert_eq!(d.kind, Kind::Battle);
        assert_eq!(named(&d), ["Attack with Dark Magician (2500 ATK)", "Attack directly with Dark Magician (2500 ATK)", "Go to Main Phase 2", "End the turn"]);
    }

    #[test]
    fn an_attack_target_is_named_with_its_attacker_and_a_hidden_card_stays_hidden() {
        let prompt = json!({ "type": msg::SELECT_CARD, "player": 0, "can_cancel": true, "min": 1, "max": 1,
            "selects": [loc(1, 4, 1, 2), loc(1, 4, 2, 4)] });
        let mut track = Track::default();
        track.observe(&[json!({ "type": msg::HINT, "hint_type": hint::SELECTMSG, "player": 0, "hint": hintmsg::ATTACKTARGET })]);
        track.answered(&json!({ "type": msg::SELECT_BATTLECMD, "player": 0, "chains": [], "to_m2": false, "to_ep": true,
            "attacks": [{ "controller": 0, "location": 4, "sequence": 0, "code": 1, "cid": 1, "can_direct": false }] }),
            &Response::BattleCmd { action: battle::ATTACK, index: Some(0) });
        let d = Decision::of(&prompt, &view(false, &track)).unwrap();
        assert_eq!(d.kind, Kind::Target);
        assert_eq!(named(&d), ["Attack Blue-Eyes White Dragon (3000 ATK) with Dark Magician", "Attack a face-down monster with Dark Magician", "Cancel the attack"]);
        assert_eq!(d.options[2].response, Response::Card(None));
        // The Millennium Eye's holder is read by no one; Pegasus without it sees the Set monster.
        let d = Decision::of(&prompt, &view(true, &track)).unwrap();
        assert_eq!(d.options[1].name, "Attack Gene-Warped Warwolf (face-down, 1000 DEF) with Dark Magician");
        // Any other one-card choice is a target, with its place.
        let prompt = json!({ "type": msg::SELECT_CARD, "player": 0, "can_cancel": false, "min": 1, "max": 1, "selects": [loc(0, 4, 0, 1), loc(1, 16, 0, 1)] });
        assert_eq!(named(&Decision::of(&prompt, &view(false, &Track::default())).unwrap()),
            ["Target Dark Magician (2500 ATK) [your field]", "Target Dark Magician [the opponent's Graveyard]"]);
    }

    #[test]
    fn a_chain_can_always_be_declined_unless_forced() {
        let mut prompt = json!({ "type": msg::SELECT_CHAIN, "player": 0, "spe_count": 1, "forced": false, "hint_timing": 0, "hint_timing_other": 0,
            "selects": [{ "controller": 0, "location": 8, "sequence": 0, "code": 3, "cid": 3, "description": 0 }] });
        let mut track = Track::default();
        track.observe(&[json!({ "type": msg::CHAINING, "controller": 1, "location": 4, "sequence": 1, "code": 2, "cid": 2, "description": 0, "chain_size": 1 })]);
        let d = Decision::of(&prompt, &view(false, &track)).unwrap();
        assert_eq!((d.kind, named(&d)), (Kind::Chain, vec!["Don't chain", "Activate Mirror Force"]));
        assert_eq!(d.question, "Chain: respond to Blue-Eyes White Dragon's activation?");
        assert_eq!(d.options[0].response, Response::Chain(None));
        // Forced with one link: nothing to decide. Forced with two: which first.
        prompt["forced"] = json!(true);
        assert!(Decision::of(&prompt, &view(false, &track)).is_none());
        let link = prompt["selects"][0].clone();
        prompt["selects"] = json!([link.clone(), link]);
        assert_eq!(named(&Decision::of(&prompt, &view(false, &track)).unwrap()), ["Activate Mirror Force", "Activate Mirror Force"]);
        // No link to chain: no decision.
        prompt["selects"] = json!([]);
        assert!(Decision::of(&prompt, &view(false, &track)).is_none());
    }

    #[test]
    fn yes_no_and_effect_options_say_what_they_ask() {
        let v = view(false, &Track::default());
        let effect = json!({ "type": msg::SELECT_EFFECTYN, "player": 0, "controller": 0, "location": 4, "sequence": 0, "code": 1, "cid": 1,
            "description": 1, "description_text": "Draw 1 card" });
        let d = Decision::of(&effect, &v).unwrap();
        assert_eq!((d.kind, d.question.as_str(), named(&d)), (Kind::YesNo, "Activate the effect of Dark Magician?: Draw 1 card", vec!["Yes", "No"]));
        assert_eq!(d.options[1].response, Response::EffectYn(false));
        let yesno = json!({ "type": msg::SELECT_YESNO, "player": 0, "description": 30, "description_text": "Attack Position?" });
        let d = Decision::of(&yesno, &v).unwrap();
        assert_eq!((d.question.as_str(), d.options[0].response.clone()), ("Attack Position?", Response::YesNo(true)));
        let option = json!({ "type": msg::SELECT_OPTION, "player": 0, "options": [1, 2, 3], "option_cids": [3, 3, 0],
            "option_texts": ["Destroy this card", null, null] });
        let d = Decision::of(&option, &v).unwrap();
        assert_eq!((d.kind, named(&d)), (Kind::EffectOption, vec!["Destroy this card", "Option 2 of Mirror Force", "Option 3"]));
        assert_eq!(d.options[2].response, Response::Option(2));
        // One option is no choice.
        let one = json!({ "type": msg::SELECT_OPTION, "player": 0, "options": [1], "option_cids": [0], "option_texts": [null] });
        assert!(Decision::of(&one, &v).is_none());
    }

    #[test]
    fn every_other_kind_of_prompt_is_the_bots_alone() {
        let v = view(false, &Track::default());
        let two = json!([loc(0, 4, 0, 1), loc(0, 2, 0, 4)]);
        for prompt in [
            json!({ "type": msg::SELECT_PLACE, "player": 0, "count": 1, "field_mask": 0 }),
            json!({ "type": msg::SELECT_DISFIELD, "player": 0, "count": 1, "field_mask": 0 }),
            json!({ "type": msg::SELECT_POSITION, "player": 0, "code": 1, "cid": 1, "positions": 5 }),
            json!({ "type": msg::SELECT_TRIBUTE, "player": 0, "can_cancel": false, "min": 1, "max": 1, "selects": two }),
            json!({ "type": msg::SELECT_CARD, "player": 0, "can_cancel": false, "min": 2, "max": 2, "selects": two }),
            json!({ "type": msg::SELECT_CARD, "player": 0, "can_cancel": false, "min": 1, "max": 2, "selects": two }),
            json!({ "type": msg::SELECT_CARD, "player": 0, "can_cancel": false, "min": 1, "max": 1, "selects": [loc(0, 4, 0, 1)] }),
            json!({ "type": msg::SELECT_SUM, "player": 0, "select_max": 0, "amount": 8, "min": 1, "max": 2, "selects_must": [], "selects": [] }),
            json!({ "type": msg::SELECT_COUNTER, "player": 0, "counter_type": 1, "count": 1, "cards": [] }),
            json!({ "type": msg::SELECT_UNSELECT_CARD, "player": 0, "can_finish": true, "can_cancel": false, "min": 1, "max": 2, "select_cards": two, "unselect_cards": [] }),
            json!({ "type": msg::SORT_CARD, "player": 0, "cards": two }),
            json!({ "type": msg::ANNOUNCE_RACE, "player": 0, "count": 1, "available": 3 }),
            json!({ "type": msg::ANNOUNCE_ATTRIB, "player": 0, "count": 1, "available": 3 }),
            json!({ "type": msg::ANNOUNCE_NUMBER, "player": 0, "options": [1, 2], "option_cids": [], "option_texts": [] }),
            json!({ "type": msg::ROCK_PAPER_SCISSORS, "player": 0 }),
            json!({ "type": msg::NEW_TURN, "player": 0 }),
        ] {
            assert!(Decision::of(&prompt, &v).is_none(), "{prompt}");
        }
    }

    #[test]
    fn explained_values_sit_next_to_their_options() {
        let prompt = json!({ "type": msg::SELECT_YESNO, "player": 0, "description": 30 });
        let d = Decision::of(&prompt, &view(false, &Track::default())).unwrap();
        let explained = Explained::of(&json!({ "now": 1200.4, "options": [{ "response": Response::YesNo(true).json(), "value": 1500.0 },
            { "response": Response::YesNo(false).json(), "value": null }] }));
        let d = d.explained(&explained, &Response::YesNo(true).json());
        assert_eq!((d.options[0].value, d.options[1].value, d.bot, d.now), (Some(1500.0), None, Some(0), Some(1200.4)));
        let json = d.json();
        assert_eq!(json["options"][0], json!({ "n": 1, "name": "Yes", "value": 1500.0 }));
        assert_eq!(json["options"][1], json!({ "n": 2, "name": "No" }));
        assert_eq!((json["bot"].clone(), json["kind"].clone()), (json!(1), json!("yes_no")));
    }

    #[test]
    fn the_viewer_sees_its_own_cards_and_the_opponents_only_as_far_as_it_may() {
        let mut track = Track::default();
        track.observe(&[json!({ "type": msg::NEW_TURN, "player": 1 }), json!({ "type": msg::NEW_PHASE, "phase": 0x04 }),
            json!({ "type": msg::CHAINING, "controller": 1, "location": 4, "sequence": 1, "code": 2, "cid": 2, "description": 0, "chain_size": 1 })]);
        let hidden = view(false, &track).json();
        assert_eq!(hidden["turn"], 1);
        assert_eq!((hidden["turn_player"].clone(), hidden["phase"].clone()), (json!("opponent"), json!("Main Phase 1")));
        assert_eq!(hidden["lp"], json!({ "you": 8000, "opponent": 6500 }));
        assert_eq!(hidden["your_hand"], json!(["Gene-Warped Warwolf", "Pot of Greed"]));
        assert_eq!(hidden["opponent_hand"], 2);
        assert!(hidden.get("opponent_hand_cards").is_none());
        assert_eq!(hidden["you"]["spells_traps"], json!([{ "zone": 1, "card": "Mirror Force", "face_down": true }]));
        assert_eq!(hidden["opponent"]["monsters"], json!([
            { "zone": 2, "card": "Blue-Eyes White Dragon", "level": 8, "position": "face-up attack", "atk": 3000, "def": 1000 },
            { "zone": 3, "face_down": true, "position": "face-down defense" }]));
        assert_eq!(hidden["opponent"]["spells_traps"], json!([{ "zone": 2, "face_down": true }]));
        assert_eq!(hidden["opponent"]["graveyard"], json!(["Dark Magician"]));
        assert_eq!(hidden["chain"], json!([{ "by": "opponent", "card": "Blue-Eyes White Dragon" }]));
        // With the Eye's sight (Pegasus): the hand and the Set cards are read.
        let seen = view(true, &track).json();
        assert_eq!(seen["opponent_hand_cards"], json!(["Blue-Eyes White Dragon", "Mirror Force"]));
        assert_eq!(seen["opponent"]["spells_traps"], json!([{ "zone": 2, "card": "Mirror Force", "face_down": true }]));
        assert_eq!(seen["opponent"]["monsters"][1]["card"], "Gene-Warped Warwolf");
    }

    #[test]
    fn a_player_wearing_the_millennium_eye_blinds_pegasus() {
        let pegasus = crate::npc::style("Maximillion Pegasus");
        let mut eye = [0u8; 82];
        eye[18..20].copy_from_slice(&84u16.to_be_bytes());
        let sight = |style: &Json| view(style["sees"] == true, &Track::default()).json();
        assert!(sight(&crate::npc::against(&pegasus, &[0; 82])).get("opponent_hand_cards").is_some());
        assert!(sight(&crate::npc::against(&pegasus, &eye)).get("opponent_hand_cards").is_none());
    }

    #[test]
    fn the_chain_and_the_turn_follow_the_messages() {
        let mut t = Track::default();
        t.observe(&[json!({ "type": msg::NEW_TURN, "player": 0 }), json!({ "type": msg::NEW_TURN, "player": 1 })]);
        assert_eq!((t.turn, t.turn_player), (2, Some(1)));
        let chaining = |size: u64| json!({ "type": msg::CHAINING, "controller": 1, "location": 8, "sequence": 0, "code": 3, "cid": 3, "description": 0, "chain_size": size });
        t.observe(&[chaining(1), chaining(2)]);
        assert_eq!(t.chain.len(), 2);
        t.observe(&[json!({ "type": msg::CHAIN_SOLVED, "chain_size": 2 })]);
        assert_eq!(t.chain.len(), 1);
        t.observe(&[json!({ "type": msg::CHAIN_END })]);
        assert!(t.chain.is_empty());
        assert_eq!(phase_name(0x04), "Main Phase 1");
        assert_eq!(phase_name(0x20), "Battle Phase");
    }
}
