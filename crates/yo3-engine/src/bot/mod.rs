//! The duel bot: how an NPC plays. At a decision that matters (what to summon, activate or Set, whether to chain,
//! which card to pick, yes or no) it tries each of its options in a copy of the duel and keeps the option that leaves
//! it best placed ([`Board::value`]); everything else follows rules of thumb (`policy`).
//!
//! A copy plays the option out, the rest of the bot's turn by its rules, then the opponent's next turn, and is judged
//! when the bot's next turn begins ([`Reach::Turn`]). At an idle prompt the two most promising actions are also tried
//! with each follow-up action (a Tuner, then the Synchro Summon it allows). [`Reach::Action`] is the first version,
//! judging right after the action, kept to measure the bot against.
//!
//! The core can't copy a duel, so a copy is a new duel with the same seed and decks, given every answer since the
//! start ([`Setup`], the history): it plays out exactly the same. A few copies are kept in step with the real duel
//! ([`Pool`], rebuilt in the background while the duel goes on); the others are rebuilt when needed. Each option is
//! tried on a thread of its own; the choice doesn't depend on timing, so a recorded duel replays the bot exactly.
//!
//! The bot plays fair, unless its [`Style`] says it sees (Pegasus and his Millennium Eye). In a copy its opponent plays
//! only with its public cards: no chains, no optional effects, no cards from the hand, only its face-up monsters
//! attacking; the bot values a position only by what it may see ([`board`]); and it decides its own attacks, where a
//! copy would show a face-down monster's DEF, by rules alone.
use std::sync::{Arc, Mutex};

use serde_json::{Value as Json, json};

use crate::cards::Library;
use crate::core::{Duel, Host, Status};
use crate::decode;

pub mod board;
pub mod brain;
pub mod knowledge;
pub mod policy;

use board::{Board, Hidden};
use knowledge::Knowledge;
use yo3_ocg::{Response, battle, hint, hintmsg, idle, msg};

const MODE_MR2: u64 = 0xD0600;
const DUEL_NORMAL_SUMMON_FACEUP_DEF: u64 = 0x10_0000_0000;

/// At most this many options are tried at one decision.
const MAX_OPTIONS: usize = 16;
/// Cards a chain window tries held for later ([`Line::hold`]).
const MAX_HELD: usize = 6;
/// The most promising actions of an idle prompt that are also tried with each follow-up action, and how many
/// follow-ups each.
const COMBO_FIRSTS: usize = 2;
const COMBO_FOLLOWUPS: usize = 8;
/// The longest line of actions tried at an idle prompt: an action and one follow-up.
const COMBO_DEPTH: usize = 2;
/// A copy plays at most this many answers past the option before it is judged.
const MAX_STEPS: usize = 600;
/// Copies kept in step with the real duel: one for each thread, so a decision's first options start without a
/// rebuild (late in a duel with a full field, replaying an answer costs the core up to 80 ms: each idle prompt checks
/// every summon the Extra Deck allows).
fn pool_size() -> usize {
    threads()
}

/// The threads trying options at once: the machine's, at most 8.
fn threads() -> usize {
    std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 8)
}

/// How long the bot may weigh one decision before it settles for the options it has tried. Each try needs a copy of
/// the duel, and once the pool's are used a copy is rebuilt by replaying every answer so far: late in a long duel a
/// decision took up to 2.7 s (tests/npc_bot.rs, seed 9001). The option of doing nothing more is always tried first,
/// each thread tries at least one option, and the two-step lines wait for time left.
pub const BUDGET: std::time::Duration = std::time::Duration::from_millis(700);
/// [`BUDGET`], or `YO3_BOT_BUDGET_MS` when set: a test that compares two decisions gives the look-ahead time to finish,
/// as a busy machine (the whole test suite at once) could cut one short and not the other.
pub fn budget() -> std::time::Duration {
    static BUDGET_SET: std::sync::OnceLock<std::time::Duration> = std::sync::OnceLock::new();
    *BUDGET_SET.get_or_init(|| std::env::var("YO3_BOT_BUDGET_MS").ok().and_then(|v| v.parse().ok()).map_or(BUDGET, std::time::Duration::from_millis))
}
/// A try still playing this long past the deadline is judged where it stands.
const GRACE: std::time::Duration = std::time::Duration::from_millis(300);

/// How far a copy plays before it is judged.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Reach {
    /// Until the option's action is done (the next idle or battle prompt, phase or turn).
    Action,
    /// Through the opponent's next turn, to the start of the bot's own.
    #[default]
    Turn,
}

