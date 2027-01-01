//! Front server: login -> player select -> world entry -> main-screen polls -> chat.
//!
//! The request/reply catalog, with the client evidence and status of every pair, is
//! `docs/protocol.md`. Keep it, this file and the contract tests in step.
mod champ;
mod commands;
pub mod presents;
mod tag_lobby;
mod tag_rooms;
use crate::lock::Locked;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use yo3_proto::{Message, Packet, Value, deck_name, words::Said};

use crate::mail::{Mail, Mailbox};
use crate::social::Social;
use crate::teams::{LEADER, MEMBER, SUBLEADER, Teams};

/// Where a session's outgoing messages go: its connection's writer task.
pub type Outbox = tokio::sync::mpsc::UnboundedSender<Message>;

/// Revival's own push of an account's BP (`Hub::push_bp`), applied by the connection DLL; unused by the client.
pub const REVIVAL_BP: u32 = 0x7A11;
/// An early rental return {rental_id} (Revival, issue #13; for the connection DLL, which has no button to send it from
/// yet).
pub const REVIVAL_RETURN: u32 = 0x7A14;
/// A player's own banlist for their NPC duels (Revival, #77): pushed by the server as `{revival_regulation}` (0: the
/// server's) at login and when it changes, and sent by the connection DLL as `{regulation_id}` when Edit Deck's Change
/// Regulations is confirmed (tools/mod/banlist.h). Auto Duel and "Latest Regulation" stay the server's list.
pub const REVIVAL_BANLIST: u32 = 0x7A15;
/// The game found no valid deck for a duel (Revival): `{regulation_id}` the banlist it checked against, sent by the
/// connection DLL (tools/mod/banlist.h); the server explains in the chat.
pub const REVIVAL_DECKCHECK: u32 = 0x7A16;
/// The tag duel lobby (Revival, #97): `{tag}` lines of text between its screens (tools/mod/tag-lobby.h) and the server,
/// both ways ([`tag_lobby`]).
pub const REVIVAL_TAG: u32 = 0x7A19;
/// What the game's "There are no valid Decks available." says under it (Revival, tools/mod/deck-reasons.h): pushed as one
/// item `{regulation_id, reason}` for each banlist that no deck of the player's passes.
pub const REVIVAL_DECKREASONS: u32 = 0x7A1A;
/// Requests after which the reasons above may differ: the main screen's roster poll, the deck list, a deck saved, picked
/// or deleted, and the game finding no deck. A new trunk is the other case; a banlist chosen changes nothing, as every
/// banlist's reasons are told.
const DECKS_MAY_DIFFER: [u32; 5] = [0x2710, 0x1F4E, 0x1F4F, 0x1F50, REVIVAL_DECKCHECK];
/// The rows the dialog has under its own sentence, and the letters one surely holds (live at 1024x768: five rows in all,
/// 43 letters in the widest). What doesn't fit is cut off without a scrollbar.
const REASON_ROWS: usize = 4;
const REASON_LETTERS: usize = 38;

/// The first of `lines` (a deck each, of `decks` in all) and the second when it fits, then how many decks are left out.
fn fit_reasons(mut lines: Vec<String>, decks: usize) -> String {
    let rows = |line: &str| {
        line.split(' ').fold((1, 0), |(rows, at), word| {
            let n = word.chars().count();
            if at > 0 && at + 1 + n > REASON_LETTERS { (rows + 1, n) } else { (rows, if at > 0 { at + 1 + n } else { n }) }
        }).0
    };
    let left_out = |shown: usize| match decks - shown {
        0 => None,
        1 => Some("1 more deck: type !deck in the chat.".to_string()),
        n => Some(format!("{n} more decks: type !deck in the chat.")),
    };
    let used = lines.iter().map(|l| rows(l)).sum::<usize>() + usize::from(left_out(lines.len()).is_some());
    if used > REASON_ROWS { lines.truncate(1) }
    lines.extend(left_out(lines.len()));
    lines.join("\n")
}

/// `official_participate`'s code for a line that informs and lets the player in (the event's own banlist).
const EVENT_BANLIST_NOTE: u32 = u32::MAX;
pub const VERSION_VALID: u32 = 0x219F;
/// The default banlist every account logs in with (0x2201 regulation_id), which Auto Duel's and the NPC duel's deck
/// check uses (the `login-regulation` setting's default, settings.rs): 20, "Season 16", the newest list this client ships, as
/// Konami's server sent its current one (issue #15; its players' saved settings left Create Duel on "Latest
/// Regulation"). The starter deck passes it; the character decks don't (Heavy Storm, Premature Burial...).
pub const LOGIN_REGULATION: u32 = 20;
/// The game's "Unlimited" banlist (regulation 3): every card, three copies each.
pub const UNLIMITED_REGULATION: u32 = 3;
/// The banlist the starter deck must pass: the client's first (the Beta list), so the starter stays legal whatever
/// banlist a host picks.
pub const STARTER_REGULATION: u32 = 1;
pub const HEARTBEAT: u32 = 0x2724;

/// Server clock in Japan time: the client treats server timestamps as JST (UTC+9) and
/// converts them to the player's local time.
/// When Duelist Premium ends, as the BOOSTERPASS window reads it (JST, "%4d-%2d-%2d %2d:%2d:%2d", 0x485B50): never on
/// this server, so the last day the client's 32-bit time holds. The window parses it on a successful code and crashes
/// without it (a null from localtime, 0x485CA1).
const PREMIUM_EXPIRE: &str = "2037-12-31 23:59:59";

/// The BOOSTERPASS reply 0x23F0 {dpauth_result, dpPoints, dpGetPoints, premium, premium_expire}: the BOOSTERPASS
/// window's answer (result 0 adds dpGetPoints), which the global dispatcher also copies into the client's premium and
/// premium_expire when the result is 0 (0x4F5349).
fn premium(result: u32, dpoint: u32, got: u32) -> Message {
    Message::reply(0x23F0)
        .with("dpauth_result", Value::U32(result))
        .with("dpPoints", Value::U32(dpoint))
        .with("dpGetPoints", Value::U32(got))
        .with("premium", Value::U32(1))
        .with("premium_expire", Value::text(PREMIUM_EXPIRE))
}

fn jst_now() -> chrono::DateTime<chrono::FixedOffset> {
    chrono::Utc::now().with_timezone(&chrono::FixedOffset::east_opt(9 * 3600).expect("valid offset"))
}

/// Main-screen polls whose replies carry nothing the client reads.
/// The requests a client makes before it has selected a player: the login and Select Player's list, create, delete and
/// select.
const BEFORE_SELECT: [u32; 6] = [0x1F47, 0x1F48, 0x1F49, 0x1F4A, 0x1F4B, 0x1F4C];

const BARE_REPLIES: [(u32, u32); 1] = [(0x271A, 0x271B)];

#[derive(Clone, Debug)]
pub struct Player {
    pub player_id: u32,
    pub name: String,
    pub index: u32,
    pub level: u32,
    /// 41 BE u16 appearance slots (character settings read 17..=40; slot meanings not mapped yet).
    pub avatar: Vec<u8>,
    /// Per-player flag blob; 4096 bits like the 4096 entries of data/extra/yo3pbininfo.bin.
    pub pbin: Vec<u8>,
    /// Character settings: the 23 speech lines, the 2 comments and the title.
    pub speeches: Vec<String>,
    pub comments: Vec<String>,
    pub title: u32,
    /// The cards the player got beyond the starter deck (bought packs): CARD_Prop row -> count.
    pub cards: BTreeMap<u16, u32>,
    /// The structure decks the player bought (preset deck ids, in order), listed after the starter deck.
    pub decks: Vec<u32>,
    /// The decks the player's clients uploaded at Select Deck or saved in Edit Deck (0x1F4F update_type 1), oldest
    /// first: the deck list hands them to a client that lacks a deck of that name, so decks follow the player to
    /// another machine.
    pub uploaded: Vec<Deck>,
    /// The protectors and avatar items the player owns, by pbin id (their bits in the record's pbin).
    pub items: std::collections::BTreeSet<u16>,
    /// Cards traded away from the starter deck: CARD_Prop row -> count.
    pub given: BTreeMap<u16, u32>,
    /// The manner ratings other players gave after duels (0x2CED eval_data, -10 to 10): how many, and their sum.
    pub eval_num: u32,
    pub eval_total: i32,
    /// The country flag others see (`country`, an ISO code of the client's `countrytbl.bin`): the account's setting,
    /// or the one its session derives from the client's language. Empty: none sent (the client then shows Germany).
    pub country: String,
    /// What the server counts of the player's duels for titles (`titles::count`), by name.
    pub counters: BTreeMap<String, u32>,
    /// The player deleted the starter deck in Edit Deck (0x1F50): the deck list no longer brings it back (#85).
    pub starter_deleted: bool,
    /// The names of decks the player renamed or deleted (Desktop, or Edit Deck's delete) that no deck of theirs holds now,
    /// oldest first: each launcher removes those files from the game's deck folder before the game starts, so a deck
    /// gone on one PC is gone on every PC (`deck_ops::launcher_decks`, `ydk::rename`).
    pub removed_decks: Vec<String>,
}

/// The client language a session starts with (0x1F48 lang 1).
const ENGLISH: u32 = 1;

/// The country a client of a language gets when its account sets none: no request carries the client's country, so
/// this is a **guess** from the login's language (0 Japanese, 1 English, then German, French, Italian, Spanish,
/// Korean, Chinese; the table `countrytbl.bin` has European countries first, so English is GB, not US).
pub fn country_for_lang(lang: u32) -> &'static str {
    match lang {
        0 => "JP",
        1 => "GB",
        2 => "DE",
        3 => "FR",
        4 => "IT",
        5 => "ES",
        6 => "KR",
        7 => "CN",
        _ => "DE",
    }
}
/// The manner level (evallevel 0-4, 4 the best; 0x45F786) of a player nobody rated.
const MANNER: u32 = 2;
/// The values `dlg_manner.swf`'s five buttons send as `eval_data` (the table at `0x790004`), worst first.
const RATINGS: [i32; 5] = [-10, -5, 0, 5, 10];

/// The manner level of `eval_num` ratings adding up to `eval_total`: their average mapped onto the buttons' values
/// (-10 level 0 ... 10 level 4, rounded). A **guess**: the original server's thresholds are unknown.
/// A player's Ace and Trump (`card_tags::signature`) from the tags they keep, among the cards they own now; (0, 0) when
/// their tags can't be read.
pub(crate) fn card_signature(world: &World, player: &Player, kept: std::io::Result<BTreeMap<u16, u8>>) -> (u32, u32) {
    let Ok(kept) = kept else { return (0, 0) };
    let tags = crate::card_tags::owned(kept, &crate::trade::collection(world, player));
    crate::card_tags::signature(&tags, |row| world.cards.get(&row).and_then(|c| world.row_of(c.cid)).unwrap_or(row) as u32)
}

pub fn manner_level(eval_num: u32, eval_total: i32) -> u32 {
    if eval_num == 0 {
        return MANNER;
    }
    let average = eval_total as f64 / eval_num as f64;
    ((average + 10.0) / 5.0).round().clamp(0.0, 4.0) as u32
}

/// 0x2BE2's error codes for an offer: ERRORCODE_TRADE_CARD_NUM_ILLEGAL, ERRORCODE_TRADE_ERROR.
const CARD_NUM_ILLEGAL: u32 = 504;
const TRADE_ERROR: u32 = 503;

/// The first user event's id: above the client's own event ids (1 for Create Duel and NPC duels, 2 for Auto Duel).
const FIRST_USER_EVENT: u32 = 100;

/// A D-Mail's mail_type: to a player, to the sender's team.
const MAIL_TO_PLAYER: u32 = 0;
const MAIL_TO_TEAM: u32 = 3;
/// 0x2B14's error_code: the player has no team.
const NO_TEAM: u32 = 404;

/// The npcbin's size: 8 bytes for each NPC id 1-512, as far as the connection DLL lets the client read it (0x51C680
/// refuses an offset of `4 * (id - 1)` u16s at 0x400 or more, id 256; the DLL raises it to 0x800, `NPC_MAX_ID` in
/// tools/mod/card-profile.h). Custom NPCs' ids reach 419 (slot 99's last level).
const NPCBIN_LEN: usize = 4096;

/// Speech lines and comments a player has (CharMake's update 0x51C960).
pub const SPEECHES: usize = 23;
pub const COMMENTS: usize = 2;

impl Player {
    pub fn new(player_id: u32, name: &str) -> Player {
        Player {
            player_id,
            name: name.into(),
            index: 0,
            level: 1,
            avatar: vec![0; 41 * 2],
            pbin: vec![0; 512],
            speeches: vec![String::new(); SPEECHES],
            comments: vec![String::new(); COMMENTS],
            title: 0,
            cards: BTreeMap::new(),
            decks: vec![],
            uploaded: vec![],
            items: Default::default(),
            given: BTreeMap::new(),
            eval_num: 0,
            eval_total: 0,
            counters: BTreeMap::new(),
            country: String::new(),
            starter_deleted: false,
            removed_decks: vec![],
        }
    }

    /// The pbin the client gets: the player's flags, with bits 0x250-0x253 set (pbin[74] bits 0-3), without which
    /// Seto Kaiba, Yami Marik, Alexis Rhodes and Jack Atlas refuse to duel (0x4BDAB0 state 2), bit 0x258 (the Online 2
    /// takeover done), and the items owned.
    fn flags(&self) -> Vec<u8> {
        self.flags_with(&[])
    }

    /// The pbin with `more` items owned too (the deck recipes on the Official tab, which the world decides).
    fn flags_with(&self, more: &[u16]) -> Vec<u8> {
        let mut pbin = self.pbin.clone();
        if let Some(b) = pbin.get_mut(74) {
            *b |= 0x0F;
        }
        // Yu-Gi-Oh! Online 2's takeover done (pbin[0x4B] bit 0): else the main screen's first startup step (0x472780)
        // sends the player's local friend and ignore lists (0x24C4) and waits before unlocking anything.
        if let Some(b) = pbin.get_mut(0x4B) {
            *b |= 1;
        }
        for &id in self.items.iter().chain(more) {
            if let Some(b) = pbin.get_mut(id as usize >> 3) {
                *b |= 1 << (id & 7);
            }
        }
        pbin
    }

    /// The record read by the player list (0x46C1E4) and the PlayerData loader (0x51C260).
    pub fn record(&self) -> Message {
        self.record_with([0; 3], None)
    }

    /// The record with the player's wins, losses and draws against players (My Profile, 0x4705D0; the VS screen) and
    /// their team's name and their authority in it (0x46C1D0: team_level 1, below 1 no team).
    pub fn record_with(&self, [wins, losses, draws]: [u32; 3], team: Option<(&str, u32)>) -> Message {
        let mut m = Message::record()
            .with("pname", Value::text(&self.name))
            .with("pindex", Value::U32(self.index))
            .with("player_id", Value::U32(self.player_id))
            .with("dlv", Value::U32(self.level))
            .with("title", Value::U32(self.title))
            .with("n_win", Value::U32(wins))
            .with("n_lose", Value::U32(losses))
            .with("n_draw", Value::U32(draws))
            .with("n_duelall", Value::U32(wins + losses + draws))
            .with("team_level", Value::U32(team.is_some() as u32))
            .with("team_name", Value::text(team.map_or("", |t| t.0)))
            .with("team_authority", Value::U32(team.map_or(0, |t| t.1)))
            .with("avatar1", Value::Bin(self.avatar.clone()))
            .with("pbin", Value::Bin(self.flags()));
        if !self.country.is_empty() {
            m = m.with("country", Value::text(&self.country));
        }
        for (i, line) in self.speeches.iter().enumerate() {
            m = m.with(&format!("speech{i:02}"), Value::text(line));
        }
        for (i, line) in self.comments.iter().enumerate() {
            m = m.with(&format!("comment{i:02}"), Value::text(line));
        }
        m
    }
}

#[derive(Clone, Debug)]
pub struct Account {
    pub user_id: u32,
    pub name: String,
    pub dpoint: u32,
    pub players: Vec<Player>,
    /// The country the host set for the account (empty: derived from the client's language at login).
    pub country: String,
    /// The banlist the account chose for its next logins (`/banlist`, #63): a regulation id. None: the server's
    /// `login-regulation`. Per account, not per player, because the game asks for it at login, before a player is chosen.
    pub banlist: Option<u32>,
    /// The account's `/hints` setting: the duel's click hints in the chat window. Off by default.
    pub hints: bool,
    /// The presents the account gave on the last day it gave any (`presents`, #136): the daily limits count them.
    pub given_today: presents::Given,
}

impl Account {
    pub fn test() -> Account {
        Account { user_id: 1001, name: "test".into(), dpoint: 0, players: vec![Player::new(1001, "test")], country: String::new(), banlist: None, hints: false, given_today: Default::default() }
    }
}

/// A deck as the deck list 0x22C8 carries it (read by 0x43FC60 and 0x414410). Cards are CARD_Prop rows.
/// Limits on what a client can make the server keep (a text is cut at a character boundary): one list of a deck's
/// rows, a deck's name, an avatar blob, a speech line or comment, a user event's form, a hosted duel's settings.
pub const MAX_DECK_NAME: usize = yo3_proto::deck_name::MAX_BYTES;
/// The decks of a deck list the client uses (0x43FC60: `if (10 < count) count = 10`, fixed slots).
const MAX_LISTED_DECKS: usize = 10;
/// The decks the server keeps a player (Select Deck's picks and Edit Deck's saves, by name): the deck list carries ten,
/// the launcher writes the rest (`/web/decks`, `yo3_launcher::decks::write_missing`). Edit Deck's and Select Deck's own
/// lists scroll past ten (live, 2026-12-13).
pub const MAX_KEPT_DECKS: usize = 50;

/// `decks` (a player's uploaded decks, oldest first) cut to the newest [`MAX_KEPT_DECKS`].
pub fn keep_newest(decks: &mut Vec<Deck>) {
    let extra = decks.len().saturating_sub(MAX_KEPT_DECKS);
    decks.drain(..extra);
}
/// The avatar's length: 41 BE u16 entries, the client's own (its 0x2CEF; fewer abort CharMake at 0x42923F).
const AVATAR_BYTES: usize = 82;
const MAX_LINE: usize = 200;
const MAX_FORM_FIELDS: usize = 64;
const MAX_FORM_TEXT: usize = 256;
/// Unfinished user events on the server at once, and rule sets of NPC duels a session keeps.
const MAX_EVENTS: usize = 100;
const MAX_RULES: usize = 32;

/// `text` cut to at most `max` bytes at a character boundary.
pub(crate) fn clip(text: &str, max: usize) -> String {
    let mut end = text.len().min(max);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_string()
}

/// A player's chat line as others get it: one line (`MAX_LINE` bytes), control characters as spaces (#39).
fn chat_line(text: &str) -> String {
    clip(text, MAX_LINE).chars().map(|c| if c.is_control() { ' ' } else { c }).collect()
}

/// A form's fields as kept: at most `MAX_FORM_FIELDS`, their texts and binaries cut to `MAX_FORM_TEXT`.
fn clip_fields(fields: impl IntoIterator<Item = (String, Value)>) -> Vec<(String, Value)> {
    fields
        .into_iter()
        .take(MAX_FORM_FIELDS)
        .map(|(k, v)| {
            let v = match v {
                Value::Text(b) => Value::Text(b.into_iter().take(MAX_FORM_TEXT).collect()),
                Value::TextAlt(b) => Value::TextAlt(b.into_iter().take(MAX_FORM_TEXT).collect()),
                Value::Bin(b) => Value::Bin(b.into_iter().take(MAX_FORM_TEXT).collect()),
                other => other,
            };
            (clip(&k, 64), v)
        })
        .collect()
}

/// The most rows of any one list (main, extra, side) of a deck taken from a client.
pub const MAX_DECK_ROWS: usize = 100;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Deck {
    pub id: u32,
    pub name: String,
    pub main: Vec<u16>,
    pub extra: Vec<u16>,
    pub side: Vec<u16>,
    /// The card protector (sleeve) the player picked for it in Edit Deck, as its uploads name it (`card_protector`; 0 the
    /// default), sent back in the deck list so the choice follows the player (#100).
    pub protector: u32,
}

impl Deck {
    pub fn record(&self) -> Message {
        Message::deck()
            .with("deck_id", Value::U32(self.id))
            .with("deck_name", Value::text(&self.name))
            .with("discription", Value::text(""))
            .with("card_protector", Value::U32(self.protector))
            .with("main", Value::u16_be_array(&self.main))
            .with("extra", Value::u16_be_array(&self.extra))
            .with("side", Value::u16_be_array(&self.side))
    }

    pub fn cards(&self) -> impl Iterator<Item = u16> + '_ {
        self.main.iter().chain(&self.extra).chain(&self.side).copied()
    }

    /// A deck as the client sends it (tag 6 item of 0x1F4F). Each list is cut at `MAX_DECK_ROWS` rows (a legal deck is
    /// far smaller, and the check refuses the cut ones all the same).
    pub fn from_record(m: &Message) -> Deck {
        let rows = |k| {
            m.get(k).and_then(Value::as_bytes).map(|b| b.as_chunks::<2>().0.iter().take(MAX_DECK_ROWS).map(|c| u16::from_be_bytes(*c)).collect())
        };
        Deck {
            id: m.get("deck_id").and_then(Value::as_u32).unwrap_or(0),
            name: clip(&m.get("deck_name").and_then(Value::as_str).unwrap_or_default(), MAX_DECK_NAME),
            main: rows("main").unwrap_or_default(),
            extra: rows("extra").unwrap_or_default(),
            side: rows("side").unwrap_or_default(),
            protector: m.get("card_protector").and_then(Value::as_u32).unwrap_or(0),
        }
    }
}

/// What a player brings to the duel they are entering: the deck picked at Select Deck (0x1F4F) and,
/// in an NPC duel, the NPC (the 0x17AC rule's cpu_id), in a duel between players the match's duel_id and the
/// opponent. The duel server finds it by player_id (0x200A).
#[derive(Clone, Debug, Default)]
pub struct DuelEntry {
    /// The authenticated launcher session that brought this deck (none: explicit legacy client).
    pub identity: Option<crate::auth::Identity>,
    pub deck: Deck,
    pub npc_id: Option<u32>,
    pub duel_id: Option<u32>,
    /// The duel id of an Ultimate Match's computer match (#18): `npc_id` is its opponent, the duel connection plays it as an
    /// NPC duel, and its end counts for the event's match.
    pub cpu_match: Option<u32>,
    pub opponent: Option<u32>,
    /// The duel's starting LP, when the match set it (a hosted duel's lp_start).
    pub lp: Option<u32>,
    /// Duels in the match: 3 for Match Mode, else one (0 counts as one).
    pub best_of: u32,
    /// The duel's time limits in seconds (turn, total; 0: off), when the match set them (a hosted duel's).
    pub times: Option<(u32, u32)>,
    /// The address of the front connection that picked the deck: only a duel connection from there may claim it
    /// (none: any, as in tests).
    pub peer: Option<std::net::IpAddr>,
    /// The player's DUEL OPTIONS auto card placing is off (`autoSet` 0 on the duel connection): they pick the zones.
    pub manual_place: bool,
    /// The match's rule turned Surrender off (`surrender` 0 in the host's settings or the event's): the Deck's menu
    /// does not offer it. A duel with no rule (Auto Duel, an NPC) allows it.
    pub no_surrender: bool,
    /// The deck's card protector (sleeve), as Select Deck's upload names it (`card_protector`, the client's own choice;
    /// 0 the default): the opponent's game draws this player's card backs with it (#100).
    pub protector: u32,
    /// The player's `/hints` setting when they picked the deck: the duel's click hints reach their chat window.
    pub hints: bool,
}

/// The rule's match_type (DuelMenu's table 0x790C50 by Rule Format button): Single Mode, Match Mode (best of three),
/// and Auto Duel's Both.
pub const SINGLE_MODE: u32 = 1;
pub const MATCH_MODE: u32 = 3;
const EITHER_MODE: u32 = 6;

/// A duel a player hosts (Create Duel, 0x17AC with its settings), waiting for a challenger (0x17B6).
struct Host {
    player_id: u32,
    record: Message,
    settings: Vec<(String, Value)>,
    /// The challenger whose offer the host is answering.
    offer: Option<u32>,
}

impl Host {
    fn setting(&self, k: &str) -> Option<&Value> {
        self.settings.iter().find(|(n, _)| n == k).map(|(_, v)| v)
    }

    fn password(&self) -> String {
        self.setting("password").and_then(Value::as_str).unwrap_or_default()
    }
}

/// The player search fields of a hosted duel (read by PlayerInfoWindow 0x4B6060, 0x4B8730, 0x4B8F30): duel_status 1
/// enables the Duel button. Players in a duel between players get duel_status DUELLING (**guess**: any other value
/// shows them as duelling).
const HOSTING: u32 = 1;
const DUELLING: u32 = 3;
/// The challenge errors (0x17B8 error_code, 0x4A28F0): the host answers someone else, the duel is gone, the password,
/// and "Duel Request was refused." (the host's Opponent's Limits).
const BUSY: u32 = 3000;
const NO_DUEL: u32 = 3001;
const WRONG_PASSWORD: u32 = 4006;
const REFUSED: u32 = 201;
/// Create Duel's Opponent's Limits (the host's party): friends only, team only (PlayerInfoWindow 0x4B6510 offers Send
/// Duel Request only to a player with the host in their friend list, or on its team; 1 is off).
const FRIENDS_ONLY: u32 = 2;
const TEAM_ONLY: u32 = 3;
/// The host's answer (0x17CA).
const ACCEPT: u32 = 2;

/// A player waiting for an automatic match (0x1798): the kind of duel and the record the opponent will see.
struct Waiting {
    player_id: u32,
    match_type: u32,
    /// The banlist the player logged in with, which the client checks the Auto Duel deck against: only the same
    /// list pairs (#63).
    regulation: u32,
    record: Message,
    /// The official event they entered (`0x1798`'s event_id): only entrants of the same one are matched (#18).
    event: Option<u32>,
    /// When they began to wait (an Ultimate Match entrant's computer comes after a wait).
    since: std::time::Instant,
}

impl Waiting {
    /// Whether two waiting players may duel: the same official event (or none), the same Rule Format (Both fits either)
    /// and the same banlist.
    fn fits(&self, other: &Waiting) -> bool {
        let (a, b) = (self.match_type, other.match_type);
        self.event == other.event && self.regulation == other.regulation && (a == b || a == EITHER_MODE || b == EITHER_MODE)
    }
}

/// Two matched players (0x1978) and their duel's rule, by duel_id.
struct Match {
    /// The two players, or a tag duel's people (up to four).
    players: Vec<u32>,
    /// A tag duel's four seats (#97).
    tag: Option<crate::table::TagPlan>,
    rule: Vec<(String, Value)>,
    /// A hosted duel's time_turn and time_total.
    times: Option<(u32, u32)>,
    /// Whether others may watch it (a hosted duel's Allow Watch Duel, watch 1).
    watchable: bool,
    /// When it was made, for [`NO_JOIN`].
    made: std::time::Instant,
    /// The official event it counts for (#18).
    event: Option<u32>,
    /// An Ultimate Match against the computer (#18): the second "player" is an NPC id, there is no table, and no engine is
    /// reserved and no "nobody came" timeout applies before the duel connection begins.
    cpu: bool,
}

/// How long a match may go without either player's duel connection before it ends with neither (both match pushes
/// lost, or both clients gone). One player who came is handled at the table (`table::NO_SHOW`).
pub const NO_JOIN: std::time::Duration = std::time::Duration::from_secs(180);

/// How long both match pushes of a hosted duel wait after the host's Yes, so the challenger's agent has read that first
/// (**guess**: it takes one message per step). An automatic match has [`tag_rooms::SETTLE`].
const MATCH_PUSH_DELAY: std::time::Duration = std::time::Duration::from_millis(1000);

/// The end of a duel (`result` 1 won, 2 lost, 3 draw), pushed on the player's front connection: duel data (tag 7)
/// "duelData" with children "result" {duel_result, duel_end} and "players" (the player's record {player_id} and its
/// "resultData"). The dispatcher (0x4F4C9E) keeps it in slot 0x15 and sets flag 0x20000, which DuelResult's first
/// step (0x512070) waits for. duel_end 1 = a normal end (**guess**: 2 and 3 show an abnormal-end dialog).
/// resultData is what the result screen shows (getResult 0x511200): `record` = the player's wins, losses and draws
/// against this opponent including this duel, and each `*_add` = this duel's change.
pub fn duel_over(player_id: u32, result: u32, record: [u32; 3]) -> Message {
    duel_over_with_log(player_id, result, record, None)
}

/// The same for a duel that changes no record (a tag duel's, #97): no `*_add`.
pub fn duel_over_uncounted(player_id: u32, result: u32, record: [u32; 3], dlog_url: Option<&str>) -> Message {
    duel_over_with(player_id, result, record, dlog_url, false)
}

/// The same with the duel's log: its `dlogURL` in the result item, which DuelResult (`0x512070`, once the `0x2009` is in
/// slot 21) reads with `duel_result` and, when the text isn't empty, hands to the client's duel log downloader
/// (`0x498700`) to keep under Duel Log > Latest Duel Logs.
pub fn duel_over_with_log(player_id: u32, result: u32, record: [u32; 3], dlog_url: Option<&str>) -> Message {
    duel_over_with(player_id, result, record, dlog_url, true)
}

fn duel_over_with(player_id: u32, result: u32, record: [u32; 3], dlog_url: Option<&str>, counted: bool) -> Message {
    let name = |n: &str| Message::record().with("name", Value::text(n));
    let counts = ["win", "lose", "draw"].iter().zip(record).enumerate().fold(name("resultData"), |m, (i, (k, n))| {
        m.with(k, Value::U32(n)).with(&format!("{k}_add"), Value::U32((counted && i as u32 + 1 == result) as u32))
    });
    let me = Message::record().with("player_id", Value::U32(player_id)).item(counts);
    let data = Message::duel_data()
        .with("name", Value::text("duelData"))
        .item(match dlog_url {
            Some(url) => name("result").with("duel_result", Value::U32(result)).with("duel_end", Value::U32(1)).with("dlogURL", Value::text(url)),
            None => name("result").with("duel_result", Value::U32(result)).with("duel_end", Value::U32(1)),
        })
        .item(name("players").item(me));
    Message::reply(0x2009).item(data)
}

/// The `0x2009` of a match its opponent left before the duel began, for the player still on the janken or turn order
/// screen: a win with `duel_end` 4, which JankenScene (`0x518631`) answers with text `0x291B` "%s has disconnected."
/// (the opponent's name from its own data) and leaves (it does nothing on 1), and the records as they were.
pub fn duel_left(player_id: u32, record: [u32; 3]) -> Message {
    let name = |n: &str| Message::record().with("name", Value::text(n));
    let counts = ["win", "lose", "draw"].iter().zip(record).fold(name("resultData"), |m, (k, n)| {
        m.with(k, Value::U32(n)).with(&format!("{k}_add"), Value::U32(0))
    });
    let me = Message::record().with("player_id", Value::U32(player_id)).item(counts);
    let result = name("result").with("duel_result", Value::U32(1)).with("duel_end", Value::U32(4));
    Message::reply(0x2009).item(Message::duel_data().with("name", Value::text("duelData")).item(result).item(name("players").item(me)))
}

/// The `0x2009` of a duel that was cancelled before it began (the other player's deck was refused): `duel_end` 3, which
/// DuelScene (`0x515BD3`) answers with text `0x2918` ("Time is up! This Duel will be deemed a non-Result.") and leaves,
/// with a draw's empty counts.
pub fn duel_cancelled(player_id: u32) -> Message {
    let name = |n: &str| Message::record().with("name", Value::text(n));
    let counts = ["win", "lose", "draw"].iter().fold(name("resultData"), |m, k| m.with(k, Value::U32(0)).with(&format!("{k}_add"), Value::U32(0)));
    let me = Message::record().with("player_id", Value::U32(player_id)).item(counts);
    let result = name("result").with("duel_result", Value::U32(3)).with("duel_end", Value::U32(3));
    Message::reply(0x2009).item(Message::duel_data().with("name", Value::text("duelData")).item(result).item(name("players").item(me)))
}

/// A duel that ended for one player (`Hub::finish_duel`). `opponent` is the player's id, or the NPC's id for the duel records.
pub struct Ended {
    pub player_id: u32,
    pub opponent: u32,
    /// Whether the opponent is an NPC (its id is not a player's).
    pub npc: bool,
    pub duel_id: u32,
    pub match_type: u32,
    pub result: u32,
    /// The duel to replay, when the duel server kept it (a duel between players).
    pub replay: Option<crate::duellog::Replay>,
    /// What the player did in the duel (their side's translator), and the LP it started with: for titles.
    pub stats: Option<crate::titles::DuelStats>,
    pub start_lp: u32,
}

/// A chat room, as listed in 0x2458 (fields read by 0x434D20).
#[derive(Clone, Debug)]
pub struct Room {
    /// Must be at least 1: the 0x245A handler ignores lower ids.
    pub id: u32,
    pub name: String,
    pub capacity: u32,
    /// Meaning of region/status/type not mapped yet; 0 works.
    pub region: u32,
    pub status: u32,
    pub kind: u32,
}

impl Room {
    fn new(id: u32, name: &str) -> Room {
        Room { id, name: name.into(), capacity: 50, region: 0, status: 0, kind: 0 }
    }
}

/// The refused BOOSTERPASS codes an account and a network may still try (#112: codes could be guessed as fast as the
/// connection asks). Generous for mistyping: [`CodeGuesses::ACCOUNT`] at once, then one a minute. A network's is
/// deeper, for several players behind one address; this PC's own address has none (a tunnel in front of the server).
#[derive(Default)]
pub struct CodeGuesses { accounts: crate::logins::Buckets<u32>, networks: crate::logins::Buckets }

impl CodeGuesses {
    /// How many at once, and how many come back each second.
    const ACCOUNT: (f64, f64) = (10.0, 1.0 / 60.0);
    const NETWORK: (f64, f64) = (40.0, 1.0 / 15.0);

    fn network(peer: Option<std::net::IpAddr>) -> Option<std::net::IpAddr> { peer.map(crate::logins::network).filter(|p| !p.is_loopback()) }

    /// How long `user` at `peer` must wait before the next code is looked at.
    fn wait(&self, user: u32, peer: Option<std::net::IpAddr>, now: std::time::Instant) -> Option<std::time::Duration> {
        let network = Self::network(peer).and_then(|p| self.networks.wait(&p, now, Self::NETWORK.0, Self::NETWORK.1));
        self.accounts.wait(&user, now, Self::ACCOUNT.0, Self::ACCOUNT.1).max(network)
    }

    fn refused(&mut self, user: u32, peer: Option<std::net::IpAddr>, now: std::time::Instant) {
        let _ = self.accounts.take_one(user, now, Self::ACCOUNT.0, Self::ACCOUNT.1);
        if let Some(p) = Self::network(peer) { let _ = self.networks.take(p, now, Self::NETWORK.0, Self::NETWORK.1); }
    }
}

