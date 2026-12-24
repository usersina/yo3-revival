//! Duel server: the connection DuelManager (0x50F690) opens at the address in the 0x22C4 push.
//!
//! Both directions are key/value messages carrying a duelRequestName; see "Duel connection" in
//! `docs/protocol.md`. The server drives the duel with engine commands, which the client's scenes
//! pop one at a time. Against an NPC it plays the janken as the CPU and runs the rules engine (see
//! `translate.rs`); a duel between two players runs at a shared table (`table.rs`).
use crate::lock::Locked;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use yo3_proto::{Message, Packet, Value};

use crate::banter::{self, Banter, Said};
use crate::llm_voice::Llm;
use crate::mind::{self, Mind};
use crate::engine::{Answer, Engine};
use crate::front::{Deck, DuelEntry, Ended, Hub, Outbox, SINGLE_MODE, World};
use crate::table::Table;
use crate::translate::{Prompt, Repeats, Translator};
use crate::wire::{Cmd, Place, cmd, request, result, table_place, zone};

/// Request id of the server's duel messages. A guess: the pump (0x5233A0) reads only
/// duelRequestName, and treats a negative id as a lost connection.
pub const SERVER_DUEL: u32 = 0x200D;
/// The client's first message on the duel connection, {player_id, autoSet} (0x50FAD1).
const ENTER: u32 = 0x200A;
/// A spectator's first message on the duel connection (DuelManager's watching state 0x50F320), instead of ENTER.
const WATCH: u32 = 0x1838;
/// Every later client message (0x49F990), told apart by duelRequestName.
const CLIENT_DUEL: u32 = 0x200C;


/// Turn order as the janken commands give it: 1 first, 2 second.
pub(crate) const FIRST: u32 = 1;
pub(crate) const SECOND: u32 = 2;

const DRAW_PHASE: u32 = 0;
const OPENING_HAND: usize = 5;
/// Engine players: the client is player 0 (setup PlayerNum), the CPU player 1.
pub(crate) const CLIENT: u32 = 0;
pub(crate) const CPU: u32 = 1;

/// The server's clock check for every duel between players (once a second, and in tests at any `now`). A table that
/// is busy (its lock is held, say by an engine call) is skipped until the next second; one that panicked, under its
/// lock or in this very check, ends its duel as a draw and goes, so one bad table never stops the others' clocks.
pub fn tick_tables(hub: &Arc<Mutex<Hub>>, now: std::time::Instant) {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::TryLockError;
    let tables: Vec<_> = hub.locked().tables.iter().map(|(id, t)| (*id, t.clone())).collect();
    let mut broken = vec![];
    for (id, table) in tables {
        match table.try_lock() {
            Ok(mut t) => {
                if catch_unwind(AssertUnwindSafe(|| t.tick(now))).is_err() {
                    broken.push((id, table.clone()));
                }
            }
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Poisoned(_)) => broken.push((id, table.clone())),
        }
    }
    let tags: Vec<_> = hub.locked().tag_tables.iter().map(|(id, t)| (*id, t.clone())).collect();
    for (id, table) in tags {
        let fine = match table.try_lock() {
            Ok(mut t) => catch_unwind(AssertUnwindSafe(|| t.tick(now))).is_ok(),
            Err(TryLockError::WouldBlock) => true,
            Err(TryLockError::Poisoned(_)) => false,
        };
        if !fine {
            tracing::error!("tag duel {id}: its table panicked; the duel ends as a draw");
            let mut t = table.locked();
            let _ = catch_unwind(AssertUnwindSafe(|| t.abort()));
            drop(t);
            hub.locked().end_match(id, None);
        }
    }
    for (id, table) in broken {
        tracing::error!("duel {id}: its table panicked; the duel ends as a draw");
        let mut t = table.locked();
        let _ = catch_unwind(AssertUnwindSafe(|| t.abort()));
        drop(t);
        hub.locked().end_match(id, None);
    }
}

/// The duel prompt ids that name the server's texts: `TEXT_IDS + slot`, slots used in turn. The client's table
/// (data manager +8, vector at +0x84) is a few hundred texts long; the DLL answers only ids past its end, and the
/// Select dialog keeps 14 bits of a label's id (0x4C592E), so they sit at the top of that range.
pub const TEXT_IDS: u32 = 0x3F00;
pub const TEXT_SLOTS: u32 = 0x100;
/// The most UTF-16 units of one text: a message is built in a 1024-unit buffer (0x519870).
const TEXT_MAX: usize = 400;

/// A text for the duel prompt id `TEXT_IDS + slot`, sent before the dialog that names it. The client's dialogs show
/// HTML (Flash htmlText), so markup characters are escaped; `@n…@0` colours as in the client's own texts.
pub fn text_message(slot: u32, text: &str) -> Message {
    let (mut escaped, mut units) = (String::new(), 0);
    for c in text.chars().filter(|&c| c != '\0') {
        let mut one = [0; 4];
        let piece = match c {
            '<' => "&lt;",
            '>' => "&gt;",
            '&' => "&amp;",
            c => &*c.encode_utf8(&mut one),
        };
        units += piece.encode_utf16().count();
        if units > TEXT_MAX {
            break;
        }
        escaped.push_str(piece);
    }
    Message::reply(SERVER_DUEL)
        .with("duelRequestName", Value::U32(request::REVIVAL_TEXT))
        .with("slot", Value::U32(slot))
        .with("text", Value::text(&escaped))
}

/// An engine command, as pump case 0x11 reads it.
pub fn command(id: u32, params: [u32; 4]) -> Message {
    let m = Message::reply(SERVER_DUEL).with("duelRequestName", Value::U32(request::ENGINE_COMMAND)).with("id", Value::U32(id));
    params.iter().zip(["param1", "param2", "param3", "param4"]).fold(m, |m, (v, k)| m.with(k, Value::U32(*v)))
}

/// The commands each card offers, as {place, command bits} (pump case 0x12), then the other flags as {key,
/// value} bytes (the phase panel reads key = button 0 DP .. 5 EP, value != 0 = enabled; 0x501C00). Places are
/// `player | zone << 8 | index << 16`; bit n is the menu entry n (see [`CardCommand`]).
pub fn command_data(cards: &[(u32, u32)], flags: &[(u8, u8)]) -> Message {
    let mut data: Vec<u8> = cards.iter().flat_map(|(place, bits)| place.to_be_bytes().into_iter().chain(bits.to_be_bytes())).collect();
    data.extend(flags.iter().flat_map(|(k, v)| [*k, *v]));
    Message::reply(SERVER_DUEL)
        .with("duelRequestName", Value::U32(request::COMMAND_DATA))
        .with("comIDsize", Value::U32(cards.len() as u32))
        .with("helpIDsize", Value::U32(0))
        .with("otherFlagSize", Value::U32(flags.len() as u32))
        .with("COMIDDATA", Value::Bin(data))
}

/// A command the player chose from a card's menu (client duelRequestName 2). `command` is the bit
/// number: 0 Attack, 1 See Details, 2 Special Summon, 3 Activate Effect, 4 Summon, 5 Flip Summon,
/// 6 and 7 Set, 8 to Attack Position, 9 to Defence Position, 10 Surrender, 11 Confirm, 12 Draw,
/// 13 Shuffle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardCommand {
    pub command: u32,
    pub player: u32,
    pub zone: u32,
    pub index: u32,
}

impl CardCommand {
    pub fn from_message(m: &Message) -> Option<CardCommand> {
        let int = |k| m.get(k).and_then(Value::as_u32);
        if m.request() != Some(CLIENT_DUEL) || int("duelRequestName") != Some(request::CARD_COMMAND) {
            return None;
        }
        Some(CardCommand { command: int("CommandID")?, player: int("player")?, zone: int("position")?, index: int("index")? })
    }
}

/// A client message on the duel connection (request 0x200C), by its duelRequestName ([`request`]). Read here once;
/// NPC duels (`Duel`) and duels between players (`Table`) act on it, and [`Translator::request`] answers the ones
/// that are answers to the engine's prompts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ClientRequest {
    /// A card menu entry (2).
    Command(CardCommand),
    /// A phase button {phase} (3): 0 DP .. 5 EP.
    Phase(u32),
    /// A closing dialog's result {DLGResult} (4): its button, or a card list's number of picks.
    DialogResult(u32),
    /// The field's right-click (5), while the command map's other flag 6 is set.
    RightClick,
    /// A card list's pick {index: its list position} (7); the first pick's own message (6) is not read.
    Pick(u32),
    /// The janken hand {selectHand} (0xC): 0 rock, 1 scissors, 2 paper.
    Hand(u32),
    /// First or second {choice} (0xD): [`FIRST`] or [`SECOND`].
    Order(u32),
    /// Card Swap is done (0xE).
    Swapped,
    /// The duel options {autoSet} (0xF): auto card placing.
    Options { auto_place: bool },
    /// The connection DLL's settle answer {seq} (`clock::SETTLED`).
    Settled(u32),
    /// The connection DLL's stop request (`request::REVIVAL_STOP`): the next chain chance asks, whatever it holds.
    Stop,
    /// The connection DLL's answer to pause marker {seq} (`request::REVIVAL_CAUGHT_UP`): the client has caught up.
    CaughtUp(u32),
}

impl ClientRequest {
    pub fn of(m: &Message) -> Option<ClientRequest> {
        let int = |k| m.get(k).and_then(Value::as_u32);
        if m.request() != Some(CLIENT_DUEL) {
            return None;
        }
        Some(match int("duelRequestName")? {
            request::CARD_COMMAND => ClientRequest::Command(CardCommand::from_message(m)?),
            request::PHASE_BUTTON => ClientRequest::Phase(int("phase")?),
            request::DIALOG_RESULT => ClientRequest::DialogResult(int("DLGResult")?),
            request::RIGHT_CLICK => ClientRequest::RightClick,
            request::PICK => ClientRequest::Pick(int("index")?),
            request::SELECT_HAND => ClientRequest::Hand(int("selectHand").unwrap_or(0) % 3),
            request::SELECT_FIRST => ClientRequest::Order(if int("choice") == Some(SECOND) { SECOND } else { FIRST }),
            request::SWAPPED => ClientRequest::Swapped,
            request::DUEL_OPTIONS => ClientRequest::Options { auto_place: int("autoSet") != Some(0) },
            crate::clock::SETTLED => ClientRequest::Settled(int("seq").unwrap_or(0)),
            request::REVIVAL_STOP => ClientRequest::Stop,
            request::REVIVAL_CAUGHT_UP => ClientRequest::CaughtUp(int("seq")?),
            _ => return None,
        })
    }
}

/// The setup message: who goes first, and both decks' sizes.
/// The translator of an NPC duel: `decks` are the player's and the NPC's main decks (CARD_Prop rows), and the NPC's
/// hidden cards (deck, hand, extra deck, face-down) reach the client without their rows, as a player opponent's do.
/// The client shows any card it has a row for, face-down or not (the attack-target window, the card panel).
pub fn npc_translator(first: u32, decks: [&[u16]; 2], cards: HashMap<u16, crate::translate::CardStats>) -> (Translator, Vec<Message>) {
    Translator::against_player(first, decks, cards)
}