/// How an NPC plays: its character. The default is a style with no character (as `{}`).
#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// -1 (holds back) to 1 (attacks whenever it can, values the opponent's LP more).
    pub aggression: f64,
    /// 0 to 1: weighs what the opponent could do to it more, and needs more to spend a card.
    pub caution: f64,
    /// Sees the opponent's hand and Set cards, and expects the opponent to use them (Pegasus' Millennium Eye).
    pub sees: bool,
    pub reach: Reach,
    /// The numbers the bot weighs a position by ([`Weights`]): today's by default, others to tune them in the arena.
    pub weights: Weights,
    /// The longest line of actions tried at an idle prompt ([`COMBO_DEPTH`] when 0), and how many of the best lines go
    /// one action deeper at each step ([`COMBO_FIRSTS`] when 0).
    pub depth: usize,
    pub firsts: usize,
    /// How it decides ([`brain::by_name`]: `search`, the default, `rules` or `placeholder`).
    pub brain: &'static str,
    /// In a copy it plays the first card offered, not toward its bosses (`policy::in_copy`; to measure by).
    pub plain_copies: bool,
    /// Into unknown Set Spells and Traps its weakest useful attacker goes first (`policy::battle`; on by default).
    pub bait: bool,
    /// A card it could activate now is also tried held, for the opponent's attack or End Phase ([`Line::hold`]; on by default).
    pub patient: bool,
    /// A Spell or Trap it could Set is also tried sprung on the opponent's turn ([`Line::hold`]; on by default).
    pub springs: bool,
    /// Each option is also tried with nothing more activated after it ([`Line::quiet`]; on by default).
    pub quiet: bool,
}

/// The numbers a position is weighed by (`Board::value`), in LP. The defaults are the bot's; a style may name others
/// (`"weights": {"card": 800, ...}`, any subset), which is how the arena tunes them (docs/development.md).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weights {
    /// A card in the hand or on the field.
    pub card: f64,
    /// A Token on the field, less than a card: as much as one, four Sheep Tokens looked like four cards drawn and
    /// Scapegoat went off at the first chance.
    pub token: f64,
    /// Per point of a monster's strength on the field (its ATK in Attack Position, its DEF in Defense).
    pub strength: f64,
    /// Per LP the opponent's next battle after the look-ahead's horizon would cost.
    pub exposure: f64,
    /// A Set Trap or Quick-Play Spell, ready (a Set Normal Spell counts `spell_set`, usually against).
    pub trap_set: f64,
    pub spell_set: f64,
    /// A Set Flip monster of the bot's own: its effect still to come (#80).
    pub flip_set: f64,
    /// What an action must gain over doing nothing more.
    pub margin: f64,
    /// A boss of the bot's deck face-up on its field, more than its strength ([`Knowledge`]).
    pub boss: f64,
    /// A piece that brings a boss out, in hand, on the field or in the Graveyard.
    pub piece: f64,
}

impl Default for Weights {
    fn default() -> Weights {
        Weights { card: 700.0, token: 250.0, strength: 0.6, exposure: 0.2, trap_set: 60.0, spell_set: -100.0, flip_set: 700.0, margin: 30.0,
            boss: 800.0, piece: 250.0 }
    }
}

impl Weights {
    /// The defaults, with each number `v` names instead.
    pub fn from_json(v: &Json) -> Weights {
        let mut w = Weights::default();
        for (key, field) in [("card", &mut w.card), ("token", &mut w.token), ("strength", &mut w.strength), ("exposure", &mut w.exposure),
            ("trap_set", &mut w.trap_set), ("spell_set", &mut w.spell_set), ("flip_set", &mut w.flip_set), ("margin", &mut w.margin), ("boss", &mut w.boss), ("piece", &mut w.piece)]
        {
            if let Some(x) = v[key].as_f64().filter(|x| x.is_finite()) {
                *field = x;
            }
        }
        w
    }
}

impl Default for Style {
    fn default() -> Style {
        Style::from_json(&Json::Null)
    }
}

impl Style {
    /// From the think request's `style` ({"aggression", "caution", "sees", "reach": "action"|"turn", "brain", "weights",
    /// "depth", "firsts", "plain_copies", "bait", "patient", "springs", "quiet"; and "knowledge": false, "plan", which the session reads}).
    pub fn from_json(v: &Json) -> Style {
        Style {
            aggression: v["aggression"].as_f64().unwrap_or(0.0).clamp(-1.0, 1.0),
            caution: v["caution"].as_f64().unwrap_or(0.0).clamp(0.0, 1.0),
            sees: v["sees"] == true,
            reach: if v["reach"] == "action" { Reach::Action } else { Reach::Turn },
            weights: Weights::from_json(&v["weights"]),
            depth: v["depth"].as_u64().unwrap_or(0).min(6) as usize,
            firsts: v["firsts"].as_u64().unwrap_or(0).min(8) as usize,
            brain: brain::by_name(v["brain"].as_str().unwrap_or_default()).name(),
            plain_copies: v["plain_copies"] == true,
            bait: v["bait"] != false,
            patient: v["patient"] != false,
            springs: v["springs"] != false,
            quiet: v["quiet"] != false,
        }
    }
}

const POSITION_FACEDOWN_DEFENSE: u32 = 0x8;
const PHASE_END: u64 = 0x200;

/// How a duel began: what `new` gave the core, in order.
#[derive(Clone, Default)]
pub struct Setup {
    pub seed: [u64; 4],
    pub lp: [u32; 2],
    /// (team, location, passcode), in the order the cards were made.
    pub cards: Vec<(u8, u32, u32)>,
    /// Tag duels: the partners' cards (team, location, passcode), made after `cards` as each team's duelist 1.
    pub partners: Vec<(u8, u32, u32)>,
    /// The skills given, as (team, Lua call), loaded after the cards (see [`skill_call`]).
    pub skills: Vec<(u8, String)>,
}