/// Server-wide state shared by all sessions.
pub struct World {
    pub regulation_ids: Vec<u16>,
    /// The client's banlists by id (`regulation_ids` with their cards), which a duel's deck is checked against. Empty
    /// without the game's data: then no deck is checked.
    pub regulations: HashMap<u32, yo3_data::Regulation>,
    /// The host's banlists that differ while More Cards are off (#146: Revival Season's rows for the More cards).
    pub regulations_without_more: HashMap<u32, yo3_data::Regulation>,
    /// The live settings (#24): the login banlist, a duel's LP and clocks, the news, the account rules.
    pub settings: Arc<crate::settings::Live>,
    /// Desktop's own server (`--owned`): its key accounts are the owner's (Play as…; friends join with password
    /// accounts), so they count as admins for the owner's own tools (`!dev`).
    pub owned: bool,
    /// The client's banlists, id and name (from its text table), to read a banlist setting by name.
    pub banlists: Vec<(u32, String)>,
    /// The client's country codes (`countrytbl.bin`): the flags a player may choose with `flag` (#81). Empty without the
    /// game's data: then any two-letter code is taken (the client shows Germany for one it doesn't have).
    pub countries: Vec<String>,
    /// The highest CARD_Prop row: the client's per-card arrays have one byte per row (row 0 is a dummy).
    pub card_rows: usize,
    /// Every player's deck until decks are stored per player (from the client's preset decks).
    pub starter_deck: Option<Deck>,
    /// The main characters' decks (the client's own NPC decks), whose cards every player owns.
    pub official_decks: Vec<Deck>,
    /// The items (pbin ids) of the recipes on every player's Official tab in Load Deck (0x43D8D0): the starter deck's
    /// and the official decks'.
    pub official_items: Vec<u16>,
    /// The avatar parts and the title every player owns from the start (pbin ids, `GameData::free_items`): Avatar
    /// Settings lists only owned ones (0x433AC0 checks the worn ones), so without them its part lists are empty.
    pub free_items: Vec<u16>,
    /// NPC opponents, every level of each (three consecutive ids per NPC, from 120).
    pub npcs: Vec<u32>,
    /// Each NPC's deck (from its preset, or ours), by npc_id. An NPC deck's `name` is its title, here and in the three below.
    pub npc_decks: HashMap<u32, Deck>,
    /// An NPC's anime deck (`engine/added/npcs/`), played instead while NPCs play their anime decks
    /// (`Switches::anime_decks`) and it can.
    pub npc_anime_decks: HashMap<u32, Deck>,
    /// An NPC level's deck in the 2011 game, of the game's own cards only (`classic_deck`, `engine/added/npcs/`): what it
    /// plays while both Boosters groups are off, and when its deck retires (`World::npc_deck`).
    pub npc_classic_decks: HashMap<u32, Deck>,
    /// The client's preset of a game NPC's level that plays a deck of ours (a Boss deck): what it plays when that deck
    /// retires (`World::npc_deck`).
    pub npc_presets: HashMap<u32, Deck>,
    /// The Kaiba Corporation tab of a custom NPC (0 Yu-Gi-Oh!, 1 GX, 2 5D's); the game's own follow their slot.
    pub npc_series: HashMap<u32, u32>,
    /// The Field Spells the client has a field picture for (`GameData::field_pictures` and the added Field Spells').
    pub field_pictures: Arc<std::collections::HashSet<u16>>,
    /// Each NPC's duel bot style (npc.rs), by npc_id.
    pub npc_styles: HashMap<u32, serde_json::Value>,
    /// Each NPC's name (the same for its three levels), by npc_id.
    pub npc_names: HashMap<u32, String>,
    /// The client's own title for each game NPC level's preset: a level whose deck has it is not renamed
    /// ([`added_render`](World::added_render)). What a level's deck is called now: [`npc_title`](World::npc_title).
    pub npc_preset_titles: HashMap<u32, String>,
    /// The title of an NPC level's own deck while the Legacy Boosters are off and it plays with stand-ins, where the
    /// title names cards that are out then (`classic_title` without a `classic_deck`).
    pub npc_stand_in_titles: HashMap<u32, String>,
    /// Refused BOOSTERPASS codes, per account and per network.
    pub code_guesses: std::sync::Mutex<CodeGuesses>,
    /// Each account's Tag Duel Hall choice (`tag.rs`, #97).
    pub tag_choices: std::sync::Mutex<crate::tag::Choices>,
    /// Each NPC's ace monster and trump card (card rows, the first of the card's id; 0 none; `engine/added/npcs/` `ace`, `trump`), by npc_id: the
    /// roster's `ace_monster` and `trump_card`, which the client reads for the ace's and the trump card's own cut-ins.
    pub npc_signatures: HashMap<u32, (u32, u32)>,
    /// Each CARD_Prop row's Konami id and stats, for the rules engine and the duel's card info.
    pub cards: HashMap<u16, crate::translate::CardStats>,
    /// The client's token cards (CARD_Prop rows with ids 3900-3999) by name, for the rules engine's tokens.
    pub token_rows: HashMap<String, Vec<u16>>,
    /// The Tuners' Konami ids (a Synchro Summon's tuning, `Translator::tuners`).
    pub tuners: std::collections::HashSet<u16>,
    /// Each Konami id's card kind (CARD_Prop, `yo3_data::Card::kind`: 13 a Spell, 14 a Trap), for a duel's stats.
    pub card_kinds: HashMap<u16, u32>,
    /// Each CARD_Prop row's artwork (`yo3_data::Card::art`: its thumbnail is `data/mini/<cid>_<art>.png`).
    pub card_arts: HashMap<u16, u32>,
    /// The client's titles (`crate::titles`).
    pub titles: Arc<crate::titles::TitleData>,
    /// Each Konami id's English name, for the rules engine to find another print of a card (`Engine::new_duel`).
    pub card_names: HashMap<u16, String>,
    /// The game's own cards' names in its seven languages, by Konami id (`yo3_data::GameData::card_names`).
    pub card_names_in: HashMap<u16, Arc<[String; yo3_proto::words::LANGUAGES]>>,
    /// Each card's text by its English name, as the client shows it (2010–2012 wording; added cards their own): what an NPC
    /// playing on its own judgement reads (#129, `llm_brain::Know`).
    pub card_texts: Arc<HashMap<String, String>>,
    /// The CARD_Prop rows of Fusion and Synchro Monsters, which belong in the Extra Deck (the deck check).
    pub extra_deck_rows: std::collections::HashSet<u16>,
    /// The card profiles the server can pin (`profile.rs`, issue #60): `card_view` is what duels and decks read.
    pub profiles: crate::profile::Profiles,
    /// Testing aid: each player's LP at the start of every duel, over the `start-lp` setting and a hosted duel's own.
    pub test_lp: Option<u32>,
    /// Testing aid: the regulation every duel's deck is checked against, over the duel's own.
    pub test_regulation: Option<u32>,
    /// Testing aid: every player's main deck in a duel, as CARD_Prop rows repeated to 40 cards.
    pub test_deck: Option<Vec<u16>>,
    /// Testing aid: every player's extra deck in a duel, as CARD_Prop rows.
    pub test_extra: Option<Vec<u16>>,
    /// Testing aid (#97 spike): NPC duels are tag duels, the player's partner (the bot) with this deck (CARD_Prop rows).
    pub test_tag: Option<Vec<u16>>,
    /// Testing aid: every duel between players' turn and total clocks in seconds (0: off), over a hosted duel's.
    pub test_times: Option<(u32, u32)>,
    /// Testing aid: cards every duel between players starts with in the hand or on the field (`--duel-field`).
    pub test_field: Option<Vec<crate::engine::Spawn>>,
    /// A testing aid (`--duel-replay FILE`): duels against the computer replay this recording (`crate::recordings::Recorded`):
    /// its start, its turn order and the computer's answers, while the player answers again on the client.
    pub test_replay: Option<std::sync::Arc<crate::recordings::Recorded>>,
    /// Testing aid: check every duel's client view against the rules engine after each step (`duelcheck.rs`).
    pub duel_check: bool,
    /// The rules engine's directory (engine/, once fetched); without it the server deals the opening itself.
    pub engine_dir: Option<std::path::PathBuf>,
    /// Why the rules engine can't run (its program missing or not running, files not fetched), checked at start:
    /// players are told in the news, since every duel would end as a draw. None: it can run.
    pub engine_problem: Option<String>,
    /// Where clients connect for their duels (0x22C4 duelData host and port).
    pub duel_server: (String, u16),
    /// The patch server's port, which also serves the duel logs.
    pub http_port: u16,
    pub rooms: Vec<Room>,
    /// The booster packs and structure decks on the shop's shelves (from the client's pack and recipe files).
    pub packs: Vec<crate::shop::ShopPack>,
    /// Blister's Special Packs (#137), whether on sale or not (`shop::special_packs`).
    pub special_packs: Vec<crate::shop::SpecialPack>,
    /// The same packs' cards by name, for players (`web.rs`'s pack pages and the `pack` chat command, #73).
    pub pack_lists: Vec<crate::shop::PackList>,
    pub structure_decks: Vec<crate::shop::ShopDeck>,
    /// The theme decks and the other starters, sold by the `recipes` chat command (#19): the shelf can't show a deck without art.
    pub recipe_decks: Vec<crate::shop::ShopDeck>,
    /// The card protectors and avatar items (with their name text) on sale, by pbin id.
    pub protectors: Vec<u16>,
    pub avatar_items: Vec<(u16, u16)>,
    /// Blister's exchange pools, and the cards the shop rents out (both from the client's pack files).
    pub exchange_pools: Vec<crate::shop::ExchangePool>,
    pub rental_pool: std::collections::HashSet<u16>,
    /// Where each card comes from, for `/where` (#55).
    pub card_sources: Vec<crate::sources::CardSource>,
    /// The Special Pack, the alternate artworks and the NPCs' recipes (`crate::prizes`).
    pub prizes: Arc<crate::prizes::Prizes>,
    /// Every duel's engine traffic, in the data folder (`crate::recordings`); None without one (tests).
    pub recordings: Option<Arc<crate::recordings::Recordings>>,
    /// The saved language-model provider, read at each NPC duel's start (`crate::llm_voice`); None without a data folder.
    pub llm_provider: Option<crate::llm_voice::Provider>,
    /// The cards the game never had (#75, `engine/added-cards.json`): already in `cards` and the other tables; served to
    /// the launcher at `/web/added-cards`, which extends the game's card files with them before the game loads them.
    pub added: Arc<yo3_data::added::Added>,
    /// The banlists players keep on the server (#77, `crate::player_banlists`), changed while it runs: read with
    /// `regulation`, `banlist_names` and `regulation_list`, which add them to the game's and the host's.
    pub player_banlists: crate::player_banlists::Shared,
}

/// The Information list (0x21FC, read by the global dispatcher `0x4F4700` whenever it arrives, so the server may push
/// it): the news, a notice while the rules engine can't run, and before a planned maintenance the game's countdown. The
/// countdown is an entry of its own with `lefttime` (seconds) and `maintenance` (a text, not "-1"): InfoIcon `0x44E130`
/// walks the `{lang}` item's entries and keeps the soonest such one, its title and body as the notice and its time for
/// the maintenance icon, whose help (`menteHelp`, `0x451700`) writes text 11311 "Maintenance will be performed
/// shortly." with the hours and minutes left into the chat window. R3, #26.
pub fn information(settings: &crate::settings::Settings, engine_problem: bool, now: i64) -> Message {
    let shown = jst_now().format("%Y-%m-%d %H:%M:%S").to_string();
    let unavailable = engine_problem.then(|| (DUELS_UNAVAILABLE.0.to_string(), DUELS_UNAVAILABLE.1.to_string()));
    // The news is Markdown for the launcher's panel; the game's list shows its words (yo3_tunnel::news::plain). It draws
    // the last entry it is given at the top (live), so they go in reverse: maintenance on top, then as the launcher has them.
    let entries = settings.news.clone().into_iter().rev().chain(unavailable).map(|(title, body)| {
        let (title, body) = (yo3_tunnel::news::plain(&title), yo3_tunnel::news::plain(&body));
        Message::record().with("starttime", Value::text(&shown)).with("title", Value::text(&title)).with("body", Value::text(&body))
    });
    let mut lang = entries.fold(Message::record().with("lang", Value::text("1")), Message::item);
    if let Some(left) = settings.maintenance_in(now) {
        let message = if settings.maintenance_message.trim().is_empty() { "Maintenance" } else { settings.maintenance_message.as_str() };
        lang = lang.item(Message::record().with("starttime", Value::text(&shown)).with("title", Value::text("Maintenance"))
            .with("body", Value::text(message)).with("lefttime", Value::U32(left.min(i64::from(u32::MAX)) as u32))
            .with("maintenance", Value::text(message)));
    }
    Message::reply(0x21FC).item(lang)
}

/// A line from the server in one player's chat window (a 0x2455 push from no one, as title awards are announced).
/// Said to everyone online when a planned maintenance is called off: the game has no way to take its wrench down
/// (InfoIcon 0x44E130 shows it with enableIcon(1); nothing calls disableIcon(1)), so it stays until the next login.
pub const MAINTENANCE_CANCELLED: &str = "Maintenance is cancelled: the wrench clears when you next log in.";

/// What a linked pair is told after a duel (#64).
/// What a debug duel's player is told after it, when the host's `debug-duels-count` is off (#104).
pub const DEBUG_DUEL: &str = "This duel doesn't count: debug commands were used, so it pays no BP and adds no record or title.";
pub const LINKED_DUEL: &str = "This duel doesn't count: your accounts play from the same PC or network, so it pays no BP and adds no record or title.";
/// What a linked pair is told when one asks the other to trade or rent (#64).
pub const LINKED_TRADE: &str = "You can't trade or rent with an account that plays from the same PC or network.";

/// What a player is told when they pick an NPC level whose deck needs cards the server has off (it retires then), after
/// the NPC's name.
pub const NPC_RETIRED: &str = "plays a deck at this level built on cards this server has off, so pick another level or NPC, or ask the host to turn those cards on.";

pub fn chat_note(from: &str, text: &str) -> Message {
    let line = Message::record().with("from_id", Value::U32(0)).with("pname", Value::text(from))
        .with("chat_type", Value::U32(crate::banter::NOTE_CHAT)).with("chat_str", Value::text(text));
    Message::reply(0x2455).item(line)
}

/// The login news entry (title, body) while the rules engine can't run (`World::engine_problem`).
pub const DUELS_UNAVAILABLE: (&str, &str) = (
    "Duels are unavailable on this server",
    "Duels are unavailable on this server: its rules engine can't run. The host should unpack the release bundle again, \
     whole (an antivirus may have removed its engine).",
);

impl World {
    /// The card of a CARD_Prop row by name, in the reader's language (a card the game never had: in English).
    pub fn card_said(&self, row: u16) -> Said {
        if let Some(card) = self.added.cards.iter().find(|c| c.row == row) { return Said::from(&card.name) }
        let cid = self.cards.get(&row).map(|c| c.cid);
        if let Some(names) = cid.and_then(|c| self.card_names_in.get(&c)) { return Said::Each(names.clone()) }
        cid.and_then(|c| self.card_names.get(&c)).map_or_else(|| format!("card {row}").into(), Said::from)
    }

    /// A banlist by id: the game's, the host's or a player's (#77).
    pub fn regulation(&self, id: u32) -> Option<yo3_data::Regulation> {
        let more_off = self.settings.now().cards.no_boosters().then(|| self.regulations_without_more.get(&id)).flatten();
        more_off.or_else(|| self.regulations.get(&id)).cloned().or_else(|| crate::player_banlists::locked(&self.player_banlists).regulation(id))
    }

    /// Every banlist's id and name: the game's, the host's, then the players'.
    pub fn banlist_names(&self) -> Vec<(u32, String)> {
        let mut names = self.banlists.clone();
        names.extend(crate::player_banlists::locked(&self.player_banlists).all().iter().map(|l| (l.id, l.name.clone())));
        names
    }

    /// Every banlist's id, as Create Duel lists them (0x2398).
    pub fn regulation_list(&self) -> Vec<u16> {
        let mut ids = self.regulation_ids.clone();
        ids.extend(crate::player_banlists::locked(&self.player_banlists).all().iter().map(|l| l.id as u16));
        ids
    }

    /// The added-cards file the launcher reads (with the card switches `switches`), with the players' banlists after the
    /// host's, each with its name's text id, and each NPC level's title that of the deck it plays then.
    pub fn added_render(&self, switches: &yo3_data::added::Switches) -> String {
        let store = crate::player_banlists::locked(&self.player_banlists);
        let mut added = (*self.added).clone();
        for (id, level) in added.npcs.iter_mut().flat_map(|n| n.ids().into_iter().zip(&mut n.levels)) {
            if let Some(title) = self.npc_title_for(id, switches) { level.title = title }
            (level.anime_title, level.classic_title) = (None, None);
        }
        for (id, level) in added.game_npcs.iter_mut().flat_map(|n| n.ids().into_iter().zip(&mut n.levels)) {
            level.title = self.npc_title_for(id, switches).filter(|t| self.npc_preset_titles.get(&id) != Some(t));
            (level.anime_title, level.classic_title) = (None, None);
        }
        let first = yo3_data::added::BANLIST_NAME_TEXT + added.banlists.len() as u32;
        let room = yo3_data::added::MAX_BANLISTS.saturating_sub(added.banlists.len());
        added.banlists.extend(store.all().iter().take(room).enumerate().map(|(i, l)| l.added(first + i as u32)));
        added.render_for(switches)
    }

    /// The deck NPC level `id` plays now: its anime deck while NPCs play theirs (some anime card or effect on) and it can,
    /// else its deck; the cards out of play, and the copies past Revival Season's limits (stricter with both Boosters
    /// groups off), replaced by their stand-ins (`Added::resolve`). A deck too far out of play
    /// retires: the level plays its 2011 deck (`npc_classic_decks`, which also comes first while both Boosters groups are
    /// off), else a game NPC's plays the client's preset and a custom NPC's none (not offered then). Its `name` is the
    /// title of the deck it is.
    pub fn npc_deck(&self, id: u32) -> Option<Deck> {
        self.npc_deck_for(id, &self.settings.now().cards)
    }

    /// [`npc_deck`](Self::npc_deck) with the card switches `switches`.
    pub fn npc_deck_for(&self, id: u32, switches: &yo3_data::added::Switches) -> Option<Deck> {
        use yo3_data::added::Resolved;
        let now = |d: &Deck| match self.added.resolve(&d.main, &d.extra, switches) {
            Resolved::AsIs => Some(d.clone()),
            Resolved::Retired => None,
            Resolved::Deck(main, extra) => Some(Deck { main, extra, ..d.clone() }),
        };
        let anime = switches.anime_decks().then(|| self.npc_anime_decks.get(&id).and_then(now)).flatten();
        let classic = || self.npc_classic_decks.get(&id).and_then(now);
        let own = || self.npc_decks.get(&id).and_then(now).map(|d| match self.npc_stand_in_titles.get(&id) {
            Some(title) if !switches.legacy_boosters => Deck { name: title.clone(), ..d },
            _ => d,
        });
        let printed = if switches.no_boosters() { classic().or_else(own) } else { own().or_else(classic) };
        anime.or(printed).or_else(|| self.npc_presets.get(&id).map(|d| now(d).unwrap_or_else(|| d.clone())))
    }

    /// What NPC level `id`'s deck is called now: the title of the deck [`npc_deck`](Self::npc_deck) deals (a retired
    /// level's own). Every screen, list and text that names the deck asks this.
    pub fn npc_title(&self, id: u32) -> Option<String> {
        self.npc_title_for(id, &self.settings.now().cards)
    }

    /// [`npc_title`](Self::npc_title) with the card switches `switches`.
    pub fn npc_title_for(&self, id: u32, switches: &yo3_data::added::Switches) -> Option<String> {
        let title = self.npc_deck_for(id, switches).or_else(|| self.npc_decks.get(&id).cloned())?.name;
        (!title.is_empty()).then_some(title)
    }

    /// Whether NPC level `id` retires now: it has a deck, but none plays with the cards in play.
    pub fn npc_retired(&self, id: u32) -> bool {
        self.npc_decks.contains_key(&id) && self.npc_deck(id).is_none()
    }

    /// Whether NPC level `id` can be dueled now: it has a deck (a server without the client's NPC data knows none, and
    /// offers every NPC it knows).
    pub fn npc_offered(&self, id: u32) -> bool {
        self.npc_decks.is_empty() || self.npc_deck(id).is_some()
    }

    /// A Konami id's first CARD_Prop row (its lowest artwork's), for a testing aid that names cards by id.
    pub fn row_of(&self, cid: u16) -> Option<u16> {
        self.cards.iter().filter(|(_, c)| c.cid == cid).map(|(row, _)| *row).min()
    }

    /// Records the duel `engine` plays between `seats` (`kind`: "npc" or "pvp") in the data folder's recordings, unless
    /// there is none or `recording-days` is 0. A recording that can't start is logged; the duel goes on.
    /// `teams`: each seat's engine team.
    pub fn record_duel(&self, engine: &mut crate::engine::Engine, kind: &str, seats: &[crate::recordings::Seat], teams: [u32; 2]) {
        let Some(recordings) = &self.recordings else { return };
        if self.settings.now().recording_days == 0 { return }
        let identity = engine.shared_identity();
        match recordings.start_with(kind, seats, Some(teams), crate::recordings::Pools::of(engine.plays_anime(), self.settings.now().cards), identity) {
            Ok(recorder) => engine.record_to(recorder),
            Err(e) => tracing::warn!("duel not recorded: {e}"),
        }
    }

    /// Whether the game of `who` loaded other card versions than the server plays now (`Profiles::current_for`). It is the
    /// Anime Effects switch alone that changes them: an Episodes group needs the anime data in the engine and nothing else.
    pub fn game_is_stale(&self, who: crate::auth::Identity) -> bool {
        !self.profiles.current_for(who, self.settings.now().cards.anime_effects)
    }

    /// The card data duels, deck checks and deck placement use now: the game's own, or the selected profile's.
    pub fn card_view(&self) -> crate::profile::CardView {
        match self.profiles.selected(self.settings.now().cards.anime_effects) {
            Some(view) => (**view).clone(),
            None => crate::profile::CardView {
                profile: Default::default(), cards: self.cards.clone(), card_kinds: self.card_kinds.clone(),
                extra_deck_rows: self.extra_deck_rows.clone(), tuners: self.tuners.clone(),
            },
        }
    }

    /// The Konami ids of cards given by their CARD_Prop rows, as the rules engine takes a deck.
    pub fn cids(&self, rows: &[u16]) -> Vec<u16> {
        rows.iter().filter_map(|row| self.cards.get(row).map(|c| c.cid)).collect()
    }

    /// `deck` with its cards in the lists the selected card profile puts them in (issue #60): a card the profile makes a
    /// Main Deck card (Flame Swordsman as the anime's Normal Monster) moves from the Extra Deck to the main, and the other
    /// way round when the game's own cards are selected again. Cards and quantities stay, in their order; only the cards the
    /// anime profile covers move, so a deck the client's own rules already refuse stays as it is.
    pub fn place_deck(&self, deck: &Deck) -> Deck {
        let Some(anime) = &self.profiles.anime else { return deck.clone() };
        let live = self.profiles.selected(self.settings.now().cards.anime_effects);
        let want_extra = |row: &u16| live.map_or_else(|| self.extra_deck_rows.contains(row), |v| v.extra_deck_rows.contains(row));
        let mut placed = deck.clone();
        let want = |row: u16| anime.profile.targets.contains_key(&row).then(|| want_extra(&row));
        (placed.main, placed.extra) = yo3_proto::placement::place(&deck.main, &deck.extra, want);
        placed
    }

    pub fn new(regulation_ids: Vec<u16>) -> World {
        World {
            regulation_ids,
            player_banlists: Default::default(),
            regulations: HashMap::new(),
            regulations_without_more: HashMap::new(),
            settings: Arc::new(crate::settings::Live::open(None, vec![]).expect("the default settings are valid")),
            owned: false,
            banlists: vec![],
            countries: vec![],
            card_rows: 0,
            starter_deck: None,
            official_decks: vec![],
            official_items: vec![],
            free_items: vec![],
            npcs: vec![],
            npc_decks: HashMap::new(),
            npc_anime_decks: HashMap::new(),
            npc_classic_decks: HashMap::new(),
            npc_presets: HashMap::new(),
            npc_series: HashMap::new(),
            field_pictures: Default::default(),
            npc_styles: HashMap::new(),
            npc_names: HashMap::new(),
            npc_preset_titles: HashMap::new(),
            npc_stand_in_titles: HashMap::new(),
            code_guesses: Default::default(),
            tag_choices: Default::default(),
            npc_signatures: HashMap::new(),
            cards: HashMap::new(),
            token_rows: HashMap::new(),
            tuners: Default::default(),
            card_kinds: HashMap::new(),
            card_arts: HashMap::new(),
            titles: Default::default(),
            card_names: HashMap::new(),
            card_names_in: HashMap::new(),
            card_texts: Default::default(),
            extra_deck_rows: Default::default(),
            profiles: Default::default(),
            engine_dir: None,
            engine_problem: None,
            test_lp: None,
            test_regulation: None,
            test_deck: None,
            test_extra: None,
            test_tag: None,
            test_field: None,
            test_replay: None,
            test_times: None,
            duel_check: false,
            duel_server: ("127.0.0.1".into(), 0),
            http_port: 0,
            rooms: vec![
                Room::new(1, "Lobby"),
                Room::new(2, "Free Talk"),
                Room::new(3, "Trading"),
                Room::new(4, "Duel Recruiting"),
            ],
            packs: vec![],
            special_packs: vec![],
            pack_lists: vec![],
            structure_decks: vec![],
            recipe_decks: vec![],
            protectors: vec![],
            avatar_items: vec![],
            exchange_pools: vec![],
            rental_pool: Default::default(),
            card_sources: vec![],
            prizes: Default::default(),
            recordings: None,
            llm_provider: None,
            added: Default::default(),
        }
    }

    /// The items (pbin ids) a player owns besides what they bought one by one: the free avatar parts and title
    /// (`free_items`), and the deck recipes on their Official tab in Load Deck (0x43D8D0), every player's
    /// (`official_items`) and the structure decks they bought.
    pub fn granted_items(&self, player: &Player) -> Vec<u16> {
        let bought = player.decks.iter().filter_map(|&id| self.structure_decks.iter().chain(&self.recipe_decks).find(|s| s.deck.id == id)?.item);
        // Our official decks (`engine/added/decks/`): every player holds them, on the Official tab of a launcher that wrote
        // their recipes (an older launcher's catalogue has no row there, which the tab skips).
        // With anime cards on, a deck with an anime list shows that list instead (the choice is made at sign-in).
        let ours = self.added.official_decks_for(&self.settings.now().cards).iter().map(yo3_data::added::OfficialDeck::item).collect::<Vec<_>>();
        self.free_items.iter().chain(&self.official_items).copied().chain(bought).chain(ours).collect()
    }
}

/// Who is online, in which chat room, and how to reach them.
/// The NPC ids' base: `cpu_id` = 120 + slot * 3 + level.
const NPC_ID_BASE: u32 = 120;

/// The next duel id after `last`: any, or the first whose `% 8` is `track` (the client's music, BGM 0x14 + duel_id % 8).
fn next_duel_id(last: u32, track: Option<u32>) -> u32 {
    let next = last.wrapping_add(1).max(1);
    match track {
        Some(t) => next + (t + 8 - next % 8) % 8,
        None => next,
    }
}

#[derive(Default)]
pub struct Hub {
    next_id: u64,
    /// The present screen's answered sends (#136).
    present_receipts: presents::Receipts,
    online: HashMap<u64, Online>,
    /// The last join_id (0x1785) and duel_id (0x17AD) handed out.
    last_join: u32,
    last_duel: u32,
    /// Duel entries by player_id.
    duel_entries: HashMap<u32, DuelEntry>,
    /// Each player's card protector in their latest duel (`DuelEntry::protector`), kept after the entry is used.
    sleeves: HashMap<u32, u32>,
    /// Wins, losses and draws by (player_id, opponent id), and the file they are kept in (none: since the start).
    records: HashMap<(u32, u32), [u32; 3]>,
    records_file: Option<std::path::PathBuf>,
    /// The accounts, which each counted duel pays BP into (none: no pay).
    directory: Option<Arc<Mutex<crate::accounts::Directory>>>,
    /// The client's titles, for those players earn (`crate::titles`).
    titles: Option<Arc<crate::titles::TitleData>>,
    /// What duels and Official Events hand out (`crate::prizes`), the random state its packs are pulled with, and the
    /// finished events whose champions were crowned this run.
    prizes: Option<Arc<crate::prizes::Prizes>>,
    prize_rng: u64,
    crowned: std::collections::HashSet<u32>,
    /// The live settings, for the duel cap (#27); none in tests that don't set them (no cap).
    settings: Option<Arc<crate::settings::Live>>,
    /// The flags a tag duel's lobby tells its games (#97).
    flags: crate::tag::Flags,
    /// Players waiting for an automatic match, in order, and the matched duels.
    waiting: Vec<Waiting>,
    matches: HashMap<u32, Match>,
    /// The latest duel ids whose match is over, so a duel connection arriving late finds out instead of making a table.
    ended: std::collections::VecDeque<u32>,
    /// Hosted duels by duel_id.
    hosts: HashMap<u32, Host>,
    /// The duel server's tables of the matched duels, by duel_id.
    pub(crate) tables: HashMap<u32, crate::table::Shared>,
    /// The tables of duels against the computer, by player_id: the player's connection keeps each.
    pub(crate) npc_tables: HashMap<u32, crate::table::Lent>,
    /// The rooms where tag duels between players are put together (#97).
    tag_rooms: tag_rooms::Rooms,
    /// Debug duels (#104): the table and seat of each player whose duel takes `!dev` commands, by player_id.
    pub(crate) dev_duels: HashMap<u32, (crate::table::Lent, usize)>,
    /// The chat of each player's NPC duel whose NPC speaks with the language model (#124), by player_id: what the duel's
    /// chat window sends goes to it (`Hub::npc_said`).
    pub(crate) npc_chats: HashMap<u32, Arc<crate::llm_voice::NpcChat>>,
    /// The chat with each player's tag partner (#97), by player_id: what the partners' tab sends (`Hub::partner_said`).
    pub(crate) npc_partner_chats: HashMap<u32, Arc<crate::llm_voice::NpcChat>>,
    /// Friends, ignore lists and friend requests.
    social: Social,
    /// D-Mail waiting for its recipients.
    mail: Mailbox,
    /// Teams and the invitations waiting for an answer.
    teams: Teams,
    /// Card trades under way, and the invitations waiting for an answer (the player invited -> the one inviting).
    trades: Vec<crate::trade::Trade>,
    trade_invites: HashMap<u32, u32>,
    /// Card rentals: the scenes under way, the invitations waiting for an answer (the player invited -> the lender),
    /// and the rentals made.
    rental_sessions: Vec<crate::rental::Session>,
    /// The host's gifts (#19) waiting to be shown in a player's PresentWindow, by player_id (kept until the server stops:
    /// the gift itself is already the player's).
    host_presents: HashMap<u32, VecDeque<crate::shop::Present>>,
    rental_invites: HashMap<u32, u32>,
    rentals: crate::rental::Rentals,
    /// Player reports (`/report`, #44).
    pub reports: crate::reports::Reports,
    /// Each player's card tags (`card_tags.rs`): Edit Deck's Tag A–D, Destiny, Ace and Trump.
    pub card_tags: crate::card_tags::CardTags,
    /// Each online player's Ace and Trump (`card_tags::signature`), added to every record of theirs ([`Hub::signed`]).
    signatures: HashMap<u32, (u32, u32)>,
    /// User events, and the last event id handed out.
    events: Vec<crate::events::Event>,
    last_event: u32,
    /// Where the events are kept (none: they end with the server).
    events_file: Option<std::path::PathBuf>,
    /// The host's official events (the Stadium, #18) with the players' scores.
    pub official: crate::official::Official,
    /// The host's Championships (#17): schedule, entries and results. The bracket under way is one of `events`.
    pub championships: crate::championship::Championships,
    /// Championships whose entry draw was announced (`0x32D0`), by id, and when the draw is made.
    champ_drawing: HashMap<u32, std::time::Instant>,
    /// How long the entry draw's "Selecting players for entry..." shows before the lots are drawn.
    champ_draw_delay: std::time::Duration,
    /// The records (`avatar1`, `country`) of a Championship's players as they were when drawn, for a seat whose player went
    /// offline: the client draws a seat blank without the avatar (0x4CEBE0).
    champ_faces: HashMap<u32, Message>,
    /// How long the lobby waits between an event's rounds (the winners go through the result screens first).
    round_delay: std::time::Duration,
    /// Where the duel logs are kept, and the HTTP port clients download them from (none: no logs).
    duel_logs: Option<std::path::PathBuf>,
    http_port: u16,
    /// Evaluations asked for and not answered yet (0x2CEC eval_id -> the rater, the player rated), and the last id.
    evals: HashMap<u32, (u32, u32)>,
    last_eval: u32,
    /// Each player's manner ratings (count, sum) as far as this run knows; the accounts have the saved ones.
    ratings: HashMap<u32, (u32, i32)>,
}

/// Only the state affected by account deletion, prepared while holding the live Hub lock.
pub(crate) struct AccountCleanup {
    social: Social, mail: Mailbox, teams: Teams, rentals: crate::rental::Rentals,
    records: HashMap<(u32, u32), [u32; 3]>, events: Vec<crate::events::Event>,
    players: Vec<u32>, notices: Vec<(Vec<u32>, Message)>, official: crate::official::Official,
    championships: crate::championship::Championships,
}
impl AccountCleanup {
    /// Everything kept for the players goes, in the hub's domains and in the database at `dir`. Inside `store::together`.
    pub(crate) fn persist(&self, hub: &Hub, dir: &std::path::Path) -> std::io::Result<()> {
        self.social.persist()?; self.mail.persist()?; self.teams.persist()?; self.rentals.persist()?;
        hub.persist_records(&self.records)?; hub.persist_events(&self.events)?;
        crate::store::delete_duel_logs_of(dir, &self.players)?;
        crate::card_tags::forget(dir, &self.players)?;
        crate::official::forget(dir, &self.players)?;
        crate::championship::forget(dir, &self.players)?;
        Ok(())
    }
}

/// A player's new name in everything the hub keeps names in, staged: only what the name changes.
pub(crate) struct Renaming {
    player: u32, name: String, social: Option<Social>, mail: Option<Mailbox>, teams: Option<Teams>, rentals: Option<crate::rental::Rentals>,
    events: Option<Vec<crate::events::Event>>, official: Option<crate::official::Official>, championships: Option<crate::championship::Championships>,
}
impl Renaming {
    pub(crate) fn persist(&self, hub: &Hub) -> std::io::Result<()> {
        if let Some(s) = &self.social { s.persist()? }
        if let Some(m) = &self.mail { m.persist()? }
        if let Some(t) = &self.teams { t.persist()? }
        if let Some(r) = &self.rentals { r.persist()? }
        if let Some(e) = &self.events { hub.persist_events(e)? }
        if let Some(o) = &self.official { o.persist_name(self.player, &self.name)? }
        if let Some(c) = &self.championships { c.persist_name(self.player, &self.name)? }
        Ok(())
    }
}

/// 0x251F's error codes for a friend request (0x4A522E): "This player cannot receive another request.", " The
/// opponent has left the lobby."; 0 is "A transmission error has occurred.".
const REQUEST_WAITING: u32 = 106;
const NOT_ONLINE: u32 = 112;
/// 0x24BB's answer that accepts a friend request (else 1, declined).
const ACCEPTED: u32 = 2;
/// The same answers' no (an invitation's answer 1).
const DECLINED: u32 = 1;

struct Online {
    player_id: u32,
    name: String,
    level: u32,
    room: Option<u32>,
    outbox: Outbox,
    /// The player's record as others get it (an opponent's vsPlayerData).
    record: Message,
    /// The client's language (0x1F48 lang: 0 Japanese, 1 English, then German, French, Italian, Spanish, Korean, Chinese).
    lang: u32,
    /// The server address this client reached: where it downloads its duel logs from.
    host: String,
}

impl Hub {
    /// The cards a player has lent out now, and those they borrowed.
    pub(crate) fn rented(&self, player_id: u32) -> (Vec<u16>, Vec<u16>) { (self.rentals.lent_by(player_id), self.rentals.borrowed_by(player_id)) }

    pub(crate) fn manager_players(&self) -> Vec<serde_json::Value> {
        self.manager_player_states().into_iter().map(|(player_id,name,duelling)|serde_json::json!({"player_id":player_id,"name":name,"duelling":duelling})).collect()
    }

    pub(crate) fn manager_player_states(&self)->Vec<(u32,String,bool)> {
        let mut players:Vec<_>=self.online.values().map(|p|(p.player_id,p.name.clone(),self.in_match(p.player_id).is_some())).collect();
        players.sort_by_key(|p|p.0);players
    }

