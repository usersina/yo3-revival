//! Translator between the rules engine (ocgcore messages, see `engine.rs`) and the client's duel stream
//! (engine commands, command maps; see "Duel connection" in `docs/protocol.md`).
//!
//! Players: the engine's team 0 goes first; the client's engine players are 0 (the client) and 1 (the CPU).
//! The server mirrors every zone of each side as client uids with their CARD_Prop rows, in the client's zone
//! numbering: field slots 0-4 (monsters), 5-9 (Spells/Traps), 10 (Field Spell), each holding one card at index 0;
//! then the lists hand 0xB, extra 0xC, deck 0xD, graveyard 0xE, banished 0xF. The client's deck is a face-down
//! bag, so a card leaving it is any deck card with that card's id.
use std::collections::{HashMap, HashSet};

use serde_json::{Value as Json, json};
use yo3_proto::{Message, Value};

use crate::card_options::CARD_OPTION_LABELS;
use crate::duel::{CLIENT, CPU, CardCommand, ClientRequest, TEXT_IDS, TEXT_SLOTS, command, command_data, text_message};
use crate::ocg::message::{Announce, AnnounceCard, Ask, Attack, Battle, Chaining, Coded, Confirm, Counter, DeckTop, Event, Field, FieldDisabled, Link, Loc, Move, PublicCard, Shuffle, ShuffleSet, Swap, SwapGraveDeck, SelectCard, SelectChain, SelectOption, SelectPlace, SelectPosition, SelectSum, SelectUnselectCard, TurnCount};
use crate::ocg::{Response, battle, hint, hintmsg, idle, loc, msg, pos, reason, resp};
use crate::wire::{Cmd, INFINITY_FROM, OPEN, LP_BEYOND, LP_SHOWN_MAX, shown_lp, Place, SURRENDERED, SURRENDER_TURN, Target, cmd, dialog, entry, flag, list, menu, mode, move_place, result, table_place, text, zone};

mod answers;
pub(crate) mod chain_field;
use chain_field::ChainStep;
mod cpu;
mod events;
mod field_picks;
use field_picks::card_done;
mod moves;
mod prompts;
mod reach;
mod texts;

use cpu::*;
pub(crate) use cpu::cpu_answer;
use moves::*;
use texts::*;
pub use answers::surrender_commands;
pub use cpu::{Repeats, bot_answer, bot_response};
pub use moves::settle_positions;
pub use prompts::echo_line;

/// An engine message as the struct the server reads it as (`yo3_ocg::message`). The duel check fails a duel whose
/// messages don't fit; here one that doesn't is warned about and read as empty.
fn typed<T: serde::de::DeserializeOwned + serde::Serialize + Default>(m: &Json) -> T {
    crate::ocg::message::lenient(m).unwrap_or_else(|e| {
        tracing::warn!("engine message doesn't fit its struct: {e} in {m}");
        T::default()
    })
}

/// A command prompt's menu lists and its response type: the battle's, else the idle one's.
fn command_lists(ask: &Ask) -> (Lists, u64) {
    match ask {
        Ask::BattleCmd(_) => (&BATTLE_LISTS, resp::BATTLECMD),
        _ => (&IDLE_LISTS, resp::IDLECMD),
    }
}

/// The cards of a command prompt's list, by the name `IDLE_LISTS` and `BATTLE_LISTS` give it, in the engine's order,
/// each with its effect's description (0 for a summon, Set or attack).
fn command_list<'a>(ask: &'a Ask, list: &str) -> Vec<(&'a Loc, u64)> {
    let plain = |cards: &'a [Loc]| cards.iter().map(|l| (l, 0)).collect();
    let effects = |cards: &'a [crate::ocg::message::Effect]| cards.iter().map(|e| (&e.loc, e.description)).collect();
    match (ask, list) {
        (Ask::IdleCmd(p), "summons") => plain(&p.summons),
        (Ask::IdleCmd(p), "special_summons") => plain(&p.special_summons),
        (Ask::IdleCmd(p), "pos_changes") => plain(&p.pos_changes),
        (Ask::IdleCmd(p), "monster_sets") => plain(&p.monster_sets),
        (Ask::IdleCmd(p), "spell_sets") => plain(&p.spell_sets),
        (Ask::IdleCmd(p), "activates") => effects(&p.activates),
        (Ask::BattleCmd(p), "attacks") => p.attacks.iter().map(|a| (&a.loc, 0)).collect(),
        (Ask::BattleCmd(p), "chains") => effects(&p.chains),
        _ => vec![],
    }
}

/// A card list's cards, in the engine's order, and how many picks it takes: `min` to `max`, none when the player may
/// back out of it.
pub(super) struct CardList {
    pub(super) selects: Vec<Loc>,
    pub(super) min: u64,
    pub(super) max: u64,
    pub(super) cancelable: bool,
    /// An order of all its cards, not a choice: the connection DLL starts it complete, to drag the cards about.
    pub(super) ordered: bool,
}

impl CardList {
    /// MSG_SELECT_CHAIN's cards, one pick; one the player may back out of unless the chain is forced.
    fn chain(m: &Json) -> CardList {
        let c: SelectChain = typed(m);
        CardList { selects: c.selects.into_iter().map(|e| e.loc).collect(), min: 1, max: 1, cancelable: !c.forced, ordered: false }
    }
}


/// What a window's chain question may hold, which decides whether the default Activation Message may answer it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChainWindow {
    /// A phase's own window (the core's PhaseEvent): its optional triggers ("During the End Phase: you can...") come in
    /// the chain question with any other card that could be activated, counted in spe_count. It must show (#53).
    Phase,
    /// A step's window (the core's PointEvent or QuickEffect): what happened there (a monster destroyed by battle, the
    /// turn's start) may be what a card responds to (Time Machine, Rope of Life), counted in spe_count. It must show.
    Step,
    /// A window the core opens for the cards that can be activated at any time and are timed to it (SetHintTiming): the
    /// Main Phase's end, the Battle Step and its end. Nothing happened there to respond to, so it is the game's "phase"
    /// question, which the default Activation Message (Semi Auto Cancel) answers No to by itself.
    FreeChain,
}

/// Every window the core marks with MSG_HINT HINT_EVENT (processor.cpp), by its value. A value the core sends that isn't
/// here fails `the_cores_chain_windows_are_all_classified` and the duel check, until it is classified.
pub const CHAIN_WINDOWS: [(u64, &str, ChainWindow); 15] = [
    (20, "Draw Phase", ChainWindow::Phase),
    (21, "Standby Phase", ChainWindow::Phase),
    (25, "Battle Phase's end", ChainWindow::Phase),
    (26, "End Phase", ChainWindow::Phase),
    (28, "Battle Phase's start", ChainWindow::Phase),
    (23, "Main Phase's end", ChainWindow::FreeChain),
    (24, "Battle Step", ChainWindow::FreeChain),
    (27, "turn's start", ChainWindow::Step),
    (29, "battle step's end", ChainWindow::FreeChain),
    (40, "Damage Step's start", ChainWindow::Step),
    (41, "before damage calculation", ChainWindow::Step),
    (42, "damage calculation", ChainWindow::Step),
    (43, "after damage calculation", ChainWindow::Step),
    (44, "Damage Step's end", ChainWindow::Step),
    (45, "damage calculation, again", ChainWindow::Step),
];

pub(crate) use crate::ocg::placeholder::{release_params, tribute_enough, tribute_view};