pub(crate) fn setup(first: u32, mine: &Deck, theirs: &Deck) -> Message {
    let len = |cards: &Vec<u16>| cards.len() as u32;
    // PlayerType: 0 for the client, 1 for the CPU (meaning unknown, a guess).
    [
        ("FirstPlayer", first),
        ("PlayerNum", CLIENT),
        ("PlayerType001", 0),
        ("PlayerType002", 1),
        ("MainDeckNum001", len(&mine.main)),
        ("MainDeckNum002", len(&theirs.main)),
        ("ExtraDeckNum001", len(&mine.extra)),
        ("ExtraDeckNum002", len(&theirs.extra)),
    ]
    .into_iter()
    .fold(Message::reply(SERVER_DUEL).with("duelRequestName", Value::U32(request::DUEL_SETUP)), |m, (k, v)| m.with(k, Value::U32(v)))
}

/// The deck and extra deck piles of both players, from the setup's counts: after the setup and before any draw.
pub(crate) fn piles() -> [Message; 4] {
    [(CLIENT, zone::DECK), (CPU, zone::DECK), (CLIENT, zone::EXTRA), (CPU, zone::EXTRA)].map(|(player, zone)| command(cmd::DECK_RESET, [player, zone, 0, 0]))
}

/// A replay's pile counts (`cmd::PILE_COUNT`): with no setup message the piles would be drawn empty (#101).
pub(crate) fn pile_counts(decks: [&Deck; 2]) -> [Message; 4] {
    let len = |cards: &Vec<u16>| cards.len() as u32;
    [(CLIENT, zone::DECK, len(&decks[0].main)), (CPU, zone::DECK, len(&decks[1].main)), (CLIENT, zone::EXTRA, len(&decks[0].extra)), (CPU, zone::EXTRA, len(&decks[1].extra))]
        .map(|(player, zone, count)| command(cmd::PILE_COUNT, [player, zone, count, 0]))
}

/// The janken {result, the opponent's hand, own hand} as the player who went first saw it, given as seat 0's (or the
/// player's) was: `lead_saw_it` when that player is the one who went first.
pub fn lead_janken([result, theirs, mine]: [u32; 3], lead_saw_it: bool) -> [u32; 3] {
    if lead_saw_it { [result, theirs, mine] } else { [[0, 2, 1][result as usize % 3], mine, theirs] }
}

/// The commands of a duel's replay (`duellog.rs`): the duel from the side of the player who went first (the first
/// deck), from the janken through the card table and the duel's events to the match's end, every card with its row
/// (Konami's replays hide no card: no card table entry with row 0 in 227 original logs, so both hands show). `history`
/// is every engine message of the duel.
pub fn replay_commands(world: &World, decks: [&Deck; 2], janken: [u32; 3], lp: u32, history: &[serde_json::Value]) -> Vec<[u32; 6]> {
    tag_replay_commands(world, decks, None, janken, lp, history)
}

/// A tag duel's partners for its replay, by replay seat (the one who went first, then the other): each partner's (main,
/// extra) rows, and each seat's (leader's name, partner's name, partner's face) for the connection DLL's 0x5F2. Seat 1,
/// going second, starts with its partner's cards in play, as the engine played it.
pub struct ReplayTag {
    pub partners: [(Vec<u16>, Vec<u16>); 2],
    pub faces: Option<[(String, String, u32); 2]>,
}

/// What an NPC duel's engine played, by client side (the player, the NPC), kept for its replay.
#[derive(Clone)]
struct Played {
    decks: [Deck; 2],
    partners: Option<[(Vec<u16>, Vec<u16>); 2]>,
    faces: Option<[(String, String, u32); 2]>,
    /// The partners' NPC ids, the player's and the NPC's (0 none).
    partner_ids: [u32; 2],
}

/// [`replay_commands`] for a duel that may be a tag duel: with `tag`, the partners' cards come in at each MSG_TAG_SWAP
/// and the 0x5F2s say who plays, as in the duel (the names' texts are not kept: the DLL names them in a replay).
pub fn tag_replay_commands(world: &World, decks: [&Deck; 2], tag: Option<&ReplayTag>, janken: [u32; 3], lp: u32,
                           history: &[serde_json::Value]) -> Vec<[u32; 6]> {
    let view = world.card_view();
    let (mut translator, table) = Translator::new(CLIENT, [&decks[0].main, &decks[1].main], view.cards.clone());
    translator.tokens(world.token_rows.clone());
    translator.tuners(view.tuners.clone());
    let [result, theirs, mine] = janken;
    let mut messages = vec![
        command(cmd::JANKEN_BEGIN, [0; 4]),
        command(cmd::JANKEN_RESOLVE, [result, theirs, mine, 0]),
        command(cmd::FIRST_BEGIN, [0; 4]),
        command(cmd::FIRST_RESOLVE, [FIRST, 0, 0, 0]),
    ];
    messages.extend(table);
    messages.extend(translator.extra_decks([&decks[0].extra, &decks[1].extra]));
    if let Some(t) = tag {
        translator.partners([(&t.partners[0].0, &t.partners[0].1), (&t.partners[1].0, &t.partners[1].1)]);
        translator.partner_first(1);
        if let Some(faces) = &t.faces {
            translator.tag_faces(faces.clone());
        }
    }
    messages.extend(translator.opening(lp));
    messages.extend(pile_counts(decks));
    messages.extend(piles());
    messages.extend(translator.tag_opening());
    messages.extend(translator.events(history));
    // The match's end for the leading player, which takes a watching client's DuelResult out of the duel.
    messages.push(command(cmd::MATCH_END, [translator.result().unwrap_or(3), 0, 0, 0]));
    crate::duellog::commands(&messages)
}

/// Fisher-Yates.
pub(crate) fn shuffle(rng: &mut u64, cards: &mut [u16]) {
    for i in (1..cards.len()).rev() {
        let j = (next(rng) % (i as u64 + 1)) as usize;
        cards.swap(i, j);
    }
}

/// xorshift64*
pub(crate) fn next(rng: &mut u64) -> u64 {
    *rng ^= *rng >> 12;
    *rng ^= *rng << 25;
    *rng ^= *rng >> 27;
    rng.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

/// What the NPC's chats look at (#124): the shared table, the duel's own `Track` of events, whether the NPC's seat reads
/// hidden cards, and the card names.
struct SightState {
    sight: Arc<crate::llm_voice::Sight>,
    track: crate::decision::Track,
    sees: bool,
    names: Arc<std::collections::HashMap<u16, String>>,
}

/// One client's duel connection: against the server as the CPU, or at a table against another player.
pub struct DuelSession {
    identity: Option<crate::auth::Identity>,
    /// The LP this NPC duel started with (the `start-lp` setting at its start).
    start_lp: u32,
    world: Arc<World>,
    hub: Arc<Mutex<Hub>>,
    /// What the player brought (found by the player_id of 0x200A).
    entry: Option<DuelEntry>,
    /// The player, from 0x200A.
    player_id: Option<u32>,
    /// The rules engine running this duel, once it started.
    engine: Option<(Engine, Translator)>,
    /// The result went to the player's front connection.
    reported: bool,
    rng: u64,
    /// This connection's outbox, and in a duel against another player the shared table and this client's seat.
    outbox: Option<Outbox>,
    table: Option<(Arc<Mutex<Table>>, usize)>,
    /// The same at a tag duel among people (#97).
    tag_table: Option<(Arc<Mutex<crate::tag_table::TagTable>>, usize)>,
    /// Watching a duel between players: nothing it sends matters after 0x1838.
    watching: bool,
    /// The turn order was taken (against the CPU, once per duel): no second engine for a repeated 0xD or janken.
    ordered: bool,
    /// The address this connection comes from, which must be the one of the front connection that brought the deck.
    peer: Option<std::net::IpAddr>,
    /// The duel this connection came for is over (its match ended before it sat): nothing it sends matters.
    closed: bool,
    /// The duel check (`--duel-check`): the client's view of the NPC duel, compared with the engine after each step.
    check: Option<crate::duelcheck::ClientModel>,
    /// The NPC's mind (crate::mind): its brain, with this duel's style (crate::npc::against: Pegasus can't see a
    /// Millennium Eye wearer), and its lines in the chat window (crate::banter) with its npc_id and name.
    mind: Mind,
    /// When the NPC's next line may go.
    chat_free: Instant,
    /// The language model playing or speaking for the NPC this duel (crate::llm_voice, crate::llm_brain): what its calls
    /// came to, and the NPC's name, for the log line at the end.
    llm: Option<(Arc<crate::llm_voice::Stats>, String)>,
    /// The player's chat with that NPC (#124), lent to the front connection through the hub while the duel lasts.
    npc_chat: Option<Arc<crate::llm_voice::NpcChat>>,
    /// A tag duel's other chats (#97): [the NPC leader's partner's, in the Opponent tab while it plays; the player's own
    /// partner's, in the partners' tab].
    tag_chats: [Option<Arc<crate::llm_voice::NpcChat>>; 2],
    /// What the chats look at (#124): the table as each team sees it, with the duel's own `Track` of events and whether the
    /// NPC's seat reads hidden cards, refreshed at each prompt while a chat speaks for an NPC.
    sight: Option<SightState>,
    /// Whether the NPC leader's partner plays now (and so speaks for its side), as last lent to the hub.
    tag_speaking: bool,
    /// The NPC's engine team this duel.
    npc_team: u64,
    /// For the NPC duel's log: the janken as the player saw it {result, the NPC's hand, the player's}, who went first,
    /// and every engine message of the duel.
    janken_seen: [u32; 3],
    first: Option<u32>,
    history: Vec<serde_json::Value>,
    /// What the engine played, by client side, for the replay: both decks (with --duel-field's cards, and the side going
    /// second's with its partner's in play) and, in a tag duel, the partners' (main, extra) and faces.
    played: Option<Played>,
    /// Debug duels (#104, `debug-duels`): the admin's `!dev` commands for this NPC duel, the player's prompt now (the
    /// engine waits on it), and this session's own handle, which the hub lends the front connection's chat.
    dev: Option<crate::devduel::Runner>,
    waiting_on: Option<serde_json::Value>,
    handle: Option<std::sync::Weak<Mutex<DuelSession>>>,
    /// The pause marker the server's own timeout was set for (`PAUSE_TIMEOUT`), so one timer a pause.
    pause_timer: Option<u32>,
    /// A test aid (#122): every NPC decision waits this long and is called slow (`mind::SlowBrain`).
    slow_decisions: Option<Duration>,
    /// Commands of the reply being built that go before what the engine's opening brings (`advance_after` sends them
    /// first when it sends a piece early): the janken's result, the turn order.
    lead: Vec<Message>,
}

/// How long the server waits for the client's answer to a pause marker (`translate::PAUSE`) before the empty chance
/// passes anyway: the connection DLL answers within 5 s of reaching the marker, which can come after a long batch (the
/// duel's opening took 19 s live), so this only keeps a duel going if it never answers.
const PAUSE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);

impl Drop for DuelSession {
    fn drop(&mut self) {
        self.log_llm();
        self.end_chat();
        if let Some(id) = self.player_id {
            let mut hub = self.hub.locked();
            if hub.dev_duels.get(&id).is_some_and(|w| w.strong_count() == 0) { hub.dev_duels.remove(&id); }
        }
        if let Some((table, seat)) = self.table.take() {
            table.locked().leave(seat);
        }
        if let Some((table, seat)) = self.tag_table.take() {
            table.locked().leave(seat);
        }
    }
}