    /// The name of the first of `players` who is signed in now (an account's player in the game).
    /// The first of `players` online (an account's player in the game).
    pub fn online_player(&self, players: &[u32]) -> Option<u32> {
        players.iter().copied().find(|id| self.online.values().any(|o| o.player_id == *id))
    }

    pub fn online_name(&self, players: &[u32]) -> Option<String> {
        players.iter().find_map(|id| self.online.values().find(|o| o.player_id == *id).map(|o| o.name.clone()))
    }

    pub fn online(&self) -> usize {
        self.online.len()
    }

    /// A player's wins, losses and draws against everyone (the admin panel's account page, #36).
    pub fn record_totals(&self, player_id: u32) -> [u32; 3] {
        self.records.iter().filter(|((me, _), _)| *me == player_id)
            .fold([0; 3], |[w, l, d], (_, [a, b, c])| [w + a, l + b, d + c])
    }

    /// Pushes `msg` to every player online (news and the maintenance countdown, #26).
    pub fn push_everyone(&self, msg: &Message) {
        for o in self.online.values() { let _ = o.outbox.send(msg.clone()); }
    }

    /// A hub whose duel records are kept in `file` (read now if it exists, written after each duel).
    pub fn with_records(file: &std::path::Path) -> Hub {
        let mut hub = Hub { records_file: Some(file.to_path_buf()), ..Hub::default() };
        let saved = crate::store::read_or_keep(file, "records");
        for r in saved["records"].as_array().into_iter().flatten() {
            let n = |k: &str| r[k].as_u64().unwrap_or(0) as u32;
            hub.records.insert((n("player_id"), n("opponent")), [n("win"), n("lose"), n("draw")]);
        }
        hub
    }

    /// The accounts duel results pay BP into.
    pub fn set_directory(&mut self, directory: Arc<Mutex<crate::accounts::Directory>>) {
        self.directory = Some(directory);
    }

    /// The client's titles: players earn them from here on (`award_titles`).
    pub fn set_titles(&mut self, titles: Arc<crate::titles::TitleData>) {
        self.titles = Some(titles);
    }

    /// What duels and Official Events hand out from here on: Special Packs, recipes (`crate::prizes`).
    pub fn set_prizes(&mut self, prizes: Arc<crate::prizes::Prizes>) {
        self.prizes = Some(prizes);
    }

    /// The duels matched now (started or not), by id.
    pub fn match_ids(&self) -> Vec<u32> { self.matches.keys().copied().collect() }

    /// Whether a duel's table is made (a player's duel connection came).
    fn seated(&self, duel_id: &u32) -> bool {
        self.tables.contains_key(duel_id)
    }

    pub fn set_flags(&mut self, flags: crate::tag::Flags) {
        self.flags = flags;
    }

    pub fn set_settings(&mut self, settings: Arc<crate::settings::Live>) {
        self.settings = Some(settings);
    }

    /// Whether the duels running (an engine each) and the ones matched but not started yet reach `max-duels` (#27).
    pub fn duels_busy(&self) -> bool {
        let Some(settings) = &self.settings else { return false };
        let pending = self.matches.iter().filter(|(d, m)| !m.cpu && !self.seated(d)).count();
        crate::engine::running() + pending >= settings.now().max_duels
    }

    /// Pairs the players waiting for an Auto Duel, whoever waited longest first, while the duel cap allows (called every
    /// second): at the cap a new player waits rather than starting a duel the server can't run, and is matched once one
    /// ends. Only players who have waited [`tag_rooms::SETTLE`]: a game takes the match once its waiting window is there,
    /// and one that got it before waited for good (two players who pressed Auto Duel at the same moment).
    pub fn match_waiting(&mut self, now: std::time::Instant) {
        while !self.duels_busy() {
            let ready: Vec<usize> = (0..self.waiting.len()).filter(|&i| now.saturating_duration_since(self.waiting[i].since) >= tag_rooms::SETTLE).collect();
            let fits = |i: usize, j: usize| self.waiting[i].fits(&self.waiting[j]);
            let Some((i, j)) = ready.iter().enumerate().find_map(|(n, &i)| ready[n + 1..].iter().find(|&&j| fits(i, j)).map(|&j| (i, j))) else { return };
            let me = self.waiting.remove(j);
            let other = self.waiting.remove(i);
            for (player, push) in self.pair(other, me) { self.push(player, &push); }
        }
    }

    /// How long an Ultimate Match entrant waits for a player when no setting says (the `ultimate-cpu-wait` default).
    const CPU_WAIT: u64 = 30;

    /// The computer plays the Ultimate Match entrants nobody joined within `ultimate-cpu-wait` seconds (0: never) (#18, called
    /// every second after [`Hub::match_waiting`]). The client calls the event "PvP or PvCPU" (text 15261) and no more: the
    /// wait and its length are a **guess**. The opponent is a random NPC of the client's roster with a deck, pushed as a
    /// match (`0x1978`, the NPC as `vsPlayerData`) of one duel.
    pub fn match_computers(&mut self, world: &World, now: std::time::Instant) {
        let wait = self.settings.as_ref().map_or(Self::CPU_WAIT as u32, |s| s.now().ultimate_cpu_wait);
        let npcs: Vec<u32> = world.npcs.iter().copied().filter(|id| world.npc_offered(*id)).collect();
        if wait == 0 || npcs.is_empty() {
            return;
        }
        let clock = chrono::Utc::now().timestamp();
        let wait = std::time::Duration::from_secs(u64::from(wait)).max(tag_rooms::SETTLE);
        while !self.duels_busy() {
            let waited = |w: &Waiting| now.saturating_duration_since(w.since) >= wait;
            let Some(at) = self.waiting.iter().position(|w| {
                waited(w) && w.event.and_then(|e| self.official.get(e)).is_some_and(|e| e.kind.computer() && e.is_open(clock))
            }) else { return };
            let me = self.waiting.remove(at);
            self.last_duel += 1;
            let duel_id = self.last_duel;
            let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
            let npc = npcs[((nanos ^ u64::from(duel_id).wrapping_mul(0x9E37_79B9_7F4A_7C15)) % npcs.len() as u64) as usize];
            let name = world.npc_names.get(&npc).cloned().unwrap_or_else(|| "CPU".into());
            let mut rule = vec![("match_type".to_string(), Value::U32(SINGLE_MODE))];
            rule.extend(self.event_regulation(me.event).map(|r| ("regulation_id".to_string(), Value::U32(r))));
            let data = rule.iter().fold(Message::record().with("name", Value::text("duelData")), |m, (k, v)| m.with(k, v.clone()));
            let vs = Player::new(npc, &name).record().with("name", Value::text("vsPlayerData"));
            let push = Message::reply(0x1978).item(vs).item(data.with("duel_id", Value::U32(duel_id)));
            self.matches.insert(duel_id, Match { players: vec![me.player_id, npc], tag: None, rule, times: None, watchable: false, made: std::time::Instant::now(), event: me.event, cpu: true });
            self.push(me.player_id, &push);
        }
    }

    /// Every duel's table, with its id when the hub matched its players.
    pub(crate) fn every_table(&self) -> Vec<(Option<u32>, crate::table::Shared)> {
        let against_npcs = self.npc_tables.values().filter_map(|t| Some((None, t.upgrade()?)));
        self.tables.iter().map(|(id, t)| (Some(*id), t.clone())).chain(against_npcs).collect()
    }

    /// `player_id` took `seat` of a duel's table: known here for its clock, an event's round, and (`debug`) the commands of
    /// a debug duel.
    pub(crate) fn sat_down(&mut self, player_id: u32, duel_id: Option<u32>, table: &crate::table::Shared, seat: usize, debug: bool) {
        match duel_id {
            Some(id) => self.duel_began(id),
            None => { self.npc_tables.insert(player_id, Arc::downgrade(table)); }
        }
        if debug { self.dev_duels.insert(player_id, (Arc::downgrade(table), seat)); }
    }

    /// `player_id`'s connection to `table` closed.
    pub(crate) fn left_table(&mut self, player_id: u32, table: &crate::table::Shared) {
        let left = |t: &crate::table::Lent| std::ptr::eq(t.as_ptr(), Arc::as_ptr(table));
        if self.npc_tables.get(&player_id).is_some_and(left) { self.npc_tables.remove(&player_id); }
        if self.dev_duels.get(&player_id).is_some_and(|(t, _)| left(t)) { self.dev_duels.remove(&player_id); }
    }

    /// The table and seat of `player_id`'s debug duel, if they play one.
    pub fn dev_duel(&self, player_id: u32) -> Option<(crate::table::Shared, usize)> {
        let (table, seat) = self.dev_duels.get(&player_id)?;
        Some((table.upgrade()?, *seat))
    }

    /// The table of `duel_id`, once somebody sat down at it (tests set how its computers play).
    pub fn table(&self, duel_id: u32) -> Option<crate::table::Shared> {
        self.tables.get(&duel_id).cloned()
    }

    /// The table of `duel_id` if others may watch it: its host allowed watching (a duel without match rules, such as
    /// an Auto Duel, does). The front's 0x1838 and the duel connection's both ask here.
    pub fn watchable_table(&self, duel_id: u32) -> Option<crate::table::Shared> {
        self.matches.get(&duel_id).is_none_or(|m| m.watchable).then(|| self.tables.get(&duel_id).cloned()).flatten()
    }

    /// Sets whether others may watch `duel_id` between `players` (a hosted duel's Allow Watch Duel).
    pub fn set_watchable(&mut self, duel_id: u32, players: [u32; 2], watchable: bool) {
        self.matches.entry(duel_id)
            .and_modify(|m| m.watchable = watchable)
            .or_insert(Match { players: players.to_vec(), tag: None, rule: vec![], times: None, watchable, made: std::time::Instant::now(), event: None, cpu: false });
    }

    pub fn enter_duel(&mut self, player_id: u32, entry: DuelEntry) {
        // Each player's game draws the opponent's card backs with the opponent's protector, which only the server knows:
        // `0x1982 {card_protector}` (DuelManager `0x50E770` keeps it in MainGamen `+0x83C`, the second player record's,
        // read by the janken's `protectorId` and every card object's back, `0x4FB170`), once both have picked their decks,
        // before the duel's cards (#100).
        let opponent = entry.opponent.and_then(|o| self.duel_entries.get(&o).filter(|e| e.opponent == Some(player_id)).map(|e| (o, e.protector)));
        if let Some((other, theirs)) = opponent {
            self.push(player_id, &Message::reply(0x1982).with("card_protector", Value::U32(theirs)));
            self.push(other, &Message::reply(0x1982).with("card_protector", Value::U32(entry.protector)));
        }
        self.sleeves.insert(player_id, entry.protector);
        let tag = entry.duel_id;
        self.duel_entries.insert(player_id, entry);
        if let Some(id) = tag { self.tag_sleeves(id); }
    }

    /// The card protector a player's latest duel was played with (0 the default), for replays and watchers (#100, #101).
    pub fn sleeve(&self, player_id: u32) -> u32 {
        self.sleeves.get(&player_id).copied().unwrap_or(0)
    }

    pub fn duel_entry(&self, player_id: u32) -> Option<DuelEntry> {
        self.duel_entries.get(&player_id).cloned()
    }

    /// A player's manner ratings: how many and their sum.
    pub fn ratings(&self, player_id: u32) -> (u32, i32) {
        if let Some(&r) = self.ratings.get(&player_id) {
            return r;
        }
        let saved = self.directory.as_ref().and_then(|d| d.locked().player(player_id).map(|p| (p.eval_num, p.eval_total)));
        saved.unwrap_or_default()
    }

    /// A player's manner level, the `evallevel` of their records.
    pub fn manner(&self, player_id: u32) -> u32 {
        let (num, total) = self.ratings(player_id);
        manner_level(num, total)
    }

    /// Asks `rater` to rate `target` (0x2CEC {eval_id}): DuelResult opens the manner dialog once it has the push.
    fn ask_to_rate(&mut self, rater: u32, target: u32) {
        self.last_eval += 1;
        self.evals.insert(self.last_eval, (rater, target));
        self.push(rater, &Message::reply(0x2CEC).with("eval_id", Value::U32(self.last_eval)));
    }

    /// `rater`'s answer to an evaluation (0x2CED {eval_id, eval_data}): the rating counts once, for the player it asked
    /// about, and goes into the accounts. False for an unknown or already answered evaluation, somebody else's, or a
    /// value that no button sends.
    pub fn rate(&mut self, rater: u32, eval_id: u32, value: i32) -> bool {
        let Some(&(who, target)) = self.evals.get(&eval_id) else { return false };
        if who != rater || !RATINGS.contains(&value) {
            return false;
        }
        self.evals.remove(&eval_id);
        let (num, total) = self.ratings(target);
        let (num, total) = (num + 1, total + value);
        if let Some(d) = &self.directory
            && let Err(why) = d.locked().update_player(target, |p| (p.eval_num, p.eval_total) = (num, total))
        {
            tracing::warn!("rating of player {target} not kept: {why}");
            return false;
        }
        self.ratings.insert(target, (num, total));
        true
    }

    /// A player as a replay shows them (`duellog::Side`): their record as the opponent's client gets it.
    /// A duel's seat for a duel recording (`crate::recordings`): the player and their name while online.
    pub fn recording_seat(&self, player_id: u32) -> crate::recordings::Seat {
        let name = self.online.values().find(|o| o.player_id == player_id).map_or_else(|| format!("player {player_id}"), |o| o.name.clone());
        crate::recordings::Seat { player_id: Some(player_id), name }
    }

    pub fn side(&self, player_id: u32, deck: &Deck, player_type: u32) -> crate::duellog::Side {
        let record = self.online.values().find(|o| o.player_id == player_id).map(|o| &o.record);
        let int = |k: &str| record.and_then(|r| r.get(k)).and_then(Value::as_u32).unwrap_or(0);
        crate::duellog::Side {
            player_id,
            level: int("dlv"),
            title: int("title"),
            main: deck.main.len() as u32,
            extra: deck.extra.len() as u32,
            player_type,
            protector: self.sleeve(player_id),
            // The flag a replay shows: the record's two-letter code, as Konami's logs carry it ("RU\0\0") (#101).
            country: record.and_then(|r| r.get("country")).and_then(Value::as_str).unwrap_or_default(),
            record: self.totals(player_id),
            name: record.and_then(|r| r.get("pname")).and_then(Value::as_str).unwrap_or_default(),
            avatar: record.and_then(|r| r.get("avatar1")).and_then(Value::as_bytes).unwrap_or_default().to_vec(),
            speeches: (0..SPEECHES).map(|i| record.and_then(|r| r.get(&format!("speech{i:02}"))).and_then(Value::as_str).unwrap_or_default()).collect(),
        }
    }

    /// Keeps each duel's log in the database of data folder `dir`, which the HTTP server on `http_port` serves
    /// (`/duellogs/NAME`).
    pub fn keep_duel_logs(&mut self, dir: &std::path::Path, http_port: u16) {
        self.duel_logs = Some(dir.to_path_buf());
        self.http_port = http_port;
    }

    /// A duel's end for one player: counts the result, saves the duel's log and pushes the `0x2009` that makes the
    /// client download it. Returns the log's file name (none without a log directory).
    pub fn finish_duel(&mut self, ended: &Ended) -> Option<String> {
        self.finish_duel_unless(ended, None)
    }

    /// `finish_duel`, counting nothing when `uncounted` says why (a debug duel, #104): no record, BP, title, recipe or
    /// score; the player is told the reason.
    pub fn finish_duel_unless(&mut self, ended: &Ended, uncounted: Option<&str>) -> Option<String> {
        // Nothing is kept for a player deleted while they dueled: their game is being disconnected.
        if self.deleted(ended.player_id) {
            if self.matches.get(&ended.duel_id).is_some_and(|m| m.cpu && m.players[0] == ended.player_id) { self.matches.remove(&ended.duel_id); }
            return None;
        }
        // Fair play (#64): a duel between linked accounts (one device or address) is played, but pays no BP and counts
        // no record, title or rating.
        let reason = if !ended.npc && self.linked(ended.player_id, ended.opponent) { Some(LINKED_DUEL) } else { uncounted };
        let linked = reason.is_some();
        let record = if linked { self.records.get(&(ended.player_id, ended.opponent)).copied().unwrap_or_default() } else { self.record_result(ended.player_id, ended.opponent, ended.result) };
        let stats = ended.stats.clone().unwrap_or_default();
        if !linked { self.award_titles(ended.player_id, Some((&stats, ended.result, ended.start_lp))); }
        if !linked && ended.npc && ended.result == 1 { self.give_npc_recipe(ended.player_id, ended.opponent); }
        let me = self.online.values().find(|o| o.player_id == ended.player_id);
        let (name, level) = me.map(|o| (o.name.clone(), o.level)).unwrap_or_default();
        let (opponent_name, opponent_level) = match self.online.values().find(|o| !ended.npc && o.player_id == ended.opponent) {
            Some(o) => (o.name.clone(), o.level),
            None => ("CPU".to_string(), 0),
        };
        // A duel against an NPC is kept too: the stock client skips the `dlogURL` step for one (DuelResult `0x512070`:
        // MainGamen `+0x804` is set), which the connection DLL lets it take (`tools/mod/npc-duel-log.h`, issue #12).
        // One the engine didn't play has nothing to replay, and isn't kept.
        let file = (!ended.npc || ended.replay.is_some()).then(|| {
            let log = crate::duellog::Log {
                duel_id: ended.duel_id,
                player_1: ended.player_id,
                player_2: ended.opponent,
                match_type: ended.match_type,
                dlv_1: level,
                dlv_2: opponent_level,
                pname_1: name,
                pname_2: opponent_name,
                owner: ended.player_id,
                ..Default::default()
            };
            self.keep_log(log, ended.replay.as_ref())
        }).flatten();
        let url = file.as_ref().map(|f| self.log_url(ended.player_id, f));
        let mut over = duel_over_with_log(ended.player_id, ended.result, record, url.as_deref());
        // An official event's duel carries the player's new score: the dispatcher (0x4F4C9E) copies `score_<player_id>`
        // into `event_score`, which the lobby and the result screen's star effect show. A duel between linked accounts
        // (#64) scores nothing, as it pays nothing.
        if !linked && let Some(score) = self.official_score(ended) {
            over = over.with(&format!("score_{}", ended.player_id), Value::U32(score));
        }
        self.push(ended.player_id, &over);
        if let Some(reason) = reason {
            self.push(ended.player_id, &chat_note("Server", reason));
        } else if !ended.npc {
            self.ask_to_rate(ended.player_id, ended.opponent);
        }
        file
    }

    /// Keeps `log`'s owner's copy of a duel that just ended, with its `replay`; its file name, none without a log directory.
    fn keep_log(&self, mut log: crate::duellog::Log, replay: Option<&crate::duellog::Replay>) -> Option<String> {
        let dir = self.duel_logs.as_ref()?;
        log.end_time = chrono::Utc::now().timestamp() as u32;
        if let Some(replay) = replay {
            // The replay shows the player who went first first.
            let [a, b] = &replay.sides;
            (log.player_1, log.player_2, log.dlv_1, log.dlv_2) = (a.player_id, b.player_id, a.level, b.level);
            [log.pname_1, log.pname_2] = replay.names.clone();
            log.body = replay.body(log.duel_id, log.match_type, log.end_time);
        }
        log.save(dir).inspect_err(|e| tracing::warn!("duel log not saved: {e}")).ok()
    }

    /// Where `player`'s game downloads the kept log `file`.
    fn log_url(&self, player: u32, file: &str) -> String {
        let host = self.online.values().find(|o| o.player_id == player).map(|o| o.host.as_str()).unwrap_or_default();
        format!("http://{host}:{}/duellogs/{file}", self.http_port)
    }

    /// Whether two players' accounts are linked (seen on one device or address) while the server's fair-play rule
    /// (`linked-accounts`) is on (#64).
    pub fn linked(&self, a: u32, b: u32) -> bool {
        let fair = self.settings.as_ref().is_none_or(|s| s.now().linked_fair);
        fair && self.directory.as_ref().is_some_and(|d| d.locked().players_linked(a, b, crate::logins::now()))
    }

    /// The Stadium's list (`0x177B`, #18): the host's official events, each with `official` 1.
    pub fn official_list(&self) -> Message {
        let now = chrono::Utc::now().timestamp();
        let shown = self.official.listed(now);
        let champ = self.championship_item(now);
        let list = Message::reply(0x177B).with("result_number", Value::U32((shown.len() + champ.is_some() as usize) as u32));
        champ.into_iter().chain(shown.iter().map(|e| e.row(now))).fold(list, Message::item)
    }

    /// The official event's lobby (`0x1780`, polled every 60 s by 0x4B0B70): the row with the player's own score.
    fn official_lobby(&self, event_id: u32, player: u32) -> Message {
        let now = chrono::Utc::now().timestamp();
        match self.official.get(event_id) {
            Some(e) => Message::reply(0x1780).item(e.row(now).with("event_score", Value::U32(e.entry(player).map_or(0, |s| s.score.min(crate::official::SCORE_SHOWN))))),
            None => Message::reply(0x1781).with("error_code", Value::U32(0)),
        }
    }

    /// `0x1784` for an official event: the player enters its lobby (their entry is made) and gets `join_id`, a non-zero
    /// `server_id`, their `event_score` and the event's id echoed (without it the lobby shows "This event is now
    /// finished" after a duel). None when the id isn't an official event's. An event not open refuses (`0x1786`).
    fn official_join(&mut self, event_id: u32, player: u32, name: &str) -> Option<Message> {
        use crate::official::{SCORE_SHOWN, SERVER_ID};
        self.official.get(event_id)?;
        let Some(entry) = self.official.join(event_id, player, name, chrono::Utc::now().timestamp()) else {
            return Some(Message::reply(0x1786).with("error_code", Value::U32(0)));
        };
        self.last_join += 1;
        Some(Message::reply(0x1785)
            .with("join_id", Value::U32(self.last_join))
            .with("server_id", Value::U32(SERVER_ID))
            .with("event_score", Value::U32(entry.score.min(SCORE_SHOWN)))
            .with("event_id", Value::U32(event_id)))
    }

    /// Whether a player may start matching in official event `event_id` (`0x1798`): None when they may, or when the id
    /// isn't an official event's (the Auto Duel queue); else the error code of `0x179A` and what to tell them in the chat.
    fn official_participate(&self, event_id: u32, player: u32, regulation: u32, banlists: &[(u32, String)]) -> Option<(u32, String)> {
        let event = self.official.get(event_id)?;
        if !event.is_open(chrono::Utc::now().timestamp()) { return Some((0, "This event is not running.".into())) }
        match event.regulation.filter(|r| *r != regulation) {
            Some(needed) => {
                let name = banlists.iter().find(|(id, _)| *id == needed).map_or_else(|| format!("banlist {needed}"), |(_, n)| n.clone());
                let _ = player;
                Some((EVENT_BANLIST_NOTE, format!("This event is played under the {name} banlist: your deck is checked against it.")))
            }
            None => None,
        }
    }

    /// A duel of an official event ended for a player: their new `event_score`, none when the duel isn't one of an event.
    fn official_score(&mut self, ended: &Ended) -> Option<u32> {
        // An NPC duel counts only as an Ultimate Match's computer match of this player (#18).
        let m = self.matches.get(&ended.duel_id);
        let computer = m.is_some_and(|m| m.cpu && m.players[0] == ended.player_id);
        let event_id = m.and_then(|m| m.event).filter(|_| !ended.npc || computer)?;
        if computer {
            self.matches.remove(&ended.duel_id);
        }
        let name = self.online.values().find(|o| o.player_id == ended.player_id).map(|o| o.name.clone()).unwrap_or_default();
        let score = self.official.record(event_id, ended.player_id, &name, ended.result, chrono::Utc::now().timestamp())?;
        self.official_awards(ended.player_id, event_id, ended.result);
        Some(score.min(crate::official::SCORE_SHOWN))
    }

    /// What a counted result of an Official Event earns at once: the event titles' counts (`titles::count_official`)
    /// and, for a win, a Special Pack while the player has won no more than `SPECIAL_PACK_CAP` times in the event.
    fn official_awards(&mut self, player_id: u32, event_id: u32, result: u32) {
        let Some(event) = self.official.get(event_id) else { return };
        let Some(entry) = event.entry(player_id) else { return };
        let (kind, best, wins, name) = (event.kind, entry.best, entry.wins, event.name.clone());
        self.award_titles_with(player_id, None, |c| crate::titles::count_official(c, kind, result, best));
        if result == 1 && wins <= crate::prizes::SPECIAL_PACK_CAP {
            self.grant_special_pack(player_id, &name);
        }
    }

    /// A win against an NPC gives the recipe of the deck it played, the first time (#19): the item that puts the deck on
    /// Load Deck's Official tab (the cards are not included), a D-Mail from the Host and a line in the chat window.
    fn give_npc_recipe(&mut self, player_id: u32, npc_id: u32) {
        let (Some(prizes), Some(directory)) = (self.prizes.clone(), self.directory.clone()) else { return };
        let Some(recipe) = prizes.npc_recipes.get(&npc_id) else { return };
        let mut new = false;
        if let Err(why) = directory.locked().update_player(player_id, |p| new = p.items.insert(recipe.item)) {
            tracing::warn!("recipe of {} for player {player_id} not kept: {why}", recipe.deck);
            return;
        }
        if !new { return }
        let name = self.online.values().find(|o| o.player_id == player_id).map(|o| o.name.clone()).unwrap_or_default();
        let sent = (chrono::Utc::now() + chrono::Duration::hours(9)).format("%Y-%m-%d %H:%M:%S").to_string();
        let body = format!("You beat {} with their deck {}. Its recipe is yours now: find it on Load Deck's Official tab (the cards are not included).", recipe.npc, recipe.deck);
        self.mail.post(Mail { from: (0, "Host".into()), to: (player_id, name), title: format!("{} recipe", recipe.deck), body, sent, ..Mail::default() });
        self.push(player_id, &Message::reply(0x2581));
        self.push(player_id, &chat_note("Server", &format!("You earned the deck recipe {} from {}. It is on Load Deck's Official tab.", recipe.deck, recipe.npc)));
    }

    /// A Special Pack for a player (#18/#19): opened now, its cards in their collection, shown as a present and told in
    /// a D-Mail from the Host. Nothing without the Special Pack's cards (no game data) or an account for the player.
    fn grant_special_pack(&mut self, player_id: u32, event: &str) {
        let (Some(prizes), Some(directory)) = (self.prizes.clone().filter(|p| !p.special.is_empty()), self.directory.clone()) else { return };
        if self.prize_rng == 0 {
            self.prize_rng = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(1) as u64 | 1;
        }
        let cards = crate::shop::open(&prizes.special, &prizes.arts, &mut self.prize_rng);
        let saved = directory.locked().update_player(player_id, |p| {
            for &row in &cards {
                *p.cards.entry(row).or_default() += 1;
            }
        });
        if let Err(why) = saved {
            tracing::warn!("Special Pack for player {player_id} from {event} not kept: {why}");
            return;
        }
        let name = self.online.values().find(|o| o.player_id == player_id).map(|o| o.name.clone()).unwrap_or_default();
        let sent = (chrono::Utc::now() + chrono::Duration::hours(9)).format("%Y-%m-%d %H:%M:%S").to_string();
        let body = format!("A win in {event} earned you a Special Pack. Its {} cards are in your collection: open the present from the map, or find them in Edit Deck.", cards.len());
        self.mail.post(Mail { from: (0, "Host".into()), to: (player_id, name), title: "Special Pack".into(), body, sent, ..Mail::default() });
        self.push(player_id, &Message::reply(0x2581));
        let waiting = self.host_presents.entry(player_id).or_default();
        waiting.push_back(crate::shop::Present::Prize { cards });
        let count = waiting.len() as u32;
        self.push(player_id, &Message::reply(0x2774).with("present_count", Value::U32(count)));
    }

    /// Ends the official events whose time is up and pays their prizes (called every second): the BP into the player's
    /// account and a D-Mail from the Host saying what for. A prize that can't be saved stays owed and is tried again.
    pub fn tick_official(&mut self, now: i64) {
        for p in self.official.settle(now) {
            let paid = self.directory.as_ref().map(|d| d.locked().pay(p.player_id, p.bp));
            let total = match paid {
                Some(Ok(Some(total))) => Some(total),
                Some(Ok(None)) | None => None,
                Some(Err(e)) => { tracing::warn!("prize of player {} in event {} not paid: {e}", p.player_id, p.event_id); continue }
            };
            let players = self.directory.as_ref().map(|d| d.locked().account_players(p.player_id)).unwrap_or_default();
            if let Some(total) = total { self.push_bp(&players, total) }
            let sent = (chrono::Utc::now() + chrono::Duration::hours(9)).format("%Y-%m-%d %H:%M:%S").to_string();
            let body = format!("{} has ended. Your best score was {}. Prize: {}.{}", p.event, p.best, p.why,
                total.map_or(String::new(), |t| format!(" You have {t} BP now.")));
            self.mail.post(Mail { from: (0, "Host".into()), to: (p.player_id, p.name.clone()), title: format!("{} prize", p.event), body, sent, ..Mail::default() });
            self.push(p.player_id, &Message::reply(0x2581));
            self.official.mark_paid(p.event_id, p.player_id);
        }
        self.crown_champions(now);
    }

