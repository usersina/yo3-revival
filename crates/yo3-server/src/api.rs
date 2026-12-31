//! The admin API (#25): every administrative operation, one versioned JSON endpoint, and the audit log.
//!
//! `POST /api/admin/v1/<op>` on the server's loopback HTTP port, with `Authorization: Bearer <token>` (the token in
//! `data/admin.json`, readable by the host's user only) and the operation as a JSON object ([`Op`], tagged by `op`).
//! The answer is `{"ok": true, "result": ...}` or `{"ok": false, "error": "..."}`. The CLI, the desktop app and later
//! the admin panel (#36) are its clients.
//!
//! Each operation is one function ([`Api::apply`]): it checks its values, applies the change to the running server's
//! state (in memory and in the database together), then writes an audit row: who, from where, what, on what, the
//! values before and after. Give BP commits the change, mail, audit and retry receipt together before publishing.
//! Invite/code, profile/role, credential, gift and live-setting changes also commit audit and receipt with their change. Other operations are
//! being adapted. With no server running, the CLI runs on the data folder (it
//! holds the folder's lock meanwhile), and those changes are audited too, from "offline".
//!
//! No player connection reaches these routes: the TLS HTTP role forwards only the game's files (`transport.rs`), and
//! a request without the token is refused even from this machine.
use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::accounts::Directory;
use crate::admin::{Live, Response, same};
use crate::front::Hub;
use crate::lock::Locked;
use crate::store::AuditRow;

pub mod give_bp;
pub mod card_images;
pub mod mutation;
pub mod codes;
pub mod invites;
pub mod profiles;
pub mod credentials;
pub mod keys;
pub mod gifts;
pub mod provider;
pub mod decks;
pub mod tags;
pub mod settings;
pub mod moderation;
pub mod deletion;
pub mod player_deletion;
pub mod server;
pub mod news;
pub mod observability;
pub mod backups;
pub mod reports;
pub mod problem_reports;
pub mod banlist;
pub mod championship;
pub mod official;
pub use give_bp::{GiveBpRequest, GiveBpResult};
pub use mutation::{Actor, MutationError, MutationErrorCode};

/// The path every operation is under.
pub const PREFIX: &str = "/api/admin/v1/";