/// The skills' Lua (`YO3Skill`), loaded into a duel that has any.
pub const SKILLS: &str = include_str!("../skills.lua");

/// The house rules every duel plays by (`house_rules.lua`: the `revival-rule` setting), loaded right after utility.lua
/// into the real duel and every look-ahead copy alike.
pub const HOUSE_RULES: &str = include_str!("../house_rules.lua");

/// The `revival-rule` this engine plays by (`YO3_REVIVAL`, set by the server for each duel): one of `official`,
/// `ignoring-means-all`, `graveyard-is-graveyard`; anything else is `official`.
pub fn revival_rule() -> &'static str {
    match std::env::var("YO3_REVIVAL").as_deref() {
        Ok("ignoring-means-all") => "ignoring-means-all",
        Ok("graveyard-is-graveyard") => "graveyard-is-graveyard",
        _ => "official",
    }
}

/// The duel mode the core plays: Master Rule 2, and with the `face-up-defense-summons` house rule (`YO3_DEFENSE_SUMMONS=1`,
/// set by the server for each duel) the core's own flag for the anime's rule: a Normal or Tribute Summon puts the
/// monster in face-up Attack or face-up Defense Position, its player's choice (EDOPro's DUEL_NORMAL_SUMMON_FACEUP_DEF).
pub fn duel_mode() -> u64 {
    if defense_summons() { MODE_MR2 | DUEL_NORMAL_SUMMON_FACEUP_DEF } else { MODE_MR2 }
}

/// Whether the `face-up-defense-summons` house rule is on (`YO3_DEFENSE_SUMMONS=1`).
pub fn defense_summons() -> bool {
    std::env::var("YO3_DEFENSE_SUMMONS").is_ok_and(|v| v == "1")
}

/// The guards every duel plays with whatever the house rules (`guards.lua`: LP amounts kept within the core's 32 bits).
pub const GUARDS: &str = include_str!("../guards.lua");

/// Loads the guards and the house rules into `duel`, after utility.lua.
pub fn load_house_rules(duel: &mut Duel) {
    duel.load_script("yo3_guards.lua", GUARDS.as_bytes());
    duel.load_script("yo3_revival_rule.lua", format!("YO3_REVIVAL_RULE = \"{}\"", revival_rule()).as_bytes());
    duel.load_script("yo3_house_rules.lua", HOUSE_RULES.as_bytes());
}

/// The Lua call that gives `team` the skill named `name` (as the server names it), or None for a skill this engine
/// doesn't know.
pub fn skill_call(name: &str, team: u8) -> Option<String> {
    let function = match name {
        "heart_of_the_cards" => "HeartOfTheCards",
        // Debug duels (#104): the server's `!dev` commands for this team.
        "dev" => return Some(format!("YO3Dev.Enable({team})")),
        _ => return None,
    };
    Some(format!("YO3Skill.{function}({team})"))
}

/// Loads `setup`'s skills into `duel` (before it starts).
pub fn give_skills(duel: &mut Duel, setup: &Setup) {
    if setup.skills.is_empty() {
        return;
    }
    duel.load_script("yo3_skills.lua", SKILLS.as_bytes());
    for (i, (_, call)) in setup.skills.iter().enumerate() {
        duel.load_script(&format!("yo3_skill_{i}.lua"), call.as_bytes());
    }
}

/// A copy's host: card data and scripts, no log.
struct Quiet(Arc<Library>);

impl Host for Quiet {
    fn card(&mut self, code: u32) -> Option<crate::core::Card> {
        self.0.card(code)
    }
    fn script(&mut self, name: &str) -> Option<Arc<Vec<u8>>> {
        self.0.script(name)
    }
    fn log(&mut self, _: i32, _: &str) {}
}

/// A copy of a duel, which may move to another thread: its host is [`Quiet`] (card data behind an `Arc`, no
/// logging), and the core keeps no state outside its duel object.
pub struct Copy(pub(crate) Duel);

// SAFETY: a Copy's duel is only ever made by `build` with a Quiet host (Send), and is used by one thread at a time.
unsafe impl Send for Copy {}

/// Copies kept in step with the real duel: `at` answers into its history, for duel `generation`.
#[derive(Default)]
pub struct Pool {
    state: Mutex<PoolState>,
}

#[derive(Default)]
struct PoolState {
    generation: u64,
    ready: Vec<(Copy, usize)>,
    building: usize,
}

impl Pool {
    /// A new duel: the copies of the old one are dropped.
    pub fn reset(&self) {
        let mut s = self.state.lock().unwrap_or_else(|e| e.into_inner());
        s.generation += 1;
        s.ready.clear();
    }