impl DuelSession {
    /// A session whose CPU choices follow `seed`.
    pub fn new(world: Arc<World>, hub: Arc<Mutex<Hub>>, seed: u64) -> DuelSession {
        DuelSession {
            identity: None,
            start_lp: world.test_lp.unwrap_or_else(|| world.settings.now().start_lp),
            world,
            hub,
            entry: None,
            player_id: None,
            engine: None,
            reported: false,
            llm: None,
            npc_chat: None,
            tag_chats: [None, None],
            sight: None,
            tag_speaking: false,
            npc_team: 1,
            rng: seed | 1,
            outbox: None,
            table: None,
            tag_table: None,
            watching: false,
            ordered: false,
            peer: None,
            closed: false,
            check: None,
            mind: Mind::default(),
            chat_free: Instant::now(),
            janken_seen: [0; 3],
            first: None,
            history: vec![],
            played: None,
            dev: None,
            waiting_on: None,
            handle: None,
            pause_timer: None,
            slow_decisions: crate::mind::slow_from_env(),
            lead: vec![],
        }
    }

    /// This session's own handle (it is kept in one): a debug duel lends it to the player's chat (`devduel`).
    pub fn set_handle(&mut self, handle: std::sync::Weak<Mutex<DuelSession>>) {
        self.handle = Some(handle);
    }

    /// Debug duels (#104): the board now as `--duel-field` takes it (`devduel::field_lines`), for the chat; the whole line
    /// goes to the log.
    pub fn dev_field(&mut self) -> Vec<String> {
        self.dev_field_whole().0
    }

    /// `dev_field`'s chat lines and the whole `--duel-field` line (both Decks and Extra Decks too).
    pub fn dev_field_whole(&mut self) -> (Vec<String>, String) {
        if let Some((table, seat)) = &self.table {
            return table.locked().dev_field(*seat);
        }
        let said = |line: &str| (vec![line.to_string()], String::new());
        let Some(team) = self.dev.as_ref().map(|d| d.team as usize) else { return said("This duel was started without debug commands.") };
        let Some((engine, _)) = self.engine.as_mut() else { return said("The duel is over.") };
        match engine.state() {
            Ok(state) => {
                let (lines, whole) = crate::devduel::field_lines(&state, team);
                tracing::info!(player = self.player_id.unwrap_or(0), "[dev] field: {whole}");
                (lines, whole)
            }
            Err(e) => said(&format!("The board can't be read: {e}")),
        }
    }

    /// Debug duels (#104): the admin's commands, run now when the player is at a Main or Battle Phase choice, else at
    /// their next one. What they did goes to the client through the outbox; the answer is for the chat.
    pub fn dev(&mut self, commands: Vec<crate::devduel::Command>) -> String {
        if let Some((table, seat)) = &self.table {
            return table.locked().dev(*seat, commands);
        }
        let Some(runner) = self.dev.as_mut() else { return "This duel was started without debug commands.".into() };
        if self.engine.is_none() { return "The duel is over.".into() }
        let n = commands.len();
        runner.push(commands);
        let Some(prompt) = self.waiting_on.clone().filter(|p| runner.can_run_at(p)) else {
            return format!("Queued ({} waiting): they run at your next Main or Battle Phase choice.", runner.waiting());
        };
        let Some(answer) = runner.answer(&prompt) else { return "Queued.".into() };
        let Some(response) = self.engine.as_mut().map(|(e, _)| e.respond(answer)) else { return "The duel is over.".into() };
        let mut out = self.advance(response);
        self.checked(&mut out);
        self.time_pause();
        if let Some(outbox) = &self.outbox {
            for m in out {
                let _ = outbox.send(m);
            }
        }
        if n == 1 { "Done.".into() } else { format!("Done ({n} commands).") }
    }

    /// The address this connection comes from: a duel entry brought by a front connection from another address is not
    /// claimed by it (0x200A names the player, and anyone can name anyone).
    pub fn with_peer(mut self, peer: std::net::IpAddr) -> DuelSession {
        self.peer = Some(peer);
        self
    }

    pub fn with_identity(mut self, identity: crate::auth::Identity) -> DuelSession {
        self.identity = Some(identity);
        self
    }

    /// Every NPC decision of this duel waits `delay` and counts as slow, so its turn is sent in pieces (#122).
    pub fn with_slow_decisions(mut self, delay: Duration) -> DuelSession {
        self.slow_decisions = Some(delay);
        self
    }

    /// The connection's outbox, through which the other player's commands reach this client.
    pub fn with_outbox(mut self, outbox: Outbox) -> DuelSession {
        self.outbox = Some(outbox);
        self
    }

    /// Sits the player at the table of a duel against another player (made by whoever connects first).
    fn sit(&mut self, duel_id: u32, entry: DuelEntry) -> Vec<Message> {
        let (Some(outbox), Some(player_id)) = (self.outbox.clone(), self.player_id) else { return vec![] };
        let seed = self.next();
        // A tag duel among people (#97) has its own table.
        let tag = self.hub.locked().tag_plan(duel_id);
        if let Some(plan) = tag {
            return self.sit_tag(duel_id, plan, entry, outbox, player_id, seed);
        }
        let table = {
            let mut hub = self.hub.locked();
            // The match is over already (the other player left before this one connected): no table to make for a
            // partner who isn't coming; this player, still before its janken, is told and sent back.
            if hub.ended(duel_id) {
                hub.cancel_for(player_id);
                self.closed = true;
                return vec![command(cmd::DUEL_END, [result::WON, 14, 0, 0])];
            }
            let make = || Arc::new(Mutex::new(Table::new(self.world.clone(), self.hub.clone(), duel_id, seed)));
            let table = hub.tables.entry(duel_id).or_insert_with(make).clone();
            hub.duel_began(duel_id);
            table
        };
        let mut t = table.locked();
        let Some((seat, out)) = t.sit(player_id, entry, outbox) else { return vec![] };
        let mine = t.deliver(seat, out);
        drop(t);
        self.table = Some((table, seat));
        // Debug duels (#104): the front connection's chat reaches the table through this session.
        if self.world.settings.now().debug_duels && let Some(handle) = self.handle.clone() {
            self.hub.locked().dev_duels.insert(player_id, handle);
        }
        mine
    }

    /// Sits the player at their seat of a tag duel among people.
    fn sit_tag(&mut self, duel_id: u32, plan: crate::tag_table::TagPlan, entry: DuelEntry, outbox: Outbox, player_id: u32, seed: u64) -> Vec<Message> {
        let make = || Arc::new(Mutex::new(crate::tag_table::TagTable::new(self.world.clone(), self.hub.clone(), duel_id, plan, seed)));
        // The seats' decks are made outside the hub's lock; two connections at once keep the first table made.
        let known = self.hub.locked().tag_tables.get(&duel_id).cloned();
        let table = known.or_else(|| {
            let new = make();
            let mut hub = self.hub.locked();
            // The match may have ended meanwhile: a table made now would stay for good.
            (!hub.ended(duel_id)).then(|| hub.tag_tables.entry(duel_id).or_insert(new).clone())
        });
        let sat = table.and_then(|table| {
            let mut t = table.locked();
            let (seat, out) = t.sit(player_id, entry, outbox)?;
            t.send(out);
            drop(t);
            Some((table, seat))
        });
        if sat.is_none() {
            // Too late (the computer plays the seat, or the duel is over): back to the map, as at a table for two.
            self.hub.locked().cancel_for(player_id);
            self.closed = true;
            return vec![command(cmd::DUEL_END, [result::WON, 14, 0, 0])];
        }
        self.tag_table = sat;
        vec![]
    }

    /// A message at a tag duel's table, which sends everyone's part itself.
    fn at_tag_table(&mut self, msg: &Message) {
        let Some((table, seat)) = self.tag_table.clone() else { return };
        let mut t = table.locked();
        let out = match ClientRequest::of(msg) {
            Some(ClientRequest::Hand(hand)) => t.hand(seat, hand),
            Some(ClientRequest::Order(order)) => t.choose(seat, order),
            Some(ClientRequest::Swapped) => Default::default(),
            Some(ClientRequest::Options { auto_place }) => {
                t.auto_place(seat, auto_place);
                Default::default()
            }
            Some(ClientRequest::Settled(seq)) => t.settled(seat, seq, Instant::now()),
            Some(answer) => t.request(seat, answer),
            None => Default::default(),
        };
        t.send(out);
    }

    /// A message at a table: routed to this client's seat, the other client's part sent on.
    fn at_table(&mut self, msg: &Message) -> Vec<Message> {
        let Some((table, seat)) = self.table.clone() else { return vec![] };
        let mut t = table.locked();
        let out = match ClientRequest::of(msg) {
            Some(ClientRequest::Hand(hand)) => t.hand(seat, hand),
            Some(ClientRequest::Order(order)) => t.choose(seat, order),
            Some(ClientRequest::Swapped) => t.swapped(seat),
            Some(ClientRequest::Options { auto_place }) => {
                t.auto_place(seat, auto_place);
                Default::default()
            }
            Some(ClientRequest::Settled(seq)) => t.settled(seat, seq, Instant::now()),
            Some(answer) => t.request(seat, answer),
            None => Default::default(),
        };
        t.deliver(seat, out)
    }

    /// Handles one client packet and returns the messages to send, in order. With the duel check on, the client's view
    /// of an NPC duel follows them and is compared with the engine: an ERROR names where they differ.
    pub fn handle(&mut self, packet: &Packet) -> Vec<Message> {
        let mut out = self.respond_to(packet);
        self.checked(&mut out);
        self.time_pause();
        out
    }

    /// A pause marker the NPC duel now waits on gets the server's own timeout: if the client never answers it, the
    /// empty chance passes after `PAUSE_TIMEOUT` and the duel goes on.
    fn time_pause(&mut self) {
        let Some(seq) = self.engine.as_ref().and_then(|(_, t)| t.pause()) else { return };
        if self.pause_timer == Some(seq) { return }
        self.pause_timer = Some(seq);
        let Some(handle) = self.handle.clone() else { return };
        std::thread::spawn(move || {
            std::thread::sleep(PAUSE_TIMEOUT);
            if let Some(session) = handle.upgrade() {
                session.locked().pause_timed_out(seq);
            }
        });
    }

    /// The server's own timeout for pause marker `seq`: unless the client answered it already, the chance passes.
    fn pause_timed_out(&mut self, seq: u32) {
        let Some(prompt) = self.engine.as_mut().and_then(|(_, t)| t.resume(seq)) else { return };
        tracing::warn!("duel: no answer to pause marker {seq} in {PAUSE_TIMEOUT:?}; the chance passes");
        let mut out = self.prompted(Some(prompt));
        self.checked(&mut out);
        self.time_pause();
        if let Some(outbox) = &self.outbox {
            for m in out {
                let _ = outbox.send(m);
            }
        }
    }

    /// With the duel check on, the client's view follows `out` (what goes to the client now, whatever started it: a
    /// packet, or a debug duel's command) and is compared with the engine.
    fn checked(&mut self, out: &mut Vec<Message>) {
        if self.check.is_none() { return }
        let Some((mut engine, translator)) = self.engine.take() else { return };
        self.check_step(&mut engine, out);
        self.engine = Some((engine, translator));
    }