    /// The events that have ended crown their champions once per run: first place in a Gunslinger, Duelist Trial,
    /// Evolution or Ultimate Match event of at least two players earns the kind's CHAMPION title (`official::Event::champions`).
    fn crown_champions(&mut self, now: i64) {
        let ended: Vec<(u32, Option<&'static str>, Vec<u32>)> = self.official.ended_without_champions(now, &self.crowned).into_iter()
            .map(|e| (e.id, crate::titles::champion_counter(e.kind), e.champions().iter().map(|c| c.player_id).collect())).collect();
        for (id, counter, champions) in ended {
            self.crowned.insert(id);
            let Some(counter) = counter else { continue };
            for player in champions {
                self.award_titles_with(player, None, |c| { c.insert(counter.to_string(), 1); });
            }
        }
    }

    /// The titles a player has earned and doesn't own yet (`crate::titles`): added to their items (Avatar Settings
    /// lists them) and announced in their chat window. `stats`: a duel just played, counted first. None without the
    /// client's titles or an account for the player.
    pub fn award_titles(&mut self, player_id: u32, stats: Option<(&crate::titles::DuelStats, u32, u32)>) -> Vec<u16> {
        self.award_titles_with(player_id, stats, |_| {})
    }

    /// [`Hub::award_titles`] after `count` changed the player's counters too (an Official Event's win or star).
    fn award_titles_with(&mut self, player_id: u32, stats: Option<(&crate::titles::DuelStats, u32, u32)>,
        count: impl FnOnce(&mut BTreeMap<String, u32>)) -> Vec<u16> {
        let (Some(titles), Some(directory)) = (self.titles.clone(), self.directory.clone()) else { return vec![] };
        let records: HashMap<u32, [u32; 3]> =
            self.records.iter().filter(|((me, them), _)| *me == player_id && *them <= 256).map(|((_, them), r)| (*them, *r)).collect();
        let npcs = titles.npc_progress(&records);
        let mut new = vec![];
        let saved = directory.locked().update_player(player_id, |p| {
            if let Some((s, result, lp)) = stats {
                crate::titles::count(&mut p.counters, s, result, lp as i64);
            }
            count(&mut p.counters);
            let collection: std::collections::HashSet<u16> = p.cards.keys().filter_map(|r| titles.row_cids.get(r)).copied().collect();
            let wearing: Vec<u16> = p.avatar.chunks(2).map(|c| u16::from_be_bytes([c[0], *c.get(1).unwrap_or(&0)])).collect();
            let progress = crate::titles::Progress { counters: &p.counters, collection: collection.len(), wearing, npcs };
            for id in crate::titles::earned(&titles, &progress, stats.map(|(s, ..)| s)) {
                if p.items.insert(id) {
                    new.push(id);
                }
            }
        });
        if let Err(why) = saved {
            // Nothing was kept: no title is announced, and the next duel or save counts again.
            tracing::warn!("titles and duel counts of player {player_id} not kept: {why}");
            return vec![];
        }
        for &id in &new {
            if let Some(name) = titles.name(id) {
                self.push(player_id, &crate::titles::note(name));
            }
        }
        new
    }

    /// Counts a duel's `result` (1 won, 2 lost, 3 draw), pays its BP into the player's account (`shop::duel_bp`), and
    /// returns the player's wins, losses and draws against this opponent.
    /// The BP and the record are saved together, in one transaction (#22): when either can't be saved, neither is
    /// kept, on disk or in memory.
    pub fn record_result(&mut self, player_id: u32, opponent: u32, result: u32) -> [u32; 3] {
        let bp = crate::shop::duel_bp(result);
        let before = self.records.get(&(player_id, opponent)).copied();
        let record = self.records.entry((player_id, opponent)).or_default();
        if let Some(n) = record.get_mut(result.wrapping_sub(1) as usize) {
            *n += 1;
        }
        let record = *record;
        let rows = self.records_file.as_ref().map(|_| {
            let mut all: Vec<_> = self.records.iter().collect();
            all.sort();
            let rows: Vec<serde_json::Value> = all.into_iter()
                .map(|((me, them), [w, l, d])| serde_json::json!({ "player_id": me, "opponent": them, "win": w, "lose": l, "draw": d }))
                .collect();
            serde_json::json!({ "records": rows })
        });
        let mut paid = None;
        let dir = self.records_file.as_deref().and_then(std::path::Path::parent).unwrap_or(std::path::Path::new(""));
        // The accounts before the store's connection, as every accounts save takes them: the other order could deadlock.
        let mut accounts = self.directory.as_ref().map(|d| d.locked());
        let saved = crate::store::together(dir, || {
            if let Some(d) = accounts.as_mut() {
                paid = d.pay(player_id, bp).map_err(std::io::Error::other)?;
            }
            if let (Some(file), Some(rows)) = (&self.records_file, &rows) { crate::store::write(file, rows)?; }
            Ok(())
        });
        if let Err(e) = saved {
            tracing::warn!("duel result of player {player_id} against {opponent} not saved (neither its BP nor its record): {e}");
            if paid.is_some() && let Some(d) = accounts.as_mut() { d.unpay(player_id, bp); }
            drop(accounts);
            match before { Some(r) => { self.records.insert((player_id, opponent), r); } None => { self.records.remove(&(player_id, opponent)); } }
            return before.unwrap_or_default();
        }
        let players = accounts.as_ref().map(|d| d.account_players(player_id)).unwrap_or_default();
        drop(accounts);
        if let Some(bp) = paid { self.push_bp(&players, bp); }
        record
    }

    /// The player's record against each NPC level id (the record's npcbin, read by 0x51C680): u16 little-endian at
    /// 8 * (id - 1) + 2k, k 0 wins, 1 losses, 2 draws, 3 experience (100 a win, 50 a draw, 10 a loss: a **guess**).
    pub fn npcbin(&self, player_id: u32) -> Vec<u8> {
        let mut npcbin = vec![0; NPCBIN_LEN];
        for (&(me, id), &[w, l, d]) in &self.records {
            let at = 8 * (id as usize).wrapping_sub(1);
            if me != player_id || !(1..=512).contains(&id) || at + 8 > npcbin.len() {
                continue;
            }
            let exp = 100 * w + 50 * d + 10 * l;
            for (k, n) in [w, l, d, exp].into_iter().enumerate() {
                npcbin[at + 2 * k..at + 2 * k + 2].copy_from_slice(&(n.min(u16::MAX as u32) as u16).to_le_bytes());
            }
        }
        npcbin
    }

    fn set_lang(&mut self, online: u64, lang: u32) {
        if let Some(o) = self.online.get_mut(&online) {
            o.lang = lang;
        }
    }

    /// The leaderboard and the team ranking from everyone's duels against other players (`crate::ranking`, #16).
    pub fn ranking(&self) -> crate::ranking::Ranking {
        let directory = self.directory.as_ref().map(|d| d.locked());
        let mut players: Vec<u32> = self.records.keys().filter(|(_, them)| *them > 256).map(|(me, _)| *me).collect();
        players.sort_unstable();
        players.dedup();
        let rows = players.into_iter().filter_map(|id| {
            let saved = directory.as_ref().and_then(|d| d.player(id));
            let name = saved.map(|p| p.name.clone()).unwrap_or_else(|| self.social.name(id));
            if name.is_empty() { return None }
            let [wins, losses, draws] = self.totals(id);
            // The country the host set, else the one the player's game logged in with (from its language; not kept).
            let country = saved.map(|p| p.country.clone()).filter(|c| !c.is_empty())
                .or_else(|| self.online.values().find(|o| o.player_id == id).and_then(|o| o.record.get("country").and_then(Value::as_str)))
                .unwrap_or_default();
            Some(crate::ranking::Row { name, country, wins, losses, draws,
                team: self.teams.of(id).map(|t| t.name.clone()) })
        });
        let totals = |id: u32| self.totals(id);
        crate::ranking::Ranking::build(rows.collect(), self.teams.all().map(|t| (t.name.clone(), t.ids().into_iter().map(totals).collect::<Vec<_>>())).collect())
    }

    /// A player's wins, losses and draws against other players (NPC ids are 256 and below: practice, not counted).
    fn totals(&self, player_id: u32) -> [u32; 3] {
        let against_players = self.records.iter().filter(|((me, them), _)| *me == player_id && *them > 256);
        against_players.fold([0; 3], |t, (_, r)| [t[0] + r[0], t[1] + r[1], t[2] + r[2]])
    }

    /// A player's own record (the player list 0x2260, the refresh 0x2CF3): with their totals, team and NPC experience,
    /// and `decks` (the items the world grants them, `World::granted_items`) among the items in its pbin.
    fn own_record(&self, player: &Player, decks: &[u16]) -> Message {
        let mut record = self.record(player).with("npcbin", Value::Bin(self.npcbin(player.player_id)));
        if let Some((_, pbin)) = record.fields.iter_mut().find(|(k, _)| k == "pbin") {
            *pbin = Value::Bin(player.flags_with(decks));
        }
        record
    }

    /// A player's record with their totals and team.
    fn record(&self, player: &Player) -> Message {
        let team = self.teams.of(player.player_id);
        let team = team.map(|t| (t.name.as_str(), t.authority(player.player_id).unwrap_or(MEMBER)));
        let (eval_num, eval_total) = self.ratings(player.player_id);
        // Tournament Points (My Profile's `tp`, 0x4705D0) and their rank (`tprank`) come from the official events' results.
        let (tp, tprank) = self.official.tp_of(player.player_id);
        let record = player
            .record_with(self.totals(player.player_id), team)
            .with("evalnum", Value::U32(eval_num))
            .with("evaltotal", Value::U32(eval_total.max(0) as u32))
            .with("evallevel", Value::U32(manner_level(eval_num, eval_total)))
            .with("tp", Value::U32(tp))
            .with("tprank", Value::U32(tprank));
        self.signed(player.player_id, record)
    }

    /// `record` with the player's Ace and Trump as `ace_monster` and `trump_card` (card rows; absent when untagged): the
    /// duel reads them from each side's PlayerData (0x409020) for the ace's own summon effect (0x514E5C: 0x21, other
    /// cards 0x23), the ace's attack line (0x4F8430), the trump card's activation motion and the surprise when either
    /// leaves (0x514A15). The player's own side comes from their record (0x2260, 0x2CF3), the opponent's from vsPlayerData.
    pub(crate) fn signed(&self, player_id: u32, mut record: Message) -> Message {
        let (ace, trump) = self.signatures.get(&player_id).copied().unwrap_or((0, 0));
        record.fields.retain(|(k, _)| k != "ace_monster" && k != "trump_card");
        if ace != 0 { record = record.with("ace_monster", Value::U32(ace)) }
        if trump != 0 { record = record.with("trump_card", Value::U32(trump)) }
        record
    }

    /// Keeps a player's Ace and Trump, and puts them in the record others are sent while they are online.
    pub(crate) fn sign(&mut self, player_id: u32, signature: (u32, u32)) {
        self.signatures.insert(player_id, signature);
        let ids: Vec<u64> = self.online.iter().filter(|(_, o)| o.player_id == player_id).map(|(&id, _)| id).collect();
        for id in ids {
            let record = std::mem::replace(&mut self.online.get_mut(&id).expect("online").record, Message::record());
            let signed = self.signed(player_id, record);
            self.online.get_mut(&id).expect("online").record = signed;
        }
    }

    fn join(&mut self, player: &Player, outbox: Outbox, lang: u32, host: String) -> u64 {
        self.next_id += 1;
        let record = self.record(player);
        let online = Online { player_id: player.player_id, name: player.name.clone(), level: player.level, room: None, outbox, record, lang, host };
        self.online.insert(self.next_id, online);
        self.correct_name(player.player_id, &player.name);
        self.social.seen(player.player_id, &player.name);
        self.tell_friends(player.player_id);
        self.next_id
    }

    /// Friends and ignore lists are kept in `file` (read now if it exists, written after each change).
    pub fn keep_social(&mut self, file: &std::path::Path) {
        self.social = Social::load(file);
    }

    /// Keeps the mail waiting for its recipients in `file`.
    pub fn keep_mail(&mut self, file: &std::path::Path) {
        self.mail = Mailbox::load(file);
    }

    /// Keeps the teams in `file`.
    pub fn keep_teams(&mut self, file: &std::path::Path) {
        self.teams = Teams::load(file);
    }

    /// How long an event waits between two rounds (none by default).
    pub fn set_round_delay(&mut self, delay: std::time::Duration) {
        self.round_delay = delay;
    }

    /// Starts the rounds whose wait is over (called every second).
    /// Ends the matches nobody joined within [`NO_JOIN`] (no table: neither duel connection came), with no winner.
    pub fn tick_matches(&mut self, now: std::time::Instant) {
        let stale: Vec<u32> = self.matches.iter()
            .filter(|(d, m)| !m.cpu && !self.seated(d) && now.saturating_duration_since(m.made) >= NO_JOIN)
            .map(|(d, _)| *d).collect();
        for d in stale {
            tracing::info!("duel {d}: neither player joined; the match ends");
            self.end_match(d, None);
        }
    }

    pub fn tick_events(&mut self, now: std::time::Instant) {
        let due: Vec<usize> = (0..self.events.len()).filter(|&at| self.events[at].next_at.is_some_and(|t| t <= now)).collect();
        for at in due {
            self.events[at].next_at = None;
            self.events[at].waiting = false;
            for p in self.events[at].players() {
                self.push(p, &Message::reply(0x3302));
            }
            self.start_round(at);
        }
    }

    /// Keeps the user events in `file`: the ones still open come back at the next start. A running event cannot (its
    /// duels die with the server, and its players are no longer in the lobby), so it ends there without a winner.
    pub fn keep_events(&mut self, file: &std::path::Path) {
        self.events_file = Some(file.to_path_buf());
        let saved = crate::store::read_or_keep(file, "events");
        self.last_event = self.last_event.max(saved["last_event"].as_u64().unwrap_or(0) as u32);
        let kept = saved["events"].as_array().into_iter().flatten().filter_map(crate::events::Event::from_json);
        self.events = kept.filter(|e| e.status == crate::events::OPEN).collect();
    }

    /// Keeps the official events and their scores in `dir`'s database (read now).
    pub fn keep_official(&mut self, dir: &std::path::Path) {
        self.official = crate::official::Official::at(dir);
    }

    fn save_events(&self) {
        if let Err(e) = self.persist_events(&self.events) { tracing::warn!("events not saved: {e}") }
    }

    fn persist_events(&self, events: &[crate::events::Event]) -> std::io::Result<()> {
        let Some(file) = &self.events_file else { return Ok(()) };
        let events: Vec<serde_json::Value> = events.iter().filter(|e| e.status != crate::events::FINISHED).map(|e| e.to_json()).collect();
        crate::store::write(file, &serde_json::json!({ "last_event": self.last_event, "events": events }))
    }

    /// A player as the accounts keep them (none without accounts).
    fn saved_player(&self, player_id: u32) -> Option<Player> {
        let d = self.directory.as_ref()?.locked();
        d.player(player_id).cloned()
    }

    /// Whether a player is in a trade or a rental scene (one scene at a time).
    fn in_scene(&self, player_id: u32) -> bool {
        self.trades.iter().any(|t| t.seat(player_id).is_some()) || self.rental_sessions.iter().any(|s| s.seat(player_id).is_some())
    }

    /// The trade a player is in, and their seat in it.
    /// The player `player_id` trades, rents or duels with now: the chat's partner tab (chat type 4), which the trade and
    /// rental scenes call Trade Partner and a matched duel Opponent. A duel against the computer has no one there.
    pub fn partner_of(&self, player_id: u32) -> Option<u32> {
        self.trades.iter().find_map(|t| t.seat(player_id).map(|s| t.players[1 - s]))
            .or_else(|| self.rental_sessions.iter().find_map(|r| r.seat(player_id).map(|s| r.players[1 - s].0)))
            .or_else(|| self.matches.values().filter(|m| !m.cpu && m.tag.is_none())
                .filter_map(|m| m.players.iter().position(|&p| p == player_id).map(|s| (m.made, m.players[1 - s])))
                .max_by_key(|(made, _)| *made).map(|(_, opponent)| opponent))
    }

    fn trade_of(&mut self, player_id: u32) -> Option<(&mut crate::trade::Trade, usize)> {
        self.trades.iter_mut().find_map(|t| t.seat(player_id).map(|s| (t, s)))
    }

    /// Ends a player's trade (they left the scene or the server): the partner gets 0x2BCD ("The trade partner has
    /// cancelled.").
    fn end_trade(&mut self, player_id: u32) {
        // Every trade of theirs (there is one now, but a stranded partner is worse than a loop).
        while let Some(at) = self.trades.iter().position(|t| t.seat(player_id).is_some()) {
            let trade = self.trades.remove(at);
            for p in trade.players.into_iter().filter(|&p| p != player_id) {
                self.push(p, &Message::reply(0x2BCD));
            }
        }
    }

    /// The card trade requests (agent step 0x4A91D0 and the trade scene, handler 0x4248F0). Each reply's error twin is
    /// the id after it, with an error_code.
    fn trade_request(&mut self, (me, my_name): (u32, &str), id: u32, msg: &Message, world: &World) -> Message {
        let int = |k: &str| msg.get(k).and_then(|v| v.as_u32().or_else(|| v.as_str()?.trim().parse().ok())).unwrap_or(0);
        let fail = |reply: u32, code: u32| Message::reply(reply + 1).with("error_code", Value::U32(code));
        match id {
            // Invite {to_id} -> 0x2BD7 {pname}; the player gets 0x2BC1 {from_id, from_name} on the bell. 106 when
            // they are away, invited, trading, or ignore the inviter.
            0x2BC0 => {
                let to = int("to_id");
                let busy = self.trade_invites.contains_key(&to) || self.in_scene(to) || self.in_scene(me) || self.social.ignores(to, me);
                let Some(name) = self.online.values().find(|o| o.player_id == to).map(|o| o.name.clone()) else {
                    return fail(0x2BD7, REQUEST_WAITING);
                };
                if busy || to == me {
                    return fail(0x2BD7, REQUEST_WAITING);
                }
                if self.linked(me, to) {
                    self.push(me, &chat_note("Server", LINKED_TRADE));
                    return fail(0x2BD7, REQUEST_WAITING);
                }
                self.trade_invites.insert(to, me);
                self.push(to, &Message::reply(0x2BC1).with("from_id", Value::U32(me)).with("from_name", Value::text(my_name)));
                Message::reply(0x2BD7).with("pname", Value::text(&name))
            }
            // The inviter cancels -> 0x2BDD; the player gets 0x2BC5.
            0x2BC4 => {
                let invited: Vec<u32> = self.trade_invites.iter().filter(|(_, from)| **from == me).map(|(&to, _)| to).collect();
                for to in invited {
                    self.trade_invites.remove(&to);
                    self.push(to, &Message::reply(0x2BC5));
                }
                Message::reply(0x2BDD)
            }
            // The answer {to_id: the inviter, answer: 2 yes, 1 no} -> 0x2BDB; the inviter gets 0x2BC3 {answer}, and a
            // yes opens both scenes.
            0x2BC2 => {
                let Some(from) = self.trade_invites.remove(&me) else { return fail(0x2BDB, 0) };
                // Either of them may be in a scene by now (the inviter had several invitations out): then it is a no.
                if self.in_scene(me) || self.in_scene(from) {
                    self.push(from, &Message::reply(0x2BC3).with("answer", Value::U32(DECLINED)));
                    return fail(0x2BDB, REQUEST_WAITING);
                }
                let answer = int("answer");
                self.push(from, &Message::reply(0x2BC3).with("answer", Value::U32(answer)));
                if answer == ACCEPTED {
                    self.trades.push(crate::trade::Trade::new([from, me]));
                }
                Message::reply(0x2BDB)
            }
            // The scene is ready -> 0x2BED; once both are, both get 0x2BD6 (NOTICE_START).
            0x2BD5 => {
                let Some((trade, seat)) = self.trade_of(me) else { return fail(0x2BED, 0) };
                trade.ready[seat] = true;
                if trade.ready == [true; 2] {
                    let players = trade.players;
                    for p in players {
                        self.push(p, &Message::reply(0x2BD6));
                    }
                }
                Message::reply(0x2BED)
            }
            // An offer {main_list} -> 0x2BE1; the partner gets 0x2BCF {main_list}. 504 for cards the player doesn't
            // have. A new offer takes back both OKs and final answers: neither approved this version of the offer.
            0x2BC6 => {
                let rows: Vec<u16> = msg.get("main_list").and_then(Value::as_bytes).unwrap_or_default().as_chunks::<2>().0.iter().map(|b| u16::from_be_bytes(*b)).collect();
                let player = self.saved_player(me);
                if player.is_some_and(|p| !crate::trade::owns(world, &p, &self.rentals.lent_by(me), &rows)) {
                    return fail(0x2BE1, CARD_NUM_ILLEGAL);
                }
                let Some((trade, seat)) = self.trade_of(me) else { return fail(0x2BE1, TRADE_ERROR) };
                trade.offers[seat] = rows.clone();
                trade.ok = [false; 2];
                trade.answers = [None; 2];
                let partner = trade.players[1 - seat];
                self.push(partner, &Message::reply(0x2BCF).with("main_list", Value::u16_be_array(&rows)));
                Message::reply(0x2BE1)
            }
            // The partner saw the offer -> 0x2BE3; the offerer gets 0x2BCE and 0x2BD0.
            0x2BC7 => {
                let Some((trade, seat)) = self.trade_of(me) else { return fail(0x2BE3, TRADE_ERROR) };
                let partner = trade.players[1 - seat];
                self.push(partner, &Message::reply(0x2BCE));
                self.push(partner, &Message::reply(0x2BD0));
                Message::reply(0x2BE3)
            }
            // OK {status: 1 on, 0 off} -> 0x2BE5; the partner gets 0x2BD1 {status}, and with both on both get 0x2BD2.
            0x2BC8 => {
                let status = int("status");
                let Some((trade, seat)) = self.trade_of(me) else { return fail(0x2BE5, TRADE_ERROR) };
                trade.ok[seat] = status == 1;
                trade.answers = [None; 2];
                let (players, both) = (trade.players, trade.ok == [true; 2]);
                self.push(players[1 - seat], &Message::reply(0x2BD1).with("status", Value::U32(status)));
                if both {
                    for p in players {
                        self.push(p, &Message::reply(0x2BD2));
                    }
                }
                Message::reply(0x2BE5)
            }
            // "Execute Trade?" {answer: 2 yes, 1 no (live: Yes sent 2)} -> 0x2BE7; once both answered, both get 0x2BCA
            // {error_code, own_status, other_status, trade_result: 1 done; a No: error_code non-zero, which makes the scene
            // show "Trade Cancelled" and close, 0x424F71}, and with two yeses the cards change hands
            // and both get a new trunk.
            0x2BC9 => {
                let yes = int("answer") == ACCEPTED;
                let Some((trade, seat)) = self.trade_of(me) else { return fail(0x2BE7, TRADE_ERROR) };
                if trade.ready != [true; 2] || trade.ok != [true; 2] {
                    return fail(0x2BE7, TRADE_ERROR);
                }
                trade.answers[seat] = Some(yes);
                let [Some(first), Some(second)] = trade.answers else { return Message::reply(0x2BE7) };
                let at = self.trades.iter().position(|t| t.seat(me).is_some()).expect("the trade");
                let trade = self.trades.remove(at);
                let done = first && second && self.exchange(&trade, world);
                let answers = [first, second];
                for (s, &p) in trade.players.iter().enumerate() {
                    let result = Message::reply(0x2BCA)
                        .with("error_code", Value::U32(if done { 0 } else { TRADE_ERROR }))
                        .with("own_status", Value::U32(answers[s] as u32))
                        .with("other_status", Value::U32(answers[1 - s] as u32))
                        .with("trade_result", Value::U32(done as u32));
                    self.push(p, &result);
                    if done && let Some(player) = self.saved_player(p) {
                        self.push(p, &crate::trade::trunk(world, &player));
                    }
                }
                Message::reply(0x2BE7)
            }
            // Leaving the scene -> 0x2BE9; the partner gets 0x2BCD.
            0x2BCB => {
                self.end_trade(me);
                Message::reply(0x2BE9)
            }
            _ => fail(id, 0),
        }
    }

    /// Keeps the rentals in `file`: they come back at the next start, and end when their time is up.
    pub fn keep_rentals(&mut self, file: &std::path::Path) {
        self.rentals = crate::rental::Rentals::load(file);
    }

    /// Ends the rentals whose time is up at `now` (unix seconds): their players get the records again, so their
    /// collections go back to what they own.
    pub fn tick_rentals(&mut self, now: i64) {
        for (lender, borrower) in self.rentals.expire(now) {
            for p in [lender, borrower].into_iter().filter(|&p| p != crate::rental::SHOP) {
                self.push(p, &self.rentals.records_for(p));
            }
        }
    }

    /// The borrower `player_id` returns rental `id` early (issue #13, `REVIVAL_RETURN`): it ends now, and both players get the records
    /// again (0x2D6C), as at its term. False when it isn't theirs or is over.
    pub fn return_rental(&mut self, id: u32, player_id: u32, now: i64) -> bool {
        let Some((lender, borrower)) = self.rentals.give_back(id, player_id, now) else { return false };
        tracing::info!("rental {id}: returned early by its borrower");
        for p in [lender, borrower] {
            self.push(p, &self.rentals.records_for(p));
        }
        true
    }

    /// The rental records of a player (0x2D6C), and their history lists (0x2D6E for kind 0 borrowed, 1 lent).
    pub fn rental_records(&self, player_id: u32) -> Message {
        self.rentals.records_for(player_id)
    }

    pub fn rental_history(&self, player_id: u32, kind: u32) -> Message {
        self.rentals.history_for(player_id, kind)
    }

    /// The rental scene a player is in, and their seat in it (0 the lender).
    fn rental_of(&mut self, player_id: u32) -> Option<(&mut crate::rental::Session, usize)> {
        self.rental_sessions.iter_mut().find_map(|t| t.seat(player_id).map(|s| (t, s)))
    }

    /// Ends a player's rental scene (they left it or the server): the partner gets 0x2C37 ("The Borrower has
    /// cancelled." or "The Lender has cancelled.").
    fn end_rental_scene(&mut self, player_id: u32) {
        while let Some(at) = self.rental_sessions.iter().position(|t| t.seat(player_id).is_some()) {
            let session = self.rental_sessions.remove(at);
            for (p, _) in session.players.into_iter().filter(|(p, _)| *p != player_id) {
                self.push(p, &Message::reply(0x2C37));
            }
        }
    }

    /// The card rental requests (agent steps 0x4A9D80 and 0x4AA430, the rental scene CardRental.cpp, handler
    /// 0x41C7E0). Each reply's error twin is the id after it, with an error_code. The player who sends the request is
    /// the lender: the scene opens with `for_rent` 1 for them (0x4AA3BB) and 0 for the one who accepts.
    fn rental_request(&mut self, (me, my_name): (u32, &str), id: u32, msg: &Message, world: &World, now: i64) -> Message {
        let int = |k: &str| msg.get(k).and_then(|v| v.as_u32().or_else(|| v.as_str()?.trim().parse().ok())).unwrap_or(0);
        let fail = |reply: u32, code: u32| Message::reply(reply + 1).with("error_code", Value::U32(code));
        let list = |k: &str| -> Vec<u16> { msg.get(k).and_then(Value::as_bytes).unwrap_or_default().as_chunks::<2>().0.iter().map(|b| u16::from_be_bytes(*b)).collect() };
        match id {
            // Invite {to_id} -> 0x2D50 {pname}; the player gets 0x2C25 {from_id, from_name} on the bell. 106 when they
            // are away, invited, in a rental, or ignore the inviter.
            0x2C24 => {
                let to = int("to_id");
                let busy = self.rental_invites.contains_key(&to) || self.in_scene(to) || self.in_scene(me) || self.social.ignores(to, me);
                let Some(name) = self.online.values().find(|o| o.player_id == to).map(|o| o.name.clone()) else {
                    return fail(0x2D50, REQUEST_WAITING);
                };
                if busy || to == me {
                    return fail(0x2D50, REQUEST_WAITING);
                }
                if self.linked(me, to) {
                    self.push(me, &chat_note("Server", LINKED_TRADE));
                    return fail(0x2D50, REQUEST_WAITING);
                }
                self.rental_invites.insert(to, me);
                self.push(to, &Message::reply(0x2C25).with("from_id", Value::U32(me)).with("from_name", Value::text(my_name)));
                Message::reply(0x2D50).with("pname", Value::text(&name))
            }
            // The inviter cancels -> 0x2D56; the player gets 0x2C29.
            0x2C28 => {
                let invited: Vec<u32> = self.rental_invites.iter().filter(|(_, from)| **from == me).map(|(&to, _)| to).collect();
                for to in invited {
                    self.rental_invites.remove(&to);
                    self.push(to, &Message::reply(0x2C29));
                }
                Message::reply(0x2D56)
            }
            // The answer {to_id: the lender, answer: 2 yes, 1 no} -> 0x2D54; the lender gets 0x2C27 {answer}, and a
            // yes opens both scenes.
            0x2C26 => {
                let Some(from) = self.rental_invites.remove(&me) else { return fail(0x2D54, 0) };
                if self.in_scene(me) || self.in_scene(from) {
                    self.push(from, &Message::reply(0x2C27).with("answer", Value::U32(DECLINED)));
                    return fail(0x2D54, REQUEST_WAITING);
                }
                let answer = int("answer");
                self.push(from, &Message::reply(0x2C27).with("answer", Value::U32(answer)));
                if answer == ACCEPTED {
                    let lender = self.online.values().find(|o| o.player_id == from).map(|o| o.name.clone()).unwrap_or_default();
                    self.rental_sessions.push(crate::rental::Session::new((from, lender), (me, my_name.to_string())));
                }
                Message::reply(0x2D54)
            }
            // The scene is ready -> a reply the scene ignores (meaning of its id unknown); once both are, both get
            // 0x2C3F (NOTICE_START).
            0x2C3E => {
                let Some((session, seat)) = self.rental_of(me) else { return fail(0x2D68, 0) };
                session.ready[seat] = true;
                if session.ready == [true; 2] {
                    let players = [session.players[0].0, session.players[1].0];
                    for p in players {
                        self.push(p, &Message::reply(0x2C3F));
                    }
                }
                Message::reply(0x2D68)
            }
            // The lender's cards {main_list, extra_list, side_list: big-endian u16 rows} -> 0x2D5A; the borrower gets
            // them as 0x2C38. 504 for cards the lender doesn't own (or has lent already) or too many. A new offer
            // withdraws the confirmation.
            0x2C2A => {
                let lists = [list("main_list"), list("extra_list"), list("side_list")];
                let Some((session, seat)) = self.rental_of(me) else { return fail(0x2D5A, TRADE_ERROR) };
                let limits = if session.kind == 0 { [90, 0, 0] } else { [60, 15, 15] };
                if seat != 0 || lists.iter().zip(limits).any(|(l, max)| l.len() > max) {
                    return fail(0x2D5A, CARD_NUM_ILLEGAL);
                }
                let all: Vec<u16> = lists.iter().flatten().copied().collect();
                let player = self.saved_player(me);
                if player.is_some_and(|p| !crate::trade::owns(world, &p, &self.rentals.lent_by(me), &all)) {
                    return fail(0x2D5A, CARD_NUM_ILLEGAL);
                }
                let (session, _) = self.rental_of(me).expect("the scene");
                session.lists = lists;
                session.offered = false;
                let (borrower, push) = (session.players[1].0, session.lists.clone());
                let [main, extra, side] = push;
                self.push(
                    borrower,
                    &Message::reply(0x2C38)
                        .with("main_list", Value::u16_be_array(&main))
                        .with("extra_list", Value::u16_be_array(&extra))
                        .with("side_list", Value::u16_be_array(&side)),
                );
                Message::reply(0x2D5A)
            }
            // The conditions {type 0 Free / 1 Deck, days} -> 0x2D5C; the borrower gets them as 0x2C39. A change of
            // type clears the cards (their places differ).
            0x2C2B => {
                let (kind, days) = (int("type"), int("days"));
                let Some((session, seat)) = self.rental_of(me) else { return fail(0x2D5C, TRADE_ERROR) };
                if seat != 0 || kind > 1 || !crate::rental::TERMS.contains(&days) {
                    return fail(0x2D5C, TRADE_ERROR);
                }
                if session.kind != kind {
                    session.lists = Default::default();
                }
                (session.kind, session.days, session.offered) = (kind, days, false);
                let borrower = session.players[1].0;
                self.push(borrower, &Message::reply(0x2C39).with("type", Value::U32(kind)).with("days", Value::U32(days)));
                Message::reply(0x2D5C)
            }
            // The partner's scene has the cards or conditions -> 0x2D5E; the partner gets 0x2C3A.
            0x2C2C => {
                let Some((session, seat)) = self.rental_of(me) else { return fail(0x2D5E, TRADE_ERROR) };
                let partner = session.players[1 - seat].0;
                self.push(partner, &Message::reply(0x2C3A));
                Message::reply(0x2D5E)
            }
            // The lender's Confirm (cards put up) -> 0x2D60; the borrower gets 0x2C2E and is asked "Borrow these
            // cards?". 504 with no cards.
            0x2C2D => {
                let Some((session, seat)) = self.rental_of(me) else { return fail(0x2D60, TRADE_ERROR) };
                if seat != 0 || session.cards().next().is_none() {
                    return fail(0x2D60, CARD_NUM_ILLEGAL);
                }
                session.offered = true;
                let borrower = session.players[1].0;
                self.push(borrower, &Message::reply(0x2C2E));
                Message::reply(0x2D60)
            }
            // The lender withdraws the confirmation -> 0x2D66; the borrower gets 0x2C32.
            0x2C31 => {
                let Some((session, seat)) = self.rental_of(me) else { return fail(0x2D66, TRADE_ERROR) };
                session.offered = false;
                let partner = session.players[1 - seat].0;
                self.push(partner, &Message::reply(0x2C32));
                Message::reply(0x2D66)
            }
            // The borrower's answer {answer: 2 yes, 1 no} -> 0x2D64; both get 0x2C30 {trade_result: 1 done, 0 not}.
            // With a yes the rental starts (the cards are still the lender's to lend) and both get the records.
            0x2C2F => {
                let yes = int("answer") == ACCEPTED;
                let Some((session, seat)) = self.rental_of(me) else { return fail(0x2D64, TRADE_ERROR) };
                if seat != 1 || !session.offered {
                    return fail(0x2D64, TRADE_ERROR);
                }
                session.offered = false;
                let (players, cards) = ([session.players[0].0, session.players[1].0], session.cards().collect::<Vec<_>>());
                let still = self.saved_player(players[0]).is_none_or(|p| crate::trade::owns(world, &p, &self.rentals.lent_by(players[0]), &cards));
                let done = yes && still;
                if done {
                    let at = self.rental_sessions.iter().position(|t| t.seat(me).is_some()).expect("the scene");
                    let session = self.rental_sessions.remove(at);
                    self.rentals.start(&session, now);
                }
                for p in players {
                    self.push(p, &Message::reply(0x2C30).with("trade_result", Value::U32(done as u32)));
                    if done {
                        self.push(p, &self.rentals.records_for(p));
                    }
                }
                Message::reply(0x2D64)
            }
            // Leaving the scene -> 0x2D6A; the partner gets 0x2C37.
            0x2C33 => {
                self.end_rental_scene(me);
                Message::reply(0x2D6A)
            }
            _ => fail(id, 0),
        }
    }

    /// Hands a trade's offers over, both still owned; whether it happened.
    fn exchange(&mut self, trade: &crate::trade::Trade, world: &World) -> bool {
        let Some(d) = self.directory.clone() else { return false };
        let mut d = d.locked();
        let owned = trade.players.iter().zip(&trade.offers).all(|(&p, offer)| d.player(p).is_some_and(|s| crate::trade::owns(world, s, &self.rentals.lent_by(p), offer)));
        if !owned {
            return false;
        }
        // Both directions in one step and one save: a crash between four saves would leave half a trade.
        let mut changes: Vec<crate::accounts::PlayerChange> = vec![];
        for s in 0..2 {
            let (giver, taker) = (trade.players[s], trade.players[1 - s]);
            let offer = &trade.offers[s];
            changes.push((giver, Box::new(move |p| crate::trade::give(p, offer))));
            changes.push((taker, Box::new(move |p| crate::trade::receive(p, offer))));
        }
        d.update_players(changes)
    }

    /// Pushes to every member of a team who is online, but `except`.
    fn tell_team(&self, members: &[u32], except: Option<u32>, msg: &Message) {
        for &id in members.iter().filter(|&&id| Some(id) != except) {
            self.push(id, msg);
        }
    }

    /// 0x2AFB: the player's team (0x2B13), or 0x2B14 {error_code 404}, which clears slot 17 (0x4F5CCA): no team.
    fn team_info(&self, me: u32) -> Message {
        match self.teams.of(me) {
            Some(t) => t.info(),
            None => Message::reply(0x2B14).with("error_code", Value::U32(NO_TEAM)),
        }
    }

    /// 0x2AFD: the team's members (0x2B17), or 0x2B18 (which changes nothing) without a team.
    fn team_members(&self, me: u32) -> Message {
        match self.teams.of(me) {
            Some(t) => t.member_list(|id| self.is_online(id)),
            None => Message::reply(0x2B18).with("error_code", Value::U32(NO_TEAM)),
        }
    }

    /// The team requests (the community agent's modes 5-11, 0x4A6490 on). Each reply's error twin is the id after it,
    /// with an error_code. Members' clients ask for the team again after each push (0x2B07-0x2B0B).
    fn team_request(&mut self, (me, my_name): (u32, &str), id: u32, msg: &Message) -> Message {
        // Some ids come as text (live: 0x2B00's to_id and team_id).
        let int = |k: &str| msg.get(k).and_then(|v| v.as_u32().or_else(|| v.as_str()?.trim().parse().ok())).unwrap_or(0);
        let fail = |reply: u32, code: u32| Message::reply(reply + 1).with("error_code", Value::U32(code));
        let mine = self.teams.of(me).cloned();
        let my_authority = mine.as_ref().and_then(|t| t.authority(me)).unwrap_or(MEMBER);
        match id {
            // Form Team {team_name} -> 0x2B0F {team_name}; 409 the name is taken, 808 bad characters.
            0x2AF9 => {
                let name = msg.get("team_name").and_then(Value::as_str).unwrap_or_default();
                if mine.is_some() {
                    return fail(0x2B0F, 0);
                }
                let created = jst_now().format("%Y-%m-%d %H:%M:%S").to_string();
                match self.teams.form((me, my_name), &name, created) {
                    Ok(_) => Message::reply(0x2B0F).with("team_name", Value::text(name.trim())),
                    Err(code) => fail(0x2B0F, code),
                }
            }
            // Invite {to_id} -> 0x2B19; the player gets 0x2AFF on the bell. 106 "This player cannot receive another
            // request." when they are in a team, invited already or ignore the inviter; any other code "A transmission error has occurred.".
            0x2AFE => {
                let to = int("to_id");
                let Some(team) = mine.filter(|_| my_authority >= SUBLEADER) else { return fail(0x2B19, 0) };
                if self.teams.of(to).is_some() || self.teams.invites.contains_key(&to) || self.social.ignores(to, me) {
                    return fail(0x2B19, REQUEST_WAITING);
                }
                if !self.is_online(to) {
                    return fail(0x2B19, NOT_ONLINE);
                }
                self.teams.invites.insert(to, (me, team.id));
                let invite = Message::reply(0x2AFF)
                    .with("from_id", Value::U32(me))
                    .with("from_name", Value::text(my_name))
                    .with("team_id", Value::U32(team.id))
                    .with("team_name", Value::text(&team.name));
                self.push(to, &invite);
                Message::reply(0x2B19)
            }
            // The inviter cancels -> 0x2B1F; the invited player gets 0x2B03.
            0x2B02 => {
                let invited: Vec<u32> = self.teams.invites.iter().filter(|(_, (from, _))| *from == me).map(|(&to, _)| to).collect();
                for to in invited {
                    self.teams.invites.remove(&to);
                    self.push(to, &Message::reply(0x2B03));
                }
                Message::reply(0x2B1F)
            }
            // The answer {to_id: the inviter, team_id, answer: 2 yes, 1 no} -> 0x2B1D; the inviter gets 0x2B01
            // {answer}, and with a yes the members 0x2B08 {member_name}.
            0x2B00 => {
                let Some((from, team_id)) = self.teams.invites.remove(&me) else { return fail(0x2B1D, 0) };
                let answer = int("answer");
                let joined = answer == ACCEPTED && mine.is_none() && self.teams.get(team_id).is_some();
                self.push(from, &Message::reply(0x2B01).with("answer", Value::U32(if joined { ACCEPTED } else { answer })));
                if joined {
                    self.teams.join(team_id, (me, my_name));
                    let members = self.teams.get(team_id).map(|t| t.ids()).unwrap_or_default();
                    self.tell_team(&members, Some(me), &Message::reply(0x2B08).with("member_name", Value::text(my_name)));
                }
                Message::reply(0x2B1D)
            }
            // Disband (the leader) -> 0x2B11; the others get 0x2B07 {team_name}.
            0x2AFA => {
                let Some(team) = mine.filter(|_| my_authority == LEADER) else { return fail(0x2B11, 0) };
                self.teams.disband(team.id);
                self.tell_team(&team.ids(), Some(me), &Message::reply(0x2B07).with("team_name", Value::text(&team.name)));
                Message::reply(0x2B11)
            }
            // Kick {to_id} (someone of lower authority) -> 0x2B25; everyone, the one kicked too, gets 0x2B0A.
            0x2B05 => {
                let to = int("to_id");
                let Some(team) = mine.filter(|t| t.authority(to).is_some_and(|a| a < my_authority)) else { return fail(0x2B25, 0) };
                let kicked = team.member(to).map(|m| m.name.clone()).unwrap_or_default();
                self.teams.remove(to);
                let push = Message::reply(0x2B0A).with("admin_name", Value::text(my_name)).with("member_name", Value::text(&kicked));
                self.tell_team(&team.ids(), Some(me), &push);
                Message::reply(0x2B25)
            }
            // Leave (not the leader) -> 0x2B23; the others get 0x2B09 {member_name}.
            0x2B04 => {
                let Some(team) = mine.filter(|_| my_authority != LEADER) else { return fail(0x2B23, 0) };
                self.teams.remove(me);
                self.tell_team(&team.ids(), Some(me), &Message::reply(0x2B09).with("member_name", Value::text(my_name)));
                Message::reply(0x2B23)
            }
            // Authority {to_id, authority: 1 subleader, 0 member, 2 the leadership} (the leader) -> 0x2B27; everyone
            // gets 0x2B0B {authority, to_name}. Handing over the leadership makes the old leader a member (**guess**).
            0x2B06 => {
                let (to, authority) = (int("to_id"), int("authority"));
                let Some(team) = mine.filter(|t| my_authority == LEADER && to != me && t.member(to).is_some()) else {
                    return fail(0x2B27, 0);
                };
                if authority > LEADER {
                    return fail(0x2B27, 0);
                }
                self.teams.set_authority(team.id, to, authority);
                if authority == LEADER {
                    self.teams.set_authority(team.id, me, MEMBER);
                }
                let name = team.member(to).map(|m| m.name.clone()).unwrap_or_default();
                let push = Message::reply(0x2B0B).with("authority", Value::U32(authority)).with("to_name", Value::text(&name));
                self.tell_team(&team.ids(), Some(me), &push);
                Message::reply(0x2B27)
            }
            _ => fail(id, 0),
        }
    }

    /// 0x2580 {mail_type, title, body, to_id} (0x4AE8E0): 0x2584 {mail_id}, the mail kept for its recipient, who gets
    /// 0x2581 if online (flag 0x1000, the bell's mail icon); or 0x2585 {error_code}: 301 "There are no Players with this
    /// name.", 700 "A transmission error has occurred.". Team mail (mail_type 3, no to_id) goes to every other member.
    fn send_mail(&mut self, from: (u32, String), kind: u32, to_id: u32, title: &str, body: &str) -> Message {
        let refuse = |code: u32| Message::reply(0x2585).with("error_code", Value::U32(code));
        let recipients: Vec<(u32, String)> = match kind {
            MAIL_TO_PLAYER => vec![(to_id, self.social.name(to_id))],
            MAIL_TO_TEAM => match self.teams.of(from.0) {
                Some(t) => t.members.iter().filter(|m| m.id != from.0).map(|m| (m.id, m.name.clone())).collect(),
                None => return refuse(700),
            },
            _ => return refuse(700),
        };
        if recipients.iter().any(|(_, name)| name.is_empty()) {
            return refuse(301);
        }
        // A full mailbox takes no more from players (#39): the host's own mail still arrives.
        let recipients: Vec<_> = recipients.into_iter().filter(|(id, _)| self.mail.count(*id) < crate::mail::MAX_WAITING).collect();
        if recipients.is_empty() {
            return refuse(700);
        }
        let team = self.teams.of(from.0).filter(|_| kind == MAIL_TO_TEAM).map(|t| (t.id, t.name.clone())).unwrap_or_default();
        let sent = jst_now().format("%Y-%m-%d %H:%M:%S").to_string();
        let mut mail_id = 0;
        for to in recipients {
            let to_id = to.0;
            let mail = Mail { kind, from: from.clone(), to, title: title.into(), body: body.into(), sent: sent.clone(), team: team.clone(), ..Mail::default() };
            let id = self.mail.post(mail);
            mail_id = if mail_id == 0 { id } else { mail_id };
            self.push(to_id, &Message::reply(0x2581));
        }
        Message::reply(0x2584).with("mail_id", Value::U32(mail_id))
    }

    /// A snapshot for preparing the host's BP gift on a copy, told to every player by D-Mail from "Host". The game
    /// has no message that opens its BOOSTERPASS result unasked (that box belongs to the window the player opened),
    /// but `0x2581` lights the bell's mail icon from the global dispatcher (`0x4F5565`: only the connection's flag
    /// `0x1000`, no fields, no window), so it is safe on any screen, a duel included.
    pub(crate) fn bp_mail(&self) -> Mailbox { self.mail.clone() }

    /// Publishes an already committed grant: the mailbox and balance become visible together under the hub lock.
    pub(crate) fn publish_bp(&mut self, mail: Mailbox, players: &[(u32, String)], total: u32) {
        self.mail = mail;
        self.push_bp(&players.iter().map(|(id, _)| *id).collect::<Vec<_>>(), total);
        for (id, _) in players { self.push(*id, &Message::reply(0x2581)); }
    }

    /// Publishes an already committed gift and mailbox. Collection pushes are deferred during a duel, trade or rental.
    pub(crate) fn publish_gift(&mut self, mail: Mailbox, player: u32, trunk: Option<&Message>, present: Option<crate::shop::Present>) -> bool {
        self.mail = mail;
        self.push(player, &Message::reply(0x2581));
        if let Some(present) = present {
            let waiting = self.host_presents.entry(player).or_default();
            waiting.push_back(present);
            let count = waiting.len() as u32;
            self.push(player, &Message::reply(0x2774).with("present_count", Value::U32(count)));
        }
        let busy = self.in_scene(player) || self.matches.values().any(|m| m.players.contains(&player));
        match trunk {
            Some(trunk) if !busy => self.push(player, trunk),
            _ => false,
        }
    }

    /// The next gift of the host's waiting for a player's PresentWindow.
    pub fn next_host_present(&mut self, player_id: u32) -> Option<crate::shop::Present> {
        let waiting = self.host_presents.get_mut(&player_id)?;
        let next = waiting.pop_front();
        if waiting.is_empty() { self.host_presents.remove(&player_id); }
        next
    }

    /// Makes two players friends (as an accepted request does).
    pub fn befriend(&mut self, (a, a_name): (u32, &str), (b, b_name): (u32, &str)) {
        self.social.seen(a, a_name);
        self.social.seen(b, b_name);
        self.social.befriend(a, b);
        self.count_friends(&[a, b]);
    }

    /// The friend list's size as the players' FRIENDS counter (its largest), for MARITIME PILOT (`crate::titles`).
    fn count_friends(&mut self, players: &[u32]) {
        for &p in players {
            let n = self.social.friends(p).len() as u32;
            self.award_titles_with(p, None, |c| {
                let top = c.entry(crate::titles::FRIENDS.to_string()).or_default();
                *top = (*top).max(n);
            });
        }
    }

    /// A player's friends, with their names.
    pub fn friends_of(&self, player_id: u32) -> Vec<(u32, String)> {
        self.social.friends(player_id).into_iter().map(|id| (id, self.social.name(id))).collect()
    }

    pub(crate) fn is_online(&self, player_id: u32) -> bool {
        self.online.values().any(|o| o.player_id == player_id)
    }

    /// The friend list 0x251C and ignore list 0x252A a player logs in with.
    fn social_lists(&self, player_id: u32) -> [Message; 2] {
        let online = |id| self.is_online(id);
        [self.social.friend_list(player_id, online), self.social.ignore_list(player_id, online)]
    }

    /// A player came or went: their online friends get their friend list again, with the new login_flag.
    fn tell_friends(&self, player_id: u32) {
        for friend in self.social.friends(player_id) {
            self.push(friend, &self.social.friend_list(friend, |id| self.is_online(id)));
        }
    }

    /// 0x24B9 {to_id}: a friend request, pushed to that player as 0x24BA {from_id, from_name} (their bell's
    /// notification) -> 0x251E; 0x251F {error_code} when they are not online or a request already waits for them.
    fn ask_friend(&mut self, me: u32, to: u32) -> Message {
        let error = |code| Message::reply(0x251F).with("error_code", Value::U32(code));
        if !self.is_online(to) {
            return error(NOT_ONLINE);
        }
        // Someone who ignores the player gets no request from them, told as for any other request that can't wait (#112).
        if self.social.requests.contains_key(&to) || self.social.are_friends(me, to) || to == me || self.social.ignores(to, me) {
            return error(REQUEST_WAITING);
        }
        self.social.requests.insert(to, me);
        let ask = Message::reply(0x24BA).with("from_id", Value::U32(me)).with("from_name", Value::text(&self.social.name(me)));
        self.push(to, &ask);
        Message::reply(0x251E)
    }

    /// 0x24BB {to_id, answer}: the answer to `from`'s request -> 0x2522 {answer, friend_id, friend_name}, and `from`'s
    /// waiting dialog gets 0x24BC with this player as the friend; answer 2 makes them friends. 0x2523 when no request
    /// waits (it was withdrawn).
    fn answer_friend(&mut self, me: u32, from: u32, answer: u32) -> Message {
        if self.social.requests.get(&me) != Some(&from) {
            return Message::reply(0x2523).with("error_code", Value::U32(0));
        }
        self.social.requests.remove(&me);
        if answer == ACCEPTED {
            self.social.befriend(me, from);
            self.count_friends(&[me, from]);
        }
        let told = |reply, friend: u32| {
            Message::reply(reply)
                .with("answer", Value::U32(answer))
                .with("friend_id", Value::U32(friend))
                .with("friend_name", Value::text(&self.social.name(friend)))
        };
        self.push(from, &told(0x24BC, me));
        told(0x2522, from)
    }

    /// 0x24BD: the player's waiting request is withdrawn -> 0x2524; the player asked gets 0x24BE (their dialog says so).
    fn withdraw_friend_request(&mut self, me: u32) -> Message {
        let asked: Vec<u32> = self.social.requests.iter().filter(|(_, from)| **from == me).map(|(to, _)| *to).collect();
        for to in asked {
            self.social.requests.remove(&to);
            self.push(to, &Message::reply(0x24BE).with("from_id", Value::U32(me)));
        }
        Message::reply(0x2524)
    }

    /// 0x24BF {to_id}: the friendship ends -> 0x2528 {to_id}, and the other player gets 0x2528 {to_id: this player}.
    fn unfriend(&mut self, me: u32, other: u32) -> Message {
        self.social.unfriend(me, other);
        self.push(other, &Message::reply(0x2528).with("to_id", Value::U32(me)));
        Message::reply(0x2528).with("to_id", Value::U32(other))
    }

    /// 0x24C2 / 0x24C3 {to_id}: onto the ignore list -> 0x252C {to_id, to_name}, or off it -> 0x252E {to_id}.
    fn ignore(&mut self, me: u32, other: u32, add: bool) -> Message {
        self.social.ignore(me, other, add);
        let reply = if add { 0x252C } else { 0x252E };
        let m = Message::reply(reply).with("to_id", Value::U32(other));
        if add { m.with("to_name", Value::text(&self.social.name(other))) } else { m }
    }

    /// `player_id`'s deck was refused at Select Deck for the matched duel `duel_id`: their client leaves for the map and
    /// never reaches the duel server, so the opponent is sent out too (`duel_cancelled`) and the match is over, won by
    /// the opponent (an event's round goes on). Nothing is counted in their records.
    pub fn refuse_deck(&mut self, duel_id: u32, player_id: u32) {
        let Some(m) = self.matches.get(&duel_id).filter(|m| m.players.contains(&player_id)) else { return };
        let others: Vec<u32> = m.players.iter().copied().filter(|&p| p != player_id).collect();
        for &p in &others { self.push(p, &duel_cancelled(p)); }
        // A tag duel among people ends for all of them, and everyone hears whose deck it was.
        if m.tag.is_some() {
            let who = self.front_of(player_id).map_or_else(|| "A player".into(), |(name, _)| name);
            for &p in &others { self.push(p, &chat_note("Server", &format!("The tag duel is off: {who}'s deck can't be used for it."))); }
        }
        self.end_match(duel_id, others.first().copied());
    }

    /// A duel between players is over (with its winner, if it had one): its match and table go, and an event's round
    /// goes on.
    pub fn end_match(&mut self, duel_id: u32, winner: Option<u32>) {
        self.matches.remove(&duel_id);
        self.tables.remove(&duel_id);
        self.tag_lobby_again(duel_id);
        if !self.ended.contains(&duel_id) {
            self.ended.push_back(duel_id);
            if self.ended.len() > 4096 {
                self.ended.pop_front();
            }
        }
        let Some(at) = self.events.iter().position(|e| e.round.iter().any(|(d, _)| *d == duel_id)) else { return };
        let event = &mut self.events[at];
        let Some(i) = event.round.iter().position(|(d, _)| *d == duel_id) else { return };
        let (_, players) = event.round.remove(i);
        // The loser is out; without a winner (nobody started) both are.
        event.alive.retain(|p| !players.contains(p) || Some(*p) == winner);
        if let Some(w) = winner {
            event.advance(w);
            event.second = players.into_iter().find(|p| *p != w);
        }
        if event.round.is_empty() {
            self.next_round(at, false);
        } else {
            self.save_events();
        }
    }

    /// The duels hosted now (Create Duel, waiting for a challenger).
    pub fn hosted_duels(&self) -> usize {
        self.hosts.len()
    }

    /// Whether the match of this duel is over (its table is gone for good).
    pub fn ended(&self, duel_id: u32) -> bool {
        self.ended.contains(&duel_id)
    }

    /// The player's match ended before its janken (the other player left, or never connected): [`duel_cancelled`],
    /// which the pre-janken screen answers with its dialog and the map (nothing is counted).
    pub fn cancel_for(&self, player_id: u32) {
        self.push(player_id, &duel_cancelled(player_id));
    }

    /// The opponent left the match at the janken or the turn order choice: `winner` gets [`duel_left`], which takes it
    /// off that screen, with the records as they were.
    pub fn left_at_janken(&self, winner: u32, loser: u32) {
        let record = self.records.get(&(winner, loser)).copied().unwrap_or_default();
        self.push(winner, &duel_left(winner, record));
    }

    /// Whether a duel between players counts for an event: an official one, a player's, or the Championship.
    pub fn is_event_duel(&self, duel_id: u32) -> bool {
        self.matches.get(&duel_id).is_some_and(|m| m.event.is_some()) || self.events.iter().any(|e| e.round.iter().any(|(d, _)| *d == duel_id))
    }

    /// The two players of a match not yet over (tests).
    pub fn match_players(&self, duel_id: u32) -> Option<[u32; 2]> {
        self.matches.get(&duel_id).and_then(|m| m.players.clone().try_into().ok())
    }

    /// The duels of an event's round under way (tests).
    pub fn event_duels(&self, event_id: u32) -> Vec<u32> {
        self.events.iter().find(|e| e.id == event_id).map(|e| e.round.iter().map(|(d, _)| *d).collect()).unwrap_or_default()
    }

    /// A duel of an event's round has begun (a player sat at its table): the lobby's status goes to "Duel in Progress".
    pub fn duel_began(&mut self, duel_id: u32) {
        let Some(at) = self.events.iter().position(|e| e.round.iter().any(|(d, _)| *d == duel_id)) else { return };
        if !self.events[at].dueling {
            self.events[at].dueling = true;
            self.refresh_lobby(at, &[6]);
        }
    }

    /// Tells an event's players to ask the lobby again (`0x32D4 {flag}`, `0x4CC5B0`): 2 the entries and phase blocks,
    /// 3 the bracket, 4 the timer, 5 the counts, 6 the state.
    fn refresh_lobby(&self, at: usize, flags: &[u32]) {
        for p in self.events[at].players() {
            for flag in flags {
                self.push(p, &Message::reply(0x32D4).with("flag", Value::U32(*flag)));
            }
        }
    }

    /// An entry or a leaving while the event is open: the others' lobbies ask for the entries, the bracket and the counts
    /// again.
    fn refresh_others(&self, at: usize, me: u32) {
        for p in self.events[at].players().into_iter().filter(|p| *p != me) {
            for flag in [2, 3, 5] {
                self.push(p, &Message::reply(0x32D4).with("flag", Value::U32(flag)));
            }
        }
    }

    /// The round banner (`0x32D3 {round, total_round, status}`: 1 "Starting ...", 0 "... has now finished"; the lobby
    /// reads `total_round` as the round's name, see `Event::round_label`).
    fn round_banner(&self, at: usize, starting: bool) {
        let event = &self.events[at];
        let label = Value::U32(event.round_label());
        let banner = Message::reply(0x32D3)
            .with("round", label.clone())
            .with("total_round", label)
            .with("status", Value::U32(starting as u32));
        for p in event.players() {
            self.push(p, &banner);
        }
    }

    /// A round is over, or the event has just started: the winner if one player is left, else the next round after
    /// the wait (the lobby shows "Match-ups coming up" and the timer `0x3301` meanwhile; `immediate` skips it).
    fn next_round(&mut self, at: usize, immediate: bool) {
        let alive = self.events[at].alive.clone();
        if self.events[at].round_number > 0 && self.events[at].played {
            self.round_banner(at, false);
        }
        if self.events[at].champ.is_some() {
            self.champ_award(at);
        }
        if alive.len() <= 1 {
            self.finish_event(at);
            return;
        }
        if self.events[at].round_number > 0 && !immediate && !self.round_delay.is_zero() {
            let event = &mut self.events[at];
            event.waiting = true;
            event.dueling = false;
            event.next_at = Some(std::time::Instant::now() + self.round_delay);
            for p in self.events[at].players() {
                self.push(p, &Message::reply(0x3301).with("timer", Value::U32(self.round_delay.as_secs() as u32)));
            }
            self.refresh_lobby(at, &[6, 5, 3]);
            return;
        }
        self.start_round(at);
    }

    /// Pairs an event's players still in for the next round, each pair getting the match push 0x1978 as the matching
    /// agent does (TournamentScene's 0x4CC60C reads it the same way), the last one without a partner going through.
    /// The lobby is told: the round's banner, the bracket, the state.
    fn start_round(&mut self, at: usize) {
        if self.events[at].champ.is_some() {
            return self.start_champ_round(at);
        }
        let alive = self.events[at].alive.clone();
        self.events[at].round_number += 1;
        self.events[at].dueling = false;
        let event = self.events[at].clone();
        let rule: Vec<(String, Value)> = [
            ("match_type", "match_type"),
            ("regulation_id", "regulation_id"),
            ("lp_start", "duel_lp_start"),
            ("surrender", "duel_surrender"),
            ("time_turn", "duel_time_turn"),
            ("time_total", "duel_time_total"),
        ]
        .into_iter()
        .map(|(k, from)| (k.to_string(), Value::U32(event.int(from))))
        .collect();
        let times = Some((event.int("duel_time_turn"), event.int("duel_time_total"))).filter(|(turn, _)| *turn > 0);
        let mut round = vec![];
        for pair in alive.chunks(2) {
            let [a, b] = pair else {
                // The one without a partner goes through.
                self.events[at].advance(pair[0]);
                continue;
            };
            let records = [*a, *b].map(|p| self.online.values().find(|o| o.player_id == p).map(|o| o.record.clone()));
            let [Some(ra), Some(rb)] = records else {
                // A player gone forfeits; the other goes through.
                let (gone, stays) = if records[0].is_none() { (*a, *b) } else { (*b, *a) };
                self.events[at].alive.retain(|p| *p != gone);
                self.events[at].advance(stays);
                continue;
            };
            self.last_duel += 1;
            let duel_id = self.last_duel;
            let push = |vs: &Message| {
                let data = rule.iter().fold(Message::record().with("name", Value::text("duelData")), |m, (k, v)| m.with(k, v.clone()));
                Message::reply(0x1978).item(vs.clone().with("name", Value::text("vsPlayerData"))).item(data.with("duel_id", Value::U32(duel_id)))
            };
            self.push(*a, &push(&rb));
            self.push(*b, &push(&ra));
            self.matches.insert(duel_id, Match { players: vec![*a, *b], tag: None, rule: rule.clone(), times, watchable: event.int("duel_watch") != 0, made: std::time::Instant::now(), event: None, cpu: false });
            round.push((duel_id, [*a, *b]));
        }
        self.events[at].round = round;
        if self.events[at].round.is_empty() {
            self.next_round(at, true);
            return;
        }
        self.round_banner(at, true);
        self.refresh_lobby(at, &[6, 5, 2, 3]);
        self.save_events();
    }

    /// The last player is left: the winner and the runner-up (`0x3307`), and the lobby's final state.
    fn finish_event(&mut self, at: usize) {
        self.events[at].status = crate::events::FINISHED;
        self.events[at].round = vec![];
        let event = &self.events[at];
        let (winner, second) = (event.alive.first().copied().unwrap_or(0), event.second.unwrap_or(0));
        let push = Message::reply(0x3307)
            .with("winner", Value::U32(winner))
            .with("winner_name", Value::text(&event.name(winner)))
            .with("second", Value::U32(second))
            .with("second_name", Value::text(&event.name(second)));
        for p in event.players() {
            self.push(p, &push);
        }
        self.refresh_lobby(at, &[6, 5, 3]);
        self.save_events();
        if self.events[at].champ.is_some() {
            self.champ_finished(at);
        }
    }

    /// The user event requests (UserEventScene 0x4D9BB0, the lobby 0x4CBD70). Each reply's error twin is the id after
    /// it, with an error_code.
    fn event_request(&mut self, (me, my_name): (u32, &str), id: u32, msg: &Message) -> Message {
        use crate::events::{Event, OPEN, RUNNING};
        let int = |k: &str| msg.get(k).and_then(|v| v.as_u32().or_else(|| v.as_str()?.trim().parse().ok())).unwrap_or(0);
        let fail = |reply: u32, code: u32| Message::reply(reply + 1).with("error_code", Value::U32(code));
        let event_id = int("event_id");
        // A Championship still waiting for its draw has no bracket yet (#17): its lobby answers from the schedule.
        if self.championships.by_event(event_id).is_some() && !self.events.iter().any(|e| e.id == event_id) {
            return self.champ_waiting(me, id, event_id, int("start_index"));
        }
        let hosted = self.events.iter().find(|e| e.host.0 == me && e.status != crate::events::FINISHED && e.champ.is_none()).map(|e| e.id);
        match id {
            // The player's own event: remain 1 keeps its id (and turns Create off).
            0x339A => Message::reply(0x33FE).with("remain", Value::U32(hosted.is_some() as u32)).with("event_id", Value::U32(hosted.unwrap_or(0))),
            // May the player create one: 0, or bit 8 "already in another event" (0x3E88).
            0x339B => {
                let busy = self.events.iter().any(|e| e.status != crate::events::FINISHED && e.entrants.iter().any(|(p, _)| *p == me))
                    || self.champ_busy(me);
                Message::reply(0x3400).with("create_status", Value::U32(if busy { 8 } else { 0 }))
            }
            // The Create form -> 0x33F4 {event_id}; the client then enters it (0x1784, 0x3397).
            0x3390 => {
                // One unfinished event per host (the client turns Create off for them, 0x339A), and a limit overall.
                if hosted.is_some() || self.events.iter().filter(|e| e.status != crate::events::FINISHED && e.champ.is_none()).count() >= MAX_EVENTS {
                    return fail(0x33F4, 0);
                }
                let fields = clip_fields(msg.fields.iter().chain(msg.items.first().map(|i| &i.fields).into_iter().flatten()).filter(|(k, _)| k != "request").cloned());
                // User event ids start above the built-in ones (Create Duel and NPC duels 1, Auto Duel 2).
                self.last_event = self.last_event.max(FIRST_USER_EVENT - 1) + 1;
                self.events.push(Event::new(self.last_event, (me, my_name.into()), fields));
                self.save_events();
                Message::reply(0x33F4).with("event_id", Value::U32(self.last_event))
            }
            // An entry -> 0x33FA; the others get 0x3399 {entry_name, entry_type 1}.
            0x3397 => {
                let Some(event) = self.events.iter_mut().find(|e| e.id == event_id && e.status == OPEN) else { return fail(0x33FA, 0) };
                if event.entrants.iter().any(|(p, _)| *p == me) {
                    return Message::reply(0x33FA);
                }
                if event.entrants.len() >= event.capacity() {
                    return fail(0x33FA, 0);
                }
                event.entrants.push((me, my_name.into()));
                let others: Vec<u32> = event.entrants.iter().map(|(p, _)| *p).filter(|&p| p != me).collect();
                let push = Message::reply(0x3399).with("entry_name", Value::text(my_name)).with("entry_type", Value::U32(1));
                for p in others {
                    self.push(p, &push);
                }
                if let Some(at) = self.events.iter().position(|e| e.id == event_id) {
                    self.refresh_others(at, me);
                }
                self.save_events();
                Message::reply(0x33FA)
            }
            // Leaving (not the host) -> 0x178F; the others get 0x3399 {entry_type 2}.
            0x178E => {
                // Leaving an official event's lobby: no longer waiting for an opponent (the score stays).
                if self.official.get(event_id).is_some() {
                    self.waiting.retain(|w| w.player_id != me);
                    return Message::reply(0x178F);
                }
                let Some(event) = self.events.iter_mut().find(|e| e.id == event_id && e.champ.is_none()) else { return Message::reply(0x178F) };
                if event.host.0 == me {
                    return fail(0x178F, 0);
                }
                event.entrants.retain(|(p, _)| *p != me);
                event.alive.retain(|p| *p != me);
                let others: Vec<u32> = event.entrants.iter().map(|(p, _)| *p).collect();
                let push = Message::reply(0x3399).with("entry_name", Value::text(my_name)).with("entry_type", Value::U32(2));
                for p in others {
                    self.push(p, &push);
                }
                if let Some(at) = self.events.iter().position(|e| e.id == event_id) {
                    self.refresh_others(at, me);
                }
                self.save_events();
                Message::reply(0x178F)
            }
            // The host cancels -> 0x33F6; the others get 0x3394 and leave the lobby.
            0x3393 => {
                let Some(at) = self.events.iter().position(|e| e.id == event_id && e.host.0 == me) else { return fail(0x33F6, 0) };
                let event = self.events.remove(at);
                for (p, _) in event.entrants.iter().filter(|(p, _)| *p != me) {
                    self.push(*p, &Message::reply(0x3394));
                }
                self.save_events();
                Message::reply(0x33F6)
            }
            // The host starts it (two players at least) -> 0x33F8; everyone gets 0x3396, then the first round's pairs
            // their match pushes.
            0x3395 => {
                let Some(at) = self.events.iter().position(|e| e.id == event_id && e.host.0 == me && e.status == OPEN) else { return fail(0x33F8, 0) };
                if self.events[at].entrants.len() < 2 {
                    return fail(0x33F8, 0);
                }
                let event = &mut self.events[at];
                event.status = RUNNING;
                event.alive = event.entrants.iter().map(|(p, _)| *p).collect();
                event.slots = event.entrants.clone();
                event.wins.clear();
                for p in event.alive.clone() {
                    self.push(p, &Message::reply(0x3396));
                }
                self.next_round(at, true);
                Message::reply(0x33F8)
            }
            // The lobby: the event (official 0, its name, the host), the entries, and the official tournament's data,
            // which a user event doesn't use.
            // The lobby's event (0x4CBD70: official 0, the host's player_id), which its Event Menu (the menu bar's duel
            // button) also shows: the list row's fields.
            0x177F if self.official.get(event_id).is_some() => self.official_lobby(event_id, me),
            0x177F if self.championships.by_event(event_id).is_some() => self.champ_row(event_id),
            0x177F => match self.events.iter().find(|e| e.id == event_id) {
                Some(e) => Message::reply(0x1780).item(e.row().with("official", Value::U32(0))),
                None => fail(0x1780, 0),
            },
            // The entries (0x4D13F0): the seats of the bracket, each with what 0x4CEBE0 shows of them (name, face).
            0x32CA => {
                let Some(event) = self.events.iter().find(|e| e.id == event_id) else { return Message::reply(0x32FD).with("total_num", Value::U32(0)) };
                let seats = event.seated();
                let list = Message::reply(0x32FD).with("total_num", Value::U32(seats.len() as u32));
                seats.iter().skip(int("start_index") as usize).fold(list, |m, (p, name)| {
                    let face = self.seat_face(*p);
                    let field = |k: &str| face.as_ref().and_then(|r| r.get(k).cloned());
                    let item = Message::record().with("player_id", Value::U32(*p)).with("player_name", Value::text(name)).with("remain", Value::U32(event.remain(*p)));
                    let item = field("avatar1").into_iter().fold(item, |i, a| i.with("avatar1", a));
                    m.item(field("country").into_iter().fold(item, |i, c| i.with("country", c)))
                })
            }
            // The lobby's state (0x4CC5B0): the tournament (0x32FB), its timer (0x3301), the counts (0x3303) and the
            // blocks (0x3305). A user event has no official tournament data.
            0x32C9 => {
                let event = self.events.iter().find(|e| e.id == event_id);
                let winner = event.and_then(|e| e.winner());
                let second = event.filter(|_| winner.is_some()).and_then(|e| e.second);
                let name = |p: Option<u32>| p.and_then(|p| event.map(|e| e.name(p))).unwrap_or_default();
                // status is the lobby's own state (+0x2F8): above 1 the event has begun and the host's Start/Cancel go
                // (0x4CE670); 0 open, 6 "Prepare to Duel", 7 "Duel in Progress", 8 "Event Completed". `total_round` is the
                // round's name (0x3BCD + n, see Event::round_label), shown beside the status.
                let label = event.map_or(0, |e| e.lobby_round());
                let tournament = event.and_then(|e| e.champ).map(|t| {
                    [("tournament_id", crate::championship::FINAL_ID), ("championship_id", t.championship), ("year", t.year), ("season", t.season)]
                });
                let reply = Message::reply(0x32FB)
                    .with("event_id", Value::U32(event_id))
                    .with("status", Value::U32(event.map_or(0, |e| e.lobby_status())))
                    .with("phase", Value::U32(tournament.is_some() as u32))
                    .with("round", Value::U32(label))
                    .with("total_round", Value::U32(label))
                    .with("winner", Value::U32(winner.unwrap_or(0)))
                    .with("winner_name", Value::text(&name(winner)))
                    .with("second", Value::U32(second.unwrap_or(0)))
                    .with("second_name", Value::text(&name(second)))
                ;
                tournament.into_iter().flatten().fold(reply, |m, (k, v)| m.with(k, Value::U32(v)))
            }
            // The time to the next round (0x3301, shown as the lobby's TIME by 0x4CEAD0).
            0x32CC => {
                let left = self.events.iter().find(|e| e.id == event_id).and_then(|e| e.next_at).map_or(0, |t| t.saturating_duration_since(std::time::Instant::now()).as_secs());
                Message::reply(0x3301).with("timer", Value::U32(left as u32))
            }
            0x32CD => {
                let event = self.events.iter().find(|e| e.id == event_id);
                Message::reply(0x3303)
                    .with("alive_num", Value::U32(event.map_or(0, |e| if e.alive.is_empty() { e.entrants.len() } else { e.alive.len() }) as u32))
                    .with("entry_num", Value::U32(event.map_or(0, |e| e.seated().len()) as u32))
                    .with("watch_num", Value::U32(0))
            }
            // The blocks the round plays in (0x3305, lit on the bracket map by 0x4CF4A0; -1 for none).
            0x32CE => {
                let blocks = self.events.iter().find(|e| e.id == event_id).map_or([u32::MAX; 3], |e| e.phase_blocks());
                let reply = Message::reply(0x3305).with("remain", Value::U32(0));
                ["phase_block1", "phase_block2", "phase_block3"].into_iter().zip(blocks).fold(reply, |m, (k, b)| m.with(k, Value::U32(b)))
            }
            // The bracket map: a flag byte per block (0x49 of them, 0x4D0F40 copies them unchecked and 0x4CF4A0 lights the
            // non-zero ones; the lobby shows block 0 first when its flag is set); without it the lobby crashed (live,
            // NULL at 0x4D10A9).
            0x32D5 => Message::reply(0x3309).with("map_data", Value::Bin(self.events.iter().find(|e| e.id == event_id).map_or(vec![0; crate::events::MAP_BLOCKS], |e| e.map_data()))),
            // A block of the bracket (0x4D10F0 asks for the one at its index, 0x4CEBE0 draws it): item `block_number`.
            0x32CB => {
                let block = self.events.iter().find(|e| e.id == event_id).and_then(|e| e.block(int("block_index")));
                block.into_iter().fold(Message::reply(0x32FF), |m, b| m.item(b))
            }
            // The event list (search_flag 1 all; the other criteria aren't kept): open and running events.
            0x1789 => {
                let shown: Vec<&Event> = self.events.iter().filter(|e| e.status != crate::events::FINISHED && e.champ.is_none()).collect();
                let page = shown.iter().skip(int("base_point") as usize).take((int("front_num") as usize).max(1));
                page.fold(Message::reply(0x177B).with("result_number", Value::U32(shown.len() as u32)), |m, e| m.item(e.row()))
            }
            _ => fail(id, 0),
        }
    }

    fn leave(&mut self, id: u64) {
        if let Some(o) = self.online.remove(&id) {
            // Friend requests end with them: one they made is withdrawn, one waiting for them fails (they left).
            if !self.is_online(o.player_id) {
                self.withdraw_friend_request(o.player_id);
                if let Some(from) = self.social.requests.remove(&o.player_id) {
                    self.push(from, &Message::reply(0x24C0).with("error_code", Value::U32(NOT_ONLINE)));
                }
                self.tell_friends(o.player_id);
            }
            self.waiting.retain(|w| w.player_id != o.player_id);
            self.leave_tag_room(o.player_id);
            self.hosts.retain(|_, h| h.player_id != o.player_id);
            // A match of theirs whose duel connection never opened (no table) would stay forever, both players shown
            // as duelling and an event's round stuck: it ends, won by the other player, who is sent out as at a
            // refused deck. (One with a table ends through its duel connection closing.)
            // In a tag duel the computer takes their seat instead, while their team has somebody.
            if !self.is_online(o.player_id) {
                self.leave_unseated_tag_duels(o.player_id);
                let stuck: Vec<(u32, u32)> = self
                    .matches
                    .iter()
                    .filter(|(d, m)| m.players.contains(&o.player_id) && !self.seated(d))
                    .flat_map(|(&d, m)| m.players.iter().filter(|&&p| p != o.player_id).map(move |&p| (d, p)))
                    .collect();
                for (duel_id, opponent) in stuck {
                    self.push(opponent, &duel_cancelled(opponent));
                    self.end_match(duel_id, Some(opponent));
                }
            }
            self.teams.invites.retain(|to, (from, _)| *to != o.player_id && *from != o.player_id);
            self.trade_invites.retain(|to, from| *to != o.player_id && *from != o.player_id);
            self.end_trade(o.player_id);
            self.rental_invites.retain(|to, from| *to != o.player_id && *from != o.player_id);
            self.end_rental_scene(o.player_id);
            let withdrawn: Vec<(u32, u32)> = self.hosts.iter().filter(|(_, h)| h.offer == Some(o.player_id)).map(|(&d, h)| (d, h.player_id)).collect();
            for (duel_id, host) in withdrawn {
                self.withdraw(duel_id, host);
            }
        }
    }

    /// Stopped-server administration has no live Hub. Refuse unreadable domains rather than deleting around them.
    pub(crate) fn deletion_data(dir: &std::path::Path) -> std::io::Result<Self> {
        for name in ["records.json", "friends.json", "mail.json", "teams.json", "events.json", "rentals.json"] {
            crate::store::read(&dir.join(name))?;
        }
        let mut hub = Self::with_records(&dir.join("records.json"));
        hub.keep_social(&dir.join("friends.json")); hub.keep_mail(&dir.join("mail.json"));
        hub.keep_teams(&dir.join("teams.json")); hub.keep_events(&dir.join("events.json")); hub.keep_rentals(&dir.join("rentals.json"));
        hub.keep_official(dir);
        hub.keep_championships(dir);
        Ok(hub)
    }

    /// Stages `player`'s new name in everything that keeps one; none when nothing does under another name.
    pub(crate) fn prepare_rename(&self, player: u32, name: &str) -> Option<Renaming> {
        let mut events = self.events.clone();
        let mut renamed = false;
        for e in events.iter_mut() {
            renamed |= e.rename(player, name);
        }
        let next = Renaming { player, name: name.into(), social: self.social.renamed(player, name), mail: self.mail.renamed(player, name),
            teams: self.teams.renamed(player, name), rentals: self.rentals.renamed(player, name), events: renamed.then_some(events),
            official: self.official.renamed(player, name), championships: self.championships.renamed(player, name) };
        let changes = next.social.is_some() || next.mail.is_some() || next.teams.is_some() || next.rentals.is_some() || next.events.is_some()
            || next.official.is_some() || next.championships.is_some();
        changes.then_some(next)
    }

    /// Installs a committed new name.
    pub(crate) fn publish_rename(&mut self, next: Renaming) {
        if let Some(s) = next.social { self.social = s }
        if let Some(m) = next.mail { self.mail = m }
        if let Some(t) = next.teams { self.teams = t }
        if let Some(r) = next.rentals { self.rentals = r }
        if let Some(e) = next.events { self.events = e }
        if let Some(o) = next.official { self.official = o }
        if let Some(c) = next.championships { self.championships = c }
    }

    /// A player signs in as `name`: what still names them otherwise is corrected (a game running through a rename goes on
    /// under its old name, and may found a team or enter an event with it).
    fn correct_name(&mut self, player: u32, name: &str) {
        let Some(next) = self.prepare_rename(player, name) else { return };
        let dir = self.records_file.as_deref().and_then(std::path::Path::parent).unwrap_or(std::path::Path::new(""));
        match crate::store::together(dir, || next.persist(self)) {
            Ok(()) => self.publish_rename(next),
            Err(e) => tracing::warn!("player {player}'s new name not saved everywhere: {e}"),
        }
    }

    /// Whether staff deleted this player (their duel may still be ending).
    fn deleted(&self, player_id: u32) -> bool {
        self.directory.as_ref().is_some_and(|d| d.locked().player(player_id).is_none())
    }

    /// Stage domain cleanup without saves, pushes or changes to the live Hub.
    pub(crate) fn prepare_account_deletion(&self, players: &[u32]) -> AccountCleanup {
        let (teams, departures) = self.teams.prepare_forget(players);
        let mut notices = vec![];
        for (id, team) in departures {
            let message = if team.authority(id) == Some(LEADER) { Message::reply(0x2B07).with("team_name", Value::text(&team.name)) }
                else { Message::reply(0x2B09).with("member_name", Value::text(&self.social.name(id))) };
            notices.push((team.ids().into_iter().filter(|p| !players.contains(p)).collect(), message));
        }
        let mut events = self.events.clone();
        events.retain(|e| {
            if !players.contains(&e.host.0) { return true }
            notices.push((e.entrants.iter().map(|(p, _)| *p).filter(|p| !players.contains(p)).collect(), Message::reply(0x3394)));
            false
        });
        for e in events.iter_mut().filter(|e| e.status == crate::events::OPEN) {
            e.entrants.retain(|(p, _)| !players.contains(p)); e.alive.retain(|p| !players.contains(p));
        }
        let mut records = self.records.clone(); records.retain(|(me, _), _| !players.contains(me));
        let mut official = self.official.clone(); official.forget_players(players);
        let mut championships = self.championships.clone(); championships.forget_players(players);
        AccountCleanup { championships, social: self.social.prepare_forget(players), mail: self.mail.prepare_forget(players), teams,
            rentals: self.rentals.prepare_forget(players), records, events, players: players.to_vec(), notices, official }
    }

    /// Deletes a player of account `user_id` with everything kept for them, all or nothing, as staff's deletion does
    /// (`api/player_deletion.rs`).
    fn delete_player(&mut self, accounts: &mut crate::accounts::Directory, user_id: u32, player_id: u32) -> Result<(), String> {
        let mut next = accounts.prepare_delete_player(user_id, player_id)?;
        let cleanup = self.prepare_account_deletion(&[player_id]);
        match self.records_file.as_deref().and_then(std::path::Path::parent) {
            Some(dir) => crate::store::together(dir, || { next.persist()?; cleanup.persist(self, dir) }),
            None => next.persist(),
        }.map_err(|e| format!("not saved: {e}"))?;
        *accounts = next;
        self.publish_account_deletion(cleanup);
        Ok(())
    }

    /// Install committed cleanup and notify surviving team/event members. Never called on transaction failure.
    pub(crate) fn publish_account_deletion(&mut self, next: AccountCleanup) {
        self.social = next.social; self.mail = next.mail; self.teams = next.teams; self.rentals = next.rentals;
        self.records = next.records; self.events = next.events; self.official = next.official; self.championships = next.championships;
        for id in &next.players { self.host_presents.remove(id); self.ratings.remove(id); }
        self.evals.retain(|_, (rater, rated)| !next.players.contains(rater) && !next.players.contains(rated));
        for (players, message) in next.notices { for player in players { self.push(player, &message); } }
    }

    fn persist_records(&self, records: &HashMap<(u32, u32), [u32; 3]>) -> std::io::Result<()> {
        let Some(file) = &self.records_file else { return Ok(()) };
        let mut all: Vec<_> = records.iter().collect(); all.sort();
        let rows: Vec<serde_json::Value> = all.into_iter()
            .map(|((me, them), [w, l, d])| serde_json::json!({ "player_id": me, "opponent": them, "win": w, "lose": l, "draw": d }))
            .collect();
        crate::store::write(file, &serde_json::json!({ "records": rows }))
    }

    /// A challenger's offer is gone: the host's offer dialog closes (0x17C0) and it waits again.
    fn withdraw(&mut self, duel_id: u32, host: u32) {
        if let Some(h) = self.hosts.get_mut(&duel_id) {
            h.offer = None;
        }
        self.push(host, &Message::reply(0x17C0).with("duel_id", Value::U32(duel_id)));
    }

    /// A player search entry with the player's duel: a hosted duel's settings, or the duel they play.
    fn duel_fields(&self, player_id: u32, entry: Message) -> Message {
        if let Some((&duel_id, host)) = self.hosts.iter().find(|(_, h)| h.player_id == player_id) {
            let setting = |k: &str| host.setting(k).and_then(Value::as_u32).unwrap_or(0);
            let entry = ["match_type", "regulation_id", "watch", "party", "level", "lang_mask", "surrender", "lp_start", "time_turn", "time_total"]
                .into_iter()
                .fold(entry, |m, k| m.with(&format!("duel_{k}"), Value::U32(setting(k))));
            return entry
                .with("duel_status", Value::U32(HOSTING))
                .with("duel_id", Value::U32(duel_id))
                .with("duel_password_flag", Value::U32(!host.password().is_empty() as u32));
        }
        // Duelling: PlayerInfoWindow offers Watch when duel_watch isn't 0 (0x4B6510), and shows the rule format.
        match self.in_match(player_id).and_then(|duel_id| Some((duel_id, self.matches.get(&duel_id)?))) {
            Some((duel_id, m)) => {
                let match_type = m.rule.iter().find(|(k, _)| k == "match_type").and_then(|(_, v)| v.as_u32()).unwrap_or(SINGLE_MODE);
                entry
                    .with("duel_status", Value::U32(DUELLING))
                    .with("duel_id", Value::U32(duel_id))
                    .with("duel_watch", Value::U32(m.watchable as u32))
                    .with("duel_match_type", Value::U32(match_type))
            }
            None => entry,
        }
    }

    /// Whether a player is in a duel between players.
    fn in_match(&self, player_id: u32) -> Option<u32> {
        self.matches.iter().find(|(_, m)| m.players.contains(&player_id)).map(|(&d, _)| d)
    }

    /// Queues a player for an automatic match ([`Hub::match_waiting`] pairs them).
    fn wait_for_match(&mut self, me: Waiting) {
        self.waiting.retain(|w| w.player_id != me.player_id);
        self.matches.retain(|_, m| !(m.cpu && m.players[0] == me.player_id));
        self.waiting.push(me);
    }

    /// The banlist an official event's duels are played under (#77: its match rule's `regulation_id`, which the game's
    /// Select Deck and the server's check read; entrants log in with the server's banlist like everyone).
    fn event_regulation(&self, event: Option<u32>) -> Option<u32> {
        event.and_then(|e| self.official.get(e)).and_then(|e| e.regulation).filter(|&r| r > 0)
    }

    /// A new Auto Duel between `other` (waiting first) and `me`: both match pushes (`other`'s first). Two players who take
    /// Both get a Single duel (**guess**).
    fn pair(&mut self, other: Waiting, me: Waiting) -> [(u32, Message); 2] {
        self.last_duel += 1;
        let duel_id = self.last_duel;
        let match_type = match (other.match_type, me.match_type) {
            (EITHER_MODE, EITHER_MODE) => SINGLE_MODE,
            (EITHER_MODE, kind) | (kind, _) => kind,
        };
        let mut rule = vec![("match_type".to_string(), Value::U32(match_type))];
        rule.extend(self.event_regulation(other.event).map(|r| ("regulation_id".to_string(), Value::U32(r))));
        let push = |vs: &Message| {
            let data = rule.iter().fold(Message::record().with("name", Value::text("duelData")), |m, (k, v)| m.with(k, v.clone()));
            Message::reply(0x1978).item(vs.clone().with("name", Value::text("vsPlayerData"))).item(data.with("duel_id", Value::U32(duel_id)))
        };
        let pushes = [(other.player_id, push(&me.record)), (me.player_id, push(&other.record))];
        self.matches.insert(duel_id, Match { players: vec![other.player_id, me.player_id], tag: None, rule, times: None, watchable: true, made: std::time::Instant::now(), event: other.event, cpu: false });
        pushes
    }

    fn set_room(&mut self, id: u64, room: Option<u32>) {
        if let Some(o) = self.online.get_mut(&id) {
            o.room = room;
        }
    }

    fn room_of(&self, id: u64) -> Option<u32> {
        self.online.get(&id).and_then(|o| o.room)
    }

    fn occupancy(&self, room: u32) -> u32 {
        self.online.values().filter(|o| o.room == Some(room)).count() as u32
    }

    /// Sends to everyone in `room` except `except`.
    fn send_room(&self, room: u32, msg: &Message, except: u64) {
        for (_, o) in self.online.iter().filter(|(id, o)| **id != except && o.room == Some(room)) {
            let _ = o.outbox.send(msg.clone());
        }
    }

    /// Tells the online players of an account its new BP: `REVIVAL_BP {revival_bp}`. The original client has no message
    /// that changes its shown BP outside the login, a purchase, a rental and the BOOSTERPASS window (protocol.md, "Where
    /// the client's BP comes from"); Revival's connection DLL applies this one (`tools/mod/bp.h`). The client itself
    /// ignores the id: the global dispatcher's default case returns (`0x4F6057`).
    pub fn push_bp(&self, players: &[u32], bp: u32) {
        let msg = Message::reply(REVIVAL_BP).with("revival_bp", Value::U32(bp));
        for &player in players {
            self.push(player, &msg);
        }
    }

    /// Pushes to a player's front connection; false if they are not online.
    pub fn push(&self, player_id: u32, msg: &Message) -> bool {
        self.send_player(Some(player_id), None, msg)
    }

    /// An online player's name and front connection (an NPC's lines go there, crate::banter).
    /// The player_id of the online player called `name` (ignoring case).
    pub fn online_player_named(&self, name: &str) -> Option<u32> {
        self.online.values().find(|o| o.name.eq_ignore_ascii_case(name.trim())).map(|o| o.player_id)
    }

    pub fn front_of(&self, player_id: u32) -> Option<(String, Outbox)> {
        self.online.values().find(|o| o.player_id == player_id).map(|o| (o.name.clone(), o.outbox.clone()))
    }

    /// Lends the chat of `player_id`'s NPC duel to the front connection (the duel session does, at its start).
    pub fn lend_npc_chat(&mut self, player_id: u32, chat: Arc<crate::llm_voice::NpcChat>) {
        self.npc_chats.insert(player_id, chat);
    }

    /// Lends the chat with `player_id`'s tag partner to the front connection (#97).
    pub fn lend_partner_chat(&mut self, player_id: u32, chat: Arc<crate::llm_voice::NpcChat>) {
        self.npc_partner_chats.insert(player_id, chat);
    }

    /// The player's line in a tag duel's partners' tab reaches their partner (#97), if it speaks with the language model.
    pub fn partner_said(&self, player_id: u32, text: &str) {
        if let Some(chat) = self.npc_partner_chats.get(&player_id) {
            chat.said(text);
        }
    }

    /// Whether the player duels an NPC now (their newest duel's entry names one).
    pub fn npc_dueling(&self, player_id: u32) -> bool {
        self.npc_chats.contains_key(&player_id) || self.duel_entries.get(&player_id).is_some_and(|e| e.npc_id.is_some())
    }

    /// The player's line in the duel's chat window reaches the NPC they duel (#124), if it speaks with the language model.
    /// Returns at once: the model's answer comes later, to the player's outbox.
    pub fn npc_said(&self, player_id: u32, text: &str) {
        if let Some(chat) = self.npc_chats.get(&player_id) {
            chat.said(text);
        }
    }

    /// An online player's game language (0x1F48 lang: 0 Japanese, 1 English, then German, French, Italian, Spanish, Korean,
    /// Chinese).
    pub fn lang_of(&self, player_id: u32) -> Option<u32> {
        self.online.values().find(|o| o.player_id == player_id).map(|o| o.lang)
    }

    /// An online player's appearance (`avatar1`) as others see it.
    pub fn avatar_of(&self, player_id: u32) -> Option<Vec<u8>> {
        let online = self.online.values().find(|o| o.player_id == player_id)?;
        online.record.get("avatar1").and_then(Value::as_bytes).map(<[u8]>::to_vec)
    }

    /// The record others get of `player` (made at login) again, after their Avatar Settings changed it.
    fn refresh(&mut self, player: &Player) {
        let record = self.record(player);
        for o in self.online.values_mut().filter(|o| o.player_id == player.player_id) {
            o.record = record.clone();
        }
    }

    /// Sends to one player by id or name; false if they are not online.
    fn send_player(&self, to_id: Option<u32>, to_name: Option<&str>, msg: &Message) -> bool {
        let target = self.online.values().find(|o| Some(o.player_id) == to_id || Some(o.name.as_str()) == to_name);
        target.is_some_and(|o| o.outbox.send(msg.clone()).is_ok())
    }
}

pub struct FrontSession {
    identity: Option<crate::auth::Identity>,
    tunnel_duel_port: Option<u16>,
    account: Account,
    world: Arc<World>,
    hub: Arc<Mutex<Hub>>,
    outbox: Outbox,
    opened: bool,
    selected: Option<usize>,
    /// Supply deck initialization only with the first trunk after a successful player selection.
    starter_pending: bool,
    /// The banlist this session logged in with (`login_regulation`).
    login_regulation: Option<u32>,
    /// Hub registration once a player is selected.
    online: Option<u64>,
    /// The rule (0x17AC item fields) of each duel this session asked for, by duel_id.
    duels: HashMap<u32, Vec<(String, Value)>>,
    /// The server address this client reached, announced as the duel server's when none is advertised.
    reached_at: Option<std::net::IpAddr>,
    /// The client's own address, which its duel connection must come from too.
    peer: Option<std::net::IpAddr>,
    /// The accounts, where a player's saved settings are kept (none: this session's copy only).
    directory: Option<Arc<Mutex<crate::accounts::Directory>>>,
    /// Bought packs and decks not shown yet, and the last present id given.
    presents: VecDeque<crate::shop::Present>,
    /// A purchase or exchange put cards in the collection that the client's trunk lacks: sent after its last present.
    trunk_due: bool,
    /// The REVIVAL_DECKREASONS this session's game has ([`FrontSession::deck_reasons`]); None until the main screen's
    /// first roster poll: the login's own exchange gets nothing extra.
    told_reasons: Option<Vec<(u32, String)>>,
    /// The present the chat's `gift` command put together, waiting for `gift yes`, and when.
    gift: Option<(std::time::Instant, presents::Offer)>,
    last_present: u32,
    rng: u64,
    /// The client's language, from its login (0x1F48 lang).
    lang: u32,
}

impl Drop for FrontSession {
    fn drop(&mut self) {
        if let Some(id) = self.online {
            self.hub.locked().leave(id);
        }
    }
}

impl FrontSession {
    pub fn new(account: Account, world: Arc<World>, hub: Arc<Mutex<Hub>>, outbox: Outbox) -> FrontSession {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        let mut session = FrontSession {
            identity: None,
            tunnel_duel_port: None,
            account,
            world,
            hub,
            outbox,
            opened: false,
            selected: None,
            starter_pending: false,
            login_regulation: None,
            online: None,
            duels: HashMap::new(),
            reached_at: None,
            peer: None,
            directory: None,
            presents: VecDeque::new(),
            trunk_due: false,
            told_reasons: None,
            gift: None,
            last_present: 0,
            rng: seed | 1,
            lang: ENGLISH,
        };
        session.apply_country();
        session
    }

