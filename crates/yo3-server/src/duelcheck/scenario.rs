//! Scenario tests' harness: a duel through the real rules engine where the test plays by plan ("summon these, then
//! Synchro Summon that"; the opponent passes or has a plan of its own), with both seats' client models fed the
//! commands the translator sends and compared with the engine after every step, as the duel check does (#67).
//!
//! Decks are Konami ids and are drawn from their end: the last five cards of a main deck are the opening hand, the
//! card before them the first draw. Cards' stats come from the engine (the client model follows its updates).
//!
//! ```ignore
//! let Some(dir) = scenario::engine_dir() else { return };
//! let mut s = Scenario::start(&dir, 7, 8000, [(&deck, &[JUNK_WARRIOR]), (&[WARWOLF; 40], &[])]).unwrap();
//! s.run(&[Summon(HEDGEHOG), Summon(JUNK_SYNCHRON), SpSummon(JUNK_WARRIOR)]).unwrap();
//! assert_eq!(s.attack_of(0, JUNK_WARRIOR), Some(2300));
//! assert!(s.problems.is_empty(), "{:#?}", s.problems);
//! ```
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde_json::{Value as Json, json};

use super::ClientModel;
use crate::duel::{piles, setup};
use crate::engine::{Answer, Engine, House, Revival};
use crate::front::Deck;
use crate::ocg::{Response, battle, idle, msg};
use crate::translate::{CardStats, Translator, bot_answer};
use crate::wire::cmd;

/// A prompt without its long card lists, for an error.
fn short(p: &Json) -> String {
    let mut text = p.to_string();
    text.truncate(300);
    text
}

/// One step of the planned side's play, by Konami id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Normal Summon.
    Summon(u16),
    /// Set a monster.
    SetMonster(u16),
    /// Special Summon (Synchro, Fusion, Xyz, or a card's own procedure).
    SpSummon(u16),
    /// Set a Spell or Trap.
    SetSpell(u16),
    /// Activate an effect or a card (a Set card, one in the hand, a monster's ignition effect).
    Activate(u16),
    /// Attack with this monster (entering the Battle Phase first); the target is the engine's default answer.
    Attack(u16),
    /// Activate this card's effect named so (its description, "" for any) in the Battle Phase, entering it first:
    /// Obelisk's "Soul Energy Max".
    BattleActivate(u16, &'static str),
    /// Chain this card's effect at the first chance its team gets to (Mirror Force at an attack), or say yes when its
    /// optional trigger is asked on its own ("use this effect?").
    Chain(u16),
    /// Chain this card's effect only in answer to an attack declaration (Zero Gardna, Mirror Force): a chance of
    /// the declaring step, not one at a summon or a phase.
    ChainOnAttack(u16),
    /// Chain the first card's effect only in answer to the second card's activation (Waboku to Soul Energy Max).
    ChainTo(u16, u16),
    /// Change this monster's position: a Flip Summon for a Set one (Morphing Jar's flip).
    Reposition(u16),
    /// End the turn: the plan goes on in the next own turn.
    EndTurn,
}

/// The engine's folder: `YO3_ENGINE_DIR`, else the repository's `engine/`; None (the test skips) before engine/fetch.sh.
pub fn engine_dir() -> Option<PathBuf> {
    let dir = std::env::var_os("YO3_ENGINE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../engine"));
    if !dir.join("vendor/cardinfo.json").is_file() {
        eprintln!("engine not fetched; skipping");
        return None;
    }
    Some(dir)
}

/// The id the client knows a card by (what a scenario's spawns, decks and assertions take), from its English name, any
/// case: the game's cards (`engine/anime/cards.tsv`, one line per card of the game, in the repository) and the added ones
/// (`engine/added-cards.json`: the stand-in for a newer card, not its Konami id). Ids typed by hand went wrong; this one
/// panics, naming the candidates, when no card has the name or several do (Dark Magician's two Konami ids): give the id
/// then. Needs no game files and no fetched engine.
pub fn card(name: &str) -> u16 {
    static NAMES: std::sync::OnceLock<HashMap<String, Vec<u16>>> = std::sync::OnceLock::new();
    let names = NAMES.get_or_init(|| {
        let engine = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../engine");
        let mut names: HashMap<String, Vec<u16>> = HashMap::new();
        let table = std::fs::read_to_string(engine.join("anime/cards.tsv")).expect("engine/anime/cards.tsv");
        for line in table.lines().skip(1) {
            let mut cols = line.split('\t');
            let (Some(Ok(cid)), Some(name)) = (cols.next().map(str::parse::<u16>), cols.next()) else { continue };
            names.entry(name.to_lowercase()).or_default().push(cid);
        }
        for added in yo3_data::added::Added::load(&engine).expect("engine/added-cards.json").cards {
            names.entry(added.name.to_lowercase()).or_default().push(added.cid);
        }
        for ids in names.values_mut() {
            ids.sort_unstable();
            ids.dedup();
        }
        names
    });
    match names.get(&name.to_lowercase()).map(Vec::as_slice) {
        Some([one]) => *one,
        Some(several) => panic!("{several:?} are all named {name:?}: give the id"),
        None => panic!("no card the client has is named {name:?} (engine/anime/cards.tsv, engine/added-cards.json)"),
    }
}