    /// `checked` with the engine at hand (the engine is not in `self.engine` while `advance` runs).
    fn check_step(&mut self, engine: &mut Engine, out: &mut Vec<Message>) {
        if let Some(model) = self.check.as_mut() {
            model.apply_all(out.iter());
            model.checkpoint_into(out);
            match engine.state() {
                Ok(state) => {
                    let problems = model.check(&state);
                    if !problems.is_empty() {
                        // Once per duel: every later step would repeat the same difference.
                        tracing::error!("duel check (NPC duel, player {:?}): {}", self.player_id, problems.join(" | "));
                        self.check = None;
                    }
                }
                Err(e) => tracing::error!("duel check: no engine state: {e}"),
            }
        }
    }

    fn respond_to(&mut self, packet: &Packet) -> Vec<Message> {
        let Packet::Message(msg) = packet else { return vec![] };
        let int = |k| msg.get(k).and_then(Value::as_u32);
        if self.watching || self.closed {
            return vec![];
        }
        match (msg.request(), int("duelRequestName")) {
            // A spectator: the table's catch-up, then (through the outbox) every event of the duel.
            (Some(WATCH), _) => {
                // Only a duel its host opened to watchers (the front's 0x1838 asks the same).
                let table = int("duel_id").and_then(|id| self.hub.locked().watchable_table(id));
                let (Some(table), Some(outbox)) = (table, self.outbox.clone()) else { return vec![] };
                self.watching = true;
                table.locked().watch(outbox)
            }
            (Some(ENTER), _) => {
                // Once per duel connection (0x50F690): a second ENTER would sit the same player again.
                if self.player_id.is_some() || self.table.is_some() || self.tag_table.is_some() {
                    tracing::warn!("a second duel entry on one duel connection (player {:?}); ignored", int("player_id"));
                    return vec![];
                }
                let mut entry = int("player_id").and_then(|id| self.hub.locked().duel_entry(id));
                if entry.as_ref().is_some_and(|e| e.identity != self.identity)
                    || (self.identity.is_some() && entry.is_none())
                {
                    tracing::warn!("duel entry does not belong to the authenticated launcher session; closed");
                    self.closed = true;
                    return vec![];
                }
                if let (Some(e), Some(peer)) = (&entry, self.peer)
                    && e.peer.is_some_and(|brought_by| brought_by != peer)
                {
                    tracing::warn!("duel connection from {peer} named player {:?}, whose deck came from {:?}; closed", int("player_id"), e.peer);
                    self.closed = true;
                    return vec![];
                }
                self.player_id = int("player_id");
                if let Some(entry) = entry.as_mut() {
                    entry.manual_place = int("autoSet") == Some(0);
                }
                if let (Some(entry), Some(rows)) = (entry.as_mut(), &self.world.test_deck) {
                    entry.deck.main = rows.iter().copied().cycle().take(40).collect();
                }
                if let (Some(entry), Some(rows)) = (entry.as_mut(), &self.world.test_extra) {
                    entry.deck.extra = rows.clone();
                }
                if let Some(entry) = entry.clone()
                    && let Some(duel_id) = entry.duel_id
                {
                    return self.sit(duel_id, entry);
                }
                // Nothing to open after the janken (no duel entry, or an NPC the server has no deck for: a server
                // without the game's data, as Select Deck refuses an unknown NPC otherwise): cancelled now, as a duel
                // connection that comes after its match ended, rather than a janken and turn order with no duel after.
                if !entry.as_ref().is_some_and(|e| e.npc_id.and_then(|id| self.world.npc_deck(id)).is_some()) {
                    tracing::warn!("duel connection of player {:?}: no NPC deck to duel against; cancelled", self.player_id);
                    if let Some(id) = self.player_id { self.hub.locked().cancel_for(id); }
                    self.closed = true;
                    return vec![command(cmd::DUEL_END, [result::WON, 14, 0, 0])];
                }
                self.entry = entry;
                vec![command(cmd::JANKEN_BEGIN, [0; 4])]
            }
            _ if self.table.is_some() => self.at_table(msg),
            _ if self.tag_table.is_some() => {
                self.at_tag_table(msg);
                vec![]
            }
            (Some(CLIENT_DUEL), _) => match ClientRequest::of(msg) {
                Some(ClientRequest::Options { auto_place }) => {
                    if let Some(entry) = self.entry.as_mut() {
                        entry.manual_place = !auto_place;
                    }
                    if let Some((_, t)) = self.engine.as_mut() {
                        t.auto_place(auto_place);
                    }
                    vec![]
                }
                Some(ClientRequest::Hand(hand)) if !self.ordered => self.janken(hand),
                Some(ClientRequest::Order(order)) if !self.ordered => self.turn_order(order),
                Some(answer) => {
                    let prompt = self.engine.as_mut().and_then(|(_, t)| t.request(answer));
                    let mut out = self.prompted(prompt);
                    if !self.reported && self.engine.as_ref().is_some_and(|(_, t)| t.conceded()) {
                        out.extend(self.surrender());
                    }
                    out
                }
                None => vec![],
            },
            _ => vec![],
        }
    }

    /// The CPU's hand against the player's (0 rock, 1 scissors, 2 paper), and what follows: nothing
    /// on a draw (the scene asks for another hand by itself, 0x518ED0), the player's choice of turn
    /// order on a win, the CPU going first on a loss.
    fn janken(&mut self, mine: u32) -> Vec<Message> {
        let theirs = (self.next() % 3) as u32;
        // Each hand beats the next one: rock > scissors > paper > rock.
        let result = if theirs == mine { 0 } else if theirs == (mine + 1) % 3 { 1 } else { 2 };
        let mut out = vec![command(cmd::JANKEN_RESOLVE, [result, theirs, mine, 0])];
        self.janken_seen = [result, theirs, mine];
        match result {
            // The scene shows both hands for a moment and asks again with no word (and the Ultimate Match's computer
            // match shows its clock at 0): a player read it as a hang (#83), so the chat window says so.
            0 => {
                if let Some((_, outbox)) = self.player_id.and_then(|id| self.hub.locked().front_of(id)) {
                    let _ = outbox.send(banter::line_from("Duel", "A draw: pick rock, paper or scissors again."));
                }
            }
            1 => out.push(command(cmd::FIRST_BEGIN, [1, 0, 0, 0])),
            _ => {
                out.push(command(cmd::FIRST_BEGIN, [0; 4]));
                // These go out first, whatever the engine sends in pieces after them (`lead`).
                self.lead = out;
                return self.turn_order(SECOND);
            }
        }
        out
    }

    /// The player's turn order, then the duel's opening.
    fn turn_order(&mut self, order: u32) -> Vec<Message> {
        self.ordered = true;
        // A replay (--duel-replay) keeps the recorded duel's turn order, whatever the janken said.
        let order = match self.replay_player_team() {
            Some(team) => if team == 0 { FIRST } else { SECOND },
            None => order,
        };
        self.lead.push(command(cmd::FIRST_RESOLVE, [order, 0, 0, 0]));
        let first = if order == FIRST { CLIENT } else { CPU };
        let opening = match self.world.engine_dir.clone() {
            Some(dir) => self.engine_opening(first, &dir),
            None => None,
        };
        match opening {
            // The opening carries the commands before it (`lead`).
            Some(opening) => opening,
            // Without the rules engine (not fetched, or its program missing) nothing can play the duel: the scripted opening
            // would stop at the first Draw Phase forever (issue #2), so the duel ends at once as a draw, as a table's
            // does and as the startup error says.
            // (No opening at all without a duel entry or the NPC's deck.)
            None => {
                let mut out = std::mem::take(&mut self.lead);
                let scripted = self.opening(first);
                if !scripted.is_empty() {
                    tracing::warn!("NPC duel: the rules engine can't run, so the duel ends as a draw");
                    out.extend(scripted);
                    out.push(command(cmd::DUEL_END, [result::DRAW, 0, 0, 0]));
                    self.report(result::DRAW);
                }
                out
            }
        }
    }

    /// The player's engine team in the duel `--duel-replay` replays (None: no replay, or the recording can't say).
    fn replay_player_team(&self) -> Option<u32> {
        let r = self.world.test_replay.as_ref()?;
        let npc = self.entry.as_ref()?.npc_id.and_then(|id| self.world.npc_deck(id)).map(|d| self.world.place_deck(&d));
        let cids = |rows: &[u16]| rows.iter().filter_map(|r| self.world.cards.get(r).map(|c| c.cid)).collect::<Vec<u16>>();
        let npc: Vec<u16> = npc.map(|d| [cids(&d.main), cids(&d.extra)].concat()).unwrap_or_default();
        let team = r.player_team(&npc);
        if team.is_none() { tracing::warn!("--duel-replay {}: which side was the player's? (a recording before v0.1.44 of a mirror match)", r.id) }
        team
    }

    /// The opening with the rules engine: setup, both decks in the card table, start and LP, then whatever the
    /// engine does up to the client's first choice (its draws, turns and phases). None if the engine won't start.
    /// The player's Destiny cards in `deck` (`card_tags::destiny_cids`); none when their tags can't be read.
    fn destiny_cards(&self, deck: &[u16]) -> Vec<u16> {
        let Some(id) = self.player_id else { return Vec::new() };
        let Ok(tags) = self.hub.locked().card_tags.of(id) else { return Vec::new() };
        crate::card_tags::destiny_cids(&tags, deck, |row| self.world.cards.get(&row).map(|c| c.cid))
    }