    /// Gives the account's players their country: the account's own setting, else the one the language implies.
    fn apply_country(&mut self) {
        let country = if self.account.country.is_empty() { country_for_lang(self.lang).to_string() } else { self.account.country.clone() };
        for p in &mut self.account.players {
            p.country.clone_from(&country);
        }
    }

    /// The server address this client connected to.
    /// The address this client connected from.
    pub fn set_peer(&mut self, ip: std::net::IpAddr) {
        self.peer = Some(ip);
    }

    /// Whether this game may not duel because its card versions are not the server's (#60): it loaded another profile
    /// than the one pinned now, or none while one is pinned (`Profiles::current_for`). Says so in the player's chat, and
    /// the caller refuses the request with the reply the client shows for that request. A session with no identity
    /// (tests; the TLS front always has one) is never stale.
    fn stale_game(&self) -> bool {
        let Some(who) = self.identity else { return false };
        if !self.world.game_is_stale(who) { return false }
        tracing::info!("user {}'s game runs another card profile than the server's now; refused", who.user_id);
        let _ = self.outbox.send(chat_note("Server", crate::engine::STALE_GAME_NOTE));
        true
    }

    pub fn set_identity(&mut self, identity: crate::auth::Identity) {
        self.identity = Some(identity);
    }

    pub fn set_tunnel_duel_port(&mut self, port: u16) { self.tunnel_duel_port = Some(port); }