/// The kind of window a HINT_EVENT value marks; none for a value [`CHAIN_WINDOWS`] doesn't know.
pub fn chain_window(hint: u64) -> Option<ChainWindow> {
    CHAIN_WINDOWS.iter().find(|(h, _, _)| *h == hint).map(|&(_, _, w)| w)
}
const POPUP: u32 = 2;
const ALL_ZONES_USABLE: u32 = 0x3FF_03FF;
/// The marker types used: an equip, the yellow ∞ (effect 0x35); a lasting target, the pink reticle (0x3B). A guess:
/// the client names none of its eight markers.
const MARK_EQUIP: u32 = 2;
const MARK_TARGET: u32 = 8;
/// Swords of Revealing Light (Konami id 4354): the engine gives it no target, so while it lies face up each of the
/// opponent's monsters is marked from it with the red circled cross (type 4), the nearest the client has to "cannot
/// attack". A guess, like the others.
const MARK_LOCKED: u32 = 4;
const SWORDS_OF_REVEALING_LIGHT: u16 = 4354;
/// Card Advance's passcode: its "look at up to 5" is answered for the player (`by_code`, the engine's).
const CARD_ADVANCE: u64 = 52112003;
/// EDOPro's counter ids (strings.conf, less COUNTER_NEED_ENABLE) by the client's counter kinds of the same name:
/// Spell, Wedge, Bushido, Psychic, Shine, Crystal, Morph, Venom, Genex, A-, Worm, Black Feather, Hyper-Venom,
/// Spellstone ("Magical Stone", **guess**), Flower, Fog, Clock, D, Junk, Gate, Plant, Guard, Dragonic, Ocean,
/// Chronicle, Magic Reflector's, Maiden, Speed, Earthbound Immortal, Protection, Des ("Death", **guess**). The others
/// show as kind 38, "Counter".
pub(crate) const COUNTER_KINDS: [(u64, u32); 32] = [
    (0x1, 0),
    (0x1002, 42),
    (0x3, 6),
    (0x4, 15),
    (0x5, 8),
    (0x6, 4),
    (0x8, 11),
    (0x1009, 39),
    (0xa, 18),
    (0x100e, 37),
    (0xf, 10),
    (0x10, 21),
    (0x11, 3),
    (0x16, 24),
    (0x18, 12),
    (0x1019, 40),
    (0x1b, 2),
    (0x1c, 7),
    (0x1d, 17),
    (0x1e, 9),
    (0x20, 13),
    (0x1021, 43),
    (0x22, 19),
    (0x23, 20),
    (0x25, 5),
    (0x102a, 36),
    (0x90, 35),
    (0x1090, 35),
    (0x91, 14),
    (0x94, 16),
    (0x1096, 41),
    (0x1097, 22),
];
const ANY_COUNTER: u32 = 38;
/// LifeDamage `0x10`'s kinds (`param3 >> 8`), as in Konami's logs: 0 effect damage, 1 battle damage (after BattleRun),
/// 2 a cost, 4 a gain. DuelCockpit (`0x502EB0`) plays the recover sound for 4, the payment sound for 2, else damage's.
const DAMAGE_EFFECT: u32 = 0;
const DAMAGE_BATTLE: u32 = 1;
const DAMAGE_COST: u32 = 2;
const DAMAGE_GAIN: u32 = 4;
/// How far the counter counts beside the pop-up of an ∞ amount into or out of ∞ LP: the pop-up stays up while the counter
/// moves, about 7,500 LP a second (DuelCockpit 0x5041D0; live under Wine, 1,400 held it a quarter of a second), so about
/// a second here; a count the DLL's raised clamp keeps at LP_BEYOND doesn't move it, and the pop-up went at once.
const INFINITE_COUNT: i64 = 7500;
/// EDOPro's TYPE_TUNER: a monster's type bit in the field report.
const TYPE_TUNER: u64 = 0x1000;
const COINS_A_TOSS: usize = 3;
/// EDOPro's SELECT_HEADS and SELECT_TAILS strings: a call's options (Time Wizard).
const CALL_HEADS: u64 = 60;
const CALL_TAILS: u64 = 61;
/// ChainSet's zone for a card with no place on the client's field: the centre (place table 0x81AE38).
const FIELD_CENTRE: u32 = 16;
const NO_LEVEL: u32 = 0xFFFF;
/// The uids of the entries a mixed list puts in the table (no card has one).
const STAGED_UID: u32 = 0xF0_0000;
/// A placement's prompt with auto card placing off (the client has none of its own).
const PLACE_MONSTER_WORDS: &str = "Select a Monster Card Zone to place the card in.";
const PLACE_SPELL_WORDS: &str = "Select a Spell & Trap Card Zone to place the card in.";
/// The command a zone's click sends (any bit works; the menu a right-click opens would name it): Summon for a monster
/// zone, Set for a Spell/Trap zone.
const ZONE_PICK_MONSTER: u32 = 4;
const ZONE_PICK_SPELL: u32 = 6;
/// The battle questions EDOPro's core asks by system string (processor.cpp: 31 attack directly instead of a monster,
/// 30 a replay), as the client's dialog texts 225 "@3Attack@0 your opponent directly?" and 223 "Replay happens.
/// Continue to @3attack@0?".
const BATTLE_QUESTIONS: [(u64, u32); 2] = [(31, 225), (30, 223)];
/// The pile views' titles (the duel prompts): 582/583 "Your/Opponent's Extra Deck", 586/587 "Your/Opponent's
/// Graveyard", 588/589 "Your/Opponent's Removed Cards", by zone, the opponent's one more.
const PILE_TITLES: [(u32, u32); 3] = [(zone::EXTRA, 582), (zone::GRAVE, 586), (zone::REMOVED, 588)];
/// Option labels of the duel prompt table for EDOPro's system strings, with the list's title: SELECT_HEADS/TAILS (60,
/// 61) "Heads", "Tails" under "Coin Toss Selection:"; DECLTYPE_MONSTER/SPELL/TRAP (70-72) "Monster Cards", "Spell
/// Cards", "Trap Cards" under "Select @3card@0 type.".
const OPTION_LABELS: [(u64, u32, u32); 5] =
    [(60, 400, 56), (61, 401, 56), (70, 440, 260), (71, 441, 260), (72, 442, 260)];
/// EDOPro's own strings (its strings.conf, not a card's) the card scripts offer as options, in the game's words: the engine
/// has no text for them (`option_texts` is empty). 573 and 574 are `aux.ToHandOrElse`'s ("add it to your hand, or…").
const SYSTEM_OPTION_WORDS: [(u64, &str); 17] = [
    (573, "Add to your hand"), (574, "Send to the Graveyard"), (1002, "Monster Card Zone"), (1003, "Spell & Trap Card Zone"),
    (1050, "Monster"), (1051, "Spell"), (1052, "Trap"), (1056, "Fusion"), (1057, "Ritual"), (1063, "Synchro"), (1073, "Xyz"), (1074, "Pendulum"),
    (1152, "Special Summon"), (1153, "Set"), (1157, "Attack"), (1213, "Yes"), (1214, "No"),
];
/// Whether an option named by one of EDOPro's own strings has words here (a label of the client's, or the server's).
pub fn system_option_named(option: u64) -> bool {
    OPTION_LABELS.iter().any(|(o, _, _)| *o == option) || SYSTEM_OPTION_WORDS.iter().any(|(o, _)| *o == option)
}
/// EDOPro's timings (TIMING_* in constant.lua) that only mark a phase or step: draw, standby and end phases, the
/// main phase's end, the battle's start, steps and end, a chain's end, a draw.
const QUIET_TIMINGS: u64 = 0x1 | 0x2 | 0x4 | 0x8 | 0x10 | 0x20 | 0x8000 | 0x10000 | 0x100_0000 | 0x400_0000;
const SELECT_MAX: usize = 4;
/// Options per page when an option prompt has more than `SELECT_MAX`: the fourth label is "More choices".
const OPTION_PAGE: usize = SELECT_MAX - 1;
const NUMBER_FORMATS: [(u64, u32); 3] = [(1000, 302), (100, 303), (1, 283)];
/// The client's types (UI texts 1031-1052) and attributes (1061-1067) in its order, as EDOPro's RACE_* and
/// ATTRIBUTE_* bits. 23 and 24 are the Spells' and Traps' (no bits); 25-27 are the Types the connection DLL teaches the
/// client (Illusion, Creator God, Wyrm, Yokai: `tools/mod/new-types.h`, which also gives the declare-a-Type dialog their
/// labels, so a Type mask's bit n + 1 is `TYPES[n]` throughout).
const TYPES: [u64; 28] = [
    0x2000, 0x10, 0x8, 0x80, 0x40000, 0x100, 0x20, 0x20000, 0x10000, 0x800, 0x4000, 0x8000, 0x400, 0x40, 0x1, 0x200, 0x4,
    0x2, 0x1000, 0x80000, 0x100000, 0x200000, 0, 0, 0x2000000, 0x400000, 0x800000, 1 << 62,
];
const ATTRIBUTES: [u64; 7] = [0x10, 0x20, 0x2, 0x4, 0x1, 0x8, 0x40];
/// A position prompt's attack and defense positions in the order the dialogs list them (face-up first). The position
/// dialog reaches one of each (its two buttons); more than one of a side is asked in a second step.
pub(super) fn position_sides(allowed: u64) -> (Vec<u64>, Vec<u64>) {
    let side = |bits: [u64; 2]| bits.into_iter().filter(|b| allowed & b != 0).collect();
    (side([pos::FACEUP_ATTACK, pos::FACEDOWN_ATTACK]), side([pos::FACEUP_DEFENSE, pos::FACEDOWN_DEFENSE]))
}
/// The server's words for a position (the client's dialogs have none for the Select dialog's labels).
const POSITION_WORDS: [(u64, &str); 4] = [
    (pos::FACEUP_ATTACK, "Face-up Attack Position"),
    (pos::FACEDOWN_ATTACK, "Face-down Attack Position"),
    (pos::FACEUP_DEFENSE, "Face-up Defense Position"),
    (pos::FACEDOWN_DEFENSE, "Face-down Defense Position"),
];
/// WIN's player for a draw.
const TEAM_DRAW: u64 = 2;
/// A prompt's card lists: (list name, card menu bit, response action).
type Lists = &'static [(&'static str, u32, u64)];

/// Card menu bits of the battle prompt's lists, with their actions.
const BATTLE_LISTS: [(&str, u32, u64); 2] = [("attacks", 0, battle::ATTACK), ("chains", 3, battle::CHAIN)];

/// Card menu bits (`CardCommand::command`) per idle-command list, with the list's action number. Set: bit 6 for
/// monsters and 7 for Spells/Traps (`duel_cardcmd.swf` draws item 6 as a card set sideways, 7 as one set upright).
const IDLE_LISTS: [(&str, u32, u64); 8] = [
    ("summons", 4, 0),
    ("special_summons", 2, 1),
    ("pos_changes", 5, 2),
    ("pos_changes", 8, 2),
    ("pos_changes", 9, 2),
    ("monster_sets", 6, 3),
    ("spell_sets", 7, 4),
    ("activates", 3, 5),
];

/// What the duel shows of a card, from its CARD_Prop row.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CardStats {
    pub cid: u16,
    pub atk: u32,
    pub def: u32,
    pub level: u32,
    pub attribute: u32,
    pub race: u32,
}

#[derive(Clone, Copy, Debug)]
struct Card {
    uid: u32,
    row: u16,
}

/// One side's zones: field slots (0..=10) hold at most one card, list zones (0xB..=0xF) any number.
#[derive(Clone, Default)]
struct Side {
    zones: HashMap<u32, Vec<Card>>,
}

impl Side {
    fn zone(&mut self, zone: u32) -> &mut Vec<Card> {
        self.zones.entry(zone).or_default()
    }
}