    fn engine_opening(&mut self, first: u32, dir: &std::path::Path) -> Option<Vec<Message>> {
        let mut entry = self.entry.clone()?;
        let mut npc = entry.npc_id.and_then(|id| self.world.npc_deck(id)).map(|d| self.world.place_deck(&d))?;
        // A testing aid (--duel-field), as in duels between players: team 0 is the player, team 1 the computer. Each card
        // joins its side's deck (so the game's card table has it) and the engine moves it to its place as the duel starts.
        let player_team = if first == CLIENT { 0 } else { 1 };
        let mut spawns = self.world.test_field.clone().unwrap_or_default();
        for s in &mut spawns {
            let Some(row) = self.world.row_of(s.cid) else { tracing::warn!("--duel-field: no card {}", s.cid); continue };
            let deck = if s.team == 0 { &mut entry.deck } else { &mut npc };
            if self.world.extra_deck_rows.contains(&row) { deck.extra.push(row) } else { deck.main.insert(0, row) }
            s.team = if s.team == 0 { player_team } else { 1 - player_team };
        }
        // A replay (--duel-replay): both sides' decks are the recording's, their spawned cards included; the field comes
        // from the recording too.
        let replay = self.world.test_replay.clone().filter(|_| self.replay_player_team().is_some());
        if let Some(r) = &replay {
            let rows = |ids: &[u16]| ids.iter().filter_map(|c| self.world.row_of(*c)).collect::<Vec<u16>>();
            let (mine, theirs) = (&r.decks[player_team as usize], &r.decks[1 - player_team as usize]);
            (entry.deck.main, entry.deck.extra) = (rows(&mine.0), rows(&mine.1));
            (npc.main, npc.extra) = (rows(&theirs.0), rows(&theirs.1));
            spawns.clear();
            tracing::info!("--duel-replay: duel {} replays, the player as team {player_team}", r.id);
        }
        // Tag duels (#97; --duel-tag for now): each side's partner deck, by client side (the player's partner plays
        // --duel-tag's rows, the NPC's a copy of the NPC's). EDOPro swaps team 1 at its first turn, so the side going
        // second starts with its partner's cards in play and its leader's waiting: both leaders play first, as in Tag
        // Force (the player going second plays turn 2, not 4).
        // The Tag Duel Hall's choice (tag.rs) when this duel is against its leader at its level: the partners' decks are
        // theirs at the levels chosen.
        let hall = self.identity.and_then(|i| self.world.tag_choices.locked().get(i.user_id))
            .filter(|c| Some(c.leader) == entry.npc_id);
        let deck_of = |id: u32| self.world.npc_deck(id).map(|d| { let d = self.world.place_deck(&d); (d.main, d.extra) });
        let mut tag: Option<[(Vec<u16>, Vec<u16>); 2]> =
            match (tag_partners(hall.is_some(), replay.is_some(), self.world.test_tag.is_some()), hall, &self.world.test_tag) {
                (TagPartners::Hall, Some(c), _) => deck_of(c.partner).zip(deck_of(c.leader_partner)).map(|(mine, theirs)| [mine, theirs]),
                (TagPartners::Test, _, Some(rows)) =>
                    Some([(rows.iter().copied().cycle().take(40).collect(), vec![]), (npc.main.clone(), vec![])]),
                _ => None,
            };
        let second = if first == CLIENT { 1 } else { 0 };
        // Destiny Draw is from the player's own Deck, which waits outside a tag duel's start when their team goes second.
        let own_main = entry.deck.main.clone();
        let own_waits = tag.is_some() && first != CLIENT;
        if let Some(t) = &mut tag {
            let deck = if second == 0 { &mut entry.deck } else { &mut npc };
            std::mem::swap(&mut deck.main, &mut t[second].0);
            std::mem::swap(&mut deck.extra, &mut t[second].1);
        }
        let decks = [&entry.deck, &npc];
        let cids = |rows: &[u16]| rows.iter().filter_map(|r| self.world.cards.get(r).map(|c| c.cid)).collect::<Vec<u16>>();
        // Engine team 0 goes first.
        let teams = if first == CLIENT { [decks[0], decks[1]] } else { [decks[1], decks[0]] };
        let (mut m0, e0, mut m1, e1) = (cids(&teams[0].main), cids(&teams[0].extra), cids(&teams[1].main), cids(&teams[1].extra));
        // The NPC's own deck as Konami ids, for a model playing it on its own judgement (#129).
        let npc_deck = (cids(&npc.main), cids(&npc.extra));
        // The partners by engine team: (main, extra) as Konami ids.
        let tag_cids = tag.as_ref().map(|t| {
            let side = |c: usize| (cids(&t[c].0), cids(&t[c].1));
            if first == CLIENT { [side(0), side(1)] } else { [side(1), side(0)] }
        });
        // The core deals in the order the cards were added (each new card goes on top; live, every duel opened
        // with the same hand), so the decks are shuffled here.
        if let Some(r) = &replay {
            // As dealt: the recording's order, not shuffled again.
            [(m0, _), (m1, _)] = r.decks.clone();
        } else {
            self.shuffle(&mut m0);
            self.shuffle(&mut m1);
        }
        let (anime, house) = { let now = self.world.settings.now(); (now.cards.anime_data(), crate::engine::House::of(&now)) };
        let mut engine = Engine::start_house(dir, anime, house).map_err(|e| tracing::warn!("rules engine not started: {e}")).ok()?;
        if self.world.duel_check { engine.record(); }
        if !spawns.is_empty() { engine.spawn_at_start(spawns); }
        if let Some([mut p0, mut p1]) = tag_cids {
            self.shuffle(&mut p0.0);
            self.shuffle(&mut p1.0);
            engine.tag_partners([p0, p1]);
        }
        let player = self.player_id.map(|id| self.hub.locked().recording_seat(id))
            .unwrap_or(crate::recordings::Seat { player_id: None, name: String::new() });
        let npc_name = entry.npc_id.and_then(|id| self.world.npc_names.get(&id)).cloned().unwrap_or_else(|| "the computer".into());
        self.world.record_duel(&mut engine, "npc", &[player, crate::recordings::Seat { player_id: None, name: npc_name }], [player_team, 1 - player_team]);
        let seed = self.next();
        // The LP at this duel's start (the `start-lp` setting now, #24), kept for the whole duel.
        let lp = self.world.test_lp.unwrap_or_else(|| self.world.settings.now().start_lp);
        self.start_lp = lp;
        // The NPC's hidden powers (crate::npc), for its engine team.
        let npc_team = if first == CLIENT { 1 } else { 0 };
        let avatar = self.player_id.and_then(|id| self.hub.locked().avatar_of(id)).unwrap_or_default();
        let base = entry.npc_id.and_then(|id| self.world.npc_styles.get(&id)).cloned().unwrap_or_default();
        let npc_style = crate::npc::against(&base, &avatar);
        let blind = base["sees"] == true && npc_style["sees"] == false;
        // The language model for this NPC (#121, #123), if the host turned one on for it: it plays its moves (the bot under it,
        // and answering whenever the model can't), and speaks for it, by the settings and the saved provider.
        let names = Arc::new(self.world.card_names.clone());
        let npc_name = entry.npc_id.and_then(|id| self.world.npc_names.get(&id)).cloned();
        let llm = npc_name.as_deref().and_then(|name| Llm::for_duel(&self.world.settings.now(), self.world.llm_provider.as_ref(), name));
        self.llm = llm.as_ref().map(|l| (l.stats.clone(), l.npc().to_string()));
        let mut brain: Box<dyn mind::Brain> = match &llm {
            Some(l) if l.plays == crate::settings::LlmPlay::Own => {
                // On its own judgement (#129) it reads the cards' texts as this duel plays them (the anime versions' when
                // the server plays those) and knows its deck.
                let mut texts = self.world.card_texts.clone();
                if let Some(view) = self.world.profiles.selected(self.world.settings.now().cards.anime_effects) {
                    let mut t = (*texts).clone();
                    for target in view.profile.targets.values() {
                        if let (Some(text), Some(name)) = (&target.text, self.world.card_names.get(&target.cid)) {
                            t.insert(name.clone(), text.clone());
                        }
                    }
                    texts = Arc::new(t);
                }
                let know = crate::llm_brain::Know { texts, main: npc_deck.0.clone(), extra: npc_deck.1.clone() };
                Box::new(crate::llm_brain::LlmBrain::new(l.clone(), npc_style.clone(), names.clone(), npc_team as usize).knowing(know))
            }
            Some(l) if l.plays != crate::settings::LlmPlay::Off => Box::new(crate::llm_brain::LlmBrain::new(l.clone(), npc_style.clone(), names.clone(), npc_team as usize)),
            _ => mind::brain(&npc_style),
        };
        if let Some(delay) = self.slow_decisions {
            brain = Box::new(mind::SlowBrain { inner: brain, delay });
        }
        self.mind = Mind { brain, banter: None, tag_banter: None, mine_banter: None };
        self.npc_team = npc_team as u64;
        let style = Some(&npc_style);
        let mut skills: Vec<(u32, String)> = style.and_then(|s| s["skills"].as_array()).into_iter().flatten()
            .filter_map(|s| s.as_str()).map(|s| (npc_team, s.to_string())).collect();
        // Destiny Draw (#71): the host's option, for the player in a casual duel against the computer only (not an
        // Ultimate Match's computer match, not a duel with an event's id).
        let destiny = destiny_draw_applies(self.world.settings.now().destiny_draw, &entry);
        let destiny_cards = if destiny { self.destiny_cards(&own_main) } else { Vec::new() };
        if let Some(skill) = destiny_skill(&destiny_cards, own_waits) {
            skills.push((1 - npc_team, skill));
        }
        // The True Name's echo comes with Destiny Draw: the player's chat names their top card in a riddle, and the NPC,
        // which hears its Deck plainly, names its own right.
        if destiny {
            skills.extend([(1 - npc_team, TRUE_NAME_ECHO.to_string()), (npc_team, TRUE_NAME_ECHO.to_string())]);
        }
        // Debug duels (#104): the player's hidden power for `!dev` commands, and the hub's way to this session.
        self.dev = None;
        if self.world.settings.now().debug_duels {
            skills.push((1 - npc_team, "dev".to_string()));
            self.dev = Some(crate::devduel::Runner::new(1 - npc_team as u64));
            if let (Some(id), Some(handle)) = (self.player_id, self.handle.clone()) {
                self.hub.locked().dev_duels.insert(id, handle);
            }
        }
        let answer = match &replay {
            Some(r) => {
                engine.replay(r.answers.clone());
                engine.new_duel_replayed(r, &self.world.card_names)
            }
            None => engine.new_duel_with(seed, lp, [(&m0, &e0), (&m1, &e1)], &self.world.card_names, &skills),
        };
        let view = self.world.card_view();
        let (mut translator, mut table) = npc_translator(first, [&entry.deck.main, &npc.main], view.cards.clone());
        translator.field_pictures = self.world.field_pictures.clone();
        translator.card_names = names.clone();
        translator.lang = self.player_id.and_then(|id| self.hub.locked().lang_of(id)).unwrap_or(1);
        if self.world.duel_check {
            // The NPC's hidden cards' rows, from a translator that hides nothing (the same uids in the same order).
            let mut model = crate::duelcheck::ClientModel::new(first, view.cards.clone());
            model.expect_profile(view.expectations());
            let (mut full, mut known) = Translator::new(first, [&entry.deck.main, &npc.main], view.cards.clone());
            known.extend(full.extra_decks([&entry.deck.extra, &npc.extra]));
            for m in &known {
                let int = |k: &str| m.get(k).and_then(Value::as_u32).unwrap_or(0);
                model.know(int("param1") & 0xFF_FFFF, int("param2") as u16);
            }
            if let Some(t) = &tag {
                full.partners([(&t[0].0, &t[0].1), (&t[1].0, &t[1].1)]);
                for (uid, row) in full.partner_rows() {
                    model.know(uid, row);
                }
            }
            self.check = Some(model);
        }
        translator.tokens(self.world.token_rows.clone());
        translator.set_hints(entry.hints);
        if destiny { translator.note(destiny_note(&destiny_cards)); }
        if let Some(id) = self.identity.filter(|i| self.world.game_is_stale(*i)) {
            tracing::info!("user {}'s game runs another card profile than the server's now", id.user_id);
            translator.note(crate::engine::RESTART_NOTE);
        }
        translator.tuners(view.tuners.clone());
        translator.auto_place(!entry.manual_place);
        // The NPC's turn plays ahead of the client's animations: the player's empty chances wait for the client, so the
        // chain stop (three quick clicks) lands while the NPC's turn is on screen.
        translator.pacing(true);
        translator.allow_surrender(!entry.no_surrender);
        translator.card_kinds(view.card_kinds.clone());
        table.extend(translator.extra_decks([&entry.deck.extra, &npc.extra]));
        let mut faces = None;
        let mut partner_ids = [0; 2];
        if let Some(t) = &tag {
            translator.partners([(&t[0].0, &t[0].1), (&t[1].0, &t[1].1)]);
            translator.partner_first(second);
            // The partners' names and portraits (`data/face/np%03df*.png`): the Hall's choice, else (--duel-tag) Joey for the
            // player and Mai for the NPC.
            let face = |id: u32| self.world.npc_names.get(&id).map(|n| (n.clone(), 0x10000 | crate::tag::face(id)));
            let named = |name: &str| self.world.npc_names.iter().find(|(_, n)| n.as_str() == name).map(|(id, _)| *id);
            let (mine, theirs) = match hall {
                Some(c) => (Some(c.partner), Some(c.leader_partner)),
                None => (named("Joey Wheeler"), named("Mai Valentine")),
            };
            let you = self.player_id.and_then(|id| self.hub.locked().front_of(id)).map(|(n, _)| n).unwrap_or_default();
            let npc_name = entry.npc_id.and_then(|id| self.world.npc_names.get(&id)).cloned().unwrap_or_default();
            partner_ids = [mine.unwrap_or(0), theirs.unwrap_or(0)];
            if let (Some((pn, pf)), Some((on, of))) = (mine.and_then(face), theirs.and_then(face)) {
                faces = Some([(you, pn, pf), (npc_name, on, of)]);
                translator.tag_faces(faces.clone().unwrap_or_default());
            }
        }
        self.played = Some(Played { decks: [entry.deck.clone(), npc.clone()], partners: tag.clone(), faces, partner_ids });
        let opening = translator.opening(lp);
        let tag_open = translator.tag_opening();
        self.engine = Some((engine, translator));
        self.first = Some(first);
        self.history.clear();
        let player = self.player_id.and_then(|id| self.hub.locked().front_of(id));
        let you = player.as_ref().map(|(name, _)| name.clone()).unwrap_or_default();
        self.end_chat();
        // Players are told when a model plays or speaks for the NPC (#125).
        if let (Some(llm), Some((_, outbox))) = (&llm, &player) {
            for line in llm.notice() {
                let _ = outbox.send(banter::line_from("Server", &line));
            }
        }
        let sight = Arc::new(crate::llm_voice::Sight::default());
        self.sight = Some(SightState { sight: sight.clone(), track: crate::decision::Track::default(), sees: npc_style["sees"] == true, names: names.clone() });
        self.mind.banter = entry.npc_id.and_then(|id| {
            let name = self.world.npc_names.get(&id)?;
            let mut banter = Banter::of(name, npc_team as u64, &you, seed.rotate_left(17))?;
            if blind { banter = banter.blind(); }
            // The language model's voice (#123) over the lines file, for the NPCs the host named.
            if let Some(llm) = llm.filter(|l| l.speaks) {
                // And what the player types in the duel's chat window is theirs to answer (#124).
                if let (Some(id), Some((_, outbox))) = (self.player_id, &player) {
                    let chat = Arc::new(crate::llm_voice::NpcChat::new(llm.clone(), id, &you, outbox.clone()).seeing(sight.clone(), npc_team as usize));
                    self.hub.locked().lend_npc_chat(id, chat.clone());
                    self.npc_chat = Some(chat);
                }
                banter = banter.llm(llm);
            }
            Some((banter, id, name.clone()))
        });
        // A tag duel's other voices (#97): the NPC leader's partner speaks for its side while it plays, and the player's own
        // partner answers in the partners' tab, when the language model speaks for them.
        self.tag_speaking = false;
        if tag.is_some() {
            let [mine, theirs] = partner_ids;
            let speaking = |name: &str| crate::llm_voice::Llm::of(&self.world.settings.now(), self.world.llm_provider.as_ref(), name);
            let name = self.world.npc_names.get(&theirs).cloned();
            if let Some((name, mut banter)) = name.and_then(|n| Banter::of(&n, npc_team as u64, &you, seed.rotate_left(29)).map(|b| (n, b))) {
                if blind { banter = banter.blind(); }
                if let Some(llm) = speaking(&name) {
                    if let Some((_, outbox)) = &player {
                        self.tag_chats[0] = Some(Arc::new(crate::llm_voice::NpcChat::new(llm.clone(), theirs, &you, outbox.clone()).seeing(sight.clone(), npc_team as usize)));
                    }
                    banter = banter.llm(llm);
                }
                self.mind.tag_banter = Some((banter, theirs, name));
            }
            // The player's own partner says how it ends, in the partners' tab, whether or not the model speaks for it.
            if let Some(name) = self.world.npc_names.get(&mine).cloned()
                && let Some(banter) = Banter::of(&name, 1 - npc_team as u64, &you, seed.rotate_left(41))
            {
                self.mind.mine_banter = Some((banter, mine, name));
            }
            let mine_speaks = self.world.npc_names.get(&mine).and_then(|name| speaking(name));
            if let (Some(llm), Some(id), Some((_, outbox))) = (mine_speaks, self.player_id, &player) {
                let chat = Arc::new(crate::llm_voice::NpcChat::new(llm, mine, &you, outbox.clone()).as_partner().seeing(sight.clone(), 1 - npc_team as usize));
                self.hub.locked().lend_partner_chat(id, chat.clone());
                self.tag_chats[1] = Some(chat);
            }
        }
        // The one playing first greets: in a tag duel the NPC leader's partner when it starts (#97).
        let partner_first = self.mind.tag_banter.is_some() && self.engine.as_ref().is_some_and(|(_, t)| t.partner_playing(npc_team as u64));
        self.tag_chat_turn(partner_first);
        let greet = match (partner_first, self.mind.tag_banter.as_mut()) {
            (true, Some((b, ..))) => b.greet().into_iter().map(|s| Said { who: 1, ..s }).collect(),
            _ => self.mind.banter.as_mut().map(|(b, ..)| b.greet()).unwrap_or_default(),
        };
        self.speak(greet);
        let mut out = vec![setup(first, &entry.deck, &npc)];
        out.extend(table);
        out.extend(opening);
        out.extend(piles());
        out.extend(tag_open);
        let mut lead = std::mem::take(&mut self.lead);
        lead.extend(out);
        Some(self.advance_after(lead, answer))
    }