/// An administrative operation, as the API takes it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Op {
    /// Whether the server is ready, who is online, how many duels run.
    Status,
    /// A pass into the dashboard for the owner of a server Desktop runs, and the dashboard's port (`owner_door.rs`):
    /// good once, for a minute.
    OwnerPass,
    Accounts,
    /// A key account with these players (none: the starting players).
    CreateAccount { #[serde(default)] names: Vec<String> },
    AddPlayer { who: String, name: String },
    /// The key of an account (a User ID or a player's name), made if it has none.
    Key { who: String },
    Rename { old: String, new: String },
    SetCountry { who: String, code: String },
    Countries,
    Titles,
    GrantTitle { player: String, title: String },
    GiveBp { who: String, amount: u32 },
    /// `count` copies (1 when none) of one artwork of a card (#19), by its English name or Konami id; `art` its first
    /// when none. The player's trunk has them at its next request (Edit Deck, the shop).
    GiveCards { player: String, card: String, #[serde(default)] art: Option<u32>, #[serde(default)] count: Option<u32> },
    /// Every artwork of every card, topped up to three copies beyond the starting cards, for `player` or, with none, for
    /// every player: Desktop's Unlock all cards on your own server. Each player who got cards gets a letter.
    UnlockCards { #[serde(default)] player: Option<String> },
    /// How many of every card (each artwork) `player` holds, starting cards included (the first player when none or not
    /// found), out of how many there are, and how many an unlock for every player would give now (Desktop's Unlock all
    /// cards: `new` is every card before the first unlock, then those an update added since).
    Collection { #[serde(default)] player: Option<String> },
    /// A player's card tags (`card_tags.rs`; the first player when none or not found): each tagged card they own with its
    /// tags (Destiny, Ace, Trump, Tag A–D).
    CardTags { #[serde(default)] player: Option<String> },
    /// One of the player's cards tagged (`off`: untagged) as the chat's `tag CARD TAG` does (`api/tags.rs`; the first
    /// player when none): CARD a name or Konami id, TAG destiny, ace, trump or a-d. Ace and Trump move off another card.
    TagCard { #[serde(default)] player: Option<String>, card: String, tag: String, #[serde(default)] off: bool },
    /// The player's decks (the first player when none): the starter deck unless deleted, then the uploaded ones.
    Decks { #[serde(default)] player: Option<String> },
    /// An EDOPro deck (a `.ydk` file's text or a `ydke://` link) kept as one of the player's decks (`name`, a free one
    /// when taken): in Load Deck the next time the game lists the decks (`api/decks.rs`).
    ImportDeck { #[serde(default)] player: Option<String>, #[serde(default)] name: String, ydk: String },
    /// One of the player's decks as an EDOPro `.ydk` file and `ydke://` link.
    ExportDeck { #[serde(default)] player: Option<String>, deck: String },
    /// One of the player's decks renamed (`ydk::rename`): every PC the player uses drops the old name's file at the game's
    /// next start, and writes the new one.
    RenameDeck { #[serde(default)] player: Option<String>, deck: String, name: String },
    /// One of the player's decks deleted (`ydk::delete`), from every PC the player uses at the game's next start.
    DeleteDeck { #[serde(default)] player: Option<String>, deck: String },
    /// A deck recipe for Load Deck's Official tab (#19), by its title or preset id; `cards` gives the recipe's cards too.
    /// The game shows it at the player's next login or after their next duel.
    GiveRecipe { player: String, deck: String, #[serde(default)] cards: bool },
    /// The deck recipes the host can give: preset id, title and how many cards.
    Recipes,
    Codes,
    /// A BOOSTERPASS code; a random one when `code` is empty.
    AddCode { #[serde(default)] code: String, bp: u32, #[serde(default)] uses: Option<u32> },
    RemoveCode { code: String },
    Invite { #[serde(default)] uses: Option<u32>, #[serde(default)] days: Option<u32> },
    Invites,
    /// Provision a password account with a caller-generated one-time setup code.
    AddUser { user: String, code: credentials::AccessCode },
    ResetCode { user: String, code: credentials::AccessCode },
    SetRole { user: String, role: String },
    /// Local recovery of a staff account's second factor: removes its authenticator and recovery codes and ends its
    /// staff sessions. A host operation (the CLI and the management API), never a route of the staff dashboard.
    StaffMfaReset { user: String },
    Settings,
    Set { name: String, value: String },
    Reset { name: String },
    /// Players' problem reports (problems.rs), newest first: WHO's only when given (50 when no limit is given).
    ProblemReports { #[serde(default)] who: Option<String>, #[serde(default)] limit: Option<u32> },
    /// One problem report with its logs.
    ProblemReport { id: String },
    /// The newest audit rows (50 when no limit is given).
    Audit { #[serde(default)] limit: Option<u32> },
    Shutdown { run_id: String },
    /// Moderation (#26). WHO is a User ID or one of its players' names.
    /// Disconnects the account's game: it shows its own disconnect dialog.
    Kick { who: String },
    /// A debug duel's command (#104, `devduel`) for WHO's NPC duel, as `!dev LINE` in their chat: the running server's
    /// `debug-duels` must be on and the duel started with it.
    Dev { who: String, line: String },
    /// Sign-in refused (for `days`, or until lifted), every device signed out, the game disconnected.
    Ban { who: String, #[serde(default)] reason: String, #[serde(default)] days: Option<u32> },
    /// Sign-in refused (for `days`, or until lifted); a game already signed in plays on until it logs in again.
    Restrict { who: String, #[serde(default)] reason: String, #[serde(default)] days: Option<u32> },
    /// Lifts a ban or a restriction.
    Lift { who: String },
    /// The account's chat lines go nowhere (for `minutes`, or until lifted).
    Mute { who: String, #[serde(default)] reason: String, #[serde(default)] minutes: Option<u32> },
    Unmute { who: String },
    /// Every device signed out and the game disconnected (a moderator's Sign out everywhere).
    SignOut { who: String },
    /// Maintenance in `minutes` (the game's countdown until then) with `message`; `off` calls it off.
    Maintenance { #[serde(default)] minutes: Option<u32>, #[serde(default)] message: Option<String>, #[serde(default)] off: bool },
    /// Deletes an account (security review #39): its players and everything kept for them, its sign-ins and devices;
    /// its game is disconnected. The audit log keeps only who deleted which User ID and when.
    DeleteAccount { who: String },
    /// Deletes one player for good, with everything kept for them; their account and its other players stay.
    DeletePlayer { player: String },
    /// One account in full (#36): its User ID, role, standing, mute, devices, BP, and each player's collection and record.
    Account { who: String },
    /// The database backups, newest first, with their times and sizes.
    Backups,
    /// A backup now (besides the hourly ones).
    BackUp,
    /// Player reports (#44): the ones with this status (open, handled, dismissed; all when none), newest first.
    Reports { #[serde(default)] status: Option<String>, #[serde(default)] limit: Option<u32> },
    /// Marks a report handled or dismissed (`status`), with a note.
    HandleReport { id: u32, status: String, #[serde(default)] note: String },
    /// The banlist an account logs in with (#63): a banlist by id or name, or `default` for the server's.
    SetBanlist { who: String, banlist: String },
    /// The game's banlists and the one an account without a choice logs in with.
    Banlists,
    /// A player's own banlists (#77, `crate::player_banlists::operate`): `request` is `{op: "banlists" | "banlist_import"
    /// | "banlist_export" | "banlist_delete", name?, conf?}`, for the player's account (`player`, else the first). On the
    /// running server only; Desktop works on a stopped one's folder itself (`player_banlists::offline`).
    PlayerBanlist { #[serde(default)] player: Option<String>, request: Value },
    /// The Stadium's official events (#18) with their standings, newest first.
    Events,
    /// Schedules an official event: KIND (gunslinger, duelist-trial, evolution, ultimate, anniversary), its name, and
    /// when it starts and ends (`parse_time`). `regulation` is a banlist by id or name (any when omitted); the prize is
    /// BP, for taking part and for reaching a score.
    CreateEvent { kind: String, name: String, start: String, end: String, #[serde(default)] regulation: Option<String>,
        #[serde(default)] participation_bp: u32, #[serde(default)] threshold: u32, #[serde(default)] threshold_bp: u32 },
    /// Changes an event that has not finished; what is left out stays. `regulation` `any` clears the banlist.
    EditEvent { id: u32, #[serde(default)] name: Option<String>, #[serde(default)] start: Option<String>, #[serde(default)] end: Option<String>,
        #[serde(default)] regulation: Option<String>, #[serde(default)] participation_bp: Option<u32>, #[serde(default)] threshold: Option<u32>,
        #[serde(default)] threshold_bp: Option<u32> },
    /// Cancels an event: it leaves the game's list and nothing is paid.
    CancelEvent { id: u32 },
    /// The Championships (#17) with their entries and results, newest first.
    Championships,
    /// Schedules the Championship: a name, when entries open (`entry_open`, now when omitted) and close, and the start
    /// (`parse_time`), all within one day. `min_duels`: duels a player must have played to enter. BP prizes: to everyone
    /// drawn, to both finalists, to the winner.
    CreateChampionship { name: String, #[serde(default)] entry_open: Option<String>, entry_close: String, start: String, #[serde(default)] min_duels: u32,
        #[serde(default)] participation_bp: u32, #[serde(default)] finalist_bp: u32, #[serde(default)] winner_bp: u32 },
    /// Changes a Championship that has not started; what is left out stays.
    EditChampionship { id: u32, #[serde(default)] name: Option<String>, #[serde(default)] entry_open: Option<String>, #[serde(default)] entry_close: Option<String>,
        #[serde(default)] start: Option<String>, #[serde(default)] min_duels: Option<u32>, #[serde(default)] participation_bp: Option<u32>,
        #[serde(default)] finalist_bp: Option<u32>, #[serde(default)] winner_bp: Option<u32> },
    /// Cancels a Championship that has not started: the game stops listing it.
    CancelChampionship { id: u32 },
    /// The server's newest log lines (`problems`: only warnings and errors), newest first.
    Logs { #[serde(default)] limit: Option<u32>, #[serde(default)] problems: bool },
    /// The language-model providers NPCs may play and speak with (#120, #130, `api/provider.rs`): the list, the one
    /// used, each one's service, URL and model, whether a token is saved, never the token.
    Provider,
    /// Sets the provider: an OpenAI-compatible URL (http or https) and the model; `token` replaces the saved token
    /// (empty removes it, left out keeps it). The token is kept sealed and never shown.
    SetProvider { url: String, model: String, #[serde(default)] token: Option<crate::model::Secret> },
    /// No provider: NPCs play and speak as the duel bot and their lines file.
    ClearProvider,
    /// Adds a provider (`id` left out) or changes one, and NPCs use it (`provider::ProviderRequest::Save`).
    SaveProvider { #[serde(default)] id: Option<String>, name: String, service: crate::model::Service, #[serde(default)] url: Option<String>, model: String,
        #[serde(default)] token: Option<crate::model::Secret> },
    /// NPCs use this provider (left out: none).
    UseProvider { #[serde(default)] id: Option<String> },
    /// A copy of a provider, its key too.
    DuplicateProvider { id: String },
    /// Removes a provider from the list.
    RemoveProvider { id: String },
    /// The models a provider lists (`{url}/models`): provider `id`'s (else the one used), or at the URL given. A saved
    /// token goes only to its own provider's URL.
    ProviderModels { #[serde(default)] url: Option<String>, #[serde(default)] token: Option<crate::model::Secret>, #[serde(default)] id: Option<String>,
        #[serde(default)] service: Option<crate::model::Service> },
    /// Tests a provider: reachable, the token accepted, the model answering; records which JSON mode works.
    TestProvider { #[serde(default)] url: Option<String>, #[serde(default)] model: Option<String>, #[serde(default)] token: Option<crate::model::Secret>,
        #[serde(default)] id: Option<String>, #[serde(default)] service: Option<crate::model::Service> },
}

impl Op {
    /// Operations migrated to a committed change/audit/receipt boundary.
    fn receipted(&self) -> bool { matches!(self, Self::BackUp | Self::Shutdown { .. } | Self::DeleteAccount { .. } | Self::DeletePlayer { .. } | Self::Kick { .. } | Self::Ban { .. } | Self::Restrict { .. } | Self::Lift { .. } | Self::Mute { .. } | Self::Unmute { .. } | Self::SignOut { .. } | Self::Set { .. } | Self::Reset { .. } | Self::Maintenance { .. } | Self::GiveCards { .. } | Self::UnlockCards { .. } | Self::ImportDeck { .. } | Self::RenameDeck { .. } | Self::DeleteDeck { .. } | Self::TagCard { .. } | Self::GiveRecipe { .. } | Self::GrantTitle { .. } | Self::CreateAccount { .. } | Self::Key { .. } | Self::GiveBp { .. } | Self::AddCode { .. } | Self::RemoveCode { .. } | Self::Invite { .. } | Self::AddPlayer { .. } | Self::Rename { .. } | Self::SetCountry { .. } | Self::SetRole { .. } | Self::AddUser { .. } | Self::ResetCode { .. } | Self::SetProvider { .. } | Self::ClearProvider | Self::SaveProvider { .. } | Self::UseProvider { .. } | Self::DuplicateProvider { .. } | Self::RemoveProvider { .. }) }
    /// Its name in the API's path and the audit log.
    pub fn name(&self) -> String {
        serde_json::to_value(self).ok().and_then(|v| v["op"].as_str().map(str::to_owned)).unwrap_or_default()
    }

    /// Whether it changes anything (and so writes an audit row).
    pub fn changes(&self) -> bool {
        !matches!(self, Op::Status | Op::Accounts | Op::Countries | Op::Titles | Op::Recipes | Op::Collection { .. } | Op::CardTags { .. } | Op::Decks { .. } | Op::ExportDeck { .. } | Op::PlayerBanlist { .. } | Op::Codes | Op::Invites | Op::Settings | Op::Audit { .. }
            | Op::Account { .. } | Op::Backups | Op::Logs { .. } | Op::Reports { .. } | Op::Banlists | Op::Events | Op::ProblemReports { .. } | Op::ProblemReport { .. } | Op::Provider
            // A provider's model list and test only read (its key too): no lock held while they wait on the network.
            | Op::ProviderModels { .. } | Op::TestProvider { .. })
    }

    /// Whether a moderator may run it (the admin panel, #36): looking, moderation, invites and reset codes. Settings,
    /// maintenance, BP, codes, keys, roles, backups and stopping the server are an admin's.
    pub fn for_moderators(&self) -> bool {
        matches!(self, Op::Status | Op::Accounts | Op::Account { .. } | Op::Countries | Op::Titles | Op::Codes | Op::Invites
            | Op::Settings | Op::Audit { .. } | Op::Logs { .. } | Op::Backups | Op::Invite { .. } | Op::ResetCode { .. }
            | Op::Rename { .. } | Op::Kick { .. } | Op::Ban { .. } | Op::Restrict { .. } | Op::Lift { .. } | Op::Mute { .. }
            | Op::Unmute { .. } | Op::SignOut { .. } | Op::Reports { .. } | Op::HandleReport { .. } | Op::SetBanlist { .. } | Op::Banlists | Op::Events
            | Op::ProblemReports { .. } | Op::ProblemReport { .. })
    }

    /// The account it acts on, if it acts on one (a User ID or a player's name).
    fn account(&self) -> Option<&str> {
        match self {
            Op::ResetCode { user, .. } | Op::SetRole { user, .. } | Op::StaffMfaReset { user } => Some(user),
            Op::Rename { old, .. } => Some(old),
            Op::Kick { who } | Op::Ban { who, .. } | Op::Restrict { who, .. } | Op::Lift { who } | Op::Mute { who, .. }
            | Op::Unmute { who } | Op::SignOut { who } | Op::GiveBp { who, .. } | Op::SetCountry { who, .. } | Op::Key { who }
            | Op::AddPlayer { who, .. } | Op::DeleteAccount { who } | Op::SetBanlist { who, .. } => Some(who),
            Op::GrantTitle { player, .. } | Op::GiveCards { player, .. } | Op::GiveRecipe { player, .. } | Op::DeletePlayer { player } => Some(player),
            _ => None,
        }
    }

    /// What it acts on, for the audit log.
    fn target(&self) -> String {
        match self {
            Op::AddPlayer { who, .. } | Op::Key { who } | Op::SetCountry { who, .. } | Op::GiveBp { who, .. } => who.clone(),
            Op::Rename { old, .. } => old.clone(),
            Op::GrantTitle { player, .. } | Op::GiveCards { player, .. } | Op::GiveRecipe { player, .. } | Op::DeletePlayer { player } => player.clone(),
            Op::UnlockCards { player } => player.clone().unwrap_or_else(|| "every player".into()),
            Op::TagCard { player, card, .. } => format!("{} ({card})", player.clone().unwrap_or_else(|| "the first player".into())),
            Op::ImportDeck { player, name, .. } => format!("{} ({name})", player.clone().unwrap_or_else(|| "the first player".into())),
            Op::RenameDeck { player, deck, .. } | Op::DeleteDeck { player, deck } => format!("{} ({deck})", player.clone().unwrap_or_else(|| "the first player".into())),
            Op::AddUser { user, .. } | Op::ResetCode { user, .. } | Op::SetRole { user, .. } | Op::StaffMfaReset { user } => user.clone(),
            Op::Kick { who } | Op::Ban { who, .. } | Op::Restrict { who, .. } | Op::Lift { who } | Op::Mute { who, .. }
            | Op::Unmute { who } | Op::SignOut { who } | Op::Dev { who, .. } => who.clone(),
            Op::Set { name, .. } | Op::Reset { name } => name.clone(),
            Op::CreateAccount { names } => names.join(", "),
            Op::AddCode { code, .. } | Op::RemoveCode { code } => code.clone(),
            Op::Account { who } | Op::DeleteAccount { who } | Op::SetBanlist { who, .. } => who.clone(),
            Op::HandleReport { id, .. } => format!("report {id}"),
            Op::EditEvent { id, .. } | Op::CancelEvent { id } => format!("event {id}"),
            Op::EditChampionship { id, .. } | Op::CancelChampionship { id } => format!("Championship {id}"),
            Op::CreateChampionship { name, .. } => name.clone(),
            Op::CreateEvent { name, .. } => name.clone(),
            Op::SetProvider { url, .. } => url.clone(),
            Op::SaveProvider { id, name, .. } => id.clone().unwrap_or_else(|| name.clone()),
            Op::UseProvider { id } => id.clone().unwrap_or_else(|| "none".into()),
            Op::DuplicateProvider { id } | Op::RemoveProvider { id } => id.clone(),
            _ => String::new(),
        }
    }

    /// Its values for the audit log, without secrets (a password's hash).
    fn detail(&self) -> Option<Value> {
        let mut v = serde_json::to_value(self).ok()?;
        let fields = v.as_object_mut()?;
        fields.remove("op");
        fields.remove("hash");
        if matches!(self, Self::AddUser { .. } | Self::ResetCode { .. }) { fields.remove("code"); }
        fields.remove("token");
        (!fields.is_empty()).then_some(v)
    }
}

/// What the status operation reports besides the players: set by a running server.
#[derive(Clone, Debug, Default)]
pub struct Status {
    pub engine_problem: Option<String>,
    pub listen: Option<SocketAddr>,
    pub diagnostic_id: Option<String>,
    /// When the server started, for its uptime.
    pub started: Option<std::time::Instant>,
}

/// The server process's resident memory in bytes, where the system says (Linux).
pub fn memory_bytes() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let kb: u64 = status.lines().find_map(|l| l.strip_prefix("VmRSS:"))?.trim().trim_end_matches("kB").trim().parse().ok()?;
    Some(kb * 1024)
}

/// The newest backup's folder name and its age in seconds.
pub fn last_backup(dir: &std::path::Path) -> Option<(String, u64)> {
    let newest = crate::store::backups(dir).into_iter().next()?;
    let age = std::fs::metadata(newest.join("server.db")).and_then(|m| m.modified()).ok()?.elapsed().map_or(0, |d| d.as_secs());
    Some((newest.file_name()?.to_string_lossy().into_owned(), age))
}

/// What the operations act on: a running server's state, or a stopped server's data folder.
pub struct Api {
    pub accounts: Arc<Mutex<Directory>>,
    pub settings: Arc<crate::settings::Live>,
    /// The online players (none when the server isn't running).
    pub hub: Option<Arc<Mutex<Hub>>>,
    /// The signed-in sessions, which a kick, a ban or maintenance ends (none when the server isn't running).
    pub sessions: Option<Arc<Mutex<crate::auth::Sessions>>>,
    /// Stops the running server.
    pub shutdown: Option<tokio::sync::watch::Sender<bool>>,
    pub status: Status,
    /// The owner's way into the dashboard: only on a running server Desktop owns, with its pages.
    pub owner: Option<crate::owner_door::Door>,
    /// Where the audit log is kept (none: in memory, for tests).
    pub data_dir: Option<PathBuf>,
    /// The game, for the country and title tables.
    pub game_dir: PathBuf,
    pub titles: Option<Arc<crate::titles::TitleData>>,
    /// The running server's world, for the collection a gift of cards pushes (none: no push).
    pub world: Option<Arc<crate::front::World>>,
    /// The cards and recipes the host can give, read from the game at the first gift.
    card_images: std::sync::OnceLock<card_images::CardImages>,
    gifts: std::sync::OnceLock<Arc<crate::gifts::Gifts>>,
    /// "server" for a running server's operations, "offline" for the CLI's on a stopped server's folder.
    pub origin: &'static str,
    run_id: String,
    memory: Mutex<Vec<AuditRow>>,
    effects: Mutex<std::collections::HashMap<(String,String), crate::store::EffectState>>,
    receipts: Mutex<std::collections::HashMap<(String, String), crate::store::Receipt>>,
    /// The key that seals staff authenticator seeds, read at first use (`staff_mfa.rs`).
    pub(crate) mfa_key: Mutex<Option<[u8; 32]>>,
    /// The key that seals the language-model provider's token, read at first use (`api/provider.rs`).
    provider_key: Mutex<Option<[u8; 32]>>,
    /// The provider when there is no data folder (tests).
    provider_memory: Mutex<Option<crate::model::Providers>>,
    /// The official events when there is neither a hub nor a data folder (tests).
    official_memory: Mutex<crate::official::Official>,
    /// The Championships when there is neither a hub nor a data folder (tests).
    championship_memory: Mutex<crate::championship::Championships>,
}

type Done = Result<(Value, Option<Value>, Option<Value>), String>;

impl Api {
    pub fn new(accounts: Arc<Mutex<Directory>>, settings: Arc<crate::settings::Live>, data_dir: Option<PathBuf>, game_dir: PathBuf, origin: &'static str) -> Api {
        Api { accounts, settings, hub: None, sessions: None, shutdown: None, status: Status::default(), owner: None, data_dir, game_dir, titles: None, world: None, gifts: Default::default(), card_images: Default::default(), origin, run_id: crate::logins::new_token(), memory: Mutex::default(), effects: Mutex::default(), receipts: Mutex::default(), mfa_key: Mutex::default(), provider_key: Mutex::default(), provider_memory: Mutex::default(), official_memory: Mutex::default(), championship_memory: Mutex::default() }
    }

    /// Runs `op` for `actor` and writes its audit row: its result, or why it was refused.
    pub fn apply(&self, op: &Op, actor: &str) -> Result<Value, String> { self.apply_as(op, actor, self.origin, None) }

    /// Runs `op` for a signed-in staff account of `role` (the admin panel, #36), audited from `origin`. A moderator
    /// runs only [`Op::for_moderators`], and not on a staff account (no moderator resets an admin's password). With no
    /// role, the host's token holder, everything.
    pub fn apply_as(&self, op: &Op, actor: &str, origin: &str, role: Option<crate::logins::Role>) -> Result<Value, String> {
        self.apply_request(op, actor, origin, role, &crate::logins::new_token())
    }

    /// The same operation with a caller's stable retry ID for migrated transactional mutations.
    pub fn apply_request(&self, op: &Op, actor: &str, origin: &str, role: Option<crate::logins::Role>, request_id: &str) -> Result<Value, String> {
        use crate::logins::Role;
        match role {
            None | Some(Role::Admin) => {}
            Some(Role::Player) => return Err("only admins and moderators may do that".into()),
            Some(Role::Moderator) => {
                if !op.for_moderators() { return Err(format!("only an admin may do that ({})", op.name())) }
                let d = self.accounts.locked();
                let staff = op.account().and_then(|who| d.user_of(who)).and_then(|u| d.login_by_id(u)).is_some_and(|l| l.staff());
                let own = op.account().is_some_and(|who| who.eq_ignore_ascii_case(actor));
                if staff && !own && !matches!(op, Op::Account { .. }) { return Err("a moderator can't act on an admin's or another moderator's account".into()) }
            }
        }
        if let Some(done) = self.player_feature(op, actor, origin, role) { return done }
        if matches!(op, Op::Provider | Op::ProviderModels { .. } | Op::TestProvider { .. }) {
            let caller = if role.is_none() { Actor::Host { by: actor } } else {
                let id = self.accounts.locked().login_of(actor).map(|(id, _)| id).ok_or("only an admin may do that")?;
                Actor::Staff { user_id: id }
            };
            return self.provider_feature(op, caller, origin).expect("a provider operation")
        }
        if op.receipted() {
            let caller = if role.is_none() { Actor::Host { by: actor } } else {
                let id = self.accounts.locked().login_of(actor).map(|(id, _)| id).ok_or("only an admin may do that")?;
                Actor::Staff { user_id: id }
            };
            return self.typed_change(op, request_id, caller, origin).map_err(|e| e.to_string())
        }
        let (result, before, after) = self.run(op)?;
        if op.changes() {
            let (target, detail) = (op.target(), op.detail());
            let row = AuditRow { at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true), actor: actor.into(),
                origin: origin.into(), op: op.name(), target, before, after, detail };
            match &self.data_dir {
                Some(dir) => if let Err(e) = crate::store::audit(dir, &row) { tracing::error!("audit row not written ({}): {e}", row.op) },
                None => self.memory.locked().push(row),
            }
        }
        Ok(result)
    }

    /// The operations on player reports and banlists (#44, #63): each audits itself.
    fn player_feature(&self, op: &Op, actor: &str, origin: &str, role: Option<crate::logins::Role>) -> Option<Result<Value, String>> {
        use crate::reports::Status;
        if !matches!(op, Op::Reports { .. } | Op::HandleReport { .. } | Op::SetBanlist { .. } | Op::Banlists | Op::Events | Op::CreateEvent { .. } | Op::EditEvent { .. } | Op::CancelEvent { .. }
            | Op::Championships | Op::CreateChampionship { .. } | Op::EditChampionship { .. } | Op::CancelChampionship { .. }) { return None }
        let caller = if role.is_none() { Actor::Host { by: actor } } else {
            match self.accounts.locked().login_of(actor).map(|(id, _)| id) {
                Some(user_id) => Actor::Staff { user_id },
                None => return Some(Err("only an admin may do that".into())),
            }
        };
        let status = |s: &str| match s.trim().to_ascii_lowercase().as_str() {
            "open" => Ok(Status::Open), "handled" => Ok(Status::Handled), "dismissed" => Ok(Status::Dismissed),
            _ => Err(format!("a report's status is open, handled or dismissed, not {s:?}")),
        };
        Some((|| -> Result<Value, String> {
            match op {
                Op::Reports { status: s, limit } => {
                    let query = reports::ReportQuery { status: s.as_deref().filter(|s| !s.is_empty() && *s != "all").map(status).transpose()?, limit: *limit };
                    let list = self.list_reports(&query, caller).map_err(|e| e.to_string())?;
                    let lines: Vec<String> = list.reports.iter().map(|r| format!("#{}\t{}\t{} -> {}\t{}{}", r.report.id, serde_json::to_value(r.report.status).ok().and_then(|v| v.as_str().map(str::to_owned)).unwrap_or_default(),
                        r.report.reporter, r.report.target, r.report.reason, r.report.note.as_ref().map(|n| format!(" [{n}]")).unwrap_or_default())
                        + &r.report.recording.as_ref().map(|id| format!("\trecording {id}")).unwrap_or_default()).collect();
                    let message = if lines.is_empty() { "no reports".to_string() } else { lines.join("\n") };
                    Ok(json!({ "reports": list.reports, "open": list.open, "message": message }))
                }
                Op::HandleReport { id, status: s, note } => {
                    let status = status(s)?;
                    let done = self.handle_report(&reports::HandleReportRequest { report_id: *id, status, note: note.clone() }, caller, origin).map_err(|e| e.to_string())?;
                    Ok(json!({ "report": done.report, "message": done.message }))
                }
                Op::SetBanlist { who, banlist } => {
                    let names = self.banlist_names_for_ops();
                    let user_id = self.accounts.locked().user_of(who).ok_or_else(|| format!("no account with the User ID or a player named {who:?}"))?;
                    let id = if banlist.trim().eq_ignore_ascii_case("default") { None } else {
                        Some(crate::regulation_by(banlist, &names)?)
                    };
                    let done = self.set_banlist(&banlist::SetBanlistRequest { user_id, banlist: id }, caller, origin).map_err(|e| e.to_string())?;
                    let message = if done.chosen { format!("{who} logs in with {} from their next login", done.banlist.name) } else { format!("{who} logs in with the server's banlist ({}) from their next login", done.banlist.name) };
                    Ok(json!({ "banlist": done, "message": message }))
                }
                Op::Events => {
                    let list = self.list_events(caller).map_err(|e| e.to_string())?;
                    let lines: Vec<String> = list.events.iter().map(|e| format!("#{}\t{}\t{:?}\t{} to {}\t{} entrants\t\"{}\"", e.event_id, e.kind.title(), e.phase,
                        e.start.format("%Y-%m-%d %H:%M"), e.end.format("%Y-%m-%d %H:%M"), e.entrants, e.name)).collect();
                    let message = if lines.is_empty() { "no official events".to_string() } else { lines.join("\n") };
                    Ok(json!({ "events": list.events, "message": message }))
                }
                Op::CreateEvent { kind, name, start, end, regulation, participation_bp, threshold, threshold_bp } => {
                    let now = chrono::Utc::now();
                    let kind = crate::official::Kind::parse(kind).ok_or_else(|| format!("no event kind {kind:?}: gunslinger, duelist-trial, evolution, ultimate or anniversary"))?;
                    let regulation = self.regulation_arg(regulation.as_deref())?;
                    let request = official::CreateEventRequest { kind, name: name.clone(), start: official::parse_time(start, now)?, end: official::parse_time(end, now)?,
                        regulation, prize: crate::official::Prize { participation_bp: *participation_bp, threshold: *threshold, threshold_bp: *threshold_bp } };
                    let done = self.create_event(&request, caller, origin).map_err(|e| e.to_string())?;
                    Ok(json!({ "event": done.event, "message": done.message }))
                }
                Op::EditEvent { id, name, start, end, regulation, participation_bp, threshold, threshold_bp } => {
                    let now = chrono::Utc::now();
                    let time = |t: &Option<String>| t.as_deref().map(|t| official::parse_time(t, now)).transpose();
                    let prize = if participation_bp.is_some() || threshold.is_some() || threshold_bp.is_some() {
                        let old = self.list_events(caller).map_err(|e| e.to_string())?.events.into_iter().find(|e| e.event_id == *id).map(|e| e.prize)
                            .ok_or_else(|| format!("no official event {id}"))?;
                        Some(crate::official::Prize { participation_bp: participation_bp.unwrap_or(old.participation_bp), threshold: threshold.unwrap_or(old.threshold),
                            threshold_bp: threshold_bp.unwrap_or(old.threshold_bp) })
                    } else { None };
                    let any = regulation.as_deref().is_some_and(|r| r.trim().eq_ignore_ascii_case("any"));
                    let request = official::EditEventRequest { event_id: *id, name: name.clone(), start: time(start)?, end: time(end)?,
                        regulation: if any { Some(0) } else { self.regulation_arg(regulation.as_deref())? }, prize };
                    let done = self.edit_event(&request, caller, origin).map_err(|e| e.to_string())?;
                    Ok(json!({ "event": done.event, "message": done.message }))
                }
                Op::CancelEvent { id } => {
                    let done = self.cancel_event(&official::CancelEventRequest { event_id: *id }, caller, origin).map_err(|e| e.to_string())?;
                    Ok(json!({ "event": done.event, "message": done.message }))
                }
                Op::Championships => {
                    let list = self.list_championships(caller).map_err(|e| e.to_string())?;
                    let lines: Vec<String> = list.championships.iter().map(|c| format!("#{}\t{:?}\t{} to {} (start {})\t{} entrants\t\"{}\"", c.championship_id, c.state,
                        c.entry_open.format("%Y-%m-%d %H:%M"), c.entry_close.format("%H:%M"), c.start.format("%H:%M"), c.entrants.len(), c.name)).collect();
                    let message = if lines.is_empty() { "no Championships".to_string() } else { lines.join("\n") };
                    Ok(json!({ "championships": list.championships, "message": message }))
                }
                Op::CreateChampionship { name, entry_open, entry_close, start, min_duels, participation_bp, finalist_bp, winner_bp } => {
                    let now = chrono::Utc::now();
                    let request = championship::CreateChampionshipRequest { name: name.clone(), entry_open: entry_open.as_deref().map(|t| official::parse_time(t, now)).transpose()?,
                        entry_close: official::parse_time(entry_close, now)?, start: official::parse_time(start, now)?, min_duels: *min_duels,
                        prize: crate::championship::ChampionshipPrize { participation_bp: *participation_bp, finalist_bp: *finalist_bp, winner_bp: *winner_bp } };
                    let done = self.create_championship(&request, caller, origin).map_err(|e| e.to_string())?;
                    Ok(json!({ "championship": done.championship, "message": done.message }))
                }
                Op::EditChampionship { id, name, entry_open, entry_close, start, min_duels, participation_bp, finalist_bp, winner_bp } => {
                    let now = chrono::Utc::now();
                    let time = |t: &Option<String>| t.as_deref().map(|t| official::parse_time(t, now)).transpose();
                    let prize = if participation_bp.is_some() || finalist_bp.is_some() || winner_bp.is_some() {
                        let old = self.list_championships(caller).map_err(|e| e.to_string())?.championships.into_iter().find(|c| c.championship_id == *id).map(|c| c.prize)
                            .ok_or_else(|| format!("no Championship {id}"))?;
                        Some(crate::championship::ChampionshipPrize { participation_bp: participation_bp.unwrap_or(old.participation_bp), finalist_bp: finalist_bp.unwrap_or(old.finalist_bp),
                            winner_bp: winner_bp.unwrap_or(old.winner_bp) })
                    } else { None };
                    let request = championship::EditChampionshipRequest { championship_id: *id, name: name.clone(), entry_open: time(entry_open)?, entry_close: time(entry_close)?,
                        start: time(start)?, min_duels: *min_duels, prize };
                    let done = self.edit_championship(&request, caller, origin).map_err(|e| e.to_string())?;
                    Ok(json!({ "championship": done.championship, "message": done.message }))
                }
                Op::CancelChampionship { id } => {
                    let done = self.cancel_championship(&championship::CancelChampionshipRequest { championship_id: *id }, caller, origin).map_err(|e| e.to_string())?;
                    Ok(json!({ "championship": done.championship, "message": done.message }))
                }
                Op::Banlists => {
                    let choices = self.banlist_choices(caller).map_err(|e| e.to_string())?;
                    let mut lines = vec![format!("server default: {}", choices.server_default.name)];
                    lines.extend(choices.choices.iter().map(|c| format!("{}\t{}", c.id, c.name)));
                    Ok(json!({ "banlists": choices, "message": lines.join("\n") }))
                }
                _ => unreachable!(),
            }
        })())
    }

    fn typed_change(&self, op: &Op, id: &str, actor: Actor<'_>, origin: &str) -> Result<Value, MutationError> {
        match op {
            Op::BackUp => self.create_backup(&backups::CreateBackupRequest {},id,actor,origin).and_then(|r| {
                if r.backup==crate::store::EffectState::Failed {return Err(MutationError::new(MutationErrorCode::PersistenceFailed,"Backup failed. Inspect the server logs; retrying this ID only checks the saved result."))}
                let mut value=json!(r.result);value["backup"]=json!(r.backup);value["message"]=json!(if r.backup==crate::store::EffectState::Completed {"Backup completed."}else{"Backup outcome unknown. Inspect the backup list and server logs."});Ok(value)
            }),
            Op::Shutdown { run_id } => self.request_stop(&server::StopRequest { run_id: run_id.clone() }, id, actor, origin).map(|r| {
                let mut value=json!(r.result);value["stop"]=json!(r.stop);value["stopping"]=json!(true);value
            }),
            Op::DeleteAccount { .. } => self.named_deletion(op, id, actor, origin),
            Op::DeletePlayer { .. } => self.named_player_deletion(op, id, actor, origin),
            Op::Kick { .. } | Op::Ban { .. } | Op::Restrict { .. } | Op::Lift { .. } | Op::Mute { .. } | Op::Unmute { .. } | Op::SignOut { .. } => self.named_moderation(op, id, actor, origin),
            Op::Set { .. } | Op::Reset { .. } | Op::Maintenance { .. } => self.named_setting(op, id, actor, origin),
            Op::GiveBp { who, amount } => self.give_bp(&GiveBpRequest { who: who.clone(), amount: *amount }, id, actor, origin).map(|r| json!(r)),
            Op::AddCode { code, bp, uses } => self.create_bp_code(&codes::CreateBpCodeRequest {
                code: (!code.trim().is_empty()).then(|| code.trim().to_string()), bp: *bp, uses: *uses,
            }, id, actor, origin).map(|r| json!(r)),
            Op::RemoveCode { code } => self.remove_bp_code(&codes::RemoveBpCodeRequest { code: code.trim().to_string() }, id, actor, origin).map(|r| json!(r)),
            Op::Invite { uses, days } => self.create_invite(&invites::CreateInviteRequest { uses: *uses, days: *days }, id, actor, origin).map(|r| json!(r)),
            Op::AddPlayer { .. } | Op::Rename { .. } | Op::SetCountry { .. } | Op::SetRole { .. } => self.edit_named_account(op, id, actor, origin),
            Op::AddUser { .. } | Op::ResetCode { .. } => self.issue_named_code(op, id, actor, origin),
            Op::CreateAccount { .. } | Op::Key { .. } => self.named_key_account(op, id, actor, origin),
            Op::GiveCards { .. } | Op::GiveRecipe { .. } | Op::GrantTitle { .. } => self.named_gift(op, id, actor, origin),
            Op::UnlockCards { player } => self.unlock_cards(player.as_deref(), id, actor, origin),
            Op::ImportDeck { player, name, ydk } => self.import_deck(player.as_deref(), name, ydk, id, actor, origin),
            Op::RenameDeck { .. } | Op::DeleteDeck { .. } => self.change_deck(op, id, actor, origin),
            Op::TagCard { .. } => self.tag_card(op, id, actor, origin),
            Op::SetProvider { .. } | Op::ClearProvider | Op::SaveProvider { .. } | Op::UseProvider { .. } | Op::DuplicateProvider { .. } | Op::RemoveProvider { .. } => self.named_provider(op, id, actor, origin),
            _ => Err(MutationError::new(MutationErrorCode::InvalidRequest, "This operation has not migrated to the typed mutation boundary.")),
        }
    }

    /// A banlist given by id or name on the command line (none when omitted).
    fn regulation_arg(&self, arg: Option<&str>) -> Result<Option<u32>, String> {
        arg.filter(|a| !a.trim().is_empty()).map(|a| crate::regulation_by(a, &self.banlist_names_for_ops())).transpose()
    }

    /// Writes an audit row for something that isn't an operation (the panel's backup download).
    pub fn note(&self, actor: &str, origin: &str, op: &str, target: &str) {
        let row = AuditRow { at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true), actor: actor.into(),
            origin: origin.into(), op: op.into(), target: target.into(), before: None, after: None, detail: None };
        match &self.data_dir {
            Some(dir) => if let Err(e) = crate::store::audit(dir, &row) { tracing::error!("audit row not written ({}): {e}", row.op) },
            None => self.memory.locked().push(row),
        }
    }

    /// The newest `limit` audit rows.
    pub fn audit(&self, limit: u32) -> Result<Vec<AuditRow>, String> {
        match &self.data_dir {
            Some(dir) => crate::store::audit_rows(dir, limit).map_err(|e| e.to_string()),
            None => Ok(self.memory.locked().iter().rev().take(limit as usize).cloned().collect()),
        }
    }

    /// Uses `gifts` instead of the game's cards and recipes (tests).
    pub fn with_gifts(self, gifts: crate::gifts::Gifts) -> Api {
        let _ = self.gifts.set(Arc::new(gifts));
        self
    }

    fn gifts(&self) -> Result<Arc<crate::gifts::Gifts>, String> {
        if let Some(g) = self.gifts.get() { return Ok(g.clone()) }
        let data = crate::game_data(&self.game_dir).map(|(data, _)| data).map_err(|e| format!("the game's cards: {e}"))?;
        Ok(self.gifts.get_or_init(|| Arc::new(crate::gifts::Gifts::from_game(&data))).clone())
    }

    /// The cards every player starts with (CARD_Prop rows, a row once per copy): the starter deck and the official
    /// decks, as `trade::collection` counts them. Without the game's data, none.
    fn starting_rows(&self) -> Vec<u16> {
        if let Some(w) = &self.world {
            return w.starter_deck.iter().chain(&w.official_decks).flat_map(crate::front::Deck::cards).collect();
        }
        let Ok((data, _)) = crate::game_data(&self.game_dir) else { return vec![] };
        data.starter_deck(crate::front::STARTER_REGULATION).into_iter()
            .chain(crate::OFFICIAL_DECKS.iter().filter_map(|&(npc, _)| data.npc_deck(npc)))
            .flat_map(|d| d.cards().collect::<Vec<_>>()).collect()
    }

    fn titles(&self) -> Result<Arc<crate::titles::TitleData>, String> {
        if let Some(t) = &self.titles { return Ok(t.clone()) }
        let data = yo3_data::GameData::load(&self.game_dir).map_err(|e| format!("the game's titles: {e}"))?;
        Ok(Arc::new(crate::titles::TitleData::from_game(&data)))
    }

    /// The operation itself: its result, and the values before and after the change.
    fn run(&self, op: &Op) -> Done {
        match op {
            Op::Dev { who, line } => {
                if line.trim().is_empty() || line.trim().eq_ignore_ascii_case("help") {
                    let lines = crate::devduel::help();
                    return Ok((json!({ "lines": lines, "message": lines.join("\n") }), None, None));
                }
                let (Some(hub), Some(world)) = (&self.hub, &self.world) else { return Err("debug commands need the running server".into()) };
                if !self.settings.now().debug_duels {
                    return Err("debug-duels is off: `set debug-duels on`, then start a duel".into());
                }
                let player = hub.locked().online_player_named(who).ok_or_else(|| format!("{who:?} is not online"))?;
                let duel = hub.locked().dev_duel(player);
                let (table, seat) = duel.ok_or_else(|| format!("{who} is in no debug duel (start a duel while debug-duels is on)"))?;
                let lines = if line.trim().eq_ignore_ascii_case("field") {
                    // The command line gets the whole line, both Decks and Extra Decks too.
                    let (mut lines, whole) = table.locked().dev_field(seat);
                    if !whole.is_empty() { lines.retain(|l| !l.starts_with("Both Decks")); lines.push(whole) }
                    lines
                } else {
                    let commands = crate::devduel::parse(line, &world.card_names)?;
                    vec![table.locked().dev(seat, commands)]
                };
                tracing::info!(player, "[dev] (command line) {who}: {line} ({})", lines.join(" "));
                Ok((json!({ "lines": lines, "message": lines.join("\n") }), None, None))
            }
            Op::Status => {
                let (players, online, duels) = match &self.hub {
                    Some(hub) => { let hub = hub.locked(); (json!(hub.manager_players()), hub.online(), hub.tables.len()) }
                    None => (json!([]), 0, 0),
                };
                let backup = self.data_dir.as_deref().and_then(last_backup);
                Ok((json!({ "run_id": self.run_id, "can_stop": self.shutdown.is_some(), "running": self.hub.is_some(), "ready": self.status.engine_problem.is_none(), "engine_problem": self.status.engine_problem,
                    "listen": self.status.listen.map(|l| l.to_string()), "release": yo3_tunnel::BUILD_VERSION, "diagnostic_id": self.status.diagnostic_id,
                    "players": players, "online": online, "duels": duels, "engines": crate::engine::running(),
                    "uptime_seconds": self.status.started.map(|t| t.elapsed().as_secs()), "memory_bytes": memory_bytes(),
                    "saving": crate::store::healthy(), "last_backup": backup.as_ref().map(|b| &b.0), "backup_age_seconds": backup.map(|b| b.1),
                    "recent_problems": crate::recent::lines(10, true) }), None, None))
            }
            Op::OwnerPass => {
                let door = self.owner.as_ref().ok_or("this server's dashboard can't be opened from here")?;
                Ok((json!({ "pass": door.issue(), "port": door.port }), None, None))
            }
            Op::Backups => {
                let dir = self.data_dir.as_ref().ok_or("this server keeps no data folder")?;
                let rows: Vec<Value> = crate::store::backups(dir).iter().map(|b| {
                    let meta = std::fs::metadata(b.join("server.db")).ok();
                    let at = meta.as_ref().and_then(|m| m.modified().ok()).map(|t| chrono::DateTime::<chrono::Utc>::from(t).to_rfc3339_opts(chrono::SecondsFormat::Secs, true));
                    json!({ "name": b.file_name().unwrap_or_default().to_string_lossy(), "at": at, "bytes": meta.map(|m| m.len()) })
                }).collect();
                Ok((json!({ "backups": rows }), None, None))
            }
            Op::BackUp => Err("backups require the typed mutation boundary".into()),
            Op::ProblemReports { who, limit } => {
                let problems = crate::problems::Problems::new(self.data_dir.as_deref());
                let user = match who.as_deref().filter(|w| !w.trim().is_empty()) {
                    Some(who) => Some(self.accounts.locked().user_of(who).ok_or_else(|| format!("no account {who:?}"))?),
                    None => None,
                };
                let list = problems.list(user, limit.unwrap_or(50).min(2000) as usize);
                let when = |at: i64| chrono::DateTime::from_timestamp(at, 0).map(|t| t.format("%Y-%m-%d %H:%M").to_string()).unwrap_or_default();
                let lines: Vec<String> = list.iter().map(|r| format!("{}\t{}\t{} (user {})\t{}\t{}", r.id, when(r.at), r.account, r.user_id, r.kind, r.summary)).collect();
                let message = if lines.is_empty() { "no problem reports".to_string() } else { lines.join("\n") };
                Ok((json!({ "reports": list, "message": message }), None, None))
            }
            Op::ProblemReport { id } => {
                let report = crate::problems::Problems::new(self.data_dir.as_deref()).get(id).ok_or_else(|| format!("no problem report {id}"))?;
                Ok((json!({ "message": report.text(), "report": report }), None, None))
            }
            Op::Logs { limit, problems } => {
                Ok((json!({ "lines": crate::recent::lines(limit.unwrap_or(200).min(crate::recent::KEEP as u32) as usize, *problems) }), None, None))
            }
            Op::Account { who } => {
                let d = self.accounts.locked();
                let user_id = d.user_of(who).ok_or_else(|| format!("no account with the User ID or a player named {who:?}"))?;
                let account = d.account_of(user_id).ok_or("the account is gone")?;
                let login = d.login_by_id(user_id).cloned();
                let has_key = d.entries().any(|(_, key, a)| a.user_id == user_id && key.is_some());
                let linked: Vec<Value> = d.linked_to(user_id, crate::logins::now()).into_iter().map(|(other, shared)| json!({ "user_id": other,
                    "login": d.login_by_id(other).map(|l| &l.user), "players": d.player_names(other), "shared": shared.iter().map(|l| l.word()).collect::<Vec<_>>() })).collect();
                drop(d);
                let hub = self.hub.as_ref().map(|h| h.locked());
                let now = crate::logins::now();
                let players: Vec<Value> = account.players.iter().map(|p| {
                    let record = hub.as_ref().map(|h| h.record_totals(p.player_id));
                    json!({ "player_id": p.player_id, "name": p.name, "slot": p.index, "level": p.level, "title": p.title,
                        "cards": p.cards.values().sum::<u32>(), "kinds": p.cards.len(), "decks": p.decks.len(), "uploaded_decks": p.uploaded.len(),
                        "items": p.items.len(), "record": record, "online": hub.as_ref().map(|h| h.is_online(p.player_id)) })
                }).collect();
                Ok((json!({ "user_id": user_id, "login": login.as_ref().map(|l| &l.user), "has_key": has_key, "bp": account.dpoint,
                    "country": account.country, "role": login.as_ref().map(|l| l.role), "banlist": self.account_banlist(account.banlist),
                    "standing": login.as_ref().map(|l| if l.refusal(now).is_some() { json!(l.standing) } else { json!({ "kind": "active" }) }),
                    "muted": login.as_ref().and_then(|l| l.mute(now)), "devices": login.as_ref().map(|l| l.devices.len()),
                    "reset_pending": login.as_ref().and_then(|l| l.reset.as_ref()).is_some_and(|(_, until)| *until > now),
                    "linked": linked, "players": players }), None, None))
            }
            Op::DeleteAccount { .. } | Op::DeletePlayer { .. } => Err("deletion requires the typed mutation boundary".into()),
            Op::Shutdown { .. } => Err("stop requires the typed mutation boundary".into()),
            Op::Settings => Ok((json!({ "message": self.settings.list(), "settings": self.settings.rows() }), None, None)),
            Op::Set { .. } | Op::Reset { .. } | Op::Maintenance { .. } => Err("settings edits require the typed mutation boundary".into()),
            Op::Kick { .. } | Op::Ban { .. } | Op::Restrict { .. } | Op::Lift { .. } | Op::Mute { .. } | Op::Unmute { .. } | Op::SignOut { .. } => Err("moderation requires the typed mutation boundary".into()),
            Op::Audit { limit } => {
                let rows = self.audit(limit.unwrap_or(50).min(10_000))?;
                Ok((json!({ "rows": rows }), None, None))
            }
            Op::Countries => {
                let codes = yo3_data::countries(&self.game_dir).map_err(|e| e.to_string())?;
                Ok((json!({ "countries": codes, "message": codes.join(" ") }), None, None))
            }
            Op::Titles => {
                let titles = self.titles()?;
                let mut names: Vec<_> = titles.by_name.keys().cloned().collect();
                names.sort();
                Ok((json!({ "titles": names, "message": names.join("\n") }), None, None))
            }
            Op::GrantTitle { .. } | Op::GiveCards { .. } | Op::GiveRecipe { .. } | Op::UnlockCards { .. } => Err("gifts require the typed mutation boundary".into()),
            Op::Collection { player } => {
                let gifts = self.gifts()?;
                let starting = self.starting_rows();
                let d = self.accounts.locked();
                let named = player.as_deref().and_then(|n| d.player_id_named(n));
                let first = || d.entries().flat_map(|(_, _, a)| a.players.iter().map(|p| p.player_id)).min();
                let held = named.or_else(first).and_then(|id| d.player(id));
                let mut have: std::collections::HashMap<u16, i64> = std::collections::HashMap::new();
                if let Some(p) = held {
                    for &row in &starting { *have.entry(row).or_default() += 1 }
                    for (&row, &n) in &p.cards { *have.entry(row).or_default() += i64::from(n) }
                    for (&row, &n) in &p.given { *have.entry(row).or_default() -= i64::from(n) }
                }
                let owned = gifts.cards.iter().filter(|c| have.get(&c.row).is_some_and(|&n| n > 0)).count();
                let unlocked = d.unlocked_cards();
                let new = gifts.cards.iter().filter(|c| unlocked.binary_search(&c.row).is_err()).count();
                let total = gifts.cards.len();
                Ok((json!({ "player": held.map(|p| p.name.clone()), "owned": owned, "total": total, "new": new, "unlocked": !unlocked.is_empty(),
                    "message": format!("{owned} / {total} cards; {new} to unlock") }), None, None))
            }
            Op::CardTags { player } => {
                let gifts = self.gifts()?;
                let starting = self.starting_rows();
                let (id, name, have) = {
                    let d = self.accounts.locked();
                    let (id, name) = Self::deck_player(&d, player.as_deref()).ok_or("No such player.")?;
                    let p = d.player(id).ok_or("No such player.")?;
                    let mut have: std::collections::BTreeMap<u16, u32> = Default::default();
                    for &row in &starting { *have.entry(row).or_default() += 1 }
                    for (&row, &n) in &p.cards { *have.entry(row).or_default() += n }
                    for (&row, &n) in &p.given { if let Some(h) = have.get_mut(&row) { *h = h.saturating_sub(n) } }
                    (id, name, have)
                };
                let kept = match &self.data_dir { Some(dir) => crate::card_tags::CardTags::at(dir).of(id).map_err(|e| e.to_string())?, None => Default::default() };
                let tagged = crate::card_tags::owned(kept, &have);
                let card_name = |row: u16| gifts.cards.iter().find(|c| c.row == row).map_or_else(|| format!("row {row}"), |c| c.name.clone());
                let cards: Vec<Value> = tagged.iter().map(|(&row, &mask)| json!({ "row": row, "card": card_name(row),
                    "tags": crate::card_tags::tags(mask).iter().map(|t| t.name()).collect::<Vec<_>>() })).collect();
                let lines: Vec<String> = tagged.iter().map(|(&row, &mask)| format!("{}: {}", card_name(row),
                    crate::card_tags::tags(mask).iter().map(|t| t.name()).collect::<Vec<_>>().join(", "))).collect();
                let message = if lines.is_empty() { format!("{name} has no tagged cards.") } else { lines.join("\n") };
                Ok((json!({ "player": name, "cards": cards, "message": message }), None, None))
            }
            Op::Decks { player } => self.list_decks(player.as_deref()).map(|v| (v, None, None)),
            Op::PlayerBanlist { player, request } => {
                let world = self.world.as_ref().ok_or("the server isn't running")?;
                let (owner, owner_name) = {
                    let d = self.accounts.locked();
                    let (id, name) = Self::deck_player(&d, player.as_deref()).ok_or("No such player.")?;
                    let owner = d.entries().find(|(_, _, a)| a.players.iter().any(|p| p.player_id == id)).map(|(_, _, a)| a.user_id).ok_or("No such player.")?;
                    (owner, name)
                };
                crate::player_banlists::live(world, owner, &owner_name, request).map(|v| (v, None, None))
            }
            Op::ExportDeck { player, deck } => self.export_deck(player.as_deref(), deck).map(|v| (v, None, None)),
            Op::ImportDeck { .. } => Err("deck imports require the typed mutation boundary".into()),
            Op::RenameDeck { .. } | Op::DeleteDeck { .. } => Err("deck changes require the typed mutation boundary".into()),
            Op::TagCard { .. } => Err("card tags require the typed mutation boundary".into()),
            Op::Recipes => {
                let gifts = self.gifts()?;
                let rows: Vec<Value> = gifts.recipes.iter().map(|r| json!({ "id": r.id, "title": r.title, "item": r.item, "cards": r.cards.len() })).collect();
                let lines: Vec<String> = gifts.recipes.iter().map(|r| format!("{}\t{}\t{} cards", r.id, r.title, r.cards.len())).collect();
                Ok((json!({ "recipes": rows, "message": lines.join("\n") }), None, None))
            }
            Op::Rename { .. } | Op::SetCountry { .. } | Op::SetRole { .. } => Err("profile edits require the typed mutation boundary".into()),
            Op::StaffMfaReset { user } => self.reset_staff_mfa(user).map(|v| (v, None, None)),
            Op::Provider | Op::SetProvider { .. } | Op::ClearProvider | Op::SaveProvider { .. } | Op::UseProvider { .. } | Op::DuplicateProvider { .. } | Op::RemoveProvider { .. }
            | Op::ProviderModels { .. } | Op::TestProvider { .. } => Err("provider operations run through api/provider.rs".into()),
            _ => self.accounts_op(op),
        }
    }

    /// The operations on the accounts alone.
    fn accounts_op(&self, op: &Op) -> Done {
        let d = self.accounts.locked();
        let done = |v: Value| Ok((v, None, None));
        match op {
            Op::Accounts => done(Value::Array(d.entries().map(|(login, key, account)| {
                let role = login.and_then(|u| d.login_of(u)).map(|(_, l)| json!(l.role));
                let held = login.and_then(|u| d.login_of(u)).map(|(_, l)| l);
                let now = crate::logins::now();
                let standing = held.as_ref().map(|l| match l.refusal(now) { Some(r) => r["error"].clone(), None => json!("active") });
                let muted = held.as_ref().is_some_and(|l| l.mute(now).is_some());
                json!({ "user_id": account.user_id, "login": login, "has_key": key.is_some(), "role": role, "bp": account.dpoint,
                    "country": account.country, "standing": standing, "muted": muted,
                    "players": account.players.iter().map(|p| json!({ "player_id": p.player_id, "name": p.name, "slot": p.index })).collect::<Vec<_>>() })
            }).collect())),
            Op::CreateAccount { .. } | Op::Key { .. } => Err("key operations require the typed mutation boundary".into()),
            Op::AddPlayer { .. } => Err("player creation requires the typed mutation boundary".into()),
            Op::Codes => done(json!(Self::bp_codes(&d).codes)),
            Op::Invite { .. } => Err("invite creation requires the typed mutation boundary".into()),
            Op::Invites => {
                let now = crate::logins::now();
                let text = if d.invites().is_empty() { "no invite codes (make one with invite)".to_string() } else {
                    d.invites().iter().map(|i| {
                        let state = if i.usable(now) { "usable" } else { "used up or expired" };
                        let left = i.uses.map_or("unlimited".to_string(), |n| format!("{n} left"));
                        let until = i.expires.and_then(|t| chrono::DateTime::from_timestamp(t, 0)).map_or("no end".to_string(), |t| format!("until {}", t.format("%Y-%m-%d %H:%M UTC")));
                        format!("{}\t{state}\t{left}\t{until}\tissued by {}\tused by {} account(s)", i.code, i.issued_by, i.used_by.len())
                    }).collect::<Vec<_>>().join("\n")
                };
                done(json!({ "invites": d.invites(), "message": text }))
            }
            Op::ResetCode { .. } | Op::AddUser { .. } => Err("credential operations require the typed mutation boundary".into()),
            other => Err(format!("{} is not an accounts operation", other.name())),
        }
    }
}

/// The API's answer to `request` (a whole HTTP request) from `peer`, if it is one of its routes.
pub fn handle(request: &str, peer: IpAddr, token: Option<&str>, api: &Api) -> Option<Response> {
    let (head, body) = request.split_once("\r\n\r\n").unwrap_or((request, ""));
    let path = head.split_whitespace().nth(1).unwrap_or_default();
    let name = path.strip_prefix(PREFIX)?;
    let reply = |status, value: Value| Response { status, content_type: "application/json", headers: vec![], body: value.to_string().into_bytes() };
    let given = head.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.eq_ignore_ascii_case("authorization").then(|| value.trim().strip_prefix("Bearer ")).flatten()
    });
    // The token, always: being on this machine is not enough (#25).
    if !peer.is_loopback() || !matches!((token, given), (Some(a), Some(b)) if same(a, b)) {
        tracing::warn!("[api] {peer}: {name} refused (not from this PC, or a wrong token)");
        return Some(reply("403 Forbidden", json!({ "ok": false, "error": "administrator authentication required" })));
    }
    if !head.starts_with("POST ") { return Some(reply("405 Method Not Allowed", json!({ "ok": false, "error": "use POST" }))) }
    let op: Op = match serde_json::from_str(body) {
        Ok(op) => op,
        Err(e) => return Some(reply("400 Bad Request", json!({ "ok": false, "error": format!("invalid request: {e}") }))),
    };
    if op.name() != name { return Some(reply("400 Bad Request", json!({ "ok": false, "error": "the path and the operation differ" }))) }
    // Who acts, for the audit log: a moderator's name the tool passes on (`--by`), else the host.
    let actor = head.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.eq_ignore_ascii_case("x-yo3-actor").then(|| value.trim().chars().filter(|c| !c.is_control()).take(40).collect::<String>())
    }).filter(|a| !a.is_empty()).unwrap_or_else(|| "host".into());
    if op.receipted() {
        let ids: Vec<&str> = head.lines().filter_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.eq_ignore_ascii_case("idempotency-key").then(|| value.trim())
        }).collect();
        if ids.len() != 1 {
            return Some(reply("400 Bad Request", json!({ "ok": false, "code": "invalid_request", "error": "This change requires one Idempotency-Key header." })))
        }
        return Some(match api.typed_change(&op, ids[0], Actor::Host { by: &actor }, api.origin) {
            Ok(result) => reply("200 OK", json!({ "ok": true, "result": result })),
            Err(error) => {
                let status = match error.code {
                    MutationErrorCode::RequestConflict | MutationErrorCode::AlreadyExists => "409 Conflict", MutationErrorCode::Forbidden => "403 Forbidden",
                    MutationErrorCode::NotFound => "404 Not Found", MutationErrorCode::PersistenceFailed => "503 Service Unavailable",
                    MutationErrorCode::InvalidRequest => "400 Bad Request",
                };
                reply(status, json!({ "ok": false, "code": error.code, "error": error.message }))
            }
        })
    }
    // Only the operation's name is logged: answers can hold keys and codes.
    match api.apply(&op, &actor) {
        Ok(result) => {
            if op.changes() { tracing::info!("[api] {name} done") }
            Some(reply("200 OK", json!({ "ok": true, "result": result })))
        }
        Err(error) => {
            tracing::warn!("[api] {name} refused: {error}");
            Some(reply("400 Bad Request", json!({ "ok": false, "error": error })))
        }
    }
}

/// The answer to `GET /health` on the loopback HTTP port (#37), for the host's monitor: 200 when the server can save
/// and duel, 503 when it can't. No token: it says nothing about players beyond how many are online.
pub fn health(api: &Api) -> Response {
    let now = crate::logins::now();
    let (online, duels) = api.hub.as_ref().map_or((0, 0), |h| { let h = h.locked(); (h.online(), h.tables.len()) });
    let saving = crate::store::healthy();
    let engine = api.status.engine_problem.is_none();
    let backup = api.data_dir.as_deref().and_then(last_backup);
    let body = json!({ "ok": saving && engine, "saving": saving, "engine": engine, "backup_age_seconds": backup.map(|b| b.1),
        "errors_recent": crate::recent::errors_within(600), "online": online, "duels": duels,
        "maintenance": api.settings.now().in_maintenance(now), "release": yo3_tunnel::BUILD_VERSION });
    let status = if saving && engine { "200 OK" } else { "503 Service Unavailable" };
    Response { status, content_type: "application/json", headers: vec![("Cache-Control", "no-store".into())], body: body.to_string().into_bytes() }
}

/// Sends `op` to the running server `live`: its result, or why not.
pub fn call(live: &Live, op: &Op) -> Result<Value, String> { call_as(live, op, "host") }

/// Capture this process's identity before requesting a stop; a restarted endpoint must not be stopped accidentally.
pub fn stop(live: &Live) -> Result<Value, String> {
    let status=call(live,&Op::Status)?;
    let run_id=status["run_id"].as_str().ok_or("The server did not provide a run identity")?.to_string();
    call(live,&Op::Shutdown {run_id})
}

/// The same, recorded in the audit log as `actor`'s (a moderator's name).
pub fn call_as(live: &Live, op: &Op, actor: &str) -> Result<Value, String> {
    call_as_request(live, op, actor, &crate::logins::new_token())
}

/// Reuse `request_id` after an uncertain response: migrated mutations return their original committed result.
pub fn call_as_request(live: &Live, op: &Op, actor: &str, request_id: &str) -> Result<Value, String> {
    if !mutation::valid_request_id(request_id) { return Err("invalid request ID (16–128 letters, digits, hyphens or underscores)".into()) }
    let actor: String = actor.chars().filter(|c| c.is_ascii_graphic() || *c == ' ').take(40).collect();
    let send = || -> anyhow::Result<Value> {
        let mut stream = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], live.port)), Duration::from_secs(3))?;
        // A provider test may wait on a local model loading (provider::TEST_LONGEST); everything else answers in seconds.
        let within = if matches!(op, Op::TestProvider { .. }) { provider::TEST_LONGEST } else { Duration::from_secs(30) };
        stream.set_read_timeout(Some(within))?;
        stream.set_write_timeout(Some(Duration::from_secs(10)))?;
        let body = serde_json::to_vec(op)?;
        write!(stream, "POST {PREFIX}{} HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {}\r\nX-YO3-Actor: {actor}\r\nIdempotency-Key: {request_id}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            op.name(), live.token, body.len())?;
        stream.write_all(&body)?;
        let mut response = String::new();
        stream.take(16 * 1024 * 1024).read_to_string(&mut response)?;
        let (_, body) = response.split_once("\r\n\r\n").ok_or_else(|| anyhow::anyhow!("the server's answer is incomplete"))?;
        Ok(serde_json::from_str(body)?)
    };
    let answer = send().map_err(|e| format!("the server didn't answer: {e}"))?;
    if answer["ok"] == true { Ok(answer["result"].clone()) } else { Err(answer["error"].as_str().unwrap_or("refused").to_string()) }
}