/// Tag duels' marker (#97), an engine command no stock dispatcher handles: the connection DLL's scene hook
/// (`tools/mod/tag-duel.h`) reads {side, face (0 the side's own, 0x10000 | an NPC's face: its slot, the face pictures' number,
/// | its level << 12, `tag::face`), the active name's text
/// slot + 1, the waiting name's text slot + 1 | (the partner's face number + 1) << 16}: the side's portrait and name bar
/// show who plays, the strip under it who waits.
pub const TAG_FACE: u32 = 0x5F2;
/// In [`TAG_FACE`]'s face: that side's hand is a partner's the player may not see, so the DLL draws it as card backs.
const TAG_HIDDEN: u32 = 0x20000;
/// A replay's tag partner's name {side | part << 8, 12 bytes of its UTF-8}, an engine command no stock dispatcher handles:
/// a duel's log keeps numbers only, so a server text named in a [`TAG_FACE`] isn't there. The connection DLL
/// (`tools/mod/tag-duel.h`) names the partner by it; without it, by the character's name of the client's own texts, which
/// a person has none of.
pub const TAG_NAME: u32 = 0x5F9;
/// A tag partner's looks, for a partner who is a person {side | part << 8 | the avatar's bytes << 16, 12 bytes of its
/// `avatar1`}, an engine command no stock dispatcher handles: a client draws the faces of a duel's two duelists only. The
/// connection DLL (`tools/mod/tag-faces.h`) has it draw the partner's too; without it they are a silhouette.
pub const TAG_AVATAR: u32 = 0x5FA;
/// The pause marker {seq}, an engine command no stock dispatcher handles: the player's empty chance in the opponent's
/// turn waits for it (`Translator::pacing`); the connection DLL (`tools/mod/duel-observer.h`) answers duelRequestName
/// `REVIVAL_CAUGHT_UP {seq}` once the client has played the batch before it, can't tell, or after 5 s.
pub const PAUSE: u32 = 0x5F3;
/// Tag duels' slide marker {side, phase, hand} (#97, phase 2; `hand` at phase 0: 1 the hand coming in is the player's to
/// see, 2 it is not, 0 as before), an engine command no stock dispatcher handles: around a
/// partner swap, the connection DLL (`tools/mod/tag-slide.h`) slides that side's hand, Deck and Extra Deck off the
/// screen (phase 0, before the leaving hand goes back onto its Deck) and the partner's in (phase 1, once their hand is
/// drawn and their portrait shown), holding the duel's commands while each slide plays, as Tag Force swaps partners.
pub const TAG_SLIDE: u32 = 0x5F4;
/// The thinking marker {side, on}, an engine command no stock dispatcher handles: an NPC's slow decision (the language
/// model's, `Brain::slow`, #122) ends the piece sent before it with {side, 1} and is followed by {side, 0}; the
/// connection DLL (`tools/mod/duel-thinking.h`) fades the cockpit's "Now Thinking" in on that side and puts the
/// portrait's glow there meanwhile, as a duel between players shows the player who decides.
pub const THINKING: u32 = 0x5F5;
/// The random pick's marker {player, index, rounds}, an engine command no stock dispatcher handles: a card picked at
/// random from a hand (MSG_RANDOM_SELECTED, Delinquent Duo) is shown being picked: the connection DLL
/// (`tools/mod/hand-roulette.h`) runs the hand's hover frame along that player's hand `rounds` times, a card every
/// 70 ms, and stops it on the card at `index`, holding the duel's commands meanwhile; the card's lock-on follows.
pub const ROULETTE: u32 = 0x5F6;
/// The big number marker {side, kind, amount, 0}, an engine command no stock dispatcher handles: what the LP counter or
/// the damage pop-up stands for when it is a finite number beyond their five digits, which the connection DLL
/// (`tools/mod/duel-numbers.h`) shows short ("100k"), as the field shows such an ATK. [`BIG_LP`]: the side's LP is
/// `amount` (0: back within 99,999, or ∞), sent after the commands that set it (the counter itself stops at 99,999).
/// [`BIG_CHANGE`]: the next pop-up's change is `amount` in size (its sign the pop-up's: it shows ±99,999), sent before it.
pub const BIG_NUMBER: u32 = 0x5F7;
/// Destiny Draw's marker {side, row} (#71), an engine command no stock dispatcher handles: the draw that follows is Destiny
/// Draw's; the connection DLL (`tools/mod/destiny-draw.h`) fades the duel to black and brings the card up in a gold glow
/// (about two seconds, a click skips it), holding the duel's commands meanwhile. The row only when the client may see the
/// card (its player's own draw), else 0: the opponent sees a card back.
pub const DESTINY: u32 = 0x5F8;
/// Someone else's possible attackers {zones, held}, an engine command no stock dispatcher handles: while a duelist chooses
/// in the Battle Phase, everyone else's client has the swords over the same monsters (a bit per monster zone, the other
/// side's from 16), which the connection DLL (`tools/mod/attack-swords.h`) draws as the game does for the one who chooses,
/// and the game takes down. Held (1) for a computer's choice: the duel's commands wait [`ATTACKERS_HELD_MS`], as its
/// attack follows at once.
pub const ATTACKERS: u32 = 0x5FB;
/// How long the DLL holds a computer's possible attackers on screen (its `YO3_SWORDS_HELD_MS`).
pub const ATTACKERS_HELD_MS: u64 = 700;
pub const BIG_LP: u32 = 0;
pub const BIG_CHANGE: u32 = 1;
/// Whether an LP or a change is beyond the client's five digits but finite: what [`BIG_NUMBER`] tells the DLL.
pub fn big(value: i64) -> bool {
    value.abs() > LP_SHOWN_MAX && value.abs() < INFINITY_FROM
}

/// What to do with an engine prompt.
#[derive(Debug, PartialEq)]
pub enum Prompt {
    /// Answer the engine right away (the CPU's choice, or a prompt the client has no window for yet).
    Answer(Json),
    /// Send these to the client and wait for its command.
    Client(Vec<Message>),
}

/// What a duel does with each message the engine sends (every type `crates/yo3-engine/src/decode.rs` decodes; the
/// coverage test fails on a type missing here). Coin tosses and dice rolls once fell through `events` silently: a type
/// still `Undecided` warns in the server log the first time a duel drops it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handling {
    /// `events` turns it into duel commands (or keeps it for what follows).
    Shown,
    /// A prompt: `prompt` asks the client or answers it.
    Asked,
    /// Nothing to show, and why.
    Ignored(&'static str),
    /// Not yet decided whether the client should show something (each tracked in issue #52).
    Undecided,
}