    /// Runs the engine from `answer`: its events become client commands, the CPU's prompts (and those the client
    /// has no window for yet) are answered, until the client must choose or the duel ends.
    /// A translator's answer to the client: the engine onwards, or the next window of the same choice.
    fn prompted(&mut self, prompt: Option<Prompt>) -> Vec<Message> {
        match prompt {
            Some(Prompt::Answer(r)) => match self.engine.as_mut().map(|(e, _)| e.respond(r)) {
                Some(answer) => self.advance(answer),
                None => vec![],
            },
            Some(Prompt::Client(out)) => {
                self.notes();
                out
            }
            None => vec![],
        }
    }

    /// What the duel windows can't say (an option list's texts), to the player's chat window now.
    fn notes(&mut self) {
        let Some((_, translator)) = self.engine.as_mut() else { return };
        let notes = translator.take_notes();
        let Some(player_id) = self.player_id.filter(|_| !notes.is_empty()) else { return };
        if let Some((_, outbox)) = self.hub.locked().front_of(player_id) {
            for note in notes {
                let _ = outbox.send(banter::note_line(&note));
            }
        }
    }

    fn advance(&mut self, answer: std::io::Result<Answer>) -> Vec<Message> {
        self.advance_after(vec![], answer)
    }

    /// `advance` after `lead`, the commands before the engine's (a duel's opening), which go out first. A brain that
    /// says its decision is slow (`Brain::slow`) gets the steps decided so far sent before it is asked (#122), the
    /// lead with the first piece: the player sees the NPC's turn as it is decided, not after all of it.
    fn advance_after(&mut self, lead: Vec<Message>, mut answer: std::io::Result<Answer>) -> Vec<Message> {
        // The engine is the loop's own while it runs (a piece sent early needs the session's other parts).
        let Some((mut engine_own, mut translator_own)) = self.engine.take() else { return lead };
        let (engine, translator) = (&mut engine_own, &mut translator_own);
        let mut out = vec![];
        let mut said: Vec<Said> = vec![];
        // The moment the client will have played what was sent so far (a piece's lines count from there).
        let mut client_free = Instant::now();
        let mut lead = Some(lead);
        if let Some((b, ..)) = self.mind.banter.as_mut() { b.begin(); }
        if let Some((b, ..)) = self.mind.tag_banter.as_mut() { b.begin(); }
        if let Some((b, ..)) = self.mind.mine_banter.as_mut() { b.begin(); }
        let mut failed = false;
        let mut repeats = Repeats::default();
        // Each round answers one prompt; a duel needs far fewer between two of the client's choices.
        for _ in 0..10_000 {
            let a = match answer {
                Ok(a) => a,
                Err(e) => {
                    tracing::warn!("rules engine: {e}");
                    failed = true;
                    break;
                }
            };
            for e in &a.errors {
                tracing::warn!("rules engine: {e}");
            }
            // A debug duel's power and its questions are not the client's to see (`devduel`).
            let mut a = a;
            if let Some(dev) = self.dev.as_mut() {
                a.messages = dev.filter(&a.messages);
                translator.creating(dev.running());
            }
            if let Some(model) = self.check.as_mut() { model.observe_engine(&a.messages); }
            self.history.extend(a.messages.iter().cloned());
            out.extend(translator.events(&a.messages));
            self.mind.brain.observe(&a.messages);
            self.look_at_the_table(engine, &a.messages, a.status == "await");
            // A tag duel's NPC side speaks through whoever plays now (#97): both voices watch, the one playing is heard.
            let partner_speaks = self.mind.tag_banter.is_some() && translator.partner_playing(self.npc_team);
            if let Some((b, ..)) = self.mind.banter.as_mut() {
                let lines = b.observe(&a.messages, &mut banter::Live { engine: &mut *engine, world: &self.world });
                // The end is every voice's: whoever plays, the leader and its partner both say theirs (#97).
                said.extend(banter::heard(lines, !partner_speaks, 0));
            }
            if let Some((b, ..)) = self.mind.tag_banter.as_mut() {
                let lines = b.observe(&a.messages, &mut banter::Live { engine: &mut *engine, world: &self.world });
                said.extend(banter::heard(lines, partner_speaks, 1));
            }
            if let Some((b, ..)) = self.mind.mine_banter.as_mut() {
                let lines = b.observe(&a.messages, &mut banter::Live { engine: &mut *engine, world: &self.world });
                said.extend(banter::heard(lines, false, 2));
            }
            self.tag_chat_turn(partner_speaks);
            let last = a.messages.last();
            let (true, Some(last)) = (a.status == "await", last) else { break };
            // A debug duel's hidden power answers first (#104).
            if let Some(response) = self.dev.as_mut().and_then(|d| d.answer(last)) {
                answer = engine.respond(response);
                continue;
            }
            // Tag duels (#97): the player's partner's prompts are the bot's.
            let team = last["player"].as_u64().unwrap_or(0);
            if translator.prompted(last) && translator.partner_playing(team) {
                let slow = self.mind.brain.slow(last);
                if slow {
                    out.push(translator.thinking(team, true));
                    self.send_piece(engine, &mut lead, &mut out, &mut said, &mut client_free);
                }
                let response = self.mind.brain.decide(engine, last).unwrap_or_default();
                if slow { out.push(translator.thinking(team, false)); }
                answer = engine.respond(response);
                continue;
            }
            match translator.prompt(last) {
                Prompt::Answer(response) => {
                    if repeats.stuck(last) {
                        tracing::warn!("rules engine: the same prompt again and again ({last}); giving the duel up");
                        failed = true;
                        break;
                    }
                    // The NPC's own choices come from its brain (crate::mind: the duel bot, crates/yo3-engine/src/bot);
                    // the translator's answer stays for the prompts the client has no window for, and if the brain
                    // can't answer.
                    let response = if translator.prompted(last) {
                        response
                    } else {
                        let slow = self.mind.brain.slow(last);
                        if slow {
                            out.push(translator.thinking(team, true));
                            self.send_piece(engine, &mut lead, &mut out, &mut said, &mut client_free);
                        }
                        let decided = self.mind.brain.decide(engine, last).unwrap_or_else(|e| {
                            tracing::warn!("duel bot ({}): {e}; the NPC plays by the simple rules", self.mind.brain.name());
                            response
                        });
                        if slow { out.push(translator.thinking(team, false)); }
                        // A line the model gave with its move (#121) goes to the chat where the events so far end.
                        if let (Some(text), Some((b, ..))) = (self.mind.brain.take_say(), self.mind.banter.as_mut()) {
                            // In a tag duel the line is the one playing's (#97).
                            if self.tag_speaking {
                                if let Some((t, ..)) = self.mind.tag_banter.as_mut() {
                                    said.extend(t.inject(&text).into_iter().map(|s| Said { who: 1, ..s }));
                                }
                            } else {
                                said.extend(b.inject(&text));
                            }
                        }
                        decided
                    };
                    answer = engine.respond(response)
                }
                Prompt::Client(messages) => {
                    if let Some(recorded) = engine.replay_next() {
                        tracing::info!("duel replay: the recording answered {recorded} to {last}");
                    }
                    self.waiting_on = Some(last.clone());
                    out.extend(messages);
                    break;
                }
            }
        }
        crate::translate::settle_positions(&mut out);
        if let Some(lead) = lead.take().filter(|l| !l.is_empty()) {
            out.splice(0..0, lead);
        }
        // An engine that died or hung can't be asked again: the duel ends as a draw (a no-result end the client shows).
        let result = if failed {
            out.push(command(cmd::DUEL_END, [result::DRAW, 0, 0, 0]));
            Some(result::DRAW)
        } else {
            translator.result()
        };
        self.engine = if failed { None } else { Some((engine_own, translator_own)) };
        if let Some(result) = result {
            self.report(result);
        }
        self.speak_from(said, client_free.max(Instant::now()));
        self.notes();
        out
    }