    pub fn set_reached_at(&mut self, ip: std::net::IpAddr) {
        self.reached_at = Some(ip);
    }

    /// The accounts the player's saved settings go to.
    pub fn set_directory(&mut self, directory: Arc<Mutex<crate::accounts::Directory>>) {
        self.directory = Some(directory);
    }

    /// Takes the account's players as the accounts keep them now (a player another session made or deleted), the
    /// selected one still selected if it exists.
    fn refresh_players(&mut self) {
        let Some(fresh) = self.directory.as_ref().and_then(|d| d.locked().account_of(self.account.user_id)) else {
            return;
        };
        let chosen = self.selected.map(|at| self.account.players[at].player_id);
        self.account.players = fresh.players;
        self.apply_country();
        self.selected = chosen.and_then(|id| self.account.players.iter().position(|p| p.player_id == id));
        if self.selected.is_none()
            && let Some(old) = self.online.take()
        {
            self.hub().leave(old);
        }
    }

    /// The banlist this session logged in with: the `login-regulation` setting at its login, kept until the player
    /// logs in again (a change reaches players at their next login, #24).
    fn login_regulation(&mut self) -> u32 {
        if self.login_regulation.is_none() {
            self.login_regulation = Some(self.chosen_regulation());
        }
        self.login_regulation.unwrap_or_default()
    }

    /// The banlist every account logs in with: the server's `login-regulation` (#24). Auto Duel, "Latest Regulation" and
    /// official play use it; a player's own choice is for their NPC duels (`personal_regulation`, #77).
    fn chosen_regulation(&self) -> u32 {
        self.world.settings.now().login_regulation
    }

    /// Whether this account turned the duel's click hints on (`/hints`), as the directory keeps it now.
    pub(crate) fn hints_on(&self) -> bool {
        self.directory.as_ref().and_then(|d| d.locked().account_of(self.account.user_id)).map_or(self.account.hints, |a| a.hints)
    }

    /// The banlist this account chose for its NPC duels (`/banlist`, Edit Deck's Change Regulations through the DLL),
    /// while the server still has it; None: the server's.
    pub(crate) fn personal_regulation(&self) -> Option<u32> {
        let own = self.directory.as_ref().and_then(|d| d.locked().account_of(self.account.user_id)).map_or(self.account.banlist, |a| a.banlist);
        own.filter(|id| self.world.banlist_names().is_empty() || self.world.banlist_names().iter().any(|(known, _)| known == id))
    }

    /// The NPC roster (0x2711, kept by the global dispatcher in slot 4 whenever it arrives, so a push replaces it): each
    /// level's tab, id and needed experience, and the player's own banlist (#77) as `regulation_id`, which the duel's deck
    /// check before the janken reads from the opponent's item (0x4A0E90; none: the login one). The item becomes the
    /// opponent's PlayerData (MainGamen `+0x408`), where the duel's cut-ins read `ace_monster` and `trump_card` (card rows, as
    /// the client's duel cards hold them: 0x5371A0 turns a Konami id into its first row):
    /// the ace's summon and attack (0x505A70, 0x4F8430) and the trump card's activation play their own motions and lines.
    pub(crate) fn npc_roster(&self) -> Message {
        let own = self.personal_regulation();
        self.world.npcs.iter().fold(Message::reply(0x2711), |m, &id| {
            let tab = crate::tag::series(&self.world.npc_series, id);
            let mut item = Message::record().with("npc_type", Value::U32(tab)).with("npc_id", Value::U32(id)).with("need_ex", Value::U32(100 * (id % 3 + 1)));
            if let Some(&(ace, trump)) = self.world.npc_signatures.get(&id) {
                if ace != 0 { item = item.with("ace_monster", Value::U32(ace)) }
                if trump != 0 { item = item.with("trump_card", Value::U32(trump)) }
            }
            m.item(match own { Some(r) => item.with("regulation_id", Value::U32(r)), None => item })
        })
    }

    /// The account's decks that can't be used under `regulation`, each with what is wrong (`deckcheck::explain`), for a
    /// game that found no valid deck (REVIVAL_DECKCHECK): it says only "There are no valid Decks available.".
    fn explain_no_deck(&self, regulation: u32) -> Vec<String> {
        let (_, owned) = self.deck_terms(None);
        let name = self.world.banlist_names().iter().find(|(id, _)| *id == regulation).map_or_else(|| format!("banlist {regulation}"), |(_, n)| n.clone());
        let mut decks: Vec<Deck> = self.starter().into_iter().cloned().collect();
        decks.extend(self.uploaded_decks());
        let mut lines = vec![format!("No deck of yours can be used under {name}:")];
        for deck in decks.iter().take(4) {
            let problems = crate::deckcheck::explain(&self.world, regulation, &owned, deck);
            if let Some(first) = problems.first() {
                let more = if problems.len() > 1 { format!(" (and {} more)", problems.len() - 1) } else { String::new() };
                lines.push(format!("\"{}\": {first}{more}", deck.name));
            }
        }
        if decks.len() > 4 {
            lines.push(format!("...and {} more deck(s). Fix one in Edit Deck, or pick another banlist there (Change Regulations).", decks.len() - 4));
        } else {
            lines.push("Fix one in Edit Deck, or pick another banlist there (Change Regulations).".into());
        }
        lines
    }

    /// What the "There are no valid Decks available." dialog says for each banlist that no deck of the player's passes:
    /// the newest deck or two with their first problem, and how many more there are, as many as fit ([`fit_reasons`]). The game opens the dialog at once from
    /// its own check, so these are told ahead ([`REVIVAL_DECKREASONS`]).
    fn deck_reasons(&self) -> Vec<(u32, String)> {
        let (login, owned) = self.deck_terms(None);
        let mut decks: Vec<Deck> = self.starter().into_iter().cloned().collect();
        decks.extend(self.uploaded_decks());
        let mut lists: Vec<u32> = self.world.banlist_names().iter().map(|(id, _)| *id).chain([login]).collect();
        lists.sort_unstable();
        lists.dedup();
        lists.retain(|&id| !decks.iter().any(|d| crate::deckcheck::check(&self.world, id, &owned, d).is_ok()));
        lists.into_iter().map(|id| {
            if decks.is_empty() { return (id, "You have no deck yet: save one in Edit Deck first.".to_string()) }
            let lines = decks.iter().rev().take(2).filter_map(|deck| {
                let problems = crate::deckcheck::explain(&self.world, id, &owned, deck);
                let more = if problems.len() > 1 { format!(" (and {} more)", problems.len() - 1) } else { String::new() };
                problems.first().map(|first| format!("\"{}\": {first}{more}", deck.name))
            }).collect();
            (id, fit_reasons(lines, decks.len()))
        }).collect()
    }

    /// The push of the reasons above, when they are not the ones this session's game has.
    fn deck_reasons_push(&mut self) -> Option<Message> {
        let reasons = self.deck_reasons();
        if reasons == *self.told_reasons.as_deref().unwrap_or_default() { self.told_reasons = Some(reasons); return None }
        let push = reasons.iter().fold(Message::reply(REVIVAL_DECKREASONS), |m, (id, reason)| {
            m.item(Message::record().with("regulation_id", Value::U32(*id)).with("reason", Value::text(reason)))
        });
        self.told_reasons = Some(reasons);
        Some(push)
    }

    /// The push that tells the connection DLL the account's own banlist (`REVIVAL_BANLIST`; 0: the server's).
    pub(crate) fn banlist_push(&self) -> Message {
        Message::reply(REVIVAL_BANLIST).with("revival_regulation", Value::U32(self.personal_regulation().unwrap_or(0)))
    }

    /// Keeps `chosen` as the account's own banlist (None or the server's: none), and tells the DLL. The lines for the chat.
    pub(crate) fn set_personal_regulation(&mut self, chosen: Option<u32>) -> Result<Vec<String>, String> {
        let server = self.world.settings.now().login_regulation;
        let chosen = chosen.filter(|&id| id != server);
        let directory = self.directory.clone().ok_or("Your banlist can't be saved on this server.")?;
        directory.locked().set_banlist_of(self.account.user_id, chosen).map_err(|e| {
            tracing::warn!("banlist not saved: {e}");
            "Your banlist could not be saved: try again.".to_string()
        })?;
        self.account.banlist = chosen;
        let _ = self.outbox.send(self.banlist_push());
        let _ = self.outbox.send(self.npc_roster());
        let name_of = |id: u32| self.world.banlist_names().iter().find(|(k, _)| *k == id).map_or_else(|| format!("banlist {id}"), |(_, n)| n.clone());
        Ok(vec![
            format!("Your banlist for duels against the computer is now {}.", name_of(chosen.unwrap_or(server))),
            format!("Auto Duel always uses the server's, {}; a room uses the one its host picks.", name_of(server)),
        ])
    }

    /// The regulation a duel is played under (its rule's `regulation_id`; 0 means the login one).
    fn duel_regulation(&self, duel_id: Option<u32>) -> u32 {
        let find = |rule: &[(String, Value)]| rule.iter().find(|(k, _)| k == "regulation_id").and_then(|(_, v)| v.as_u32());
        if let Some(id) = self.world.test_regulation {
            return id;
        }
        let Some(id) = duel_id else { return 0 };
        match self.duels.get(&id) {
            Some(rule) => find(rule),
            None => self.hub().matches.get(&id).and_then(|m| find(&m.rule)),
        }
        .unwrap_or(0)
    }

    /// Whether the selected player may bring `deck` to the duel: sizes, cards owned (with the ones they borrowed) and
    /// the duel's regulation, as the client checks them itself.
    fn check_deck(&self, duel_id: Option<u32>, deck: &Deck) -> Result<(), crate::deckcheck::Refusal> {
        let (regulation, owned) = self.deck_terms(duel_id);
        crate::deckcheck::check(&self.world, regulation, &owned, deck)
    }

    /// What is wrong with `deck` for the duel (`deckcheck::explain`), in the player's words: empty when it passes.
    fn explain_deck(&self, duel_id: Option<u32>, deck: &Deck) -> Vec<String> {
        let (regulation, owned) = self.deck_terms(duel_id);
        crate::deckcheck::explain(&self.world, regulation, &owned, deck)
    }

    /// The banlist a deck is checked against for the duel, and the cards the selected player may use.
    fn deck_terms(&self, duel_id: Option<u32>) -> (u32, std::collections::BTreeMap<u16, u32>) {
        let me = self.player();
        let saved = self.directory.as_ref().and_then(|d| d.locked().player(me.player_id).cloned());
        // Lent cards are the borrower's to play until the rental ends, not the lender's too (#39).
        let (lent, borrowed) = self.hub().rented(me.player_id);
        let owned = crate::trade::usable(&self.world, saved.as_ref().unwrap_or(me), &lent, &borrowed);
        // A duel that names no banlist, or one the client doesn't have, uses the one this player logged in with.
        let login = self.login_regulation.unwrap_or_else(|| self.chosen_regulation());
        let regulation = Some(self.duel_regulation(duel_id)).filter(|id| self.world.regulation(*id).is_some()).unwrap_or(login);
        (regulation, owned)
    }

    /// The one line said when a duel's deck is picked: "Banlist: NAME · anime versions on." for the duel `duel_id` (its
    /// rule's banlist, else the player's login one, when the server knows the game's banlists; the anime part when the
    /// server's anime cards are on). None when neither applies.
    fn start_line(&self, duel_id: Option<u32>) -> Option<String> {
        let (regulation, _) = self.deck_terms(duel_id);
        let banlist = self.world.banlist_names().iter().find(|(id, _)| *id == regulation).map(|(_, name)| {
            let unlimited = if regulation == UNLIMITED_REGULATION { " (any card, three copies each)" } else { "" };
            format!("Banlist: {name}{unlimited}")
        });
        let anime = self.world.settings.now().cards.anime_effects.then(|| "anime versions on".to_string());
        let parts: Vec<String> = banlist.into_iter().chain(anime).collect();
        (!parts.is_empty()).then(|| format!("{}.", parts.join(" · ")))
    }

    /// The decks the selected player's clients uploaded, as the accounts keep them now.
    /// The starter deck, unless the selected player deleted it (the newest account state, as `uploaded_decks`).
    fn starter(&self) -> Option<&Deck> {
        let at = self.selected?;
        let me = &self.account.players[at];
        let deleted = self.directory.as_ref().and_then(|d| d.locked().player(me.player_id).map(|p| p.starter_deleted));
        if deleted.unwrap_or(me.starter_deleted) { None } else { self.world.starter_deck.as_ref() }
    }

    fn uploaded_decks(&self) -> Vec<Deck> {
        let Some(at) = self.selected else { return vec![] };
        let me = &self.account.players[at];
        let saved = self.directory.as_ref().and_then(|d| d.locked().player(me.player_id).map(|p| p.uploaded.clone()));
        saved.unwrap_or_else(|| me.uploaded.clone())
    }

    /// Changes the selected player's uploaded decks, here and in the accounts.
    /// `gone`: a deck the editor deleted, noted for the player's other PCs (`Player::removed_decks`); a name a deck holds
    /// again is no longer noted.
    fn change_uploaded(&mut self, gone: Option<&str>, change: impl Fn(&mut Vec<Deck>)) {
        let Some(at) = self.selected else { return };
        let mut decks = self.uploaded_decks();
        change(&mut decks);
        let starter = self.world.starter_deck.clone();
        let note = |p: &mut Player| { p.uploaded.clone_from(&decks); crate::ydk::note_removed(p, gone, starter.as_ref()) };
        if let Some(d) = &self.directory
            && let Err(why) = d.locked().update_player(self.account.players[at].player_id, note)
        {
            tracing::warn!("uploaded decks not kept: {why}");
            return;
        }
        note(&mut self.account.players[at]);
    }

    /// A deck the player picked at Select Deck or saved in Edit Deck: kept by name (a newer upload replaces it and is
    /// the newest; the oldest goes past [`MAX_KEPT_DECKS`]), unless the starter deck's name (while the player has it)
    /// or an empty deck. The name of the one that went.
    fn keep_deck(&mut self, deck: Deck) -> Option<String> {
        let given = self.starter().is_some_and(|s| deck_name::same(&s.name, &deck.name));
        if deck.name.is_empty() || deck.main.is_empty() || given {
            return None;
        }
        let before = self.uploaded_decks();
        self.change_uploaded(None, |decks| {
            decks.retain(|d| !deck_name::same(&d.name, &deck.name));
            decks.push(deck.clone());
            keep_newest(decks);
        });
        let after = self.uploaded_decks();
        before.into_iter().map(|d| d.name).find(|n| !after.iter().any(|d| deck_name::same(&d.name, n)))
    }

    /// The editor deleted a deck: the server forgets its copy, and the starter deck is no longer listed (#85).
    fn forget_deck(&mut self, name: &str) {
        if self.starter().is_some_and(|s| s.name == name)
            && let Some(at) = self.selected
        {
            if let Some(d) = &self.directory
                && let Err(why) = d.locked().update_player(self.account.players[at].player_id, |p| p.starter_deleted = true)
            {
                tracing::warn!("the starter deck's deletion not kept: {why}");
                return;
            }
            self.account.players[at].starter_deleted = true;
        }
        self.change_uploaded(Some(name), |decks| decks.retain(|d| d.name != name));
    }

    /// Select Player's create 0x1F4A {pindex, pname} (builder 0x4F2D50) -> 0x2262, after which the client lists its
    /// players again; 0x2263 for a slot taken, a name taken, empty or too long, or a full account.
    fn create_player(&mut self, msg: &Message) -> Message {
        let index = msg.get("pindex").and_then(Value::as_u32).unwrap_or(u32::MAX);
        let name = msg.get("pname").and_then(Value::as_str).unwrap_or_default().to_string();
        let made = self.directory.as_ref().map(|d| d.locked().create_player(self.account.user_id, index, &name));
        match made {
            Some(Ok(())) => {
                self.refresh_players();
                Message::reply(0x2262)
            }
            _ => Message::reply(0x2263),
        }
    }

    /// Select Player's delete 0x1F4B {player_id} (builder 0x4F2EB0) -> 0x2264, after which the client lists its players
    /// again; 0x2265 for a player the account doesn't have, its last player, or the leader of a team (who disbands it
    /// first: **guess**, the original's rules are unknown). A member leaves their team.
    fn delete_player(&mut self, msg: &Message) -> Message {
        let Some(id) = msg.get("player_id").and_then(Value::as_u32) else { return Message::reply(0x2265) };
        let Some(d) = self.directory.clone() else { return Message::reply(0x2265) };
        let deleted = {
            // Hub first, then accounts: team authority cannot change between its check and the deletion. The
            // directory checks ownership and the last player against current state, before any side-file cleanup.
            let mut hub = self.hub();
            if hub.teams.of(id).and_then(|t| t.authority(id)).is_some_and(|a| a == LEADER) {
                return Message::reply(0x2265);
            }
            let mut accounts = d.locked();
            hub.delete_player(&mut accounts, self.account.user_id, id)
        };
        match deleted {
            Ok(()) => {
                self.refresh_players();
                Message::reply(0x2264)
            }
            Err(why) => {
                tracing::info!("player {id} not deleted: {why}");
                Message::reply(0x2265)
            }
        }
    }

    /// The player update 0x2CEF (CharMake's Confirm, 0x51C960): {avatar1 (binary), speech00-22, comment00-01,
    /// title} -> 0x2CF5, or 0x2CF6 without a binary avatar1 (as text it would crash the PlayerData loader).
    fn update_player(&mut self, msg: &Message) -> Message {
        let body = msg.items.first().filter(|i| i.get("avatar1").is_some()).unwrap_or(msg);
        let Some(Value::Bin(avatar)) = body.get("avatar1").cloned() else { return Message::reply(0x2CF6) };
        if avatar.len() != AVATAR_BYTES {
            return Message::reply(0x2CF6);
        }
        let text = |k: String| clip(&body.get(&k).and_then(Value::as_str).unwrap_or_default(), MAX_LINE);
        let speeches: Vec<String> = (0..SPEECHES).map(|i| text(format!("speech{i:02}"))).collect();
        let comments: Vec<String> = (0..COMMENTS).map(|i| text(format!("comment{i:02}"))).collect();
        let title = body.get("title").and_then(Value::as_u32).unwrap_or(0);
        let apply = move |p: &mut Player| {
            p.avatar = avatar.clone();
            p.speeches = speeches.clone();
            p.comments = comments.clone();
            p.title = title;
        };
        let Some(at) = self.selected else { return Message::reply(0x2CF6) };
        if let Some(d) = &self.directory
            && let Err(why) = d.locked().update_player(self.account.players[at].player_id, apply.clone())
        {
            tracing::warn!("player settings not saved: {why}");
            return Message::reply(0x2CF6);
        }
        apply(&mut self.account.players[at]);
        let player_id = self.account.players[at].player_id;
        let earned = {
            let mut hub = self.hub();
            hub.refresh(&self.account.players[at]);
            // A new look may earn a title (THE AFRO KAISER).
            !hub.award_titles(player_id, None).is_empty()
        };
        // The new title's bit comes back with the record the client reads next.
        if earned && let Some(p) = self.directory.as_ref().and_then(|d| d.locked().player(player_id).cloned()) {
            self.account.players[at].items = p.items;
        }
        Message::reply(0x2CF5)
    }