/// Every engine message type, by EDOPro's name (ocgapi_constants.h), and what a duel does with it.
pub const ENGINE_MESSAGES: &[(u64, &str, Handling)] = &{
    use Handling::*;
    const SHOWN_AT_ING: Handling = Ignored("the summon was shown at its -ING message (60, 62, 64)");
    const NOT_HERE: Handling = Ignored("tag duels, puzzles and EDOPro's own client only: never sent in these duels");
    [
        (1, "MSG_RETRY", Ignored("the engine refused an answer: the session answers again, the client sees nothing")),
        (2, "MSG_HINT", Shown),
        (5, "MSG_WIN", Shown),
        (10, "MSG_SELECT_BATTLECMD", Asked),
        (11, "MSG_SELECT_IDLECMD", Asked),
        (12, "MSG_SELECT_EFFECTYN", Asked),
        (13, "MSG_SELECT_YESNO", Asked),
        (14, "MSG_SELECT_OPTION", Asked),
        (15, "MSG_SELECT_CARD", Asked),
        (16, "MSG_SELECT_CHAIN", Asked),
        (18, "MSG_SELECT_PLACE", Asked),
        (19, "MSG_SELECT_POSITION", Asked),
        (20, "MSG_SELECT_TRIBUTE", Asked),
        (21, "MSG_SORT_CHAIN", Asked),
        (22, "MSG_SELECT_COUNTER", Asked),
        (23, "MSG_SELECT_SUM", Asked),
        (24, "MSG_SELECT_DISFIELD", Asked),
        (25, "MSG_SORT_CARD", Asked),
        (26, "MSG_SELECT_UNSELECT_CARD", Asked),
        (30, "MSG_CONFIRM_DECKTOP", Shown),
        (31, "MSG_CONFIRM_CARDS", Shown),
        (32, "MSG_SHUFFLE_DECK", Shown),
        (33, "MSG_SHUFFLE_HAND", Shown),
        (34, "MSG_REFRESH_DECK", Ignored("the core never sends it (no new_message(MSG_REFRESH_DECK) in ygopro-core); the Deck pile counts and shows its top by itself")),
        (35, "MSG_SWAP_GRAVE_DECK", Shown),
        (36, "MSG_SHUFFLE_SET_CARD", Shown),
        (37, "MSG_REVERSE_DECK", Shown),
        (38, "MSG_DECK_TOP", Shown),
        (39, "MSG_SHUFFLE_EXTRA", Ignored("the client has no Extra Deck shuffle: DeckShuffle 0x15 is the Deck's (Konami never sent param2 other than 0), the Extra Deck is looked up by card, not by place, and one card of the 4,700 the client has even shuffles it")),
        (40, "MSG_NEW_TURN", Shown),
        (41, "MSG_NEW_PHASE", Shown),
        (42, "MSG_CONFIRM_EXTRATOP", Ignored("Pendulum-era: no card the client has uses Duel.ConfirmExtratop (a census of the card scripts)")),
        (50, "MSG_MOVE", Shown),
        (53, "MSG_POS_CHANGE", Shown),
        (54, "MSG_SET", Ignored("a Set is shown by its MSG_MOVE: move_card plays the Set effect (CardSet 0x1E, kind 5), as Konami's logs do")),
        (55, "MSG_SWAP", Shown),
        (56, "MSG_FIELD_DISABLED", Shown),
        (60, "MSG_SUMMONING", Shown),
        (61, "MSG_SUMMONED", SHOWN_AT_ING),
        (62, "MSG_SPSUMMONING", Shown),
        (63, "MSG_SPSUMMONED", SHOWN_AT_ING),
        (64, "MSG_FLIPSUMMONING", Shown),
        (65, "MSG_FLIPSUMMONED", SHOWN_AT_ING),
        (70, "MSG_CHAINING", Shown),
        (71, "MSG_CHAINED", Ignored("the activation was shown at MSG_CHAINING")),
        (72, "MSG_CHAIN_SOLVING", Shown),
        (73, "MSG_CHAIN_SOLVED", Shown),
        (74, "MSG_CHAIN_END", Shown),
        (75, "MSG_CHAIN_NEGATED", Ignored("the client has no negation display: Konami's logs resolve a negated link through the same ChainSet and ChainRun, then the card leaves as any destroyed one does (its move, which is shown)")),
        (76, "MSG_CHAIN_DISABLED", Ignored("as MSG_CHAIN_NEGATED: the link is solved and its effect just does nothing")),
        (80, "MSG_CARD_SELECTED", Ignored("a highlight EDOPro's client draws for choices that do not target; the client has no such command (its one per-card cursor, CardLockon, Konami sent for targets), and Konami's logs show none")),
        (81, "MSG_RANDOM_SELECTED", Shown),
        (83, "MSG_BECOME_TARGET", Shown),
        (90, "MSG_DRAW", Shown),
        (91, "MSG_DAMAGE", Shown),
        (92, "MSG_RECOVER", Shown),
        (93, "MSG_EQUIP", Shown),
        (94, "MSG_LPUPDATE", Shown),
        (96, "MSG_CARD_TARGET", Shown),
        (97, "MSG_CANCEL_TARGET", Shown),
        (100, "MSG_PAY_LPCOST", Shown),
        (101, "MSG_ADD_COUNTER", Shown),
        (102, "MSG_REMOVE_COUNTER", Shown),
        (110, "MSG_ATTACK", Shown),
        (111, "MSG_BATTLE", Shown),
        (112, "MSG_ATTACK_DISABLED", Shown),
        (113, "MSG_DAMAGE_STEP_START", Ignored("the client has no Damage Step start: DuelBattle's commands are 0xA-0xE (init, select, attack, run, end) and the battle is shown by MSG_ATTACK and MSG_BATTLE; its end is MSG_DAMAGE_STEP_END")),
        (114, "MSG_DAMAGE_STEP_END", Shown),
        (120, "MSG_MISSED_EFFECT", Ignored("EDOPro's hint that an optional effect missed its timing: the client has no command or text for it, and the original did not say it")),
        (121, "MSG_BE_CHAIN_TARGET", Ignored("the core never sends it (no new_message(MSG_BE_CHAIN_TARGET) in ygopro-core); targets are MSG_BECOME_TARGET")),
        (122, "MSG_CREATE_RELATION", Ignored("the core never sends it (ygopro-core has no new_message(MSG_CREATE_RELATION)); the client's relation markers come from MSG_EQUIP, MSG_CARD_TARGET and MSG_BECOME_TARGET")),
        (123, "MSG_RELEASE_RELATION", Ignored("the core never sends it, as MSG_CREATE_RELATION")),
        (130, "MSG_TOSS_COIN", Shown),
        (131, "MSG_TOSS_DICE", Shown),
        (132, "MSG_ROCK_PAPER_SCISSORS", Asked),
        (133, "MSG_HAND_RES", Ignored("no card the client has plays rock-paper-scissors in a duel (a census of the card scripts: no Duel.RockPaperScissors), and the janken scene (1501) is the pre-duel one")),
        (140, "MSG_ANNOUNCE_RACE", Asked),
        (141, "MSG_ANNOUNCE_ATTRIB", Asked),
        (142, "MSG_ANNOUNCE_CARD", Asked),
        (143, "MSG_ANNOUNCE_NUMBER", Asked),
        (160, "MSG_CARD_HINT", Ignored("a text label EDOPro's client puts on a card (a declared name or number); the client has no per-card label command, and the declaring window names the choice")),
        (161, "MSG_TAG_SWAP", Shown),
        (162, "MSG_RELOAD_FIELD", NOT_HERE),
        (163, "MSG_AI_NAME", NOT_HERE),
        (164, "MSG_SHOW_HINT", NOT_HERE),
        (165, "MSG_PLAYER_HINT", Ignored("EDOPro's icons for an effect that binds a player (cannot summon, cannot activate): the client has no command for them")),
        (170, "MSG_MATCH_KILL", Ignored("Victory Dragon's match win: every duel here is a single duel, so the LP its attack takes to 0 already ends it")),
        (180, "MSG_CUSTOM_MSG", NOT_HERE),
        (190, "MSG_REMOVE_CARDS", Shown),
    ]
};

/// What the client is answering besides the engine's prompt itself (`Translator::pending`): one thing at a time, so a
/// state can't outlive the window it belongs to.
#[derive(Clone, Debug, Default, PartialEq)]
enum Asking {
    /// The prompt's own window (a command map, a dialog, a card list), or nothing.
    #[default]
    Prompt,
    /// Which card of a pile, or which of a card's effects, a command is for, in the card list: the response's type and
    /// action, and the candidates' indices in the prompt's list.
    Choice { kind: u64, action: u64, candidates: Vec<usize> },
    /// A direct attack waiting for the client's Yes: its engine response.
    DirectAttack(Json),
    /// A pile's view: closing it goes back to what it was opened from.
    PileView { from: ViewedFrom },
    /// A chain chance answered by clicking the cards that can be activated (`chain_field`).
    Chain(ChainStep),
    /// The stop's look at the field (EDOPro's Yes to "Check the field?", `look_at_field`): the duel waits with the piles
    /// clickable; the field's right-click asks the question again.
    Looking,
    /// A zone choice's clicks once its OK dialog closed: the zones picked so far.
    Zones(Vec<Json>),
    /// An attack's target, picked on the field (#51, see `target_on_field`).
    FieldTarget,
    /// An effect's one target, picked on the field (#91, see `effect_target_on_field`): its hint, for the card list a
    /// right-click opens instead.
    EffectTarget(u64),
    /// Tributes or a Level sum picked by clicks (`field_picks`): the hint (for the card list a right-click opens), whether
    /// the Ritual banner counts the Levels, the candidates picked so far (the engine's indices, in click order), and
    /// while a pile's several candidates are listed, their indices.
    FieldPicks { hint: u64, banner: bool, picked: Vec<usize>, listing: Option<Vec<usize>> },
    /// The Surrender question ("Do you surrender?", Yes/No) or, before the turn it opens, the OK dialog saying when.
    Surrender,
    SurrenderEarly,
    /// A choice the client's dialogs can't make in one window, asked in steps (#16): see [`Steps`].
    Steps(Steps),
}

/// What a pile's view was opened from.
#[derive(Clone, Copy, Debug, PartialEq)]
enum ViewedFrom {
    /// The prompt, asked again once the view closes.
    Prompt,
    /// The stop's look at the field (`look_at_field`).
    Look,
    /// A chain chance on the field (`chain_field`).
    Chain,
}

/// Where a choice asked in several windows stands. Each step is a dialog the client has: the engine's prompt stays
/// pending until the last one answers it.
#[derive(Clone, Debug, PartialEq)]
enum Steps {
    /// A position prompt of three or four positions (or two of one side): the position dialog is up, whose buttons
    /// are attack and defense; the side's face-up and face-down positions are asked next (`name`: the card's name entry).
    PositionSide { name: u32 },
    /// The Select dialog of positions is up (the engine's bits, in the labels' order).
    Position { options: Vec<u64> },
    /// Several Types declared one dialog at a time: the races (EDOPro's bits) declared so far.
    Types { picked: Vec<u64> },
    /// A number the number dialog can't show, narrowed by ranges: the options (indices of the engine's list, by value)
    /// each label stands for, and the dialog's title text.
    Number { groups: Vec<Vec<usize>>, title: u32 },
    /// An option prompt of more than four options, a page at a time: the first option shown and the dialog's title.
    Options { start: usize, title: u32 },
    /// The anime Enemy Controller's commands on the connection DLL's pad: the number dialog, a press its option's index.
    Pad,
    /// Which of a card's effects a command activates (#98: Gateway of the Six's, each labelled by its text in the Select
    /// dialog): the response's type and action, and each label's index in the prompt's list.
    Effects { kind: u64, action: u64, candidates: Vec<usize> },
}

/// The anime Enemy Controller's pad (`prompts::pad`): the presses it shows (option indices as digits) and when the
/// last press was asked. A press after `PAD_IDLE` without one starts the shown presses over: the pad's display clears
/// itself then (flash/controller-pad), so a wrong press is forgotten. The card itself keeps every press.
#[derive(Clone, Default)]
struct Pad {
    presses: String,
    asked: Option<std::time::Instant>,
}
const PAD_IDLE: std::time::Duration = std::time::Duration::from_secs(3);

/// A tag duel's two sides as a view shows them (#97), the client's own first.
#[derive(Clone, Debug, Default)]
pub struct TagSides {
    /// The cards that wait off the table at the start (main, extra), as CARD_Prop rows.
    pub waiting: [(Vec<u16>, Vec<u16>); 2],
    /// Each side's own duelist's name, its other one's, and that one's face (0x10000 | `tag::face`).
    pub faces: [(String, String, u32); 2],
    /// The other duelist's `avatar1`, empty for one who has none (a character).
    pub avatars: [Vec<u8>; 2],
    /// The other duelist's cards are in play at the start.
    pub partner_starts: [bool; 2],
    /// The side is one duelist alone.
    pub alone: [bool; 2],
}