    /// Sends the steps decided so far (`out`, after the opening `lead` the first time) through the connection's outbox
    /// before a slow decision (#122). Replies of the request being handled leave through the same outbox after
    /// the handler returns, so they follow the pieces in order. `settle_positions` and the duel check see each piece
    /// as they would the whole, and the NPC's lines are paced from when the client will have played the pieces before.
    fn send_piece(&mut self, engine: &mut Engine, lead: &mut Option<Vec<Message>>, out: &mut Vec<Message>, said: &mut Vec<Said>, client_free: &mut Instant) {
        let Some(outbox) = self.outbox.clone() else { return };
        crate::translate::settle_positions(out);
        let mut piece = lead.take().unwrap_or_default();
        piece.append(out);
        if piece.is_empty() && said.is_empty() { return }
        self.check_step(engine, &mut piece);
        let base = (*client_free).max(Instant::now());
        let mut played = 0.0;
        if let Some((b, ..)) = self.mind.banter.as_mut() {
            played = b.clock();
            b.restart();
        }
        if let Some((b, ..)) = self.mind.tag_banter.as_mut() {
            b.restart();
        }
        if let Some((b, ..)) = self.mind.mine_banter.as_mut() {
            b.restart();
        }
        self.speak_from(std::mem::take(said), base);
        *client_free = base + Duration::from_secs_f64(played * banter::PACE);
        for m in piece {
            if outbox.send(m).is_err() { break }
        }
    }

    /// Sends the NPC's lines to the player's chat window, each when the client should be showing its moment (and
    /// some time after the one before).
    fn speak(&mut self, said: Vec<Said>) {
        self.speak_from(said, Instant::now());
    }

    /// `speak` with the lines' times counted from `now` (the moment the client starts on the commands they belong to).
    fn speak_from(&mut self, said: Vec<Said>, now: Instant) {
        let (Some(player_id), Some((_, npc_id, name)), false) = (self.player_id, self.mind.banter.as_ref(), said.is_empty()) else { return };
        let Some((_, outbox)) = self.hub.locked().front_of(player_id) else { return };
        // A tag duel's line is its speaker's (#97): the leader's, or its partner's.
        let partner = self.mind.tag_banter.as_ref().map(|(_, id, name)| (*id, name.clone()));
        // The player's own partner speaks in the partners' tab (#97).
        let mine = self.mind.mine_banter.as_ref().map(|(_, id, name)| (*id, name.clone()));
        let mut lines = vec![];
        for s in said {
            let at = (now + Duration::from_secs_f64(s.after * banter::PACE)).max(self.chat_free);
            self.chat_free = at + banter::GAP;
            let (id, who, kind) = match (&partner, &mine, s.who) {
                (Some((id, name)), _, 1) => (*id, name.clone(), banter::NPC_CHAT),
                (_, Some((id, name)), 2) => (*id, name.clone(), banter::PARTNER_CHAT),
                _ => (*npc_id, name.clone(), banter::NPC_CHAT),
            };
            lines.push((at, s, id, who, kind));
        }
        std::thread::spawn(move || {
            for (at, said, npc_id, name, kind) in lines {
                std::thread::sleep(at.saturating_duration_since(Instant::now()));
                // The language model's line if it is in, else the file's (`banter::deliver`).
                if outbox.send(banter::chat_line_as(npc_id, &name, &banter::deliver(&said, at), kind)).is_err() {
                    break;
                }
            }
        });
    }

    /// The player surrendered (the deck menu's Surrender, confirmed): the duel ends for them as a loss, the NPC's win
    /// counted as after any duel (see `Table::surrender`); the engine is left where it was.
    fn surrender(&mut self) -> Vec<Message> {
        let Some((_, t)) = self.engine.as_mut() else { return vec![] };
        let out = t.surrender_end(true);
        self.report(result::LOST);
        out
    }

    /// A tag duel's NPC side speaks through whoever plays (#97): when the leader's partner starts or stops playing, the
    /// Opponent tab's words go to the one playing now (none when its words aren't the model's).
    fn tag_chat_turn(&mut self, partner: bool) {
        if partner == self.tag_speaking || self.mind.tag_banter.is_none() { return }
        self.tag_speaking = partner;
        let Some(id) = self.player_id else { return };
        let chat = if partner { self.tag_chats[0].clone() } else { self.npc_chat.clone() };
        let mut hub = self.hub.locked();
        match chat {
            Some(chat) => hub.lend_npc_chat(id, chat),
            None => { hub.npc_chats.remove(&id); }
        }
    }

    /// Keeps what the NPC's chats look at current (#124): follows the step's messages and, at each prompt, reads the engine's
    /// state once for both teams' seats. Nothing when no chat speaks with a language model.
    fn look_at_the_table(&mut self, engine: &mut Engine, messages: &[serde_json::Value], prompt: bool) {
        if self.npc_chat.is_none() && self.tag_chats.iter().all(Option::is_none) {
            return;
        }
        let npc_team = self.npc_team as usize;
        let Some(SightState { sight, track, sees, names }) = self.sight.as_mut() else { return };
        track.observe(messages);
        if !prompt {
            return;
        }
        if let Ok(state) = engine.state() {
            sight.look(npc_team, &state, *sees, track, names);
            sight.look(1 - npc_team, &state, false, track, names);
        }
    }

    /// The duel's chat with the player stops (#124): no more replies, and the hub forgets it (unless a newer duel's), a tag
    /// duel's other chats too (#97).
    fn end_chat(&mut self) {
        let chats = [self.npc_chat.take(), self.tag_chats[0].take(), self.tag_chats[1].take()];
        let Some(id) = self.player_id else {
            chats.iter().flatten().for_each(|c| c.end());
            return;
        };
        let mut hub = self.hub.locked();
        for chat in chats.into_iter().flatten() {
            chat.end();
            if hub.npc_chats.get(&id).is_some_and(|c| Arc::ptr_eq(c, &chat)) {
                hub.npc_chats.remove(&id);
            }
            if hub.npc_partner_chats.get(&id).is_some_and(|c| Arc::ptr_eq(c, &chat)) {
                hub.npc_partner_chats.remove(&id);
            }
        }
    }

    /// The one log line of the language model's calls this duel (#125), once.
    fn log_llm(&self) {
        if let Some((stats, name)) = &self.llm {
            stats.log_once(name);
        }
    }

    /// Tells the hub the NPC duel ended with `result`, once.
    fn report(&mut self, result: u32) {
        if let (Some(player_id), false) = (self.player_id, self.reported) {
            self.reported = true;
            self.log_llm();
            self.end_chat();
            let opponent = self.entry.as_ref().and_then(|e| e.npc_id).unwrap_or(0);
            let duel_id = self.entry.as_ref().and_then(|e| e.cpu_match.or(e.duel_id)).unwrap_or(0);
            let mut hub = self.hub.locked();
            let replay = self.replay(&hub);
            let stats = self.engine.as_ref().map(|(_, t)| t.stats().clone());
            let start_lp = self.start_lp;
            let ended = Ended { player_id, opponent, npc: true, duel_id, match_type: SINGLE_MODE, result, replay, stats, start_lp };
            // A debug duel whose commands were used counts for nothing unless the host says it does (#104).
            let debug = self.dev.as_ref().is_some_and(crate::devduel::Runner::used) && !self.world.settings.now().debug_duels_count;
            hub.finish_duel_unless(&ended, debug.then_some(crate::front::DEBUG_DUEL));
        }
    }

    /// The NPC duel as a replay (`duellog::Replay`, issue #12), as a duel between players is kept (`Table::replay`): from
    /// the side of whoever went first, the player or the NPC, with that side first. None for a duel the engine didn't
    /// play (no history). The client fetches it through the connection DLL, which lets DuelResult (0x512070) take its
    /// dlogURL step for NPC duels too (`tools/mod/npc-duel-log.h`).
    fn replay(&self, hub: &Hub) -> Option<crate::duellog::Replay> {
        let (entry, first, player_id) = (self.entry.as_ref()?, self.first?, self.player_id?);
        let npc_id = entry.npc_id?;
        let npc = self.world.npc_deck(npc_id)?;
        if self.history.is_empty() {
            return None;
        }
        // The decks as the engine played them (a tag duel's second side starts with its partner's), else as chosen.
        let played = self.played.as_ref();
        let [my_deck, npc_deck] = played.map(|p| [&p.decks[0], &p.decks[1]]).unwrap_or([&entry.deck, &npc]);
        let mut theirs = hub.side(player_id, npc_deck, 1);
        theirs.player_id = npc_id;
        theirs.name = self.world.npc_names.get(&npc_id).cloned().unwrap_or_default();
        (theirs.level, theirs.title, theirs.record, theirs.avatar, theirs.speeches) = (0, 0, [0; 3], vec![], vec![]);
        // The NPC plays with the default card backs. Its flag is the NPC mark (duellog::NPC_MARK): the client's replay
        // never says which side is an NPC, and the connection DLL makes this one an NPC by it (its faces and cut-ins).
        (theirs.protector, theirs.country) = (0, crate::duellog::NPC_MARK.into());
        // A tag duel's partners, the player's and the NPC's, in the NPC's record (its wins and losses, 0 otherwise): the
        // DLL makes their cut-in models with the duel's, as in the duel itself (a model made later never finishes a motion).
        if let Some(p) = played.filter(|p| p.partners.is_some()) {
            theirs.record = [p.partner_ids[0], p.partner_ids[1], 0];
        }
        let mine = hub.side(player_id, my_deck, 0);
        let janken = lead_janken(self.janken_seen, first == CLIENT);
        let lead = first == CLIENT;
        let (sides, decks) = if lead { ([mine, theirs], [my_deck, npc_deck]) } else { ([theirs, mine], [npc_deck, my_deck]) };
        let tag = played.and_then(|p| {
            let [a, b] = p.partners.clone()?;
            let faces = p.faces.clone().map(|[x, y]| if lead { [x, y] } else { [y, x] });
            Some(ReplayTag { partners: if lead { [a, b] } else { [b, a] }, faces })
        });
        let commands = tag_replay_commands(&self.world, decks, tag.as_ref(), janken, self.start_lp, &self.history);
        Some(crate::duellog::Replay { sides, commands })
    }