/// The client's card names by id (the inverse of [`card`]'s table): what the duel's prompts for a model name cards by.
pub fn card_names() -> HashMap<u16, String> {
    let engine = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    let mut names: HashMap<u16, String> = HashMap::new();
    let table = std::fs::read_to_string(engine.join("anime/cards.tsv")).expect("engine/anime/cards.tsv");
    for line in table.lines().skip(1) {
        let mut cols = line.split('\t');
        if let (Some(Ok(cid)), Some(name)) = (cols.next().map(str::parse::<u16>), cols.next()) {
            names.insert(cid, name.to_string());
        }
    }
    for added in yo3_data::added::Added::load(&engine).expect("engine/added-cards.json").cards {
        names.insert(added.cid, added.name);
    }
    names
}

/// The engine's card type of a Konami id (its card data, asked before the duel starts), for where a spawned card is
/// kept first. The scenario's own engine answers: a second engine for it cost each scenario test an engine start.
fn engine_type(engine: &mut Engine, cid: u16) -> Option<u64> {
    engine.cards(&[(cid, "")]).ok()?.first()?["data"]["type"].as_u64()
}

/// A duel between the planned side (engine team 0, which goes first) and a passive opponent.
pub struct Scenario {
    engine: Engine,
    views: Vec<(Translator, ClientModel)>,
    answer: Answer,
    state: Json,
    steps: usize,
    /// The engine message types of the last steps (newest last), for an error to say what happened before it.
    trail: Vec<String>,
    /// An attack was declared and its battle has not been calculated yet (the chances to chain to the attack).
    attacking: bool,
    /// The card whose activation is the chain's last link, until the chain ends.
    chained: Option<u16>,
    /// Cards the planned side picks first when an effect asks it to select cards (a target, a discard): (controller, Konami id).
    prefer: Vec<(u64, u16)>,
    /// The position the planned side's position choices take when it is allowed (`pos::FACEUP_DEFENSE`...); None: the CPU's (Attack).
    position: Option<u64>,
    /// The number the planned side declares when asked, through the client's windows (`declare_number`).
    number: Option<u64>,
    /// The card a card-name declaration names (`declare_card`), by Konami id.
    card_name: Option<u16>,
    /// The options effect-option choices take, in turn (`choose_options`): their indexes, the first used first.
    options: std::collections::VecDeque<usize>,
    /// Card choices take as many of the preferred cards as they allow, not the fewest (`prefer_most`).
    most: bool,
    /// Cards whose optional triggers the default answer turns down (`decline`), by Konami id, either team's.
    declined: Vec<u16>,
    /// The client's dialogs shown for the planned side's numbers, one per step.
    pub dialogs: usize,
    /// Every prompt answered so far as (team, engine message type), oldest first.
    pub prompts: Vec<(usize, u64)>,
    /// Every difference between a seat's client model and the engine, with the seat and the step.
    pub problems: Vec<String>,
    /// A debug duel's command runs (`creating`): the translators take cards from no place as made by it.
    creating: bool,
}

/// The most engine steps a scenario takes, and the own turns an action may wait to become possible.
const MAX_STEPS: usize = 800;
const MAX_WAIT_TURNS: u32 = 8;

impl Scenario {
    /// Starts the duel: `decks` by engine team, (main deck, extra deck) in Konami ids, team 0 planned.
    pub fn start(dir: &Path, seed: u64, lp: u32, decks: [(&[u16], &[u16]); 2]) -> Result<Scenario, String> {
        Scenario::start_with(dir, House::OFFICIAL, false, seed, lp, decks, &[], vec![], &[])
    }

    /// `start` from a board: each of `field`'s cards (in its team's deck or Extra Deck, which this adds it to) moved to
    /// its place as the duel starts (`Engine::spawn_at_start`), and both seats' client models told as for any move.
    pub fn start_field(dir: &Path, seed: u64, lp: u32, decks: [(&[u16], &[u16]); 2], field: &[crate::engine::Spawn]) -> Result<Scenario, String> {
        Scenario::start_with(dir, House::OFFICIAL, false, seed, lp, decks, &[], field.to_vec(), &[])
    }

    /// `start` with hidden skills given to a team (the engine's `skills`: (team, name), as an NPC's or Destiny Draw, #71).
    pub fn start_skills(dir: &Path, seed: u64, lp: u32, decks: [(&[u16], &[u16]); 2], skills: &[(u32, String)]) -> Result<Scenario, String> {
        Scenario::start_with(dir, House::OFFICIAL, false, seed, lp, decks, skills, vec![], &[])
    }

    /// [`start_skills`](Self::start_skills) from a board, as [`start_field`](Self::start_field).
    pub fn start_skills_field(dir: &Path, seed: u64, lp: u32, decks: [(&[u16], &[u16]); 2], skills: &[(u32, String)],
        field: &[crate::engine::Spawn]) -> Result<Scenario, String> {
        Scenario::start_with(dir, House::OFFICIAL, false, seed, lp, decks, skills, field.to_vec(), &[])
    }

    /// A debug duel (#104): team 0 has the `!dev` power, and the client's card table knows `known` too, as a real
    /// server's knows every card, for the cards its commands make from nothing.
    pub fn start_dev(dir: &Path, seed: u64, lp: u32, decks: [(&[u16], &[u16]); 2], known: &[u16]) -> Result<Scenario, String> {
        Scenario::start_with(dir, House::OFFICIAL, false, seed, lp, decks, &[(0, "dev".into())], vec![], known)
    }