    /// A purchase 0x1B68 {sale_id, item_num, end_time} -> 0x1C24 {dpoint}: the BP left (shown as user_bp), or 0x1C25
    /// (shop buy error, "An error occurred." on screen; the host's log says why) for goods not on sale, a count of 0 or
    /// beyond item_max, or too few BP. Each pack's or deck's cards join the player's collection at once and wait as a
    /// present (0x2775) for the client to show.
    fn buy(&mut self, msg: &Message) -> Message {
        let int = |k| msg.get(k).and_then(Value::as_u32).unwrap_or(0);
        let (sale_id, count) = (int("sale_id"), int("item_num"));
        // The booster pack picked in a Special Pack's bonus chooser, -1 or no field without one.
        let bonus = msg.get("ex_pack").and_then(Value::as_u32).filter(|&id| id != u32::MAX);
        match self.purchase(sale_id, count, bonus) {
            Ok(dpoint) => Message::reply(0x1C24).with("dpoint", Value::U32(dpoint)),
            Err(why) => {
                // The client shows every refusal as "An error occurred." (text 10504): the host's log says which.
                let player = self.selected.and_then(|at| self.account.players.get(at)).map(|p| p.name.clone()).unwrap_or_default();
                tracing::warn!("[shop] purchase refused: {why} (player={player} sale_id={sale_id} count={count} bp={})", self.account.dpoint);
                Message::reply(0x1C25)
            }
        }
    }

    /// A purchase's work for `buy`: the BP left, or why it was refused.
    fn purchase(&mut self, sale_id: u32, count: u32, bonus: Option<u32>) -> Result<u32, String> {
        let world = self.world.clone();
        let goods = crate::shop::Goods::find(&world, sale_id).ok_or("not on sale")?;
        let (price, max) = goods.price(&world.settings.now().shop);
        if count == 0 || count > max {
            return Err(format!("count {count} outside 1..={max}"));
        }
        // A count from the client: its price must not overflow (a panic in a debug build, a cheap bargain in release).
        let cost = price.checked_mul(count).ok_or("count too large")?;
        let at = self.selected.ok_or("no player selected")?;
        let item = goods.item();
        if item.is_some_and(|id| self.account.players[at].items.contains(&id)) {
            return Err("already owned".into());
        }
        let bonus = match (&goods, bonus) {
            (crate::shop::Goods::Special(pack, _), Some(id)) if pack.bonus => match crate::shop::bonus_pack(&world, id) {
                Some(goods) => Some(goods),
                None => {
                    let _ = self.outbox.send(chat_note("Server", "That pack can't come as a bonus: choose any other booster pack. No BP was taken."));
                    return Err(format!("pack {id} can't be a bonus"));
                }
            },
            _ => None,
        };
        let bought: Vec<crate::shop::Present> = (0..count)
            .flat_map(|_| std::iter::once(&goods).chain(&bonus).map(|g| g.take(&mut self.rng, &world.prizes.arts)).collect::<Vec<_>>()).collect();
        let add = |p: &mut Player| {
            if let Some(id) = item {
                p.items.insert(id);
            }
            for &row in bought.iter().flat_map(crate::shop::Present::cards) {
                *p.cards.entry(row).or_default() += 1;
            }
            for present in &bought {
                if let crate::shop::Present::Deck { id, .. } = present
                    && !p.decks.contains(id)
                {
                    p.decks.push(*id);
                }
            }
        };
        // The BP and the goods change together in the stored account under its lock: duel rewards paid since this
        // session last looked are neither lost nor spent twice, and a failed save neither takes BP nor gives cards.
        match &self.directory {
            Some(d) => {
                let (left, stored) = d.locked().purchase(self.account.players[at].player_id, cost, item, add)?;
                self.account.dpoint = left;
                self.account.players[at] = stored;
                // The stored player has the account's own flag only: the language's comes from this session.
                self.apply_country();
            }
            None => {
                self.account.dpoint = self.account.dpoint.checked_sub(cost).ok_or("not enough BP")?;
                add(&mut self.account.players[at]);
            }
        }
        self.trunk_due |= bought.iter().any(|p| !p.cards().is_empty());
        self.presents.extend(bought);
        Ok(self.account.dpoint)
    }

    /// A card exchange 0x1B6A {sale_id (the pool), item_id (the card picked), kaban (the player's cards given, big-endian
    /// u16 rows)} -> 0x1C28 (no fields; the client then asks for presents, 0x47C4A0) or 0x1C29 (an error dialog): the
    /// picked card must be in the pool, the cards given exactly its cost and all the player's own (not lent out;
    /// borrowed cards are not theirs to give). The card arrives as a present.
    fn exchange(&mut self, msg: &Message) -> Message {
        let fail = Message::reply(0x1C29);
        let int = |k| msg.get(k).and_then(Value::as_u32).unwrap_or(0);
        let world = self.world.clone();
        let Some(pool) = world.exchange_pools.iter().find(|p| p.id == int("sale_id")) else { return fail };
        let Some(card) = u16::try_from(int("item_id")).ok().filter(|c| pool.cards.contains(c)) else { return fail };
        let Some(kaban) = msg.get("kaban").and_then(Value::as_bytes) else { return fail };
        let given: Vec<u16> = kaban.as_chunks::<2>().0.iter().map(|&b| u16::from_be_bytes(b)).collect();
        let Some(at) = self.selected else { return fail };
        if given.len() != world.settings.now().shop.trade_cards as usize || kaban.len() % 2 != 0 {
            return fail;
        }
        let me = self.account.players[at].player_id;
        let lent = self.hub().rentals.lent_by(me);
        let change = |p: &mut Player| {
            crate::trade::give(p, &given);
            *p.cards.entry(card).or_default() += 1;
        };
        // Checked and changed under the accounts' lock: the stored player is the one that must own the cards.
        match &self.directory {
            Some(d) => {
                let mut d = d.locked();
                if !d.player(me).is_some_and(|p| crate::trade::owns(&world, p, &lent, &given)) || !d.update_players(vec![(me, Box::new(change))]) {
                    return fail;
                }
                if let Some(stored) = d.player(me) {
                    self.account.players[at] = stored.clone();
                }
            }
            None => {
                if !crate::trade::owns(&world, &self.account.players[at], &lent, &given) {
                    return fail;
                }
                change(&mut self.account.players[at]);
            }
        }
        // The stored player has the account's own flag only: the language's comes from this session.
        self.apply_country();
        // A card no booster pack holds (the extra pool's rentals) has no pack to name: it arrives as a gift of one card.
        let present = match world.packs.iter().find(|p| p.tiers.iter().flatten().any(|&c| c == card)) {
            Some(p) => crate::shop::Present::Card { pack: p.id, card },
            None => crate::shop::Present::Gift { cards: vec![card] },
        };
        self.presents.push_back(present);
        self.trunk_due = true;
        Message::reply(0x1C28)
    }

    /// The shop's rental offer (0x2D75 for 0x2C40): how many cards, for how many BP, for how many days; all 0 (an offer
    /// nobody can confirm) without the client's rental pool.
    fn rental_terms(&self) -> Message {
        let shop = self.world.settings.now().shop;
        let terms = if self.world.rental_pool.is_empty() { [0; 3] } else { [shop.rental_cards, shop.rental_bp, shop.rental_days] };
        ["rental_cardnum", "rental_point", "rental_term"].into_iter().zip(terms).fold(Message::reply(0x2D75), |m, (k, v)| m.with(k, Value::U32(v)))
    }

    /// A rental from the shop 0x2C41 {main_list (big-endian u16 rows)} -> 0x2D77 {dpoint} (the client sets its BP from
    /// it) or 0x2D78: exactly the offer's number of cards, all from the rental pool, and the BP to pay. It replaces the
    /// player's rental from the shop under way. The client then asks for the rental records itself (0x2C34, live), from
    /// which it adds the cards to its collection.
    fn rent_from_shop(&mut self, msg: &Message) -> Message {
        let shop = self.world.settings.now().shop;
        let (rental_bp, rental_cards, rental_days) = (shop.rental_bp, shop.rental_cards, shop.rental_days);
        let fail = Message::reply(0x2D78);
        let Some(list) = msg.get("main_list").and_then(Value::as_bytes) else { return fail };
        let cards: Vec<u16> = list.as_chunks::<2>().0.iter().map(|&b| u16::from_be_bytes(b)).collect();
        let pool = &self.world.rental_pool;
        if list.len() % 2 != 0 || cards.len() != rental_cards as usize || pool.is_empty() || !cards.iter().all(|c| pool.contains(c)) {
            return fail;
        }
        let Some(at) = self.selected else { return fail };
        let me = (self.account.players[at].player_id, self.account.players[at].name.clone());
        match &self.directory {
            Some(d) => match d.locked().purchase(me.0, rental_bp, None, |_| {}) {
                Ok((left, _)) => self.account.dpoint = left,
                Err(why) => {
                    tracing::warn!("[shop] rental refused: {why}");
                    return fail;
                }
            },
            None => match self.account.dpoint.checked_sub(rental_bp) {
                Some(left) => self.account.dpoint = left,
                None => return fail,
            },
        }
        self.hub().rentals.start_from_shop(me, cards, rental_days, chrono::Utc::now().timestamp());
        Message::reply(0x2D77).with("dpoint", Value::U32(self.account.dpoint))
    }

    fn hub(&self) -> std::sync::MutexGuard<'_, Hub> {
        self.hub.locked()
    }

    /// Handles one client packet and returns the replies to send, in order.
    pub fn handle(&mut self, packet: &Packet) -> Vec<Message> {
        let mut replies = self.answer(packet);
        let Packet::Message(msg) = packet else { return replies };
        let id = msg.request().unwrap_or(0);
        let trunk = || replies.iter().any(|m| m.request() == Some(crate::trade::TRUNK));
        if self.selected.is_some() && (id == 0x2710 || self.told_reasons.is_some() && (DECKS_MAY_DIFFER.contains(&id) || trunk()))
            && let Some(push) = self.deck_reasons_push()
        {
            // After the roster, as the banlist's push; the other requests' screens wait for their own reply ids.
            if id == 0x2710 { replies.push(push) } else { let _ = self.outbox.send(push); }
        }
        replies
    }

    fn answer(&mut self, packet: &Packet) -> Vec<Message> {
        if !self.opened {
            self.opened = true;
            return vec![Message::reply(VERSION_VALID)];
        }
        let Packet::Message(msg) = packet else { return vec![] };
        let Some(id) = msg.request() else { return vec![] };
        if let Some(&(_, reply)) = BARE_REPLIES.iter().find(|(req, _)| *req == id) {
            return vec![Message::reply(reply)];
        }
        // The login gives the client's language (player search's language criterion).
        if id == 0x1F48
            && let Some(lang) = msg.get("lang").and_then(Value::as_u32)
        {
            self.lang = lang;
            self.apply_country();
            if let Some(online) = self.online {
                self.hub().set_lang(online, lang);
            }
        }
        // The login replies and purchases read the BP, which may have grown since this session began (duels pay
        // into the account).
        if matches!(id, 0x1F47 | 0x1F48 | 0x1B68 | 0x2C41)
            && let Some(bp) = self.directory.as_ref().and_then(|d| d.locked().dpoint(self.account.user_id))
        {
            self.account.dpoint = bp;
        }
        // Until a player is selected only the login and Select Player's own requests mean anything: the rest acts for a
        // player (matching, hosting, trade, rental, mail...), and with none it would act for the first one.
        if self.selected.is_none() && !BEFORE_SELECT.contains(&id) && id != HEARTBEAT {
            tracing::debug!("request {id:#x} before a player was selected; ignored");
            return vec![];
        }
        // The game's own login (ONLINE): a restricted or banned account is refused with the game's text, 0x219E
        // "This User ID is currently restricted." (LoginWindow `0x469C00`, dialog kind 6; R2, #26). A game signed in
        // before a restriction plays on until here.
        if id == 0x1F47 && let Some(d) = &self.directory
            && d.locked().login_by_id(self.account.user_id).is_some_and(|l| l.refusal(crate::logins::now()).is_some())
        {
            return vec![Message::reply(0x219E)];
        }
        let regulation = self.login_regulation();
        let a = &self.account;
        let reply = match id {
            0x1F47 => Message::reply(0x219A)
                .with("regulation_id", Value::U32(regulation))
                .with("user_id", Value::U32(a.user_id))
                .with("uname", Value::text(&a.name))
                .with("dpoint", Value::U32(a.dpoint)),
            // premium (UserData+4, 0x4BF520): every NPC, Form Team and Create Event open.
            0x1F48 => Message::reply(0x2201).with("regulation_id", Value::U32(regulation)).item(
                Message::record()
                    .with("user_id", Value::U32(a.user_id))
                    .with("uname", Value::text(&a.name))
                    .with("dpoint", Value::U32(a.dpoint))
                    .with("premium", Value::U32(1))
                    .with("country", Value::text(a.players.first().map_or("", |p| p.country.as_str()))),
            ),
            0x1F49 => {
                self.refresh_players();
                let hub = self.hub.locked();
                let world = &self.world;
                self.account.players.iter().fold(Message::reply(0x2260), |m, p| m.item(hub.own_record(p, &world.granted_items(p))))
            }
            0x1F4A => self.create_player(msg),
            0x1F4B => self.delete_player(msg),
            0x1F4C => {
                // As the accounts keep them now: staff may have renamed or deleted one since the game listed them.
                self.refresh_players();
                self.selected = self.find_player(msg);
                self.starter_pending = self.selected.is_some();
                if self.selected.is_none() {
                    // No such player: whoever they were before is no longer online either (no ghost in searches or
                    // matching).
                    if let Some(old) = self.online.take() {
                        self.hub.locked().leave(old);
                    }
                    return vec![];
                }
                let signature = self.signature();
                let mut hub = self.hub.locked();
                if let Some(old) = self.online {
                    hub.leave(old);
                }
                hub.sign(self.player().player_id, signature);
                let host = self.duel_server().0;
                let id = hub.join(self.player(), self.outbox.clone(), self.lang, host);
                drop(hub);
                self.online = Some(id);
                Message::reply(0x2266)
            }
            0x1FA4 => {
                if self.find_player(msg).or(self.selected).is_none() {
                    return vec![];
                }
                // Players own their starter deck's cards and the cards they bought or got in trades, less the ones
                // traded away. A trade changes the partner's collection in the accounts, so take it from there.
                if let (Some(at), Some(d)) = (self.selected, &self.directory) {
                    let id = self.account.players[at].player_id;
                    let saved = d.locked().player(id).cloned();
                    if let Some(saved) = saved {
                        let me = &mut self.account.players[at];
                        (me.cards, me.given) = (saved.cards, saved.given);
                    }
                }
                let trunk = crate::trade::trunk(&self.world, self.player());
                // The client never asks for its friend and black lists; the global dispatcher stores
                // 0x251C in dataset slot 6 and 0x252A in slot 7, and listing any player reads both
                // without a NULL check (0x45E6D0, 0x45E810). Likewise the rental records 0x2D6C (slot 8),
                // which opening the shop reads (0x48F080).
                let [friends, ignored] = self.hub().social_lists(self.player().player_id);
                let rentals = self.hub().rental_records(self.player().player_id);
                let mut replies = vec![trunk, friends, ignored, rentals];
                // Required DLL's post-dispatch hook at 0x4F44BD consumes the existing tag-6 deck shape after
                // slots 18/8 are populated, then uses 0x51AA80 and the native file writer/cache loader.
                // Local decks were loaded at player selection (0x46BDB0). Neither editor entry nor guessed fields
                // are needed. A traded-away or banned starter must not be installed as a playable deck.
                if std::mem::take(&mut self.starter_pending) {
                    // Owned official decks give a fresh profile an alternative when the starter is banned
                    // or its cards were traded away. Native validation
                    // remains authoritative and only one missing deck is installed.
                    let decks = self.starter().into_iter().chain(&self.world.official_decks)
                        .filter(|deck| self.check_deck(None, deck).is_ok()).take(MAX_LISTED_DECKS)
                        .fold(Message::reply(0x22C8), |m, deck| m.item(deck.record()));
                    if !decks.items.is_empty() { replies.push(decks); }
                }
                return replies;
            }
            // Shop (handler 0x48AA60): its text, then a chain where each reply asks for the next:
            // items (the booster packs), exchange items, protectors, event items, perks, rental terms, avatar
            // items (the last clears isLoading).
            // An empty text: the game greets with its own line, in its own language (#84).
            0x1B66 => Message::reply(0x1C20).with("text", Value::text("")),
            0x1B67 => {
                let settings = self.world.settings.now();
                let shop = settings.shop;
                // The packs of added cards first (the Anime Collection, then the printed ones): the shelf pages by ten,
                // and the game's 75 packs would bury them on the last page.
                let mut shelf: Vec<&crate::shop::ShopPack> = self.world.packs.iter().filter(|p| crate::shop::on_sale(&self.world, p, &settings.cards)).collect();
                shelf.sort_by_key(|p| match p.id { crate::shop::ANIME_PACK => 0, id if crate::shop::added_pack(id) => 1, _ => 2 });
                let packs = shelf.into_iter().map(|p| crate::shop::shelf_item(p, crate::shop::pack_price(p, &shop)));
                let decks = self.world.structure_decks.iter().map(|d| crate::shop::shelf_deck(d, shop.deck_cost));
                packs.chain(decks).fold(Message::reply(0x1C22), Message::item)
            }
            0x1B68 => self.buy(msg),
            0x1B6F => {
                let cost = self.world.settings.now().shop.trade_cards;
                self.world.exchange_pools.iter().map(|p| crate::shop::exchange_item(p, cost)).fold(Message::reply(0x1C26), Message::item)
            }
            0x1B6A => self.exchange(msg),
            0x1B6B => self.world.protectors.iter().map(|&id| crate::shop::shelf_protector(id)).fold(Message::reply(0x1C32), Message::item),
            0x1B6D => {
                let cost = self.world.settings.now().shop.special_pack_cost;
                crate::shop::special_packs(&self.world).into_iter().map(|p| crate::shop::special_item(p, cost)).fold(Message::reply(0x1C2E), Message::item)
            }
            // perk_num is compared with 500 to show _root.expack_del; meaning unknown.
            0x1B72 => Message::reply(0x1C36).with("perk_num", Value::U32(0)),
            0x2C40 => self.rental_terms(),
            0x2C41 => self.rent_from_shop(msg),
            0x1B69 => self.world.avatar_items.iter().map(|&(id, _)| crate::shop::shelf_avatar_item(id)).fold(Message::reply(0x1C2A), Message::item),
            // Event list {event_type, status, event_id} (TournamentScene 0x4D0BB0) and event search
            // (UserEventScene 0x4D9E37): no events are held.
            // The Stadium's official events (OfficialEventScene 0x4B0110, read by 0x4B1060, which keeps the items with
            // `official` set) and the Championship's search for its `event_type` 10 (none here).
            // The Championship, when the host has one: `event_type` 10 with `status` 12 (TournamentScene 0x4CBD70).
            0x177A => self.hub().official_list(),
            // User events (Satellite Plaza's list and Create, the lobby).
            0x3390 | 0x3397 if self.stale_game() => Message::reply(if id == 0x3390 { 0x33F5 } else { 0x33FB }).with("error_code", Value::U32(0)),
            0x339A | 0x339B | 0x3390 | 0x3397 | 0x178E | 0x3393 | 0x3395 | 0x177F | 0x32C9 | 0x32CA | 0x32CC | 0x32CD | 0x32CE | 0x32D5
            | 0x32CB | 0x1789 => {
                let p = self.player();
                let me = (p.player_id, p.name.clone());
                self.hub().event_request((me.0, &me.1), id, msg)
            }
            // Duel Log (0x499750): the championship list it asks for on opening (its server log tab waits for it), and
            // Server Duel Logs, which would list replays to download; the server keeps none.
            0x1793 => self.hub().championship_past(),
            // The same request with an `event_id` is Duel Log's viewer of a past Championship's final duels (DuelLogWindow
            // 0x49C470, step 1): it needs each duel's replay file, which the server keeps none of, and opening it with none
            // crashed the client (live), so that is answered with the list's error (0x1790).
            0x19C8 if msg.get("event_id").and_then(Value::as_u32).is_some_and(|e| self.hub().championships.by_event(e).is_some()) => {
                Message::reply(0x1790).with("error_code", Value::U32(0))
            }
            0x19C8 => Message::reply(0x19C9),
            // Rental Card List (0x481A30) opens once all three come: the rental records, then the borrowed (rental_kind
            // 0) and lent (1) lists: rentals between players and from the shop.
            0x2C34 => self.hub().rental_records(self.player().player_id),
            0x2C35 => {
                let kind = msg.get("rental_kind").and_then(Value::as_u32).unwrap_or(0);
                self.hub().rental_history(self.player().player_id, kind)
            }
            // An early return {rental_id} (Revival, issue #13): the Rental Card List's Return button, which the connection
            // DLL adds to the Borrowed tab (tools/mod/rental-return.h). No reply: the records come as pushes.
            REVIVAL_RETURN => {
                let id = msg.get("rental_id").and_then(Value::as_u32).unwrap_or(0);
                let me = self.player().player_id;
                self.hub().return_rental(id, me, chrono::Utc::now().timestamp());
                return vec![];
            }
            // The game found no valid deck for a duel (Revival, the DLL's tools/mod/banlist.h): it says only "There are no
            // valid Decks available.", so the chat says what breaks each deck under that banlist.
            REVIVAL_DECKCHECK => {
                let regulation = msg.get("regulation_id").and_then(Value::as_u32).filter(|id| self.world.regulation(*id).is_some())
                    .unwrap_or_else(|| self.world.settings.now().login_regulation);
                for line in self.explain_no_deck(regulation) {
                    let _ = self.outbox.send(chat_note("Server", &line));
                }
                return vec![];
            }
            // Edit Deck's Change Regulations confirmed (Revival, #77, the DLL's tools/mod/banlist.h): the account's own banlist
            // for its NPC duels. No reply; the chat says what changed.
            REVIVAL_TAG => return self.tag_lobby(msg),
            REVIVAL_BANLIST => {
                let id = msg.get("regulation_id").and_then(Value::as_u32).unwrap_or(0);
                if !self.world.banlist_names().iter().any(|(known, _)| *known == id) || self.personal_regulation().unwrap_or(self.world.settings.now().login_regulation) == id {
                    return vec![];
                }
                let lines = self.set_personal_regulation(Some(id)).unwrap_or_else(|e| vec![e]);
                for line in lines {
                    let _ = self.outbox.send(chat_note("Server", &line));
                }
                return vec![];
            }
            // A BOOSTERPASS code (BpInputWindow, 0x40F7B0): one the host made (`add-code`), once per account, gives its
            // BP (result 0 adds dpGetPoints to the shown BP); anything else is refused (the "ng" frame: "Incorrect
            // BOOSTERPASS CODE."). Konami's own codes are gone. The global dispatcher keeps premium from it (0x4F5349),
            // so it stays 1.
            0x20D0 => {
                let code = msg.get("dpcode").and_then(Value::as_str).unwrap_or_default().to_string();
                let user = a.user_id;
                // Past the allowance a code isn't looked at, right or wrong: the refusal is the game's own, the reason in chat.
                let now = std::time::Instant::now();
                let wait = self.world.code_guesses.locked().wait(user, self.peer, now);
                if let Some(wait) = wait {
                    tracing::warn!("user {user}'s BOOSTERPASS code not looked at: too many wrong ones");
                    let seconds = wait.as_secs() + 1;
                    let _ = self.outbox.send(chat_note("Server", &format!("Too many wrong BOOSTERPASS codes: try again in {seconds} second{}.", if seconds == 1 { "" } else { "s" })));
                    return vec![premium(1, self.account.dpoint, 0)];
                }
                let redeemed = self.directory.as_ref().map(|d| d.locked().redeem(user, &code));
                let (result, got) = match redeemed {
                    Some(Ok((got, total))) => {
                        tracing::info!("user {user} redeemed a BOOSTERPASS code: {got} BP, {total} now");
                        self.account.dpoint = total;
                        (0, got)
                    }
                    Some(Err(why)) => {
                        tracing::info!("user {user}'s BOOSTERPASS code refused: {why}");
                        self.world.code_guesses.locked().refused(user, self.peer, now);
                        (1, 0)
                    }
                    None => (1, 0),
                };
                premium(result, self.account.dpoint, got)
            }
            // Yu-Gi-Oh! Online 2's takeover (the main screen's first startup step, 0x472780): the player's local friend
            // and ignore lists, sent once while pbin[0x4B] bit 0 is clear (we set it). It waits for 0x2530/0x2531 and
            // reads nothing from it (it notes yo2_takeover itself); there is no Online 2 account to take over.
            0x24C4 => Message::reply(0x2530),
            // The player's own user event (UserEventScene 0x4D9BB0): none.
            // Deck list (deck editor 0x43FC60): the player's own decks, which it saves as local files when it lacks one
            // of the name (the client uses at most 10). The starter deck, then the newest decks this player's clients
            // uploaded, oldest first (the newest account state: another machine may have uploaded since); the launcher
            // writes the older ones before the game starts (`/web/decks`). The official and bought structure
            // decks are on Load Deck's Official tab instead (their items in the player's pbin, `World::granted_items`).
            0x1F4E => {
                let uploaded = self.uploaded_decks();
                let starter = self.starter();
                let own: Vec<&Deck> = uploaded.iter().filter(|u| !starter.is_some_and(|s| s.name == u.name)).collect();
                let room = MAX_LISTED_DECKS - usize::from(starter.is_some());
                let decks = starter.into_iter().chain(own[own.len().saturating_sub(room)..].iter().copied());
                decks.fold(Message::reply(0x22C8), |m, d| m.item(self.world.place_deck(d).record()))
            }
            0x17D4 => return self.duel_ready(msg),
            // Deck updated: the deck editor's save, and the deck a player picks for a duel (DuelManager
            // 0x50ECF0, {duel_id, event_id, update_type 1, item: the deck}), which is kept for the duel.
            0x1F4F => {
                let duel_id = msg.get("duel_id").and_then(Value::as_u32);
                let player_id = self.player().player_id;
                // Edit Deck's Save and New, sent by the connection DLL (tools/mod/deck-upload.h) as update_type 1 with
                // the deck and no duel_id (Select Deck always names one). Kept unchecked, since a save is not a duel,
                // and unanswered: the editor (0x43FC60) reloads its deck list on 0x22CA and opens a dialog on 0x22CB,
                // and no timer waits for a reply to 0x1F4F.
                if duel_id.is_none() && msg.get("update_type").and_then(Value::as_u32) == Some(1) {
                    if let Some(item) = msg.items.first() {
                        let deck = self.world.place_deck(&Deck::from_record(item));
                        // The game marks a deck its banlist refuses with ⊘ and never says why: the chat does, card by
                        // card, against the banlist the player duels under. Nothing while the deck can duel.
                        let problems = if deck.main.is_empty() { vec![] } else { self.explain_deck(None, &deck) };
                        if !problems.is_empty() {
                            let _ = self.outbox.send(chat_note("Server", &format!("\"{}\" is saved, but it can't duel yet:", deck.name)));
                            for line in problems { let _ = self.outbox.send(chat_note("Server", &line)); }
                        }
                        if let Some(oldest) = self.keep_deck(deck) {
                            let _ = self.outbox.send(chat_note("Server", &format!("The server keeps {MAX_KEPT_DECKS} decks: \"{oldest}\", the oldest, is now on this PC only. Delete decks you don't need.")));
                        }
                    }
                    return vec![];
                }
                // A duel id identifies a match, not permission to upload or refuse its deck. Check before deck
                // validation, whose refusal otherwise cancels the match for the other player.
                if let Some(id) = duel_id
                    && !self.duels.contains_key(&id)
                    && !self.hub().matches.get(&id).is_some_and(|m| m.players.contains(&player_id))
                {
                    let reply = if msg.get("update_type").and_then(Value::as_u32) == Some(1) { 0x22CB } else { 0x22CA };
                    return vec![Message::reply(reply)];
                }
                // Select Deck is the last way into any duel (Auto Duel, NPC, hosted, events): a game that cannot show the
                // server's card versions is refused here too, whatever it queued or matched under (#60).
                if duel_id.is_some() && msg.get("update_type").and_then(Value::as_u32) == Some(1) && self.stale_game() {
                    if let Some(id) = duel_id {
                        self.hub().refuse_deck(id, player_id);
                    }
                    return vec![Message::reply(0x22CB)];
                }
                // An NPC duel's opponent is the client's cpu_id: one the server has no NPC for would leave the duel
                // connection nothing to open (the client sat after the janken), so its Select Deck is refused too.
                // A server without the client's NPC data (no game files) knows no NPCs and keeps its placeholder.
                if msg.get("update_type").and_then(Value::as_u32) == Some(1)
                    && !self.world.npcs.is_empty()
                    && let Some(rule) = duel_id.and_then(|id| self.duels.get(&id))
                {
                    let npc_id = rule.iter().find(|(k, _)| k == "cpu_id").and_then(|(_, v)| v.as_u32()).unwrap_or(0);
                    let has_deck = self.world.npc_offered(npc_id);
                    if self.world.npcs.contains(&npc_id) && !has_deck && self.world.npc_retired(npc_id) {
                        tracing::info!("player {player_id}: NPC {npc_id}'s level retires with the cards in play now; refused");
                        let name = self.world.npc_names.get(&npc_id).map_or("This NPC", String::as_str);
                        let _ = self.outbox.send(chat_note("Server", &format!("{name} {}", NPC_RETIRED)));
                        return vec![Message::reply(0x22CB)];
                    }
                    if !self.world.npcs.contains(&npc_id) || !has_deck {
                        tracing::info!("player {player_id}: an NPC duel against unknown NPC {npc_id}; refused");
                        return vec![Message::reply(0x22CB)];
                    }
                }
                // Select Deck (update_type 1): the deck must pass the check the client makes itself. 0x22CB shows
                // text 0x2919 and leaves the duel scene (0x50EFD5).
                let item = msg.items.first();
                if msg.get("update_type").and_then(Value::as_u32) == Some(1)
                    && let Some(item) = item
                    && let Err(why) = self.check_deck(duel_id, &self.world.place_deck(&Deck::from_record(item)))
                {
                    tracing::info!("player {player_id}'s deck refused for duel {duel_id:?}: {why:?}");
                    // The game shows only "You have been disconnected from the Duel Server." (0x2919): the chat says why,
                    // card by card, before it.
                    let deck = self.world.place_deck(&Deck::from_record(item));
                    let _ = self.outbox.send(chat_note("Server", &format!("Your deck \"{}\" can't be used for this duel:", deck.name)));
                    for line in self.explain_deck(duel_id, &deck) {
                        let _ = self.outbox.send(chat_note("Server", &line));
                    }
                    if let Some(id) = duel_id {
                        self.hub().refuse_deck(id, player_id);
                    }
                    return vec![Message::reply(0x22CB)];
                }
                // Any other update that names a duel (Card Swap's, update_type 2) becomes the duel's deck too, so it
                // passes the same check; one that fails is ignored and the deck the player had stays (the swap only
                // takes a deck of the same cards anyway).
                let unchecked = msg.get("update_type").and_then(Value::as_u32) != Some(1)
                    && duel_id.is_some()
                    && item.is_some_and(|item| self.check_deck(duel_id, &self.world.place_deck(&Deck::from_record(item))).is_err());
                if unchecked {
                    tracing::info!("player {player_id}: a deck update for duel {duel_id:?} fails the check; ignored");
                    return vec![Message::reply(0x22CA)];
                }
                let mut said: Option<String> = None;
                // Select Deck (update_type 1) sends the whole deck: keep it for the player's other machines.
                if msg.get("update_type").and_then(Value::as_u32) == Some(1)
                    && let Some(item) = msg.items.first()
                {
                    let _ = self.keep_deck(self.world.place_deck(&Deck::from_record(item)));
                    // The duel's banlist, said before it starts: a room on "Unlimited" let an opponent bring three Morphing
                    // Jar and Heavy Storm, which read as cheating (a Discord report, 2026-11-27).
                    // After the reply, so nothing comes between Select Deck and its answer.
                    said = duel_id.and_then(|_| self.start_line(duel_id));
                }
                if let (Some(id), Some(item)) = (duel_id, msg.items.first()) {
                    let deck = self.world.place_deck(&Deck::from_record(item));
                    let protector = deck.protector;
                    let mut hub = self.hub();
                    if let Some(rule) = self.duels.get(&id) {
                        let npc_id = rule.iter().find(|(k, _)| k == "cpu_id").and_then(|(_, v)| v.as_u32()).filter(|&id| id > 0);
                        hub.enter_duel(player_id, DuelEntry { deck, npc_id, identity: self.identity, peer: self.peer, protector, hints: self.hints_on(), ..DuelEntry::default() });
                    } else if let Some(m) = hub.matches.get(&id).filter(|m| m.players.contains(&player_id) && m.cpu) {
                        // An Ultimate Match against the computer (#18): the duel connection plays the NPC.
                        let npc_id = Some(m.players[1]);
                        hub.enter_duel(player_id, DuelEntry { deck, npc_id, cpu_match: Some(id), identity: self.identity, peer: self.peer, protector, hints: self.hints_on(), ..DuelEntry::default() });
                    } else if let Some(m) = hub.matches.get(&id).filter(|m| m.players.contains(&player_id)) {
                        let opponent = m.players.iter().copied().find(|&p| p != player_id && m.tag.is_none());
                        let rule = |k: &str| m.rule.iter().find(|(n, _)| n == k).and_then(|(_, v)| v.as_u32());
                        let lp = rule("lp_start").filter(|&lp| lp > 0);
                        let best_of = if rule("match_type") == Some(MATCH_MODE) { 3 } else { 1 };
                        let times = m.times;
                        let no_surrender = rule("surrender") == Some(0);
                        hub.enter_duel(player_id, DuelEntry { deck, duel_id: Some(id), opponent, lp, best_of, times, no_surrender, identity: self.identity, peer: self.peer, protector, hints: self.hints_on(), ..DuelEntry::default() });
                    }
                }
                if let Some(line) = said {
                    return vec![Message::reply(0x22CA), chat_note("Server", &line)];
                }
                Message::reply(0x22CA)
            }
            // Deck deleted (its local file is already gone). The starter deck too: the server stops listing it, or the
            // editor would save it again from the next list (#85).
            0x1F50 => {
                let name = msg.get("deck_name").and_then(Value::as_str).unwrap_or_default();
                self.forget_deck(&name);
                Message::reply(0x22CC)
            }
            // NPC roster (kept in slot 4; SelectNpcScene 0x4BEB40 reads it three items per NPC, ids 120 + 3k on).
            // The picked item becomes the opponent's PlayerData. Level j is mastered once the experience with its id
            // (the record's npcbin) reaches its need_ex (0: mastered from the start; 0x4BFDC4 divides by the three
            // summed). npc_type is the series tab: NPCs 0-8 Yu-Gi-Oh!, 9-16 GX, 17-25 5D's. need_ex 100/200/300 and
            // the tabs are guesses.
            // The main screen's roster poll, once the player is in: the player's own banlist again for the connection DLL
            // (#77), which now finds Edit Deck's and Create Duel's saved settings (the selected player's profile, not loaded
            // yet at the login's push). After the roster, so no game reads it as the roster's answer.
            0x2710 => return vec![self.npc_roster(), self.banlist_push()],
            // Duel entry (DuelMatchingAgent step 0x4A1090): join_id comes back in 0x17AC.
            // The global dispatcher (0x4F4AE7) keeps the reply's event_id, which a user event's lobby then asks with. Only
            // a user event's goes back: with Auto Duel's (2) the client queued itself again after every match (live).
            0x1784 => {
                let player = self.player();
                let (me, name) = (player.player_id, player.name.clone());
                let mut hub = self.hub();
                if let Some(reply) = hub.official_join(msg.get("event_id").and_then(Value::as_u32).unwrap_or(0), me, &name) {
                    return vec![reply];
                }
                if let Some(reply) = hub.championship_join(msg.get("event_id").and_then(Value::as_u32).unwrap_or(0), me, &name) {
                    return vec![reply];
                }
                hub.last_join += 1;
                let reply = Message::reply(0x1785).with("join_id", Value::U32(hub.last_join));
                match msg.get("event_id").and_then(Value::as_u32).filter(|id| hub.events.iter().any(|e| e.id == *id)) {
                    Some(event_id) => reply.with("event_id", Value::U32(event_id)),
                    None => reply,
                }
            }
            // DuelMenu (0x49D310) opens with the number of players duelling, hosting a duel and waiting for an
            // automatic match (menu +0x58, +0x5C, +0x60).
            0x17FC => {
                let me = self.player().player_id;
                let hub = self.hub();
                Message::reply(0x17FD)
                    // The tag duels they could join, for the menu's Tag Duel button (the DLL's).
                    .with("tag_open", Value::U32(hub.tag_open(me)))
                    .with("duel_playing", Value::U32(hub.matches.values().map(|m| m.players.len() as u32).sum()))
                    .with("duel_ready", Value::U32(hub.hosts.len() as u32))
                    .with("duel_auto", Value::U32(hub.waiting.len() as u32))
            }
            // Create Duel's Cancel (0x4A2500): {event_id, duel_id}.
            0x17F2 => {
                let player_id = self.player().player_id;
                let duel_id = msg.get("duel_id").and_then(Value::as_u32).unwrap_or(0);
                self.hub().hosts.retain(|&d, h| !(d == duel_id && h.player_id == player_id));
                Message::reply(0x17F3)
            }
            0x17B6 => return self.challenge(msg),
            // The challenger's Cancel while the host decides (0x4A28F0): {event_id, join_id, duel_id}.
            0x17C0 => {
                let player_id = self.player().player_id;
                let duel_id = msg.get("duel_id").and_then(Value::as_u32).unwrap_or(0);
                let mut hub = self.hub();
                if let Some(host) = hub.hosts.get(&duel_id).filter(|h| h.offer == Some(player_id)).map(|h| h.player_id) {
                    hub.withdraw(duel_id, host);
                }
                Message::reply(0x17C1)
            }
            0x17CA => return self.answer_challenge(msg),
            // Automatic matching (DuelMenu's decideAuto, agent mode 2, step 0x4A1380): 0x1799 reads nothing, then the
            // agent waits (0x4A1D10) for the match push 0x1978 (0x4A2D30).
            0x1798 if self.stale_game() => Message::reply(0x179A).with("error_code", Value::U32(0)),
            0x1798 => {
                let player = self.player();
                let mut match_type = msg.get("match_type").and_then(Value::as_u32).unwrap_or(0);
                let (player_id, record) = (player.player_id, self.hub().signed(player.player_id, player.record()));
                // Participate in an official event (#18): no format is sent, the event's kind decides it.
                let event_id = msg.get("event_id").and_then(Value::as_u32).unwrap_or(0);
                let regulation = self.login_regulation();
                let mut event = None;
                let banlists = self.world.banlist_names();
                if let Some((code, line)) = self.hub().official_participate(event_id, player_id, regulation, &banlists) {
                    let _ = self.outbox.send(chat_note("Server", &line));
                    // An event under another banlist than the server's is joined all the same: its duels carry it.
                    if code != EVENT_BANLIST_NOTE {
                        return vec![Message::reply(0x179A).with("error_code", Value::U32(code))];
                    }
                }
                if let Some(kind) = self.hub().official.get(event_id).map(|e| e.kind) {
                    (event, match_type) = (Some(event_id), if kind.is_match() { MATCH_MODE } else { SINGLE_MODE });
                }
                let me = Waiting { player_id, match_type, regulation, record, event, since: std::time::Instant::now() };
                // In a tag duel's room (#97), Auto Duel is how each of its people gets ready.
                let me = if event.is_none() { self.hub().tag_ready(me) } else { Some(me) };
                let Some(me) = me else { return vec![Message::reply(0x1799)] };
                self.hub().wait_for_match(me);
                Message::reply(0x1799)
            }
            // The wait cancelled (0x4A15D0).
            0x17A2 => {
                let player_id = self.player().player_id;
                let mut hub = self.hub();
                hub.waiting.retain(|w| w.player_id != player_id);
                hub.tag_unready(player_id);
                Message::reply(0x17A3)
            }
            // Duel (step 0x4A1790): for an NPC duel the client then opens DuelManager. The item holds
            // the duel's rule (cpu_id, match_type, regulation_id, surrender, time_turn, time_total...).
            // At the duel cap (#27): the game's NPC duel and Create Duel error (0x17AE shows "A transmission error has
            // occurred.", text 10508, whatever the code: `0x4A1790`), and the reason in the player's chat.
            0x17AC if self.stale_game() => Message::reply(0x17AE).with("error_code", Value::U32(2)),
            0x17AC if self.hub().duels_busy() => {
                let _ = self.outbox.send(chat_note("Server", "Duels are busy: try again in a moment."));
                Message::reply(0x17AE).with("error_code", Value::U32(1))
            }
            0x17AC => {
                let rule = clip_fields(msg.items.first().map(|i| i.fields.clone()).unwrap_or_default());
                // The duel's opening music is the client's, by the id: BGM 0x14 + duel_id % 8 (`0x4A1C89`). Against the
                // computer the id is picked so each character duels to its own track (its slot's, slot % 8).
                let cpu = rule.iter().find(|(k, _)| k == "cpu_id").and_then(|(_, v)| v.as_u32()).filter(|id| *id >= NPC_ID_BASE);
                let duel_id = {
                    let mut hub = self.hub();
                    hub.last_duel = next_duel_id(hub.last_duel, cpu.map(|id| (id - NPC_ID_BASE) / 3 % 8));
                    hub.last_duel
                };
                // Create Duel (agent mode 0) sends its settings with a status and no cpu_id; it then waits for
                // challengers (0x4A1D10).
                if rule.iter().any(|(k, _)| k == "status") && !rule.iter().any(|(k, _)| k == "cpu_id") {
                    let player = self.player();
                    let host = Host { player_id: player.player_id, record: self.hub().signed(player.player_id, player.record()), settings: rule, offer: None };
                    // One hosted duel per player: a new Create Duel replaces the old (which no challenger can reach
                    // any more, the client having left that screen).
                    let mut hub = self.hub();
                    let me = host.player_id;
                    hub.hosts.retain(|_, h| h.player_id != me);
                    hub.hosts.insert(duel_id, host);
                } else {
                    if self.duels.len() >= MAX_RULES {
                        self.duels.clear();
                    }
                    self.duels.insert(duel_id, rule);
                }
                Message::reply(0x17AD).with("duel_id", Value::U32(duel_id))
            }
            0x2072 => Message::reply(0x2398).with("regulations", Value::u16_be_array(&self.world.regulation_list())),
            0x27D8 => Message::reply(0x27D9).item(Message::record()),
            0x2CEE => {
                // The client reads its player again after a duel: the accounts' copy, with any titles the duel earned.
                if let Some(at) = self.selected
                    && let Some(p) = self.directory.as_ref().and_then(|d| d.locked().player(self.account.players[at].player_id).cloned())
                {
                    self.account.players[at] = p;
                    self.apply_country();
                }
                let record = self.hub().own_record(self.player(), &self.world.granted_items(self.player()));
                Message::reply(0x2CF3).item(record)
            }
            0x2CEF => self.update_player(msg),
            // The manner dialog's answer (see "Manner ratings" in docs/protocol.md): 0x2CF1, or 0x2CF2 {error_code}.
            0x2CED => {
                let int = |k: &str| msg.get(k).and_then(Value::as_u32).unwrap_or(0);
                let me = self.player().player_id;
                if self.hub().rate(me, int("eval_id"), int("eval_data") as i32) {
                    Message::reply(0x2CF1)
                } else {
                    Message::reply(0x2CF2).with("error_code", Value::U32(0))
                }
            }
            // D-Mail (MailWindow 0x4AC6B0): the count waiting (also the startup step 0x4730B0's, which lights the bell),
            // the fetch (the client files each mail by its id), and a send.
            0x2583 => Message::reply(0x2588).with("count", Value::U32(self.hub().mail.count(self.player().player_id))),
            0x2582 => self.hub().mail.take(self.player().player_id),
            0x2580 => {
                let p = self.player();
                let from = (p.player_id, p.name.clone());
                let text = |k: &str| msg.get(k).and_then(Value::as_str).unwrap_or_default();
                let int = |k: &str| msg.get(k).and_then(Value::as_u32).unwrap_or(0);
                // What waits for the recipient is kept in a file: a title and a body of a sane size.
                let (title, body) = (clip(&text("title"), 128), clip(&text("body"), 2048));
                // A mute covers D-Mail too (#39): "a transmission error", as the game has no text for a mute.
                let muted = self.directory.as_ref().is_some_and(|d| d.locked().mute_of_player(p.player_id, crate::logins::now()).is_some());
                if muted { return vec![Message::reply(0x2585).with("error_code", Value::U32(700))] }
                self.hub().send_mail(from, int("mail_type"), int("to_id"), &title, &body)
            }
            0x1F41 => information(&self.world.settings.now(), self.world.engine_problem.is_some(), crate::logins::now()),
            0x2CF0 => {
                let found = self.player_search(msg);
                // The left panel's friend and ignore list views (tabs 9 and 10, 0x45B920 / 0x45BA70) search with no
                // paging and mark a reply pending (+0xD7), and their rows are drawn only once none is (0x459BA0): the
                // search reply clears it, then the list fills the tab and draws it (0x458410).
                let view = if msg.get("base_point").is_none() { msg.get("search_flag").and_then(Value::as_u32) } else { None };
                let [friends, ignored] = self.hub().social_lists(self.player().player_id);
                return match view {
                    Some(0x40) => vec![found, friends],
                    Some(0x80) => vec![found, ignored],
                    _ => vec![found],
                };
            }
            // The left panel's friend and ignore list views (0x4F2FB0, 0x4F3090) ask for their lists.
            0x24B8 | 0x24C1 => {
                let [friends, ignored] = self.hub().social_lists(self.player().player_id);
                if id == 0x24B8 { friends } else { ignored }
            }
            // Friends and the ignore list (the community agent 0x4A4EE0).
            0x24B9 | 0x24BB | 0x24BD | 0x24BF | 0x24C2 | 0x24C3 => {
                let me = self.player().player_id;
                let to = msg.get("to_id").and_then(Value::as_u32).unwrap_or(0);
                let mut hub = self.hub();
                match id {
                    0x24B9 => hub.ask_friend(me, to),
                    0x24BB => hub.answer_friend(me, to, msg.get("answer").and_then(Value::as_u32).unwrap_or(0)),
                    0x24BD => hub.withdraw_friend_request(me),
                    0x24BF => hub.unfriend(me, to),
                    _ => hub.ignore(me, to, id == 0x24C2),
                }
            }
            0x1838 => self.watch(msg),
            // Card trades (Player Information's Send Trade Request, then the trade scene).
            0x2BC0 | 0x2BC4 | 0x2BC2 | 0x2BD5 | 0x2BC6 | 0x2BC7 | 0x2BC8 | 0x2BC9 | 0x2BCB => {
                let p = self.player();
                let me = (p.player_id, p.name.clone());
                let world = self.world.clone();
                self.hub().trade_request((me.0, &me.1), id, msg, &world)
            }
            // Card rentals (Player Information's Send Rental Request, then the rental scene).
            0x2C24 | 0x2C28 | 0x2C26 | 0x2C3E | 0x2C2A | 0x2C2B | 0x2C2C | 0x2C2D | 0x2C31 | 0x2C2F | 0x2C33 => {
                let p = self.player();
                let me = (p.player_id, p.name.clone());
                let world = self.world.clone();
                self.hub().rental_request((me.0, &me.1), id, msg, &world, chrono::Utc::now().timestamp())
            }
            // Teams (the Team window 0x4BBEC0 asks 0x2AFB then 0x2AFD; so do the main screen's startup steps).
            0x2AFB => self.hub().team_info(self.player().player_id),
            0x2AFD => self.hub().team_members(self.player().player_id),
            0x2AF9 | 0x2AFE | 0x2B02 | 0x2B00 | 0x2AFA | 0x2B05 | 0x2B04 | 0x2B06 => {
                let p = self.player();
                let me = (p.player_id, p.name.clone());
                self.hub().team_request((me.0, &me.1), id, msg)
            }
            // Next present: 0x2777 would carry one; 0x2778 = none, which closes PresentWindow
            // (0x4783C9) and lets the main screen unlock its facilities and menu (0x473B87).
            // The session's own presents (a purchase, an exchange) first, then the host's gifts (#19).
            0x2775 => match self.presents.pop_front().or_else(|| {
                let me = self.account.players.get(self.selected?)?.player_id;
                let present = self.hub().next_host_present(me);
                // An event's cards were given during a duel perhaps: the trunk follows the last present.
                self.trunk_due |= matches!(present, Some(crate::shop::Present::Prize { .. }));
                present
            }) {
                Some(present) => {
                    self.last_present += 1;
                    present.message(self.last_present)
                }
                // The end of a purchase's presents: the client doesn't add the cards to its trunk itself, so Edit Deck
                // would lack them until the shop is opened again or the next login. The trunk follows.
                None if std::mem::take(&mut self.trunk_due) => return vec![Message::reply(0x2778), crate::trade::trunk(&self.world, self.player())],
                None => Message::reply(0x2778),
            },
            0x2135 => self.room_list(),
            0x2136 => self.enter_room(msg),
            0x2137 => {
                if let Some(id) = self.online {
                    self.hub().set_room(id, None);
                }
                Message::reply(0x245C)
            }
            0x2134 => return self.chat(msg),
            _ => return vec![],
        };
        // The login also fills the client's premium_expire (only a 0x23F0 with result 0 does, 0x4F5349), which the eagle
        // at the top left parses: empty, it crashed the client (0x485CA1).
        if id == 0x1F48 {
            // The player's own banlist for the connection DLL (#77), after the login's replies (an unsolicited message
            // before them could be read as the login's answer).
            return vec![reply, premium(0, self.account.dpoint, 0), self.banlist_push()];
        }
        vec![reply]
    }