    /// Setup (both decks' sizes), both shuffled decks in the card table, the duel start, both players'
    /// LP, five cards each (the first player first), then the first player's Draw Phase. Nothing
    /// without the player's deck and an NPC to play.
    fn opening(&mut self, first: u32) -> Vec<Message> {
        let Some(entry) = self.entry.clone() else { return vec![] };
        let Some(npc) = entry.npc_id.and_then(|id| self.world.npc_deck(id)).map(|d| self.world.place_deck(&d)) else { return vec![] };
        let mut out = vec![setup(first, &entry.deck, &npc)];
        // uids 1.. in table order: the client's deck, then the CPU's.
        let mut decks = [entry.deck.main.clone(), npc.main.clone()];
        let mut uids: [Vec<u32>; 2] = [vec![], vec![]];
        for (player, deck) in decks.iter_mut().enumerate() {
            self.shuffle(deck);
            for (i, &row) in deck.iter().enumerate() {
                let uid = uids[0].len() as u32 + uids[1].len() as u32 + 1;
                uids[player].push(uid);
                out.push(Cmd::Card { uid, open: false, row: row as u32, place: table_place(player as u32, zone::DECK, i) }.message());
            }
        }
        out.extend([
            command(cmd::DUEL_START, [0; 4]),
            command(cmd::SET_LP, [CLIENT, self.start_lp, 0, 0]),
            command(cmd::SET_LP, [CPU, self.start_lp, 0, 0]),
        ]);
        out.extend(piles());
        for player in [first, 1 - first] {
            let p = player as usize;
            for i in 0..OPENING_HAND.min(decks[p].len()) {
                let (uid, row) = (uids[p][i], decks[p][i] as u32);
                out.push(Cmd::Card { uid, open: false, row, place: table_place(player, zone::HAND, i) }.message());
                out.push(Cmd::Move { uid, kind: row, from: Place { player, zone: zone::DECK, ..Place::default() }, to: Place { player, zone: zone::HAND, index: i, ..Place::default() } }.message());
            }
        }
        out.push(command(cmd::PHASE, [first, DRAW_PHASE, 0, 0]));
        out
    }

    fn shuffle(&mut self, cards: &mut [u16]) {
        shuffle(&mut self.rng, cards)
    }

    fn next(&mut self) -> u64 {
        next(&mut self.rng)
    }
}

/// Whether the player's duel against the computer has Destiny Draw (#71): the host's `destiny-draw` is on and the duel is a casual one against
/// the computer (an NPC duel), not a duel between players (they never start through `engine_opening`), an official
/// or user event's match (it has a duel id) or an Ultimate Match's computer match.
pub fn destiny_draw_applies(on: bool, entry: &DuelEntry) -> bool {
    on && entry.npc_id.is_some() && entry.cpu_match.is_none() && entry.duel_id.is_none() && entry.opponent.is_none()
}

/// The engine's Destiny Draw skill for a player whose Deck holds the Destiny cards `destiny` (Konami ids,
/// `card_tags::destiny_cids`), against the computer or another player alike; none without any. `waits`: a tag duelist whose
/// cards are their team's partner's as the engine starts (`Engine::tag_partners`).
pub fn destiny_skill(destiny: &[u16], waits: bool) -> Option<String> {
    let cids = destiny.iter().map(u16::to_string).collect::<Vec<_>>().join(",");
    (!destiny.is_empty()).then(|| format!("destiny_draw{}:{cids}", if waits { "_partner" } else { "" }))
}

/// The engine's skill for The True Name's echo (Destiny Draw's): the player's card name declaration for The True Name
/// carries the Konami id of the top card of their Deck (`echo`), which the chat gives as a riddle
/// (`translate::echo_line`) and the bot names.
pub const TRUE_NAME_ECHO: &str = "true_name_echo";

/// What the duel's chat window tells that player at the start.
pub fn destiny_note(destiny: &[u16]) -> &'static str {
    if destiny.is_empty() { crate::engine::DESTINY_NO_CARDS_NOTE } else { crate::engine::DESTINY_NOTE }
}

/// Where an NPC duel's tag partners come from.
#[derive(Debug, PartialEq)]
enum TagPartners { Hall, Test, None }

/// An NPC duel's tag partners: the Tag Duel Hall's choice (`hall`, when the duel is against its leader), else the
/// testing aid `--duel-tag`. A replayed duel (`--duel-replay`) takes neither: it plays the recording's duel, which had none.
fn tag_partners(hall: bool, replaying: bool, test_tag: bool) -> TagPartners {
    if replaying { TagPartners::None } else if hall { TagPartners::Hall } else if test_tag { TagPartners::Test } else { TagPartners::None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::mpsc::unbounded_channel;

    #[test]
    fn destiny_draw_comes_only_from_destiny_cards_and_says_so_without_any() {
        assert_eq!(destiny_skill(&[4041, 5526], false).as_deref(), Some("destiny_draw:4041,5526"));
        assert_eq!(destiny_skill(&[4041], true).as_deref(), Some("destiny_draw_partner:4041"), "a tag duelist whose cards wait");
        assert_eq!(destiny_skill(&[], false), None);
        assert_eq!(destiny_note(&[4041]), crate::engine::DESTINY_NOTE);
        assert_eq!(destiny_note(&[]), crate::engine::DESTINY_NO_CARDS_NOTE);
    }

    #[test]
    fn destiny_draw_is_for_casual_duels_against_the_computer_only() {
        let npc = DuelEntry { npc_id: Some(3), ..DuelEntry::default() };
        assert!(destiny_draw_applies(true, &npc));
        assert!(!destiny_draw_applies(false, &npc), "off by default");
        assert!(!destiny_draw_applies(true, &DuelEntry { cpu_match: Some(9), ..npc.clone() }), "an Ultimate Match's computer");
        assert!(!destiny_draw_applies(true, &DuelEntry { duel_id: Some(9), ..npc.clone() }), "an event's duel");
        assert!(!destiny_draw_applies(true, &DuelEntry { opponent: Some(2), ..DuelEntry::default() }), "a duel between players");
        assert!(!destiny_draw_applies(true, &DuelEntry::default()), "Auto Duel");
    }

    #[test]
    fn a_replayed_duel_takes_no_tag_partners() {
        assert_eq!(tag_partners(true, false, true), TagPartners::Hall, "the Tag Duel Hall's choice before --duel-tag");
        assert_eq!(tag_partners(false, false, true), TagPartners::Test);
        assert_eq!(tag_partners(false, false, false), TagPartners::None);
        // --duel-replay replays a duel without partners: neither the Hall's choice nor --duel-tag joins it.
        assert_eq!(tag_partners(true, true, true), TagPartners::None);
        assert_eq!(tag_partners(false, true, true), TagPartners::None);
    }

    fn message(id: u32, fields: &[(&str, u32)]) -> Packet {
        Packet::Message(fields.iter().fold(Message::reply(id), |m, (k, v)| m.with(k, Value::U32(*v))))
    }

    /// 1001 and 1002 seated at the table of duel 7, with what each was pushed.
    type Seat = (DuelSession, tokio::sync::mpsc::UnboundedReceiver<Message>);

    fn seated() -> (Arc<Mutex<Hub>>, [Seat; 2]) {
        let world = Arc::new(World::new((1..=20).collect()));
        let hub = Arc::new(Mutex::new(Hub::default()));
        let seats = [(1001, 1002), (1002, 1001)].map(|(me, them)| {
            let entry = DuelEntry { duel_id: Some(7), opponent: Some(them), best_of: 1, ..DuelEntry::default() };
            hub.locked().enter_duel(me, entry);
            let (tx, rx) = unbounded_channel();
            let mut session = DuelSession::new(world.clone(), hub.clone(), 3).with_outbox(tx);
            session.handle(&message(ENTER, &[("player_id", me), ("autoSet", 1)]));
            (session, rx)
        });
        (hub, seats)
    }

    fn ended_as_draw(rx: &mut tokio::sync::mpsc::UnboundedReceiver<Message>) -> bool {
        std::iter::from_fn(|| rx.try_recv().ok())
            .any(|m| m.get("id") == Some(&Value::U32(cmd::DUEL_END)) && m.get("param1") == Some(&Value::U32(result::DRAW)))
    }

    #[test]
    fn a_seats_auto_card_placing_follows_its_duel_options() {
        // ENTER's autoSet (seated() sends 1: on), then the duel options 0xF {player, autoSet} as the player changes it.
        let (hub, [(mut a, _ra), (_b, _rb)]) = seated();
        let table = hub.locked().tables.get(&7).cloned().expect("the table");
        assert_eq!(table.locked().manual_place(0), Some(false));
        let options = |on| message(CLIENT_DUEL, &[("duelRequestName", request::DUEL_OPTIONS), ("player", 0), ("autoSet", on)]);
        a.handle(&options(0));
        assert_eq!(table.locked().manual_place(0), Some(true));
        a.handle(&options(1));
        assert_eq!(table.locked().manual_place(0), Some(false));
    }

    #[test]
    fn a_poisoned_hub_does_not_stop_the_clock() {
        let (hub, _seats) = seated();
        let h = hub.clone();
        let _ = std::thread::spawn(move || {
            let _held = h.lock().unwrap();
            panic!("a bug under the hub lock");
        })
        .join();
        assert!(hub.is_poisoned());
        tick_tables(&hub, std::time::Instant::now());
        tick_tables(&hub, std::time::Instant::now());
    }

    #[test]
    fn a_table_that_panicked_ends_its_duel_and_the_others_keep_running() {
        let (hub, [(_a, mut rx_a), (_b, mut rx_b)]) = seated();
        let table = hub.locked().tables.get(&7).cloned().expect("the table");
        let t = table.clone();
        let _ = std::thread::spawn(move || {
            let _held = t.lock().unwrap();
            panic!("a bug under the table lock");
        })
        .join();
        assert!(table.is_poisoned());
        tick_tables(&hub, std::time::Instant::now());
        assert!(hub.locked().tables.is_empty(), "the broken table is dropped");
        assert!(ended_as_draw(&mut rx_a) && ended_as_draw(&mut rx_b), "both seats are told");
        // The clock task goes on.
        tick_tables(&hub, std::time::Instant::now());
    }

    #[test]
    fn a_table_that_is_busy_is_skipped_not_waited_for() {
        let (hub, _seats) = seated();
        let table = hub.locked().tables.get(&7).cloned().expect("the table");
        let _busy = table.lock().unwrap();
        // Would block forever on a plain lock (this thread holds it).
        tick_tables(&hub, std::time::Instant::now());
        assert!(hub.locked().tables.contains_key(&7));
    }
}