    /// `start_field` with the anime card versions on.
    pub fn start_anime_field(dir: &Path, seed: u64, lp: u32, decks: [(&[u16], &[u16]); 2], field: &[crate::engine::Spawn]) -> Result<Scenario, String> {
        Scenario::start_with(dir, House::OFFICIAL, true, seed, lp, decks, &[], field.to_vec(), &[])
    }

    /// `start` with the anime card versions on (the `anime-cards` setting): the reviewed cards play by their anime effects.
    pub fn start_anime(dir: &Path, seed: u64, lp: u32, decks: [(&[u16], &[u16]); 2]) -> Result<Scenario, String> {
        Scenario::start_with(dir, House::OFFICIAL, true, seed, lp, decks, &[], vec![], &[])
    }

    /// `start_field` (`start_anime_field` with `anime`) playing by the `revival-rule` house rule `revival`.
    pub fn start_rule(dir: &Path, revival: Revival, anime: bool, seed: u64, lp: u32, decks: [(&[u16], &[u16]); 2],
        field: &[crate::engine::Spawn]) -> Result<Scenario, String> {
        Scenario::start_with(dir, House { revival, ..House::OFFICIAL }, anime, seed, lp, decks, &[], field.to_vec(), &[])
    }

    /// `start_rule` playing by the house rules `house` (the `face-up-defense-summons` setting beside the revival rule).
    pub fn start_house(dir: &Path, house: House, anime: bool, seed: u64, lp: u32, decks: [(&[u16], &[u16]); 2],
        field: &[crate::engine::Spawn]) -> Result<Scenario, String> {
        Scenario::start_with(dir, house, anime, seed, lp, decks, &[], field.to_vec(), &[])
    }