#[derive(Clone)]
pub struct Translator {
    /// Tag duels (#97 spike): each client side's partner's cards off the field (Deck and hand together, and the Extra
    /// Deck), swapped in at MSG_TAG_SWAP; and whether that side's partner plays now.
    bench: [Option<(Vec<Card>, Vec<Card>)>; 2],
    partner_turn: [bool; 2],
    /// Each client side's (leader's name, partner's name, partner's face: 0x10000 | `tag::face`), for the
    /// connection DLL's portrait and name bar at each swap (`tools/mod/tag-duel.h`).
    tag_faces: [Option<(String, String, u32)>; 2],
    tag_avatars: [Vec<u8>; 2],
    /// Each side that starts with its partner's cards in play (the side going second: EDOPro swaps team 1 at its first
    /// turn, which brings its leader in).
    partner_first: [bool; 2],
    /// The client's engine player of team 0.
    first: u32,
    sides: [Side; 2],
    cards: HashMap<u16, CardStats>,
    turn_player: u32,
    turns: u32,
    /// The opponent's LP was still their starting LP when this turn began (a win this turn is KING OF DESTRUCTION's).
    foe_full_at_turn: bool,
    /// The client's pending prompt (idle or battle command, card choice, question), and whether its chain chance shows
    /// the card list (after Yes).
    pending: Option<Json>,
    /// The side the client called for the coin toss that follows (heads true); none: heads wins.
    coin_call: Option<bool>,
    /// Engine messages this duel dropped that the table doesn't say are fine to drop: each warns once.
    unshown: HashSet<u64>,
    chain_list: bool,
    /// The window the core last marked for the client's next chance (MSG_HINT HINT_EVENT), until the client is asked:
    /// only a free-chain window (23, 24, 29) may go at the phase level.
    window: Option<u64>,
    /// The next chain chance comes right after a chain resolved (MSG_CHAIN_END): what the chain did may have made a
    /// "When ...: You can" effect possible (Doppelwarrior from the hand), which the core counts in spe_count.
    after_chain: bool,
    /// A summon is under way (MSG_SUMMONING, SPSUMMONING, FLIPSUMMONING): the chance that follows is the window to
    /// negate it (Solemn Judgment, Solemn Warning), which the core sends with no timing and no chain (#105).
    summon_window: bool,
    /// The player asked to stop (`ClientRequest::Stop`): the next chain chance asks whatever it holds, once.
    stop: bool,
    /// The pending chain chance was asked under the stop: answering it uses the stop up.
    stopping: bool,
    /// The player's empty chances in the opponent's turn wait for the client to catch up (`pacing`), and the pause
    /// marker now waited on.
    pace: bool,
    paused: Option<u32>,
    next_pause: u32,
    /// The chain's last link (MSG_CHAINING) until the chain ends, and each link's {player, zone} by its number - 1.
    chaining: Option<Chaining>,
    chain: Vec<(u32, u32)>,
    /// A battle shown on the client and not ended yet, and whether the duel is in a Battle Phase.
    in_battle: bool,
    battle_phase: bool,
    /// The last selection hint (HINTMSG_*), what it says when it is a card's own string, and the client's picks in the
    /// card list so far.
    hint: u64,
    hint_note: Option<(u64, String)>,
    picks: Vec<usize>,
    /// The engine's index of each card list position: the list shows the field's cards as they lie on it.
    list_order: Vec<usize>,
    /// The duel's result for the client (1 won, 2 lost, 3 draw), once it ended.
    result: Option<u32>,
    /// By player, whether that side's hidden cards (deck, hand, extra deck, face-down) go to the client without their
    /// rows: the opponent's against a player or an NPC (`duel::npc_translator`), both for a spectator, none for a
    /// translator that shows everything (`new`: duel log replays, the duel check's view of what the client isn't told).
    hidden: [bool; 2],
    /// By player, the same for that side's hand, Deck and Extra Deck alone: a tag duel between players hides the partner's
    /// from the client while the partner plays, but not the team's Set cards (`tag_player`); else as `hidden`.
    hidden_piles: [bool; 2],
    /// A tag duel between players: the client's own side's piles are the partner's, and hidden, whenever the partner plays.
    hides_partner: bool,
    /// The opponent's hand cards the engine showed the client (MSG_CONFIRM_CARDS: Confiscation), by uid, until the
    /// turn ends: a card list shows their faces (`list_row`), as the player saw them.
    seen_hand: Vec<u32>,
    /// By client side: its next draw is Destiny Draw's ([`DESTINY`]).
    destiny: [bool; 2],
    /// The opponent's hand cards a pick holds face up (HandOpen), {player, uid}: turned back ahead of the answer.
    opened_hand: Vec<(u32, u32)>,
    /// The places of the cards an effect keeps revealed (The Eye of Truth, Mind Scan), from the last field report, and
    /// the cards of the other side the client was shown for it, by uid (see `sync_public`).
    public: Vec<PublicCard>,
    revealed: Vec<Revealed>,
    /// The Field Spells the client has a field picture for (`GameData::field_pictures`, and the added Field Spells, whose
    /// picture the launcher puts in its folder: EDOPro's, else a clear one): another one changes the field to the plain
    /// board rather than white. Empty: every Field Spell's id is sent.
    pub field_pictures: std::sync::Arc<std::collections::HashSet<u16>>,
    /// The player's game language (0x1F48 lang: 0 Japanese, 1 English...): the server's own texts are in it (#92).
    pub lang: u32,
    /// The cards' English names by Konami id (`World::card_names`), for the chat lines the duel windows can't say.
    pub card_names: std::sync::Arc<HashMap<u16, String>>,
    /// The values each monster zone's record last went with (level, ATK, DEF, base ATK, base DEF), by player and zone.
    records: HashMap<(u32, u32), [u32; 5]>,
    /// A monster zone's Type and Attribute (the client's numbers) where an effect changed them from CARD_Prop's.
    kinds: HashMap<(u32, u32), (u32, u32)>,
    /// The last table entry sent for each player's Deck index 0, which the deck pile shows (0x4FE4D0): a revealed top
    /// card takes that place for a moment and the entry goes back.
    deck_tops: [Option<[u32; 4]>; 2],
    /// The client's attacker (player, zone) from its last attack command, until the battle or the next command
    /// prompt; with it, an attack target is picked on the field (`Asking::FieldTarget`, see `wire::cmd::BATTLE_SELECT`).
    attacker: Option<(u32, u32)>,
    /// The client's monster (player, zone) whose chain link is resolving: an attack its effect makes (Obelisk the
    /// Tormentor's Soul Energy MAX) is aimed from it, as the player's own attack is from the attacker.
    solving: Option<(u32, u32)>,
    /// Client commands that go ahead of the next events (`events`): what a choice answered by clicks left on the client.
    ahead: Vec<Message>,
    /// What the client is answering besides the prompt's own window.
    asking: Asking,
    /// An attack taken back on the field: the client still marks its attacker (DuelBattle's state 3, effect 0x39)
    /// until a BattleEnd, which the next prompt starts with (the battle commands then draw the swords again).
    taken_back: bool,
    /// Lines for the player's chat window, for what a duel window can't say (`take_notes`).
    notes: Vec<String>,
    /// The player's `/hints` setting: whether the click hints (`click_hint`) reach their chat window. Off by default.
    hints: bool,
    /// The next slot of the server's own dialog texts (`text`).
    next_text: u32,
    /// Both Decks turned over (Convulsion of Nature): each pile shows its top card's face.
    decks_reversed: bool,
    /// Each monster zone's position as last shown (face up, defense), by player and zone.
    positions: HashMap<(u32, u32), (bool, bool)>,
    /// The counts the client holds on each card, by uid and counter kind.
    counters: HashMap<(u32, u32), u32>,
    /// The client's token cards (CARD_Prop rows) by name, the tokens on the field (uids), and the next token's uid.
    token_rows: HashMap<String, Vec<u16>>,
    tokens: Vec<u32>,
    next_token: u32,
    /// How many tokens were made: which of a token's client cards comes next (the four Sheep Tokens' colours).
    tokens_made: usize,
    /// Uids one after another whatever the side (`new_in_order`, for tests), not by each side's parity.
    in_order: bool,
    /// The uid and row a token's position dialog gave the token about to appear (see `position_dialog`).
    reserved_token: Option<(u32, u16)>,
    /// The Tuners' Konami ids (a Synchro material's TuningRun says which levels are the Tuners').
    tuners: HashSet<u16>,
    /// Each monster's type by its (player, zone), as the last field report gave it: a monster an effect made a Tuner
    /// (Noble Knight's Spearholder) tunes as one.
    field_types: HashMap<(u32, u32), u64>,
    /// A Tribute, Fusion or Synchro Summon whose materials are moving (see [`Summoning`]).
    summoning: Option<Summoning>,
    /// The player's DUEL OPTIONS auto card placing (`Translator::auto_place`): off, the player picks the zones.
    auto_place: bool,
    /// The duel allows Surrender (the host's `surrender` setting; the deck's menu offers it), and the client's player
    /// surrendered (the table or NPC duel ends the duel: `Translator::conceded`).
    surrender: bool,
    conceded: bool,
    /// What the client's player did in the duel, for titles (`Translator::stats`), and each card's kind to tell Spells
    /// from Traps (`Translator::card_kinds`).
    stats: crate::titles::DuelStats,
    card_kinds: HashMap<u16, u32>,
    /// Each engine team's LP, from the opening (`Translator::opening`) and every change since: the client is sent
    /// [`shown_lp`] of it, as its counter keeps at most 99,999. The client's lowest is its stats' `lowest_change` from
    /// `start_lp` (a comeback title), whatever changed it: damage, an effect that sets LP, ∞ settling.
    lp: [i64; 2],
    start_lp: [i64; 2],
    /// How many card names the CPU has declared: each try names the next card of the duel's (the core asks again
    /// when a name doesn't fit).
    declared: usize,
    /// The anime Enemy Controller's pad: the presses it shows and when it last asked; None when the last prompt was
    /// not its, so a new activation starts a new combo.
    pad: Option<Pad>,
    /// Xyz materials: cards that left the field to sit under an Xyz Monster, which the client has no place for, with the
    /// field place each left (whose slot still holds its hidden object until another card lands there).
    materials: Vec<(Card, Place)>,
    /// Cards an effect revealed (MSG_CONFIRM_CARDS) that wait to reach a hand, by Konami id.
    revealing: Vec<u16>,
    /// Cards the core holds in no place between two moves (`SendtoDeck(..., -2, ...)` then `SendtoGrave`, Cemetery Change's
    /// swap of the Graveyards: MSG_MOVE to location 0, then from it): each one's Konami id, the place it left and its
    /// mirror card's uid, which the mirror still holds it by until the second move.
    limbo: Vec<(u16, Place, u32)>,
    /// A debug duel's command is running (#104, `devduel`): a card arriving from no place is one it made, not a token;
    /// the next uid for such a card.
    creating: bool,
    next_created: u32,
    /// The card list open is a mixed one (see `card_list`), and how many table entries it staged.
    mixed: bool,
    /// The card list open stands for SELECT_OPTION's options (the client has no labels for them).
    option_cards: bool,
    /// The text of the sum's card list, for showing it again after picks that don't make the sum.
    sum_text: Option<u32>,
    staged: Option<usize>,
    /// The engine's links between cards (uids): (card, linked card, marker type), from MSG_EQUIP and MSG_CARD_TARGET.
    links: Vec<(u32, u32, u32)>,
    /// The relations the client holds: (source place, target place, marker type), places as `player | zone << 8`.
    relations: Vec<(u32, u32, u32)>,
    /// Each chain link's target markers (MSG_BECOME_TARGET): (the link's number, the activating card's uid, the
    /// target's uid), until it is solved.
    target_marks: Vec<(u32, u32, u32)>,
    /// The engine's lasting effects of field cards on monsters (the field report's `relations`): (source place,
    /// monster place, marker type), places as `player | zone << 8`.
    lasting: Vec<(u32, u32, u32)>,
    /// The cards' turn counts at the last field report, by uid: (count, on the field) (`cmd::TURN_COUNT`).
    turn_counts: HashMap<u32, (u32, bool)>,
}