    /// 0x17D4 {event_id, join_id, duel_id}, sent by DuelManager (0x50F030) once its duel object is
    /// ready (state 2) or failed (-1) -> 0x17D5, which lets it go on, then the 0x22C4 push its next
    /// state (0x50F690) waits for: item "duelData" {host, port} sends it to the duel server,
    /// and its sub-item "rule" (the rule asked for in 0x17AC) becomes the duel's rule.
    fn duel_ready(&self, msg: &Message) -> Vec<Message> {
        let ack = Message::reply(0x17D5);
        let duel_id = msg.get("duel_id").and_then(Value::as_u32);
        let matched = duel_id.and_then(|id| self.hub().matches.get(&id)
            .filter(|m| m.players.contains(&self.player().player_id)).map(|m| m.rule.clone()));
        let Some(asked) = duel_id.and_then(|id| self.duels.get(&id).cloned()).or(matched) else { return vec![ack] };
        let rule = asked.iter().fold(Message::record().with("name", Value::text("rule")), |m, (k, v)| m.with(k, v.clone()));
        let (host, port) = self.duel_server();
        let data = Message::record()
            .with("name", Value::text("duelData"))
            .with("host", Value::text(&host))
            .with("port", Value::U32(port))
            .item(rule);
        vec![ack, Message::reply(0x22C4).item(data)]
    }

    /// The duel server's address for this client: the advertised one, else the address it reached.
    fn duel_server(&self) -> (String, u32) {
        if let Some(port) = self.tunnel_duel_port { return ("127.0.0.1".into(), port as u32) }
        let (advertised, port) = &self.world.duel_server;
        let reached = self.reached_at.map(|ip| ip.to_string()).unwrap_or_else(|| "127.0.0.1".into());
        (if advertised.is_empty() { reached } else { advertised.clone() }, *port as u32)
    }

    /// Watching a duel (agent mode 4, 0x4A3340): 0x1838 {duel_id} -> 0x1839 {host, port, card_protector_1,
    /// card_protector_2} with the items avatar_1 and avatar_2 (the players' records by seat, loaded as the duel's two
    /// players) and duelData {event_type, official, duel_id, match_type} (0x4A3650, the duel's rule); 0x183A when the
    /// duel isn't being played by two seated players, its host didn't allow watching, or the watcher's game runs another
    /// card profile than the server's.
    fn watch(&self, msg: &Message) -> Message {
        let refused = Message::reply(0x183A);
        // A game that loaded another card profile would show the duel with other cards' stats and texts (#60).
        if self.stale_game() {
            return refused;
        }
        let Some(duel_id) = msg.get("duel_id").and_then(Value::as_u32) else { return refused };
        let (table, match_type) = {
            let hub = self.hub();
            let m = hub.matches.get(&duel_id);
            let rule = m.and_then(|m| m.rule.iter().find(|(k, _)| k == "match_type").and_then(|(_, v)| v.as_u32()));
            (hub.watchable_table(duel_id), rule.unwrap_or(SINGLE_MODE))
        };
        let Some(table) = table else { return refused };
        // The hub is free while the table is locked (the table locks the hub when a duel ends).
        let Some(duelists) = table.locked().duelists_to_watch() else { return refused };
        let hub = self.hub();
        let [Some(first), Some(second)] = duelists.each_ref().map(|d| hub.duelist_record(d)) else { return refused };
        let sleeves = duelists.map(|d| d.player().map_or(0, |id| hub.sleeve(id)));
        drop(hub);
        let (host, port) = self.duel_server();
        let data = Message::record()
            .with("name", Value::text("duelData"))
            .with("event_type", Value::U32(0))
            .with("official", Value::U32(0))
            .with("duel_id", Value::U32(duel_id))
            .with("match_type", Value::U32(match_type));
        Message::reply(0x1839)
            .with("host", Value::text(&host))
            .with("port", Value::U32(port))
            .with("card_protector_1", Value::U32(sleeves[0]))
            .with("card_protector_2", Value::U32(sleeves[1]))
            .item(first.with("name", Value::text("avatar_1")))
            .item(second.with("name", Value::text("avatar_2")))
            .item(data)
    }

    /// 0x2135 -> 0x2458: top-level lang, one item per room (ChatWindow 0x435950, items via 0x434D20).
    fn room_list(&self) -> Message {
        let hub = self.hub();
        self.world.rooms.iter().fold(Message::reply(0x2458).with("lang", Value::U32(1)), |m, r| {
            m.item(
                Message::record()
                    .with("id", Value::U32(r.id))
                    .with("name", Value::text(&r.name))
                    .with("capacity", Value::U32(r.capacity))
                    .with("num", Value::U32(hub.occupancy(r.id)))
                    .with("region", Value::U32(r.region))
                    .with("status", Value::U32(r.status))
                    .with("type", Value::U32(r.kind)),
            )
        })
    }

    /// 0x2136 {room_id} -> 0x245A {room_id}, or 0x245B {error_code} if unknown or full.
    fn enter_room(&self, msg: &Message) -> Message {
        let wanted = msg.get("room_id").and_then(Value::as_u32);
        let room = self.world.rooms.iter().find(|r| Some(r.id) == wanted);
        let (Some(room), Some(id)) = (room, self.online) else {
            return Message::reply(0x245B).with("error_code", Value::U32(1));
        };
        let mut hub = self.hub();
        if hub.room_of(id) != Some(room.id) && hub.occupancy(room.id) >= room.capacity {
            return Message::reply(0x245B).with("error_code", Value::U32(2));
        }
        hub.set_room(id, Some(room.id));
        Message::reply(0x245A).with("room_id", Value::U32(room.id))
    }

    /// 0x2CF0 -> 0x2CF7: the online players matching the search, one page of them. InfoWindow
    /// 0x458410 reads result_number (the total; it shows pages of 100) and each item through
    /// 0x475A20 in player mode. It skips its own player_id, so the searcher is listed too.
    /// search_flag bits come from the builder 0x45F390; 0x4B6AF0 looks one player up by id.
    fn player_search(&self, msg: &Message) -> Message {
        const BY_NAME: u32 = 0x2;
        const BY_LANGUAGE: u32 = 0x4;
        const BY_COUNTRY: u32 = 0x8;
        const BY_LEVEL: u32 = 0x10;
        const BY_MANNER: u32 = 0x100;
        // The status bits (Detailed Search 0x45F84A): waiting for a Single Mode duel, a Match Mode one, any, and a duel
        // in progress (a guess from the UI texts); and the event bits (official, championship, user event).
        const WAITING_SINGLE: u32 = 0x200;
        const WAITING_MATCH: u32 = 0x400;
        const WAITING: u32 = 0x800;
        const DUELLING_NOW: u32 = 0x1000;
        const IN_EVENT: u32 = 0xE000;
        const IN_MY_ROOM: u32 = 0x20000;
        const BY_ID: u32 = 0x40000;
        // The community bits (the preset tabs): friends ("Display online friends."), the ignore list, the team.
        const FRIENDS: u32 = 0x40;
        const IGNORED: u32 = 0x80;
        const TEAM: u32 = 0x20;
        let uint = |k| msg.get(k).and_then(Value::as_u32);
        let flags = uint("search_flag").unwrap_or(0);
        // Guess: case-insensitive part of the name. Nobody is in an event.
        let name = msg.get("pname").and_then(Value::as_str).unwrap_or_default().to_lowercase();
        let levels = uint("min_level").unwrap_or(0)..=uint("max_level").unwrap_or(u32::MAX);
        let me = self.player().player_id;
        let hub = self.hub();
        let mut found: Vec<&Online> = hub
            .online
            .values()
            .filter(|o| flags & BY_NAME == 0 || o.name.to_lowercase().contains(&name))
            .filter(|o| flags & FRIENDS == 0 || o.player_id == me || hub.social.are_friends(me, o.player_id))
            .filter(|o| flags & IGNORED == 0 || o.player_id == me || hub.social.ignores(me, o.player_id))
            .filter(|o| flags & TEAM == 0 || hub.teams.of(me).is_some_and(|t| t.member(o.player_id).is_some()))
            .filter(|o| flags & BY_LEVEL == 0 || levels.contains(&o.level))
            .filter(|o| flags & BY_COUNTRY == 0 || o.record.get("country").and_then(Value::as_str) == msg.get("country").and_then(Value::as_str))
            .filter(|o| flags & BY_LANGUAGE == 0 || uint("lang").unwrap_or(0).checked_shr(o.lang).unwrap_or(0) & 1 != 0)
            .filter(|o| flags & BY_MANNER == 0 || uint("eval_level").unwrap_or(0).checked_shr(hub.manner(o.player_id)).unwrap_or(0) & 1 != 0)
            .filter(|o| {
                let status = flags & (WAITING_SINGLE | WAITING_MATCH | WAITING | DUELLING_NOW);
                let hosted = hub.hosts.values().find(|h| h.player_id == o.player_id).map(|h| h.setting("match_type").and_then(Value::as_u32).unwrap_or(SINGLE_MODE));
                status == 0
                    || (status & DUELLING_NOW != 0 && hub.in_match(o.player_id).is_some())
                    || (status & WAITING != 0 && hosted.is_some())
                    || (status & WAITING_SINGLE != 0 && hosted.is_some_and(|t| t != MATCH_MODE))
                    || (status & WAITING_MATCH != 0 && hosted.is_some_and(|t| t != SINGLE_MODE))
            })
            .filter(|_| flags & IN_EVENT == 0)
            .filter(|o| flags & IN_MY_ROOM == 0 || (o.room.is_some() && o.room == self.online.and_then(|id| hub.room_of(id))))
            .filter(|o| flags & BY_ID == 0 || Some(o.player_id) == uint("player_id"))
            .collect();
        found.sort_by_key(|o| o.player_id);
        // Guess: a page starts at base_point and holds at most front_num players.
        let skip = uint("base_point").unwrap_or(0) as usize;
        let page = found.iter().skip(skip).take(uint("front_num").unwrap_or(100) as usize);
        page.fold(Message::reply(0x2CF7).with("result_number", Value::U32(found.len() as u32)), |m, o| {
            let [wins, losses, draws] = hub.totals(o.player_id);
            let team = hub.teams.of(o.player_id);
            let entry = Message::record()
                .with("player_id", Value::U32(o.player_id))
                .with("pname", Value::text(&o.name))
                .with("dlv", Value::U32(o.level))
                .with("n_win", Value::U32(wins))
                .with("n_lose", Value::U32(losses))
                .with("n_draw", Value::U32(draws))
                .with("team_id", Value::U32(team.map_or(0, |t| t.id)))
                .with("team_name", Value::text(team.map_or("", |t| t.name.as_str())))
                .with("team_authority", Value::U32(team.and_then(|t| t.authority(o.player_id)).unwrap_or(0)))
                .with("evallevel", Value::U32(hub.manner(o.player_id)));
            let entry = match o.record.get("country") {
                Some(country) => entry.with("country", country.clone()),
                None => entry,
            };
            m.item(hub.duel_fields(o.player_id, entry))
        })
    }

    /// 0x17B6 {event_id, join_id, duel_id, password}: a challenger's offer for a hosted duel (agent mode 1,
    /// 0x4A28F0). 0x17B7 tells it the offer went ("Requesting Duel"); the host gets the offer as 0x17B6 with item
    /// "playerInfo" (the challenger's record, 0x4A1D10). 0x17B8 {error_code} when it can't go through.
    fn challenge(&mut self, msg: &Message) -> Vec<Message> {
        let me = self.player().clone();
        let duel_id = msg.get("duel_id").and_then(Value::as_u32).unwrap_or(0);
        let password = msg.get("password").and_then(Value::as_str).unwrap_or_default();
        let refuse = |code: u32| vec![Message::reply(0x17B8).with("error_code", Value::U32(code))];
        if self.stale_game() { return refuse(REFUSED) }
        let mut hub = self.hub();
        let Some(host) = hub.hosts.get(&duel_id).filter(|h| h.player_id != me.player_id) else { return refuse(NO_DUEL) };
        let teammates = hub.teams.of(host.player_id).is_some_and(|t| t.member(me.player_id).is_some());
        match host.setting("party").and_then(Value::as_u32) {
            Some(FRIENDS_ONLY) if !hub.social.are_friends(host.player_id, me.player_id) => return refuse(REFUSED),
            Some(TEAM_ONLY) if !teammates => return refuse(REFUSED),
            _ => {}
        }
        let Some(host) = hub.hosts.get_mut(&duel_id) else { return refuse(NO_DUEL) };
        if host.password() != password {
            return refuse(WRONG_PASSWORD);
        }
        if host.offer.is_some_and(|p| p != me.player_id) {
            return refuse(BUSY);
        }
        host.offer = Some(me.player_id);
        let host_id = host.player_id;
        let offer = Message::reply(0x17B6).with("duel_id", Value::U32(duel_id)).item(hub.signed(me.player_id, me.record()).with("name", Value::text("playerInfo")));
        hub.push(host_id, &offer);
        vec![Message::reply(0x17B7)]
    }

    /// 0x17CA {event_id, join_id, duel_id, answer}: the host's answer (0x4A1D10) -> 0x17CB. The challenger gets it as
    /// 0x17CA {answer} (0x4A28F0); on ACCEPT both then get the match 0x1978, a second later each (**guess**, as for an
    /// automatic match: the agents read one message per step, and the challenger's must take the answer first).
    fn answer_challenge(&mut self, msg: &Message) -> Vec<Message> {
        let player_id = self.player().player_id;
        let duel_id = msg.get("duel_id").and_then(Value::as_u32).unwrap_or(0);
        // A host whose card versions went stale while it waited declines (the challenger sees its offer refused).
        let accepted = msg.get("answer").and_then(Value::as_u32) == Some(ACCEPT) && !self.stale_game();
        let mut hub = self.hub();
        let Some(host) = hub.hosts.get_mut(&duel_id).filter(|h| h.player_id == player_id) else { return vec![Message::reply(0x17CB)] };
        let Some(challenger) = host.offer.take() else { return vec![Message::reply(0x17CB)] };
        let answer = Message::reply(0x17CA).with("duel_id", Value::U32(duel_id)).with("answer", Value::U32(if accepted { ACCEPT } else { 1 }));
        hub.push(challenger, &answer);
        if accepted {
            let host = hub.hosts.remove(&duel_id).expect("the host");
            let challenger_record = hub.online.values().find(|o| o.player_id == challenger).map(|o| o.record.clone());
            let match_type = host.setting("match_type").and_then(Value::as_u32).unwrap_or(SINGLE_MODE);
            let mut rule: Vec<(String, Value)> = host.settings.iter()
                .filter(|(k, _)| k == "lp_start" || k == "regulation_id" || k == "surrender").cloned().collect();
            rule.push(("match_type".to_string(), Value::U32(match_type)));
            let push = |vs: &Message| {
                let data = rule.iter().fold(Message::record().with("name", Value::text("duelData")), |m, (k, v)| m.with(k, v.clone()));
                Message::reply(0x1978).item(vs.clone().with("name", Value::text("vsPlayerData"))).item(data.with("duel_id", Value::U32(duel_id)))
            };
            let mut pushes = vec![(challenger, push(&host.record))];
            if let Some(record) = challenger_record {
                pushes.push((player_id, push(&record)));
            }
            let setting = |k| host.setting(k).and_then(Value::as_u32).unwrap_or(0);
            let times = Some((setting("time_turn"), setting("time_total")));
            let watchable = host.setting("watch").and_then(Value::as_u32).is_none_or(|w| w == 1);
            hub.matches.insert(duel_id, Match { players: vec![player_id, challenger], tag: None, rule, times, watchable, made: std::time::Instant::now(), event: None, cpu: false });
            let outboxes: Vec<(Outbox, Message)> = pushes
                .into_iter()
                .filter_map(|(to, m)| hub.online.values().find(|o| o.player_id == to).map(|o| (o.outbox.clone(), m)))
                .collect();
            std::thread::spawn(move || {
                std::thread::sleep(MATCH_PUSH_DELAY);
                for (outbox, m) in outboxes {
                    let _ = outbox.send(m);
                }
            });
        }
        vec![Message::reply(0x17CB)]
    }

    /// 0x2134 -> 0x2456 to the sender, and the line as a 0x2455 push to the room (or the whisper
    /// target). The client sends its fields in one item (tag 10): chat_str, chat_type, and to_id
    /// (room chat: chat_type 1, to_id = the room) or to_name (whisper). The client shows nothing
    /// on 0x2456, so the sender gets the 0x2455 echo too. 0x2455 is read by ChatWindow 0x435950.
    fn chat(&mut self, msg: &Message) -> Vec<Message> {
        const WHISPER_CHAT: u32 = 0;
        const ROOM_CHAT: u32 = 1;
        // A room's TRADE tab: `to_id` the room, like its chat (live).
        const ROOM_TRADE_CHAT: u32 = 2;
        const TEAM_CHAT: u32 = 3;
        // The partner tab (Trade Partner in a trade or rental, Opponent when matched for a duel): `to_id` 0 (live).
        const PARTNER_CHAT: u32 = 4;
        // A tag duel's partners' tab (#97), the window's fifth slot the connection DLL opens there (tools/mod/npc-chat.h).
        const TAG_CHAT: u32 = crate::banter::PARTNER_CHAT;
        let Some(id) = self.online else { return vec![Message::reply(0x2457)] };
        // The server's chat commands (`/p Server banlist`, `!draw5`): answered to the sender alone, even when muted.
        {
            let body = msg.items.first().unwrap_or(msg);
            let text = body.get("chat_str").and_then(Value::as_str).unwrap_or_default();
            if let Some(lines) = self.chat_command(&text, body.get("to_name").and_then(Value::as_str).as_deref()) {
                return commands::reply(&lines);
            }
        }
        // A muted player's lines go nowhere; they are told why in their own chat window (the game has no muted reply
        // or text of its own: R6, #26).
        let muted = self.directory.as_ref().and_then(|d| d.locked().mute_of_player(self.player().player_id, crate::logins::now()));
        if let Some(mute) = muted {
            let until = mute.until.and_then(|t| chrono::DateTime::from_timestamp(t, 0))
                .map_or("until a moderator lifts it".to_string(), |t| format!("until {}", t.format("%Y-%m-%d %H:%M UTC")));
            let why = if mute.reason.trim().is_empty() { String::new() } else { format!(": {}", mute.reason) };
            return vec![Message::reply(0x2456), chat_note("Moderator", &format!("You are muted {until}{why}"))];
        }
        let body = msg.items.first().unwrap_or(msg);
        let sent_type = body.get("chat_type").and_then(Value::as_u32).unwrap_or(0);
        let to_id = body.get("to_id").and_then(Value::as_u32);
        let to_name = body.get("to_name").and_then(Value::as_str);
        let whispered = to_name.is_some();
        // The line's type is its route's (#112): a whisper is 0, as every tab sends it, so a client can't pick another
        // type (a tab, a colour) for where its line goes. Anything else no tab sends is refused.
        let chat_type = match (sent_type, to_id, whispered) {
            (_, _, true) => WHISPER_CHAT,
            (PARTNER_CHAT, _, false) | (TEAM_CHAT | ROOM_CHAT | ROOM_TRADE_CHAT, Some(_), false) => sent_type,
            (TAG_CHAT, _, false) if { let (hub, me) = (self.hub(), self.player().player_id); hub.npc_dueling(me) || hub.tag_plan_of(me).is_some() } => sent_type,
            _ => return vec![Message::reply(0x2457)],
        };
        let player = self.player();
        let line = Message::record()
            .with("from_id", Value::U32(player.player_id))
            .with("pname", Value::text(&player.name))
            .with("chat_type", Value::U32(chat_type))
            .with("chat_str", Value::text(&chat_line(&body.get("chat_str").and_then(Value::as_str).unwrap_or_default())));
        let push = Message::reply(0x2455).item(line);
        let hub = self.hub();
        let tag = hub.tag_plan_of(player.player_id).cloned();
        let delivered = match (chat_type, to_id, to_name) {
            (_, _, Some(name)) => hub.send_player(None, Some(&name), &push),
            // A tag duel among people (#97): the Opponent tab's lines reach the other team, the Partner tab's the partner.
            (PARTNER_CHAT, _, None) if let Some(plan) = &tag => {
                for p in plan.opponents(player.player_id) { hub.push(p, &push); }
                true
            }
            (TAG_CHAT, _, None) if let Some(plan) = &tag => {
                if let Some(p) = plan.partner(player.player_id) { hub.push(p, &push); }
                true
            }
            (PARTNER_CHAT, _, None) => match hub.partner_of(player.player_id) {
                Some(partner) => hub.send_player(Some(partner), None, &push),
                // An NPC duel's Opponent tab (the connection DLL's, tools/mod/npc-chat.h): the NPC hears it when it
                // speaks with the language model (#124); either way the line shows, as to a player.
                None => hub.npc_dueling(player.player_id),
            },
            // The partner is an NPC: the line shows, and reaches them when they speak with the language model.
            (TAG_CHAT, _, None) => true,
            (TEAM_CHAT, Some(team), None) => match hub.teams.of(player.player_id).filter(|t| t.id == team) {
                Some(t) => {
                    hub.tell_team(&t.ids(), Some(player.player_id), &push);
                    true
                }
                None => false,
            },
            (ROOM_CHAT | ROOM_TRADE_CHAT, Some(room), None) => {
                let here = hub.room_of(id) == Some(room);
                if here {
                    hub.send_room(room, &push, id);
                }
                here
            }
            _ => false,
        };
        if !delivered {
            return vec![Message::reply(0x2457)];
        }
        // In an NPC duel the Opponent tab's line is the player's words to an NPC that speaks with the language model (#124).
        if chat_type == PARTNER_CHAT && !whispered && tag.is_none() && hub.partner_of(player.player_id).is_none() {
            hub.npc_said(player.player_id, &chat_line(&body.get("chat_str").and_then(Value::as_str).unwrap_or_default()));
        }
        if chat_type == TAG_CHAT && !whispered && tag.is_none() {
            hub.partner_said(player.player_id, &chat_line(&body.get("chat_str").and_then(Value::as_str).unwrap_or_default()));
        }
        vec![Message::reply(0x2456), push]
    }

    fn find_player(&self, msg: &Message) -> Option<usize> {
        let id = msg.get("player_id").and_then(Value::as_u32)?;
        self.account.players.iter().position(|p| p.player_id == id)
    }

    fn player(&self) -> &Player {
        &self.account.players[self.selected.unwrap_or(0)]
    }
}