    #[allow(clippy::too_many_arguments, reason = "The private constructor behind the public start_* ones.")]
    fn start_with(dir: &Path, house: House, anime: bool, seed: u64, lp: u32, decks: [(&[u16], &[u16]); 2], skills: &[(u32, String)],
        field: Vec<crate::engine::Spawn>, known: &[u16]) -> Result<Scenario, String> {
        let mut engine = Engine::start_house(dir, anime, house).map_err(|e| format!("engine: {e}"))?;
        // The spawned cards are deck cards first: `extra` lists the Extra Deck's, the engine knows which is which.
        let mut owned: [(Vec<u16>, Vec<u16>); 2] = [(decks[0].0.to_vec(), decks[0].1.to_vec()), (decks[1].0.to_vec(), decks[1].1.to_vec())];
        if !field.is_empty() {
            // By the versions this duel plays: the anime Five-Headed Dragon is a Ritual Monster, in the Main Deck.
            for s in &field {
                let extra = engine_type(&mut engine, s.cid).is_some_and(|t| t & (0x40 | 0x2000 | 0x80_0000) != 0);
                let deck = &mut owned[s.team as usize & 1];
                if extra { deck.1.push(s.cid) } else { deck.0.insert(0, s.cid) }
            }
            engine.spawn_at_start(field);
        }
        let decks: [(&[u16], &[u16]); 2] = [(&owned[0].0, &owned[0].1), (&owned[1].0, &owned[1].1)];
        if anime && !engine.anime_on().map_err(|e| format!("engine: {e}"))? {
            return Err("the anime card versions are not available: engine/fetch.sh and engine/anime-cards.json".into());
        }
        let all: Vec<u16> = {
            let mut v: Vec<u16> = decks.iter().flat_map(|(m, e)| m.iter().chain(e.iter())).chain(known).copied().collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        let list: Vec<(u16, &str)> = all.iter().map(|&c| (c, "")).collect();
        let data = engine.cards(&list).map_err(|e| format!("engine: {e}"))?;
        const TYPE_TUNER: u64 = 0x1000;
        let tuners: HashSet<u16> =
            all.iter().zip(&data).filter(|(_, d)| d["data"]["type"].as_u64().is_some_and(|t| t & TYPE_TUNER != 0)).map(|(c, _)| *c).collect();
        let mut cards: HashMap<u16, CardStats> = all.iter().map(|&c| (c, CardStats { cid: c, ..CardStats::default() })).collect();
        // The client's token cards (Doppel Token, Sheep Tokens...), as a real duel's card table has them: found by Konami id
        // or by name. Every scenario has them, the game's cards' tokens as much as the anime cards'.
        let tokens = {
            let (rows, names) = super::selfplay::client_tokens(dir)?;
            cards.extend(rows);
            names
        };
        let views = (0..2)
            .map(|seat| {
                let (mine, theirs) = (decks[seat], decks[1 - seat]);
                let (mut translator, mut table) = Translator::against_player(seat as u32, [mine.0, theirs.0], cards.clone());
                translator.tokens(tokens.clone());
                translator.tuners(tuners.clone());
                table.extend(translator.extra_decks([mine.1, theirs.1]));
                let mut model = ClientModel::new(seat as u32, cards.clone());
                let deck = |(main, extra): (&[u16], &[u16])| Deck { id: 0, name: String::new(), main: main.to_vec(), extra: extra.to_vec(), side: vec![], protector: 0 };
                let mut opening = vec![setup(seat as u32, &deck(mine), &deck(theirs))];
                opening.extend(table);
                opening.extend(translator.opening(lp));
                opening.extend(piles());
                model.apply_all(&opening);
                (translator, model)
            })
            .collect();
        let answer = engine.new_duel_with(seed, lp, decks, &HashMap::new(), skills).map_err(|e| format!("engine: {e}"))?;
        let mut s = Scenario { engine, views, answer, state: Json::Null, steps: 0, trail: vec![], attacking: false, chained: None, prefer: vec![], position: None, number: None, card_name: None, options: Default::default(), most: false, declined: vec![], dialogs: 0, prompts: vec![], problems: vec![], creating: false };
        s.observe()?;
        Ok(s)
    }

    /// Feeds the last answer to both seats and compares them with the engine.
    fn observe(&mut self) -> Result<(), String> {
        if !self.answer.errors.is_empty() {
            return Err(format!("step {}: the engine reported {:?}", self.steps, self.answer.errors));
        }
        for m in &self.answer.messages {
            match m["type"].as_u64() {
                Some(msg::ATTACK) => self.attacking = true,
                Some(msg::CHAINING) => self.chained = m["cid"].as_u64().map(|c| c as u16),
                Some(msg::CHAIN_END) => self.chained = None,
                Some(msg::BATTLE) | Some(msg::ATTACK_DISABLED) | Some(msg::DAMAGE_STEP_END) | Some(msg::NEW_PHASE) => self.attacking = false,
                _ => {}
            }
        }
        let kinds: Vec<String> = self.answer.messages.iter().map(|m| m["type"].to_string()).collect();
        self.trail.push(format!("{}: {}", self.steps, kinds.join(" ")));
        if self.trail.len() > 12 {
            self.trail.remove(0);
        }
        self.state = self.engine.state().map_err(|e| format!("engine state: {e}"))?;
        for (seat, (translator, model)) in self.views.iter_mut().enumerate() {
            translator.creating(self.creating);
            model.observe_engine(&self.answer.messages);
            model.apply_all(&translator.events(&self.answer.messages));
            for problem in model.check(&self.state) {
                self.problems.push(format!("seat {seat}, step {}: {problem}", self.steps));
            }
        }
        Ok(())
    }

    /// Whether a debug duel's command runs (#104, `devduel::Runner::running`) for the next steps.
    pub fn creating(&mut self, on: bool) {
        self.creating = on;
    }

    /// Answers the current prompt and observes the result.
    pub fn respond(&mut self, response: Json) -> Result<(), String> {
        if self.answer.status != "await" {
            return Err(format!("the duel is over ({}) at step {}", self.answer.status, self.steps));
        }
        self.steps += 1;
        let asked = self.prompt();
        self.prompts.push((asked["player"].as_u64().unwrap_or(0) as usize & 1, asked["type"].as_u64().unwrap_or(0)));
        if self.steps > MAX_STEPS {
            return Err(format!("no end after {MAX_STEPS} steps"));
        }
        self.answer = self.engine.respond(response).map_err(|e| format!("engine: {e}"))?;
        self.observe()
    }

    /// A line for an error: the cards in each team's hand and the engine message types of the last steps.
    pub fn context(&self) -> String {
        let cids = |t: usize, place: &str| -> Vec<u64> {
            self.state[t][place].as_array().map_or(vec![], |h| h.iter().filter_map(|c| c["cid"].as_u64()).collect())
        };
        let teams: Vec<String> = (0..2)
            .map(|t| {
                let [h, m, st, g, r] = ["hand", "mzone", "szone", "grave", "removed"].map(|p| cids(t, p));
                format!("team {t}: LP {}, hand {h:?}, monsters {m:?}, spells {st:?}, grave {g:?}, banished {r:?}", self.lp(t))
            })
            .collect();
        format!("{}\nmessage types of the last steps: [{}]", teams.join("\n"), self.trail.join(" | "))
    }

    /// The duel bot's answer to the prompt (the engine's `think` with `style`), without playing it.
    pub fn think(&mut self, style: Json) -> Result<Json, String> {
        self.engine.think(style).map_err(|e| e.to_string())
    }

    /// A brain's answer to the prompt (`Brain::decide` on this duel's engine), without playing it.
    pub fn decide(&mut self, brain: &mut dyn crate::mind::Brain) -> Result<Json, String> {
        let prompt = self.prompt().clone();
        brain.decide(&mut self.engine, &prompt).map_err(|e| e.to_string())
    }

    /// [`think`](Self::think) and what the bot's look-ahead tried (`"explain": true`).
    pub fn think_explained(&mut self, style: Json) -> Result<(Json, crate::engine::Explained), String> {
        self.engine.think_explained(style).map_err(|e| e.to_string())
    }

    /// The engine's last message: the prompt waiting for an answer.
    pub fn prompt(&self) -> &Json {
        self.answer.messages.last().unwrap_or(&Json::Null)
    }

    /// The engine's messages of the last step.
    pub fn messages(&self) -> &[Json] {
        &self.answer.messages
    }

    /// The engine's field (`state` op): per team, `mzone`, `szone`, `hand`, `grave`... with each card's stats.
    pub fn state(&self) -> &Json {
        &self.state
    }

    /// The first monster with this Konami id in a team's Monster Zones.
    pub fn monster(&self, team: usize, cid: u16) -> Option<&Json> {
        self.state[team]["mzone"].as_array()?.iter().find(|c| c["cid"] == cid)
    }

    /// That monster's current ATK.
    pub fn attack_of(&self, team: usize, cid: u16) -> Option<i64> {
        self.monster(team, cid)?["attack"].as_i64()
    }

    /// How many cards with this Konami id a team has in a place (`grave`, `hand`, `szone`, `removed`...). Not the Deck:
    /// the state gives only its size (`state()[team]["deck"]`), so a Deck count is always 0.
    pub fn count(&self, team: usize, place: &str, cid: u16) -> usize {
        self.state[team][place].as_array().map_or(0, |cards| cards.iter().filter(|c| c["cid"] == cid).count())
    }

    /// A team's Life Points.
    pub fn lp(&self, team: usize) -> i64 {
        self.state[team]["lp"].as_i64().unwrap_or(-1)
    }

    /// A monster's position on the field (`pos`: 1 face-up Attack, 4 face-up Defense, 8 face-down Defense).
    pub fn position_of(&self, team: usize, cid: u16) -> Option<u64> {
        self.monster(team, cid)?["position"].as_u64()
    }

    /// A monster's current Level.
    pub fn level_of(&self, team: usize, cid: u16) -> Option<u64> {
        self.monster(team, cid)?["level"].as_u64()
    }

    /// The hover markers seat `seat`'s client holds: (source place, target place, marker type), places as the
    /// client's `player | zone << 8` (its own side 0).
    pub fn markers(&self, seat: usize) -> &[(u32, u32, u32)] {
        self.views[seat].1.relations()
    }

    /// Every turn count seat `seat`'s client was given on a field card (0x25), in order: (place as the client's
    /// `player | zone << 8`, count).
    pub fn turn_counts(&self, seat: usize) -> &[(u32, u32)] {
        self.views[seat].1.turn_counts()
    }

    /// The other side's cards seat `seat`'s client can see: held face up in the hand, and Set on the field with a name
    /// (Konami ids).
    pub fn seen_cards(&self, seat: usize) -> (Vec<u16>, Vec<u16>) {
        self.views[seat].1.seen_cards()
    }

    /// The table place of the card each off-field count popped up on, on seat `seat`'s client.
    pub fn popups(&self, seat: usize) -> &[u32] {
        self.views[seat].1.popups()
    }

    /// Card choices (targets, discards, Tributes) take these cards first, (controller, Konami id), when they are on offer:
    /// "Brionac returns the opponent's monster, not itself". Either team's choices; the default answer fills the rest.
    pub fn prefer(&mut self, picks: &[(usize, u16)]) {
        self.prefer = picks.iter().map(|&(team, cid)| (team as u64, cid)).collect();
    }

    /// Position choices (a Special Summon that lets its player pick) take this position when it is allowed, for every
    /// player; `None` goes back to the CPU's choice (face-up Attack).
    pub fn prefer_position(&mut self, position: Option<u64>) {
        self.position = position;
    }

    /// Number declarations (Wall of Revealing Light's LP, Star Blast's) are answered the way a player does: through the
    /// translator's windows for that seat, their Select dialogs narrowed step by step to this number (the label whose
    /// range holds it) or the number dialog set to it, the client's model fed every window. `None`: the CPU's answer.
    pub fn declare_number(&mut self, number: Option<u64>) {
        self.number = number;
    }

    /// Card-name declarations (Lullaby of Obedience, Goddess Urd's Verdict) name this card, by Konami id, when it is
    /// among the names the declaration allows; `None`: the CPU's (the first allowed).
    pub fn declare_card(&mut self, cid: Option<u16>) {
        self.card_name = cid;
    }

    /// Effect-option choices ("Select effect to activate": Maiden in Love's counter or control, Eye of Illusion's three)
    /// take these indexes in turn, one per choice, the first first; a choice past them gets the CPU's (the first option).
    pub fn choose_options(&mut self, indexes: &[usize]) {
        self.options = indexes.iter().copied().collect();
    }

    /// The default answer ([`pass`](Self::pass)) says no to "use this effect?" for these cards' optional triggers, either
    /// team's (the CPU says yes to every one; a chance to chain it already passes). The plan's `Chain` actions still use
    /// them. A test of what happens when an optional trigger is not used: Dark Alligator's search left alone.
    pub fn decline(&mut self, cids: &[u16]) {
        self.declined = cids.to_vec();
    }

    /// Card choices take as many of the preferred cards ([`prefer`](Self::prefer)) as they allow, up to their maximum,
    /// not the fewest: "up to 2", "any number" (Assault Dog's Dogs, D Cubed's discards).
    pub fn prefer_most(&mut self, most: bool) {
        self.most = most;
    }

    /// The pending prompt through the translator's windows for `seat`, as the client gets them: the messages (the client's
    /// model fed them and checked), or None when the translator answers by itself.
    /// The lines the translator left for `seat`'s chat window since the last call (`Translator::take_notes`).
    pub fn notes(&mut self, seat: usize) -> Vec<String> {
        self.views[seat].0.take_notes()
    }

    /// Gives both seats' translators the cards' English names, for the chat lines that name a card.
    pub fn name_cards(&mut self) {
        let names = std::sync::Arc::new(card_names());
        for (translator, _) in &mut self.views {
            translator.card_names = names.clone();
        }
    }

    pub fn windows(&mut self, seat: usize) -> Option<Vec<yo3_proto::Message>> {
        let p = self.prompt().clone();
        let (translator, model) = &mut self.views[seat];
        let crate::translate::Prompt::Client(out) = translator.prompt(&p) else { return None };
        model.apply_all(&out);
        for problem in model.check(&self.state) {
            self.problems.push(format!("seat {seat}, step {}: {problem}", self.steps));
        }
        Some(out)
    }

    /// The answer the translator gives `seat`'s pending prompt by itself (no window for the player), or None when it
    /// asks the player.
    pub fn own_answer(&mut self, seat: usize) -> Option<Json> {
        let p = self.prompt().clone();
        match self.views[seat].0.prompt(&p) {
            crate::translate::Prompt::Answer(a) => Some(a),
            _ => None,
        }
    }

    /// The card list of a choice `windows` opened for `seat` to pick by clicks (`Translator::list_instead`, as shown
    /// where clicks can't pick; the field's right-click opened it before 2026-12-11): its messages (the client's model fed
    /// them and checked), or None.
    pub fn card_list(&mut self, seat: usize) -> Option<Vec<yo3_proto::Message>> {
        let (translator, model) = &mut self.views[seat];
        let crate::translate::Prompt::Client(out) = translator.list_instead()? else { return None };
        model.apply_all(&out);
        for problem in model.check(&self.state) {
            self.problems.push(format!("seat {seat}, step {}: {problem}", self.steps));
        }
        Some(out)
    }

    /// A Confirm click (bit 11) on the card at `zone`/`index` of `player`'s side as the client sends it (a field card from
    /// its own slot, index 0; a hand card at zone 11, its index; a pile at index 0), on the windows `windows` opened for
    /// `seat`: an answer goes to the engine (Ok(None)), else the messages the click brought (fed to the client's model).
    pub fn click(&mut self, seat: usize, player: u32, zone: u32, index: u32) -> Result<Option<Vec<yo3_proto::Message>>, String> {
        let command = crate::duel::CardCommand { command: crate::wire::menu::CONFIRM, player, zone, index };
        let (translator, model) = &mut self.views[seat];
        match translator.command(command) {
            Some(crate::translate::Prompt::Answer(a)) => self.respond(a).map(|_| None),
            Some(crate::translate::Prompt::Client(out)) => {
                model.apply_all(&out);
                for problem in model.check(&self.state) {
                    self.problems.push(format!("seat {seat}, step {}: {problem}", self.steps));
                }
                Ok(Some(out))
            }
            None => Err(format!("the click on player {player} zone {zone} index {index} was not taken")),
        }
    }

    /// Answers the pending prompt the way the client does: `picks` in the card list (indexes), then the dialog's `result`
    /// (a Yes/No's 1 or 0, a list's pick count); the translator's answer goes to the engine.
    pub fn answer_in_windows(&mut self, seat: usize, picks: &[u32], result: u32) -> Result<(), String> {
        let translator = &mut self.views[seat].0;
        for &i in picks {
            translator.pick(i);
        }
        match translator.dialog_result(result) {
            Some(crate::translate::Prompt::Answer(a)) => self.respond(a),
            _ => Err("the window's result was not an answer".into()),
        }
    }

    /// The answer to the number question now pending, played through the translator's windows.
    fn number_through_windows(&mut self, target: u64) -> Result<Json, String> {
        let p = self.prompt().clone();
        let seat = p["player"].as_u64().unwrap_or(0) as usize & 1;
        let texts_of = |out: &[yo3_proto::Message]| -> HashMap<u32, String> {
            out.iter()
                .filter(|m| m.get("duelRequestName") == Some(&yo3_proto::Value::U32(0x7A12)))
                .filter_map(|m| Some((0x3F00 + m.get("slot")?.as_u32()?, m.get("text")?.as_str()?)))
                .collect()
        };
        let (translator, model) = &mut self.views[seat];
        let mut shown = translator.prompt(&p);
        for _ in 0..16 {
            let crate::translate::Prompt::Client(out) = shown else {
                let crate::translate::Prompt::Answer(a) = shown else { unreachable!() };
                return Ok(a);
            };
            self.dialogs += 1;
            model.apply_all(&out);
            for problem in model.check(&self.state) {
                self.problems.push(format!("seat {seat}, step {}: {problem}", self.steps));
            }
            let int = |m: &yo3_proto::Message, k: &str| m.get(k).and_then(yo3_proto::Value::as_u32).unwrap_or(0);
            let texts = texts_of(&out);
            let dialog = out.iter().rev().find(|m| int(m, "id") == cmd::DIALOG).ok_or("no dialog in the window")?;
            let result = if int(dialog, "param1") == crate::wire::dialog::NUMBER {
                // The number dialog: max << 24 | step << 20 | min << 16 | format, the number in its unit.
                let format = int(dialog, "param3") & 0xFFFF;
                let unit = match format { 302 => 1000, 303 => 100, _ => 1 };
                (target / unit) as u32
            } else {
                let ids: Vec<u32> = out.iter().filter(|m| int(m, "id") == cmd::LIST_VALUES).flat_map(|m| (1..=4).map(move |i| m.get(&format!("param{i}")).and_then(yo3_proto::Value::as_u32).unwrap_or(0))).filter(|&v| v != 0).map(|v| v & 0x7FFF).collect();
                let holds = |label: &str| {
                    let (lo, hi) = label.split_once('-').unwrap_or((label, label));
                    matches!((lo.parse::<u64>(), hi.parse::<u64>()), (Ok(lo), Ok(hi)) if (lo..=hi).contains(&target))
                };
                ids.iter().position(|id| texts.get(id).is_some_and(|t| holds(t))).ok_or_else(|| format!("{target} is in none of the labels {texts:?}"))? as u32
            };
            shown = translator.dialog_result(result).ok_or("the window's result was not taken")?;
        }
        Err(format!("{target} took more than 16 windows"))
    }

    /// The preferred cards among a card choice's options: as many as it needs, None when it offers too few of them.
    fn preferred(&mut self, p: &Json) -> Option<Json> {
        use crate::ocg::message::Ask;
        match Ask::lenient(p) {
            Ok(Some(Ask::CardName(a))) => {
                let cid = self.card_name?;
                return a.fits.contains(&(cid as u64)).then(|| Response::CardName(cid as u64).json());
            }
            Ok(Some(Ask::Option(o))) => {
                let i = *self.options.front()?;
                if i >= o.options.len() {
                    return None;
                }
                self.options.pop_front();
                return Some(Response::Option(i).json());
            }
            Ok(Some(Ask::UnselectCard(u))) if self.most => {
                // One card at a time: the next preferred card on offer, then finish once nothing preferred is left.
                let next = self.prefer.iter().find_map(|&(team, cid)| u.select_cards.iter().position(|s| s.controller == team && s.cid == Some(cid as u64)));
                return match next {
                    Some(i) => Some(Response::UnselectCard(Some(i)).json()),
                    None if u.can_finish => Some(Response::UnselectCard(None).json()),
                    None => None,
                };
            }
            _ => {}
        }
        let Ok(Some(Ask::Card(c) | Ask::Tribute(c))) = Ask::lenient(p) else { return None };
        let tribute = p["type"] == msg::SELECT_TRIBUTE;
        let fewest = c.min.max(1) as usize;
        let want = if self.most { (c.max as usize).max(fewest) } else { fewest };
        let mut picks: Vec<usize> = vec![];
        for &(team, cid) in &self.prefer {
            for (i, s) in c.selects.iter().enumerate() {
                if s.controller == team && s.cid == Some(cid as u64) && !picks.contains(&i) && picks.len() < want {
                    picks.push(i);
                }
            }
        }
        (picks.len() >= fewest).then(|| Response::cards(if tribute { crate::ocg::resp::TRIBUTE } else { crate::ocg::resp::CARD }, Some(picks)).json())
    }

    /// The default answer: the opponent and the planned side between actions pass (end the turn from the Main Phase,
    /// leave the Battle Phase), every other prompt gets the CPU's answer.
    pub fn pass(&mut self) -> Result<(), String> {
        let p = self.prompt();
        // A turn that can't end yet (a monster that must attack: Maiden in Love's "must attack this card") goes to the
        // Battle Phase and attacks with the first monster that can, as the client's greyed-out End Phase leaves a player.
        let response = if p["type"] == msg::SELECT_IDLECMD && p["to_ep"] == false && p["to_bp"] == true {
            json!({"type": 1, "action": idle::TO_BP, "index": null})
        } else if p["type"] == msg::SELECT_IDLECMD {
            json!({"type": 1, "action": idle::TO_EP, "index": null})
        } else if p["type"] == msg::SELECT_BATTLECMD && p["to_ep"] == false {
            match p["attacks"].as_array().is_some_and(|a| !a.is_empty()) {
                true => json!({"type": 1, "action": battle::ATTACK, "index": 0}),
                false => json!({"type": 1, "action": battle::TO_M2, "index": null}),
            }
        } else if p["type"] == msg::SELECT_BATTLECMD {
            json!({"type": 1, "action": battle::TO_EP, "index": null})
        } else if let (Some(wanted), Ok(Some(crate::ocg::message::Ask::Position(q)))) = (self.position, crate::ocg::message::Ask::lenient(p))
            && q.positions & wanted != 0
        {
            Response::Position(wanted).json()
        } else if let (Some(number), Ok(Some(crate::ocg::message::Ask::Number(_)))) = (self.number, crate::ocg::message::Ask::lenient(p)) {
            self.number_through_windows(number)?
        } else if p["type"] == msg::SELECT_EFFECTYN && p["cid"].as_u64().is_some_and(|c| self.declined.contains(&(c as u16))) {
            Response::yes(crate::ocg::resp::EFFECTYN, false).json()
        } else {
            let p = p.clone();
            self.preferred(&p).unwrap_or_else(|| bot_answer(&p))
        };
        self.respond(response)
    }

    /// Plays the plan in order on the planned side's idle prompts: an action not possible yet ends the turn and waits
    /// for the next own turn (a Normal Summon a turn), at most a few turns. Returns at the first settled idle prompt
    /// after the last action, when its effects have resolved.
    pub fn run(&mut self, plan: &[Action]) -> Result<(), String> {
        self.run_both([plan, &[]])
    }

    /// [`run`](Self::run) with a plan for each team (team 1 goes second): each team's actions happen on its own
    /// prompts, in order. Returns at the first idle prompt after both plans are done.
    pub fn run_both(&mut self, plans: [&[Action]; 2]) -> Result<(), String> {
        self.play(plans, None)
    }

    /// [`run`](Self::run) that stops at the first prompt `until` holds for (after the plan is done or not), with the
    /// prompt left unanswered: to answer it through the client's windows ([`windows`](Self::windows)).
    pub fn run_to(&mut self, plan: &[Action], until: impl Fn(&Json) -> bool) -> Result<(), String> {
        self.play([plan, &[]], Some(&until))
    }

    /// [`run_to`](Self::run_to) with a plan for each team, as [`run_both`](Self::run_both).
    pub fn run_both_to(&mut self, plans: [&[Action]; 2], until: impl Fn(&Json) -> bool) -> Result<(), String> {
        self.play(plans, Some(&until))
    }

    fn play(&mut self, plans: [&[Action]; 2], until: Option<&dyn Fn(&Json) -> bool>) -> Result<(), String> {
        let mut next = [0usize; 2];
        let mut waited = [0u32; 2];
        loop {
            let p = self.prompt().clone();
            if until.is_some_and(|until| until(&p)) {
                return Ok(());
            }
            let team = p["player"].as_u64().unwrap_or(0) as usize & 1;
            let kind = p["type"].as_u64().unwrap_or(0);
            let done = next[0] == plans[0].len() && next[1] == plans[1].len();
            if done && (kind == msg::SELECT_IDLECMD || kind == msg::SELECT_BATTLECMD) {
                return Ok(());
            }
            let action = plans[team].get(next[team]).copied();
            let found = |list: &str, cid: u16| p[list].as_array().and_then(|v| v.iter().position(|c| c["cid"] == cid));
            if kind == msg::SELECT_IDLECMD {
                let choice = match action {
                    Some(Action::Summon(c)) => found("summons", c).map(|i| (idle::SUMMON, i)),
                    Some(Action::SetMonster(c)) => found("monster_sets", c).map(|i| (idle::MONSTER_SET, i)),
                    Some(Action::SpSummon(c)) => found("special_summons", c).map(|i| (idle::SPSUMMON, i)),
                    Some(Action::SetSpell(c)) => found("spell_sets", c).map(|i| (idle::SPELL_SET, i)),
                    Some(Action::Activate(c)) => found("activates", c).map(|i| (idle::ACTIVATE, i)),
                    Some(Action::Reposition(c)) => found("pos_changes", c).map(|i| (idle::REPOS, i)),
                    Some(Action::Attack(_) | Action::BattleActivate(..)) if p["to_bp"] == true => {
                        // Into the Battle Phase; the attack is chosen at its prompt below.
                        self.respond(json!({"type": 1, "action": idle::TO_BP, "index": null}))?;
                        continue;
                    }
                    _ => None,
                };
                match (choice, action) {
                    (Some((act, index)), _) => {
                        next[team] += 1;
                        waited[team] = 0;
                        self.respond(json!({"type": 1, "action": act, "index": index}))?;
                    }
                    (None, Some(Action::EndTurn)) => {
                        next[team] += 1;
                        self.pass()?;
                    }
                    (None, Some(action)) => {
                        waited[team] += 1;
                        if waited[team] > MAX_WAIT_TURNS {
                            return Err(format!("team {team}: {action:?} never became possible: {}\n{}", short(&p), self.context()));
                        }
                        self.pass()?;
                    }
                    (None, None) => self.pass()?,
                }
            } else if kind == msg::SELECT_BATTLECMD {
                match action {
                    Some(Action::Attack(c)) => {
                        let i = p["attacks"].as_array().and_then(|v| v.iter().position(|a| a["cid"] == c));
                        let Some(i) = i else { return Err(format!("team {team}: {c} can't attack: {}\n{}", short(&p), self.context())) };
                        next[team] += 1;
                        self.respond(json!({"type": 1, "action": battle::ATTACK, "index": i}))?;
                    }
                    Some(Action::BattleActivate(c, name)) => {
                        let named = |a: &Json| a["cid"] == c && (name.is_empty() || a["description_text"] == name);
                        let i = p["chains"].as_array().and_then(|v| v.iter().position(named));
                        let Some(i) = i else { return Err(format!("team {team}: {c} can't activate: {}\n{}", short(&p), self.context())) };
                        next[team] += 1;
                        self.respond(json!({"type": 1, "action": battle::CHAIN, "index": i}))?;
                    }
                    _ if p["to_m2"] == false => self.pass()?, // a monster that must attack: pass attacks with it
                    _ => self.respond(json!({"type": 1, "action": battle::TO_M2, "index": null}))?,
                }
            } else if let (true, Some(Action::ChainOnAttack(c))) = (kind == msg::SELECT_CHAIN, action)
                && self.attacking
                && let Some(i) = found("selects", c)
            {
                next[team] += 1;
                self.respond(Response::Chain(Some(i)).json())?;
            } else if let (true, Some(Action::ChainTo(c, on))) = (kind == msg::SELECT_CHAIN, action)
                && self.chained == Some(on)
                && let Some(i) = found("selects", c)
            {
                next[team] += 1;
                self.respond(Response::Chain(Some(i)).json())?;
            } else if let (true, Some(Action::Chain(c))) = (kind == msg::SELECT_CHAIN, action)
                && let Some(i) = found("selects", c)
            {
                next[team] += 1;
                self.respond(Response::Chain(Some(i)).json())?;
            } else if let (true, Some(Action::Chain(c))) = (kind == msg::SELECT_EFFECTYN, action)
                && p["cid"] == c
            {
                // A single optional trigger is asked as "use this effect?": yes.
                next[team] += 1;
                self.respond(Response::yes(crate::ocg::resp::EFFECTYN, true).json())?;
            } else {
                self.pass()?;
            }
        }
    }
}