impl Translator {
    /// `decks[p]` is the main deck (CARD_Prop rows) of the client's engine player p; `first` goes first. Returns
    /// the translator and the card-table commands that put both decks in the client's card table (uids 1..).
    pub fn new(first: u32, decks: [&[u16]; 2], cards: HashMap<u16, CardStats>) -> (Translator, Vec<Message>) {
        Translator::build(first, decks, cards, [false, false], false)
    }

    /// [`new`](Self::new) numbering the cards one after another whatever their side (1, 2, 3… across both decks), as
    /// before issue #99: only for tests that spell the uids out. A duel numbers each side by its own parity.
    pub fn new_in_order(first: u32, decks: [&[u16]; 2], cards: HashMap<u16, CardStats>) -> (Translator, Vec<Message>) {
        Translator::build(first, decks, cards, [false, false], true)
    }

    /// [`against_player`](Self::against_player) numbered as [`new_in_order`](Self::new_in_order), for such tests.
    pub fn against_player_in_order(first: u32, decks: [&[u16]; 2], cards: HashMap<u16, CardStats>) -> (Translator, Vec<Message>) {
        Translator::build(first, decks, cards, [false, true], true)
    }

    /// The same for a duel against another player, whose hidden cards the client gets with row 0 (**guess**: Online
    /// 2 used placeholders).
    pub fn against_player(first: u32, decks: [&[u16]; 2], cards: HashMap<u16, CardStats>) -> (Translator, Vec<Message>) {
        Translator::build(first, decks, cards, [false, true], false)
    }

    /// A tag duel's duelist among other people (#97): the opponents' hidden cards hidden as [`against_player`]'s, and on
    /// the client's own side the partner's hand, Deck and Extra Deck while the partner plays (`partner_starts`: now).
    /// `decks` are the ones in play at the start; call [`partners`](Self::partners) with the others.
    pub fn tag_player(first: u32, decks: [&[u16]; 2], cards: HashMap<u16, CardStats>, partner_starts: bool) -> (Translator, Vec<Message>) {
        let (mut t, table) = Translator::build_piles(first, decks, cards, [false, true], [partner_starts, true], false);
        t.hides_partner = true;
        // On its own side the client is the leader: the portrait and name bar are its own while it plays.
        t.partner_first[CLIENT as usize] = partner_starts;
        (t, table)
    }

    /// The duel's start with both players at `lp`: start, then set LP for each side (the client's player first).
    pub fn opening(&mut self, lp: u32) -> Vec<Message> {
        self.opening_each([lp; 2])
    }

    /// [`opening`](Translator::opening) with each side's own LP, the client's player's first (a tag duel of one against two).
    pub fn opening_each(&mut self, lps: [u32; 2]) -> Vec<Message> {
        self.start_lp = [0, 1].map(|team| i64::from(lps[self.side(team) as usize]));
        self.lp = self.start_lp;
        let mut out = vec![command(cmd::DUEL_START, [0; 4])];
        let sides = [(CLIENT, lps[0]), (CPU, lps[1])];
        out.extend(sides.map(|(side, lp)| command(cmd::SET_LP, [side, shown_lp(i64::from(lp)) as u32, 0, 0])));
        out.extend(sides.into_iter().filter(|(_, lp)| big(i64::from(*lp))).map(|(side, lp)| command(BIG_NUMBER, [side, BIG_LP, lp, 0])));
        out
    }

    /// The [`BIG_NUMBER`] marker after a side's LP moved from `before` to `after`, when either is a finite number beyond
    /// the counter's five digits.
    fn big_lp(side: u32, before: i64, after: i64) -> Option<Message> {
        (big(before) || big(after)).then(|| command(BIG_NUMBER, [side, BIG_LP, if big(after) { after as u32 } else { 0 }, 0]))
    }

    /// Adds each side's extra deck (CARD_Prop rows) to the card table at the extra deck zone, after the main decks:
    /// the card table commands. Its cards are found by id when they leave (the engine keeps its own order).
    pub fn extra_decks(&mut self, extras: [&[u16]; 2]) -> Vec<Message> {
        let mut next = self.sides.iter().flat_map(|s| s.zones.values()).flatten().map(|c| c.uid).max().unwrap_or(0) + 1;
        let mut out = vec![];
        for (p, extra) in extras.iter().enumerate() {
            for &row in extra.iter() {
                let uid = next_uid(self.in_order, &mut next, p as u32);
                let zone = self.sides[p].zone(zone::EXTRA);
                zone.push(Card { uid, row });
                let shown = if self.hidden_piles[p] { 0 } else { row as u32 };
                out.push(Cmd::Card { uid, open: false, row: shown, place: table_place(p as u32, zone::EXTRA, zone.len() - 1) }.message());
            }
        }
        with_card_ids(&self.cards, &mut out);
        out
    }

    /// The client's token cards (CARD_Prop rows, ids 3900-3999) by name: EDOPro's tokens have no Konami id, so the
    /// sidecar names them.
    /// Whether a debug duel's command runs now (#104): cards arriving from no place are the ones it makes.
    pub fn creating(&mut self, on: bool) {
        self.creating = on;
    }

    pub fn tokens(&mut self, rows: HashMap<String, Vec<u16>>) {
        self.token_rows = rows;
    }

    /// The player's auto card placing (DUEL OPTIONS, `duelOption.auto_place`, sent as `autoSet` on entering the duel
    /// and when it changes): on (the default) the server places a summoned, Set or activated card centre out, as
    /// Konami's did; off, MSG_SELECT_PLACE is the player's, with the zone prompt of MSG_SELECT_DISFIELD.
    pub fn auto_place(&mut self, on: bool) {
        self.auto_place = on;
    }

    /// Whether the duel offers Surrender on the player's Deck (the match's `surrender` setting, on unless a host turned
    /// it off).
    pub fn allow_surrender(&mut self, on: bool) {
        self.surrender = on;
    }

    /// The confirmed surrender doesn't end the duel (a tag duel's partner plays on): the pending `prompt` again.
    pub fn play_on(&mut self, prompt: &serde_json::Value) -> Vec<Message> {
        self.conceded = false;
        match self.prompt(prompt) { Prompt::Client(messages) => messages, Prompt::Answer(_) => vec![] }
    }

    /// The client's player confirmed Surrender: the duel is over for them (`concede` says what is sent).
    pub fn conceded(&self) -> bool {
        self.conceded
    }

    /// Each Konami id's card kind (CARD_Prop: 13 a Spell, 14 a Trap): a duel's stats count the client's activations.
    pub fn card_kinds(&mut self, kinds: HashMap<u16, u32>) {
        self.card_kinds = kinds;
    }

    /// What the client's player did in the duel so far: their summons, Spells and Traps, how low their LP went, and
    /// the win's reason (`crate::titles`).
    pub fn stats(&self) -> &crate::titles::DuelStats {
        &self.stats
    }

    /// An engine team's LP is now `lp`: kept, and the client's lowest noted for its stats.
    fn set_lp(&mut self, team: usize, lp: i64) {
        self.lp[team] = lp;
        if self.side(team as u64) == CLIENT {
            self.stats.lowest_change = self.stats.lowest_change.min(lp - self.start_lp[team]);
        }
    }

    /// The Tuners among the cards, by Konami id: a Synchro Summon's tuning tells the Tuners' levels from the others'.
    pub fn tuners(&mut self, cids: HashSet<u16>) {
        self.tuners = cids;
    }

    /// The same for a spectator watching from player 0's side, who sees neither player's hidden cards.
    pub fn spectating(first: u32, decks: [&[u16]; 2], cards: HashMap<u16, CardStats>) -> (Translator, Vec<Message>) {
        Translator::build(first, decks, cards, [true, true], false)
    }

    fn build(first: u32, decks: [&[u16]; 2], cards: HashMap<u16, CardStats>, hidden: [bool; 2], in_order: bool) -> (Translator, Vec<Message>) {
        Translator::build_piles(first, decks, cards, hidden, hidden, in_order)
    }