    fn take(&self) -> Option<(Copy, usize)> {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).ready.pop()
    }

    /// Starts building copies in the background until [`pool_size`] are ready or on their way, from the duel as it is
    /// now (`history`).
    pub fn refill(self: &Arc<Self>, library: &Arc<Library>, setup: &Arc<Setup>, history: &[Vec<u8>]) {
        let (missing, generation) = {
            let mut s = self.state.lock().unwrap_or_else(|e| e.into_inner());
            let missing = pool_size().saturating_sub(s.ready.len() + s.building);
            s.building += missing;
            (missing, s.generation)
        };
        for _ in 0..missing {
            let (pool, library, setup, history) = (self.clone(), library.clone(), setup.clone(), history.to_vec());
            std::thread::spawn(move || {
                let copy = build(&library, &setup, &history);
                let mut s = pool.state.lock().unwrap_or_else(|e| e.into_inner());
                s.building -= 1;
                if let Some(copy) = copy.filter(|_| s.generation == generation) {
                    s.ready.push((copy, history.len()));
                }
            });
        }
    }
}

/// Runs a duel until it awaits an answer or ends; its messages (decoded when `decode`).
fn settle(duel: &mut Duel, decode: bool) -> (Status, Vec<Json>) {
    let mut out = vec![];
    loop {
        let status = duel.process();
        let bytes = duel.messages();
        if decode {
            out.extend(decode::messages(&bytes).unwrap_or_default());
        }
        if status != Status::Continue {
            return (status, out);
        }
    }
}

/// A new copy of the duel `setup` began, after the answers `history`: None if the core refuses it.
pub(crate) fn build(library: &Arc<Library>, setup: &Setup, history: &[Vec<u8>]) -> Option<Copy> {
    let mut duel = Duel::new(setup.seed, duel_mode(), setup.lp, 5, Box::new(Quiet(library.clone())))?;
    for name in ["constant.lua", "utility.lua"] {
        let text = library.script(name).unwrap_or_default();
        duel.load_script(name, &text);
    }
    load_house_rules(&mut duel);
    for &(team, location, code) in &setup.cards {
        duel.new_card(team, 0, code, team, location, 0, POSITION_FACEDOWN_DEFENSE);
    }
    for &(team, location, code) in &setup.partners {
        duel.new_card(team, 1, code, team, location, 0, POSITION_FACEDOWN_DEFENSE);
    }
    give_skills(&mut duel, setup);
    duel.start();
    settle(&mut duel, false);
    for answer in history {
        duel.respond(answer);
        settle(&mut duel, false);
    }
    Some(Copy(duel))
}

/// The options worth trying at prompt `m`, in the order the bot prefers them when they come out even; None when
/// rules decide. For an idle prompt the last option is doing nothing more (battle, or end the turn).
fn options(m: &Json, board: &Board, hint: Option<u64>) -> Option<Vec<Json>> {
    let len = |k: &str| m[k].as_array().map_or(0, Vec::len);
    let kind = m["type"].as_u64().unwrap_or(0);
    let sees = board.style.sees;
    let mut out = match kind {
        msg::SELECT_IDLECMD => {
            let mut out = vec![];
            // A tie goes to the option tried first. Where a Normal Summon may be in face-up Defense (the
            // `face-up-defense-summons` rule) it is often worth exactly a Set to the bot, which values its own monsters
            // the same face up or down: the Sets come first, so the monster is Set (it tells the opponent nothing, and a
            // Flip monster's effect needs it). Bandit Keith Summoned his Wall of Illusion and Man-Eater Bug face up.
            let (first, second) = if board.defense_summons {
                (("monster_sets", idle::MONSTER_SET), ("summons", idle::SUMMON))
            } else {
                (("summons", idle::SUMMON), ("monster_sets", idle::MONSTER_SET))
            };
            for (key, action) in [first, ("special_summons", idle::SPSUMMON), ("activates", idle::ACTIVATE),
                second, ("spell_sets", idle::SPELL_SET), ("pos_changes", idle::REPOS)]
            {
                // A monster that would destroy itself on arrival is no option (#103: a look-ahead read just after the
                // summon, before the core destroyed it, saw a 3000 ATK monster on the field).
                let arrives = |i: &usize| action != idle::SPSUMMON || !board.self_destroys(m[key][*i]["code"].as_u64().unwrap_or(0) as u32);
                out.extend((0..len(key)).filter(arrives).map(|i| Response::IdleCmd { action, index: Some(i) }.json()));
            }
            out
        }
        // Attacks are tried only by a bot that sees: a copy would show a face-down monster's DEF.
        msg::SELECT_BATTLECMD if sees => {
            let end = if m["to_m2"] == true { battle::TO_M2 } else { battle::TO_EP };
            (0..len("attacks")).map(|i| Response::BattleCmd { action: battle::ATTACK, index: Some(i) }.json())
                .chain([Response::BattleCmd { action: end, index: None }.json()])
                .collect()
        }
        msg::SELECT_CHAIN if len("selects") > 0 && m["forced"] != true => {
            std::iter::once(Response::Chain(None).json())
                .chain((0..len("selects")).map(|i| Response::Chain(Some(i)).json()))
                .collect()
        }
        msg::SELECT_EFFECTYN => vec![Response::EffectYn(true).json(), Response::EffectYn(false).json()],
        msg::SELECT_YESNO => vec![Response::YesNo(true).json(), Response::YesNo(false).json()],
        msg::SELECT_OPTION if len("options") > 1 => (0..len("options")).map(|i| Response::Option(i).json()).collect(),
        // One card, unless it is an attack target and the bot doesn't see: of many (the Heart of the Cards' Deck), the
        // rules' favourites; the rules' favourite first, so it wins a tie.
        msg::SELECT_CARD if m["max"] == 1 && m["min"] == 1 && len("selects") >= 2 && (sees || hint != Some(hintmsg::ATTACKTARGET)) => {
            policy::ranked(m, board.me, board, hint).into_iter().map(|i| Response::Card(Some(vec![i])).json()).collect()
        }
        _ => return None,
    };
    out.truncate(MAX_OPTIONS);
    if kind == msg::SELECT_IDLECMD {
        if out.is_empty() {
            return None;
        }
        out.push(policy::answer(&json!({ "type": msg::SELECT_IDLECMD, "to_bp": m["to_bp"] }), board.me, board, hint));
    }
    (out.len() > 1).then_some(out)
}