    fn build_piles(first: u32, decks: [&[u16]; 2], cards: HashMap<u16, CardStats>, hidden: [bool; 2], hidden_piles: [bool; 2],
        in_order: bool) -> (Translator, Vec<Message>) {
        let mut sides = [Side::default(), Side::default()];
        // Every zone usable, as Konami's openings say (1006 0x3FF03FF): the client's starting mask isn't known, and a
        // later disabled zone is drawn against it.
        let mut out = vec![command(cmd::ZONES_USABLE, [ALL_ZONES_USABLE, 0, 0, 0])];
        // Each side's cards by the parity of their uids, from 2: the client's even, the opponent's odd (`uid_for`).
        let mut in_order_next = 1;
        for (p, deck) in decks.iter().enumerate() {
            let mut next = 2 + p as u32;
            for (i, &row) in deck.iter().enumerate() {
                let uid = if in_order { next_uid(true, &mut in_order_next, 0) } else { uid_for(&mut next, p as u32) };
                sides[p].zone(zone::DECK).push(Card { uid, row });
                let shown = if hidden_piles[p] { 0 } else { row as u32 };
                out.push(Cmd::Card { uid, open: false, row: shown, place: table_place(p as u32, zone::DECK, i) }.message());
            }
        }
        let t = Translator {
            bench: [None, None],
            partner_turn: [false; 2],
            tag_faces: [None, None],
            tag_avatars: [vec![], vec![]],
            partner_first: [false; 2],
            first,
            sides,
            cards,
            turn_player: first,
            turns: 0,
            foe_full_at_turn: false,
            pending: None,
            coin_call: None,
            unshown: HashSet::new(),
            chain_list: false,
            window: None,
            after_chain: false,
            summon_window: false,
            stop: false,
            stopping: false,
            pace: false,
            paused: None,
            next_pause: 1,
            chaining: None,
            in_battle: false,
            battle_phase: false,
            hint: 0,
            hint_note: None,
            next_text: 0,
            picks: vec![],
            list_order: vec![],
            result: None,
            hidden,
            hidden_piles,
            hides_partner: false,
            seen_hand: vec![],
            destiny: [false; 2],
            opened_hand: vec![],
            public: vec![],
            revealed: vec![],
            field_pictures: Default::default(),
            lang: 1,
            card_names: Default::default(),
            records: HashMap::new(),
            kinds: HashMap::new(),
            deck_tops: [None; 2],
            attacker: None,
            solving: None,
            ahead: vec![],
            asking: Asking::Prompt,
            taken_back: false,
            notes: vec![],
            hints: false,
            decks_reversed: false,
            positions: HashMap::new(),
            token_rows: HashMap::new(),
            tokens: vec![],
            next_token: FIRST_TOKEN_UID,
            tokens_made: 0,
            in_order,
            reserved_token: None,
            tuners: HashSet::new(),
            field_types: HashMap::new(),
            summoning: None,
            auto_place: true,
            surrender: true,
            conceded: false,
            stats: Default::default(),
            card_kinds: HashMap::new(),
            lp: [0; 2],
            start_lp: [0; 2],
            counters: HashMap::new(),
            declared: 0,
            pad: None,
            revealing: vec![],
            limbo: vec![],
            creating: false,
            next_created: FIRST_CREATED_UID,
            materials: vec![],
            mixed: false,
            option_cards: false,
            sum_text: None,
            chain: vec![],
            staged: None,
            links: vec![],
            relations: vec![],
            target_marks: vec![],
            lasting: vec![],
            turn_counts: HashMap::new(),
        };
        with_card_ids(&t.cards, &mut out);
        let mut t = t;
        t.note_deck_tops(&out);
        (t, out)
    }

    /// The lines for the player's chat window since the last call (an option list's texts): what a duel window can't
    /// say, as the client takes only text ids there.
    /// A text of the server's own for a dialog's message or label: the message carrying it (`duel::text_message`) goes
    /// into `out`, ahead of the dialog, and the duel prompt id that names it is returned. The connection DLL keeps the
    /// texts by slot and answers the client's lookups of those ids (`tools/mod/dialog-text.h`); slots are used in turn,
    /// so a text stays until 256 more have been sent.
    fn text(&mut self, out: &mut Vec<Message>, text: &str) -> u32 {
        let slot = self.next_text % TEXT_SLOTS;
        self.next_text = self.next_text.wrapping_add(1);
        out.push(text_message(slot, text));
        TEXT_IDS + slot
    }

    /// A card choice's message after the selection hint `hint`: the card's own string when the hint is one (code << 20
    /// | n), the client's text where one says the same, else the server's own words for EDOPro's hint in the player's language (`hint_words`).
    fn hint_message(&mut self, out: &mut Vec<Message>, hint: u64) -> Option<u32> {
        if let Some((_, note)) = self.hint_note.take().filter(|(h, _)| *h == hint && hint != 0) {
            return Some(self.text(out, &note));
        }
        if let Some(id) = hint_text(hint) {
            return Some(id);
        }
        let words = hint_words(hint, self.lang)?;
        Some(self.text(out, words))
    }

    /// A line for the player's chat window with the next choice (`take_notes`).
    pub fn note(&mut self, text: impl Into<String>) {
        self.notes.push(text.into());
    }

    /// A click hint (what to click, how to take a pick back) for the chat window: sent only when the player turned
    /// `/hints` on. The option lists' texts and a shown Deck are information and go through `note`.
    pub fn click_hint(&mut self, text: impl Into<String>) {
        if self.hints {
            self.notes.push(text.into());
        }
    }

    /// The player's `/hints` setting for this duel.
    pub fn set_hints(&mut self, on: bool) {
        self.hints = on;
    }

    pub fn take_notes(&mut self) -> Vec<String> {
        std::mem::take(&mut self.notes)
    }

    /// The duel's result for the client (1 won, 2 lost, 3 draw), once the engine ended the duel.
    pub fn result(&self) -> Option<u32> {
        self.result
    }

    /// The client's engine player of an engine team.
    fn player(&self, team: &Json) -> u32 {
        if team.as_u64() == Some(0) { self.first } else { 1 - self.first }
    }

    /// The client's player of an engine team.
    fn side(&self, team: u64) -> u32 {
        if team == 0 { self.first } else { 1 - self.first }
    }

    /// The thinking marker for an engine team's decision ([`THINKING`]): `on` before it, off after.
    pub fn thinking(&self, team: u64, on: bool) -> Message {
        crate::duel::command(THINKING, [self.side(team), on as u32, 0, 0])
    }

    /// The monsters someone else's Battle Phase prompt can attack with, for this client's swords ([`ATTACKERS`]), held for
    /// a moment when a computer answers it; none for any other prompt. What can attack is open to everyone: the monsters'
    /// positions, their attacks and the effects on them all are.
    pub fn attackers(&self, m: &Json, computer: bool) -> Option<Message> {
        let ask = Ask::lenient(m).ok().flatten().filter(|a| matches!(a, Ask::BattleCmd(_)))?;
        let places = command_list(&ask, "attacks").into_iter().filter_map(|(loc, _)| self.place(loc));
        let zones = places.filter(|p| p >> 8 & 0xFF == 0).fold(0u32, |zones, p| zones | 1 << ((p >> 16) + if p & 0xFF == CLIENT { 0 } else { 16 }));
        Some(crate::duel::command(ATTACKERS, [zones, u32::from(computer && zones != 0), 0, 0]))
    }

    /// Whether an engine prompt asks this client (not the other side).
    pub fn prompted(&self, m: &Json) -> bool {
        matches!(Ask::lenient(m), Ok(Some(ask)) if self.side(ask.player()) == CLIENT)
    }

    /// The row the client gets for a card at a place: none for the opponent's hidden cards when hiding.
    fn shown_row(&self, place: &Place, row: u16) -> u32 {
        let lies_open = place.zone > zone::FIELD_SPELL || place.face_up;
        let piled = matches!(place.zone, zone::HAND | zone::DECK | zone::EXTRA);
        if self.hides(place.player, place.zone) && (piled || !lies_open) { 0 } else { row as u32 }
    }

    /// Whether the client is told nothing of a side's cards at a zone (the ones that lie face down, for a field zone).
    fn hides(&self, player: u32, zone: u32) -> bool {
        let piled = matches!(zone, zone::HAND | zone::DECK | zone::EXTRA);
        if piled { self.hidden_piles[player as usize] } else { self.hidden[player as usize] }
    }

    /// The card table entry that gives the client card `uid` with its card, when it holds that card without one (an
    /// opponent's card in the hand, Deck, Extra Deck or face down, about to be shown): before its Fusion or Synchro
    /// animation, its Tribute or material effect, its activation. The client draws an animation's card from its card
    /// table, so without it Jaden's Fusion Summons showed only the light (#79); Konami's server sent the same entry
    /// first (its 228 duel logs never name a card the client holds without one, `duelcheck/shown.rs`).
    fn reveal(&self, uid: u32) -> Option<Message> {
        for (player, side) in self.sides.iter().enumerate() {
            let player = player as u32;
            for (&zone, cards) in &side.zones {
                let Some(at) = cards.iter().position(|c| c.uid == uid) else { continue };
                let field = zone <= zone::FIELD_SPELL;
                let (face_up, defense) = if field { self.positions.get(&(player, zone)).copied().unwrap_or_default() } else { (false, false) };
                let index = if field { 0 } else { at };
                let row = cards[at].row;
                if self.shown_row(&Place { player, zone, index, face_up, defense }, row) != 0 {
                    return None;
                }
                return Some(Cmd::Card { uid, open: open(zone), row: row as u32, place: table_place(player, zone, index) }.message());
            }
        }
        None
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sort_of_the_decks_bottom_is_told_from_its_top_by_the_order_the_engine_lists_them() {
        let at = |seqs: &[u64]| seqs.iter().map(|&s| Loc { location: 1, sequence: s, ..Loc::default() }).collect::<Vec<_>>();
        assert!(prompts::deck_bottom(&at(&[0, 1, 2])), "the bottom, listed from the bottom up");
        assert!(!prompts::deck_bottom(&at(&[34, 33, 32, 31, 30])), "the top, listed from the top down");
        assert!(!prompts::deck_bottom(&at(&[2, 1, 0])), "a whole Deck from its top");
        assert!(!prompts::deck_bottom(&at(&[0])), "one card has no order");
    }

    #[test]
    fn a_field_spell_without_a_field_picture_shows_the_plain_board() {
        // The client loads data/field/<id>_1.png for FieldChange (7): a Field Spell the game never had (The Seal of
        // Orichalcos, 10327) would turn the field white, so it gets 0, the plain board; one with a picture its id.
        let (mut t, _) = Translator::new(0, [&[], &[]], HashMap::new());
        t.field_pictures = std::sync::Arc::new([4336u16].into_iter().collect());
        let field = |cid| {
            let from = crate::wire::Place { player: 0, zone: zone::HAND, index: 0, face_up: false, defense: false };
            let to = crate::wire::Place { player: 0, zone: zone::FIELD_SPELL, index: 0, face_up: true, defense: false };
            t.presented(vec![], cid, from, to, moves::MOVE_ACTIVATE)
        };
        // The FieldChange command (duel command 7) and its first parameter.
        let sent = |cid| field(cid).iter().find(|m| m.get("id").and_then(Value::as_u32) == Some(cmd::FIELD_CHANGE)).and_then(|m| m.get("param1").and_then(Value::as_u32));
        assert_eq!((sent(4336), sent(10327)), (Some(4336), Some(0)));
    }

    #[test]
    fn a_field_spell_leaving_shows_the_other_sides_still_face_up() {
        // The Seal of Orichalcos beside Sogen, or the older of two Field Spells sent away by the newer one's activation:
        // the board shows the Field Spell that stays, the plain board once there is none.
        let stats = |cid| CardStats { cid, atk: 0, def: 0, level: 0, attribute: 0, race: 0 };
        let (mut t, _) = Translator::new(CLIENT, [&[], &[]], HashMap::from([(1u16, stats(4339)), (2, stats(4336))]));
        t.sides[CPU as usize].zone(zone::FIELD_SPELL).push(Card { uid: 1, row: 1 });
        t.positions.insert((CPU, zone::FIELD_SPELL), (true, false));
        let leaves = |t: &Translator| {
            let from = crate::wire::Place { player: CLIENT, zone: zone::FIELD_SPELL, index: 0, face_up: true, defense: false };
            let to = crate::wire::Place { player: CLIENT, zone: zone::GRAVE, index: 0, face_up: true, defense: false };
            let out = t.presented(vec![], 4336, from, to, 0);
            out.iter().find(|m| m.get("id").and_then(Value::as_u32) == Some(cmd::FIELD_CHANGE)).and_then(|m| m.get("param1").and_then(Value::as_u32))
        };
        assert_eq!(leaves(&t), Some(4339));
        t.positions.insert((CPU, zone::FIELD_SPELL), (false, false));
        assert_eq!(leaves(&t), Some(0), "a Set one shows nothing");
        t.sides[CPU as usize].zone(zone::FIELD_SPELL).clear();
        assert_eq!(leaves(&t), Some(0));
    }

    /// Issue #99: the client takes a card's owner from its uid's parity (the hover frame: red on the opponent's cards, and
    /// on half of the player's own while the uids ran 1, 2, 3 across both decks). Each side's deck, Extra Deck, tokens and
    /// made cards take their own parity: the client's even, the opponent's odd, as in Konami's logs.
    #[test]
    fn each_sides_cards_have_uids_of_its_own_parity() {
        let (mut t, table) = Translator::new(CLIENT, [&[10, 11, 12, 13, 14], &[20, 21, 22]], HashMap::new());
        let extra = t.extra_decks([&[30, 31, 32], &[40, 41]]);
        let entries: Vec<(u32, u32)> = table.iter().chain(&extra).filter_map(|m| match Cmd::decode(
            m.get("id").and_then(Value::as_u32)?, ["param1", "param2", "param3", "param4"].map(|k| m.get(k).and_then(Value::as_u32).unwrap_or(0))) {
            Some(Cmd::Card { uid, place, .. }) => Some((uid, place & 1)),
            _ => None,
        }).collect();
        assert_eq!(entries.len(), 13);
        for (uid, player) in &entries {
            assert_eq!(uid & 1, *player, "uid {uid} on side {player}");
        }
        let uids: std::collections::HashSet<u32> = entries.iter().map(|e| e.0).collect();
        assert_eq!(uids.len(), entries.len(), "every uid once");
        let mut next = moves::FIRST_TOKEN_UID;
        let made: Vec<u32> = [1, 1, 0, 1].iter().map(|&p| moves::uid_for(&mut next, p)).collect();
        assert_eq!(made, [0x4001, 0x4003, 0x4004, 0x4005], "tokens and made cards too, each new");
    }

    #[test]
    fn a_set_field_spell_is_activated_from_the_field_zone_and_shows_its_field() {
        // Live (2026-11-26, Sogen Set then activated): keyed as Spell & Trap zone 5, the activation had no menu, and
        // turned face up the card left the plain board. The client keys and sends the Field Zone as (zone 10, index 0).
        let sogen = CardStats { cid: 4339, atk: 0, def: 0, level: 0, attribute: 0, race: 0 };
        let (mut t, _) = Translator::new(CLIENT, [&[], &[]], HashMap::from([(1u16, sogen)]));
        t.field_pictures = std::sync::Arc::new([4339u16].into_iter().collect());
        t.sides[CLIENT as usize].zone(zone::FIELD_SPELL).push(Card { uid: 1, row: 1 });
        t.positions.insert((CLIENT, zone::FIELD_SPELL), (false, false));
        let mut idle = idle_with_activations(1);
        idle["activates"][0] = json!({ "controller": 0, "location": loc::SZONE, "sequence": 5, "cid": 4339, "description": 0 });
        assert!(matches!(t.prompt(&idle), Prompt::Client(_)));
        let key = table_place(CLIENT, zone::FIELD_SPELL, 0);
        assert!(t.command_map(&Ask::lenient(&idle).unwrap().unwrap()).iter().any(|&(place, bits)| place == key && bits & 1 << 3 != 0));
        assert_eq!(t.unreachable_answers(), Vec::<String>::new());
        let activate = CardCommand { command: 3, player: CLIENT, zone: zone::FIELD_SPELL, index: 0 };
        assert_eq!(t.command(activate), Some(Prompt::Answer(json!({ "type": resp::IDLECMD, "action": 5, "index": 0 }))));
        // The flip: the field's background with it.
        let at = Loc { controller: 0, location: loc::SZONE, sequence: 5, ..Loc::default() };
        let field = t.turn(&at, pos::FACEUP_ATTACK);
        let changed = field.iter().find(|m| m.get("id").and_then(Value::as_u32) == Some(cmd::FIELD_CHANGE));
        assert_eq!(changed.and_then(|m| m.get("param1").and_then(Value::as_u32)), Some(4339));
    }

    #[test]
    fn the_picks_of_a_card_list_are_capped() {
        let (mut t, _) = Translator::new(0, [&[], &[]], HashMap::new());
        for i in 0..1_000_000 {
            t.pick(i);
        }
        assert_eq!(t.picks.len(), MAX_PICKS);
    }

    /// An idle prompt of the client's: the hand card at sequence 0 offers `effects` activations.
    fn idle_with_activations(effects: u64) -> Json {
        let activates: Vec<Json> = (0..effects)
            .map(|e| json!({ "controller": 0, "location": loc::HAND, "sequence": 0, "cid": 4007, "description": e }))
            .collect();
        json!({ "type": msg::SELECT_IDLECMD, "player": 0, "summons": [], "special_summons": [], "pos_changes": [],
                "monster_sets": [], "spell_sets": [], "activates": activates, "to_bp": false, "to_ep": true, "shuffle": false })
    }

    #[test]
    fn a_card_offering_two_effects_asks_which_and_both_are_reachable() {
        let (mut t, _) = Translator::new(CLIENT, [&[], &[]], HashMap::new());
        assert!(matches!(t.prompt(&idle_with_activations(2)), Prompt::Client(_)));
        // The round trip (the duel check's): before the card list, only the first effect was reachable.
        assert_eq!(t.unreachable_answers(), Vec::<String>::new());
        let activate = CardCommand { command: 3, player: CLIENT, zone: zone::HAND, index: 0 };
        let Some(Prompt::Client(list)) = t.command(activate) else { panic!("a card list") };
        let begin = list.iter().find(|m| m.get("id").and_then(yo3_proto::Value::as_u32) == Some(cmd::LIST_BEGIN)).expect("a list");
        assert_eq!(begin.get("param1").and_then(yo3_proto::Value::as_u32), Some(2));
        t.pick(1);
        assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": resp::IDLECMD, "action": 5, "index": 1 }))));
    }

    #[test]
    fn the_round_trip_names_an_option_no_menu_reaches() {
        let (mut t, _) = Translator::new(CLIENT, [&[], &[]], HashMap::new());
        let mut idle = idle_with_activations(1);
        // A card where the client has no menu (an Xyz material, location 0x80; the Deck has the pile's menu since the
        // Special Summons from the Deck were offered there).
        idle["activates"][0]["location"] = json!(0x80);
        assert!(matches!(t.prompt(&idle), Prompt::Client(_)));
        let missing = t.unreachable_answers();
        assert!(missing.len() == 1 && missing[0].starts_with("activates[0]"), "{missing:?}");
    }
}