/// What a copy plays: `answers`, the first to the decision at hand and each further one to the bot's next idle prompt.
#[derive(Clone)]
struct Line {
    answers: Vec<Json>,
    /// A card (passcode) not activated now but held: the copy activates it when the opponent attacks, or in the
    /// opponent's End Phase. Without such lines, not activating a card now was never using it, so whatever a Set card
    /// would gain made the bot activate it in the first window, before the opponent had shown anything.
    hold: Option<u64>,
    /// After `answers` the copy activates nothing more in the bot's Main Phases. The rules there activate what they can, so
    /// without such lines Heavy Storm went off in every line, and keeping it was never judged.
    quiet: bool,
}

impl From<Vec<Json>> for Line {
    fn from(answers: Vec<Json>) -> Line {
        Line { answers, hold: None, quiet: false }
    }
}

/// The decision at hand and what is needed to copy the duel.
pub struct Thinker<'a> {
    pub library: &'a Arc<Library>,
    pub setup: &'a Setup,
    /// Every answer given so far, as the core read it.
    pub history: &'a [Vec<u8>],
    pub pool: &'a Pool,
    pub style: Style,
    /// What the bot knows of its own deck (its bosses and their pieces).
    pub knowledge: Arc<Knowledge>,
    /// When to stop trying more options ([`BUDGET`] from the start of the decision).
    pub deadline: std::time::Instant,
    /// With `"explain": true` in the think request: what the look-ahead tried at this decision ([`Explained`]), for the
    /// server to show next to its own list of options (docs/development.md). None otherwise: nothing is kept.
    pub explain: Option<Mutex<Explained>>,
}

/// What a look-ahead decision tried: the position's value as it stands and each option with what it came to (the data
/// `YO3_BOT_TRACE` writes). An option the look-ahead cut off unjudged has no value; a decision the rules made has no
/// options.
#[derive(Default)]
pub struct Explained {
    pub now: Option<f64>,
    pub options: Vec<(Json, Option<f64>)>,
}

impl Explained {
    /// `{"now": value, "options": [{"response": answer, "value": value|null}, ...]}`, the think reply's `explain`.
    pub fn json(&self) -> Json {
        let number = |v: Option<f64>| v.filter(|v| v.is_finite()).map_or(Json::Null, |v| json!(v.round()));
        let options: Vec<Json> = self.options.iter().map(|(response, value)| json!({ "response": response, "value": number(*value) })).collect();
        json!({ "now": number(self.now), "options": options })
    }
}

impl Thinker<'_> {
    /// The duel as it is now: a pooled copy brought up to date, else one rebuilt from the start.
    fn copy(&self) -> Option<Duel> {
        if let Some((Copy(mut duel), at)) = self.pool.take().filter(|(_, at)| *at <= self.history.len()) {
            for answer in &self.history[at..] {
                duel.respond(answer);
                settle(&mut duel, false);
            }
            return Some(duel);
        }
        build(self.library, self.setup, self.history).map(|Copy(d)| d)
    }

    /// What `me` sees of `duel` with this thinker's style.
    fn observe(&self, duel: &mut Duel, me: u8, hidden: &Hidden) -> Board {
        Board::observe(duel, me, self.library, hidden, self.style, &self.knowledge)
    }

    /// Answers prompt `p` in a copy: the bot by its rules, the opponent with its public cards only.
    fn copy_answer(&self, duel: &mut Duel, p: &Json, me: u8, hidden: &Hidden, hint: Option<u64>) -> Json {
        if p["player"] == me {
            let board = self.observe(duel, me, hidden);
            return policy::in_copy(p, me, &board, hint);
        }
        let them = 1 - me;
        let kind = p["type"].as_u64().unwrap_or(0);
        match kind {
            // Its public cards only: battle with the monsters it shows, nothing from the hand.
            msg::SELECT_IDLECMD => {
                let action = if p["to_bp"] == true { idle::TO_BP } else { idle::TO_EP };
                Response::IdleCmd { action, index: None }.json()
            }
            msg::SELECT_BATTLECMD => {
                let mine_hidden: Hidden = Board::hidden_monsters(duel, them);
                let board = Board::observe(duel, them, self.library, &mine_hidden, Style::default(), &Knowledge::none());
                let public = json!({ "type": msg::SELECT_BATTLECMD, "to_m2": p["to_m2"], "to_ep": p["to_ep"],
                    "attacks": p["attacks"].as_array().map(|a| a.iter().filter(|a| board.sides[them as usize].monster(a["sequence"].as_u64().unwrap_or(9) as u8).is_some_and(|m| m.faceup)).cloned().collect::<Vec<_>>()) });
                let mut answer = policy::answer(&public, them, &board, None);
                // Back to the real list's index.
                if answer["action"] == battle::ATTACK
                    && let Some(chosen) = public["attacks"].get(answer["index"].as_u64().unwrap_or(0) as usize)
                {
                    answer["index"] = json!(p["attacks"].as_array().and_then(|a| a.iter().position(|x| x == chosen)).unwrap_or(0));
                }
                answer
            }
            _ => policy::passive(p),
        }
    }

    /// How the position looks to `me` after the answers `line` in a copy: the first answers the decision at hand,
    /// each further one the bot's next idle prompt. The copy plays on until [`Style::reach`] says to judge it.
    fn try_line(&self, line: &Line, me: u8, hidden: &Hidden) -> f64 {
        let Some(mut duel) = self.copy() else { return f64::NEG_INFINITY };
        let Line { answers: line, mut hold, quiet } = line.clone();
        duel.respond(&crate::encode::response(&line[0]));
        // The moment a held card waits for: the opponent attacks, or its End Phase comes (the turn's player is known from
        // the next turn on: until then any End Phase will do).
        let (mut mine, mut now) = (false, false);
        let mut next = 1;
        let mut hint = None;
        let cutoff = self.deadline + GRACE;
        // Whether the copy reached a point to judge it at: a line cut off by the deadline (or the step limit) in the
        // middle of something is not judged (#103: right after a Malefic's summon, before the core destroyed it, the
        // copy showed a 3000 ATK monster on the field).
        let mut settled = false;
        for _ in 0..MAX_STEPS {
            if std::time::Instant::now() > cutoff {
                break;
            }
            let (status, messages) = settle(&mut duel, true);
            for m in &messages {
                if m["type"] == msg::HINT && m["hint_type"] == hint::SELECTMSG && m["player"] == me {
                    hint = m["hint"].as_u64();
                }
                match m["type"].as_u64().unwrap_or(0) {
                    msg::NEW_TURN => mine = m["player"] == me,
                    msg::NEW_PHASE => now = !mine && m["phase"] == PHASE_END,
                    msg::ATTACK => now = m["card"]["controller"] != me,
                    _ => {}
                }
            }
            let kind_of = |m: &Json| m["type"].as_u64().unwrap_or(0);
            let ended = messages.iter().any(|m| match self.style.reach {
                Reach::Action => [msg::WIN, msg::NEW_TURN, msg::NEW_PHASE].contains(&kind_of(m)),
                Reach::Turn => kind_of(m) == msg::WIN || kind_of(m) == msg::NEW_TURN && m["player"] == me,
            });
            let Some(prompt) = messages.last().filter(|_| status == Status::Awaiting && !ended) else {
                settled = true;
                break;
            };
            let kind = kind_of(prompt);
            if kind == msg::ANNOUNCE_CARD
                || self.style.reach == Reach::Action && [msg::SELECT_IDLECMD, msg::SELECT_BATTLECMD].contains(&kind)
            {
                settled = true;
                break;
            }
            let answer = if kind == msg::SELECT_IDLECMD && prompt["player"] == me && next < line.len() {
                next += 1;
                line[next - 1].clone()
            } else if let Some(i) = hold.filter(|_| now && kind == msg::SELECT_CHAIN && prompt["player"] == me)
                .and_then(|code| prompt["selects"].as_array().and_then(|s| s.iter().position(|c| c["code"] == code)))
            {
                hold = None;
                Response::Chain(Some(i)).json()
            } else if quiet && kind == msg::SELECT_IDLECMD && prompt["player"] == me {
                let mut keeping = prompt.clone();
                keeping["activates"] = json!([]);
                self.copy_answer(&mut duel, &keeping, me, hidden, hint)
            } else {
                self.copy_answer(&mut duel, prompt, me, hidden, hint)
            };
            duel.respond(&crate::encode::response(&answer));
        }
        if !settled {
            return f64::NEG_INFINITY;
        }
        self.observe(&mut duel, me, hidden).value()
    }

    /// The bot's idle prompt after the actions `line` in a copy (each answering the bot's next idle prompt, the bot's
    /// rules answering what comes between), with the board then: None when the turn moves on first.
    fn next_idle(&self, line: &[Json], me: u8, hidden: &Hidden) -> Option<(Json, Board)> {
        let mut duel = self.copy()?;
        duel.respond(&crate::encode::response(&line[0]));
        let mut next = 1;
        let mut hint = None;
        for _ in 0..MAX_STEPS {
            let (status, messages) = settle(&mut duel, true);
            for m in &messages {
                if m["type"] == msg::HINT && m["hint_type"] == hint::SELECTMSG && m["player"] == me {
                    hint = m["hint"].as_u64();
                }
            }
            if messages.iter().any(|m| [msg::WIN, msg::NEW_TURN, msg::NEW_PHASE].contains(&m["type"].as_u64().unwrap_or(0))) {
                return None;
            }
            let prompt = messages.last().filter(|_| status == Status::Awaiting)?;
            if prompt["player"] == me && prompt["type"] == msg::SELECT_IDLECMD {
                if next < line.len() {
                    duel.respond(&crate::encode::response(&line[next]));
                    next += 1;
                    continue;
                }
                let board = self.observe(&mut duel, me, hidden);
                return Some((prompt.clone(), board));
            }
            if [msg::SELECT_BATTLECMD, msg::ANNOUNCE_CARD].contains(&prompt["type"].as_u64().unwrap_or(0)) {
                return None;
            }
            let answer = self.copy_answer(&mut duel, prompt, me, hidden, hint);
            duel.respond(&crate::encode::response(&answer));
        }
        None
    }

    /// The bot's answer to prompt `m` in duel `now` (the real one), with the last selection hint it was given and the
    /// ATK of the attacker it just declared, by its style's brain. Also the ATK of the attacker this answer declares,
    /// if it attacks.
    pub fn think(&self, now: &mut Duel, m: &Json, hint: Option<u64>, attacker: Option<i32>) -> (Json, Option<i32>) {
        let me = m["player"].as_u64().unwrap_or(0) as u8 & 1;
        let hidden = if self.style.sees { Hidden::new() } else { Board::hidden_monsters(now, me) };
        let mut board = self.observe(now, me, &hidden);
        board.attacker = attacker;
        let decision = brain::Decision { prompt: m, me, board: &board, hint, hidden: &hidden };
        let answer = brain::by_name(self.style.brain).decide(self, &decision);
        let declared = policy::declared_attacker(m, &answer, me, &board);
        (answer, declared)
    }

    /// The look-ahead's answer ([`brain::Search`]): the options that matter each tried in a copy, the rules for the rest.
    pub(crate) fn search(&self, d: &brain::Decision) -> Json {
        match options(d.prompt, d.board, d.hint) {
            None => policy::answer(d.prompt, d.me, d.board, d.hint),
            Some(options) => self.best(&options, d.prompt, d.me, d.hidden, d.board),
        }
    }

    /// The lines' values, each tried in a copy, on threads of their own.
    fn values(&self, lines: &[Line], me: u8, hidden: &Hidden) -> Vec<f64> {
        let threads = threads().min(lines.len().max(1));
        let mut values = vec![f64::NEG_INFINITY; lines.len()];
        std::thread::scope(|scope| {
            let chunks: Vec<_> = (0..threads)
                .map(|t| scope.spawn(move || {
                    // Past the deadline a thread stops after its first line; the lines left are not tried.
                    (t..lines.len()).step_by(threads).enumerate()
                        .take_while(|(k, _)| *k == 0 || std::time::Instant::now() < self.deadline)
                        .map(|(_, i)| (i, self.try_line(&lines[i], me, hidden))).collect::<Vec<_>>()
                }))
                .collect();
            for chunk in chunks {
                for (i, v) in chunk.join().unwrap_or_default() {
                    values[i] = v;
                }
            }
        });
        values
    }

    /// The best of `options`. At an idle prompt the last option is doing nothing more, which an action must beat by
    /// [`MARGIN`] (more for a cautious style); with [`Reach::Turn`] the most promising actions are also tried with
    /// each follow-up action, and count as their best line.
    fn best(&self, options: &[Json], m: &Json, me: u8, hidden: &Hidden, board: &Board) -> Json {
        let started = std::time::Instant::now();
        let idle = m["type"] == msg::SELECT_IDLECMD;
        let deep = idle && self.style.reach == Reach::Turn;
        let tried = if idle && !deep { &options[..options.len() - 1] } else { options };
        let mut lines: Vec<Line> = tried.iter().map(|o| vec![o.clone()].into()).collect();
        // Not activating anything now is worth what each card does held.
        let held = if m["type"] == msg::SELECT_CHAIN && self.style.patient && self.style.reach == Reach::Turn {
            let mut codes: Vec<u64> = m["selects"].as_array().into_iter().flatten().filter_map(|c| c["code"].as_u64()).collect();
            codes.sort_unstable();
            codes.dedup();
            codes.truncate(MAX_HELD);
            lines.extend(codes.iter().map(|&code| Line { answers: vec![options[0].clone()], hold: Some(code), quiet: false }));
            codes.len()
        } else {
            0
        };
        // Doing nothing more first: it is what every action must beat, so it is always tried.
        if deep {
            lines.rotate_right(1);
        }
        // A card Set is worth what it does sprung on the opponent's turn: (its option, the line that springs it).
        let mut sprung = vec![];
        if deep && self.style.springs {
            for (i, o) in tried.iter().enumerate().filter(|(_, o)| o["action"] == idle::SPELL_SET) {
                let code = o["index"].as_u64().and_then(|k| m["spell_sets"][k as usize]["code"].as_u64());
                if code.is_some() && sprung.len() < MAX_HELD {
                    sprung.push(i);
                    lines.push(Line { answers: vec![o.clone()], hold: code, quiet: false });
                }
            }
        }
        // Each option again with nothing more activated after it, last: under time pressure these go first.
        let quiet = if self.style.quiet && self.style.reach == Reach::Turn {
            let again: Vec<Line> = lines[..tried.len()].iter().map(|l| Line { quiet: true, ..l.clone() }).collect();
            lines.extend(again);
            tried.len()
        } else {
            0
        };
        let mut values = self.values(&lines, me, hidden);
        for (i, v) in values.split_off(values.len() - quiet).into_iter().enumerate() {
            values[i] = values[i].max(v);
        }
        let sprung_values = values.split_off(values.len() - sprung.len());
        for v in values.split_off(values.len() - held) {
            values[0] = values[0].max(v);
        }
        if deep {
            values.rotate_left(1);
            for (&i, v) in sprung.iter().zip(sprung_values) {
                values[i] = values[i].max(v);
            }
            if std::time::Instant::now() < self.deadline {
                self.combos(&tried[..tried.len() - 1], &mut values, me, hidden);
            }
        }
        trace(m, board, tried, &values, started.elapsed());
        if let Some(explain) = &self.explain {
            let mut e = explain.lock().unwrap_or_else(|e| e.into_inner());
            e.now = Some(board.value());
            e.options = tried.iter().cloned().zip(values.iter().map(|v| Some(*v))).collect();
        }
        let (mut best, mut best_value) = (None, f64::NEG_INFINITY);
        for (i, v) in values.iter().enumerate() {
            if *v > best_value {
                (best, best_value) = (Some(i), *v);
            }
        }
        if idle {
            // Doing nothing more, unless its own line was cut off unjudged: the position as it is.
            let stay = if deep && values[values.len() - 1].is_finite() { values[values.len() - 1] } else { board.value() };
            let margin = self.style.weights.margin * (1.0 + 4.0 * self.style.caution);
            if let Some(explain) = &self.explain {
                // Doing nothing more is worth the position as it stays.
                explain.lock().unwrap_or_else(|e| e.into_inner()).options.push((options[options.len() - 1].clone(), Some(stay)));
            }
            return match best {
                Some(i) if i < options.len() - 1 && best_value > stay + margin => options[i].clone(),
                _ => options[options.len() - 1].clone(),
            };
        }
        best.map_or_else(|| options[0].clone(), |i| options[i].clone())
    }

    /// Longer lines: the best lines so far (the [`Style::firsts`] best, starting from the single `actions` by `values`)
    /// each go one action deeper with every follow-up at the bot's next idle prompt, up to [`Style::depth`] actions or
    /// the deadline; an action's value becomes its best line's when that is better. With the defaults: the two best
    /// actions, each with its follow-ups.
    fn combos(&self, actions: &[Json], values: &mut [f64], me: u8, hidden: &Hidden) {
        let depth = if self.style.depth == 0 { COMBO_DEPTH } else { self.style.depth };
        let firsts = if self.style.firsts == 0 { COMBO_FIRSTS } else { self.style.firsts };
        // (the first action's index, the line, its value)
        let mut frontier: Vec<(usize, Vec<Json>, f64)> = actions.iter().enumerate().map(|(i, a)| (i, vec![a.clone()], values[i])).collect();
        for _ in 1..depth {
            if std::time::Instant::now() >= self.deadline {
                break;
            }
            frontier.sort_by(|a, b| b.2.total_cmp(&a.2));
            frontier.truncate(firsts);
            let nexts: Vec<Option<(Json, Board)>> = std::thread::scope(|scope| {
                let handles: Vec<_> = frontier.iter().map(|(_, line, _)| scope.spawn(move || self.next_idle(line, me, hidden))).collect();
                handles.into_iter().map(|h| h.join().unwrap_or(None)).collect()
            });
            let mut lines = vec![];
            for ((i, line, _), next) in frontier.iter().zip(&nexts) {
                let Some((prompt, board)) = next else { continue };
                let Some(follow) = options(prompt, board, None) else { continue };
                // The follow-up actions, not doing nothing (that line is the shorter line's own value).
                for f in follow.iter().take(follow.len() - 1).take(COMBO_FOLLOWUPS) {
                    let mut longer = line.clone();
                    longer.push(f.clone());
                    lines.push((*i, longer));
                }
            }
            if lines.is_empty() {
                break;
            }
            let found = self.values(&lines.iter().map(|(_, l)| l.clone().into()).collect::<Vec<_>>(), me, hidden);
            frontier = lines.into_iter().zip(found).map(|((i, line), v)| {
                values[i] = values[i].max(v);
                (i, line, v)
            }).collect();
        }
    }
}

/// With `YO3_BOT_TRACE=FILE`, each look-ahead decision goes to FILE: the prompt, the position's value, and each
/// option with what it came to (for tuning the bot; off by default).
fn trace(m: &Json, board: &Board, options: &[Json], values: &[f64], took: std::time::Duration) {
    let Some(path) = std::env::var_os("YO3_BOT_TRACE") else { return };
    use std::io::Write;
    let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) else { return };
    let me = &board.sides[board.me as usize];
    let them = &board.sides[1 - board.me as usize];
    let _ = writeln!(file, "prompt {} now {:.0} (lp {}/{}, hand {}/{}, monsters {}/{}) in {} ms", m, board.value(), me.lp, them.lp, me.hand,
        them.hand, me.monsters.len(), them.monsters.len(), took.as_millis());
    for (o, v) in options.iter().zip(values) {
        let _ = writeln!(file, "  {v:>10.0}  {o}");
    }
}
