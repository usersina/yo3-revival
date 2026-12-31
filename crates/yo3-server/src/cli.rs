//! Shared CLI definitions: the server parser is also the desktop option catalogue.
use std::net::IpAddr;
use std::path::PathBuf;
use clap::{Parser, Subcommand, CommandFactory};

/// Yu-Gi-Oh! ONLINE 3 private server (gate, front, duel and patch HTTP).
#[derive(Parser)]
#[command(version = yo3_tunnel::BUILD_VERSION)]
pub struct Args {
    /// An admin command instead of running the server: through the running server's admin API when one runs on the
    /// data directory, else on the directory itself. Every change is in the audit log (`audit`).
    #[command(subcommand)]
    pub admin: Option<Admin>,
    /// The server's TOML file of restart-only settings (listeners, TLS files, folders, the engine); default
    /// server.toml in the current folder when it is there. A flag wins over the file. Live settings are not in it:
    /// `settings` lists them and `set` changes them.
    #[arg(long, global = true)]
    pub config: Option<PathBuf>,
    /// The moderator's name an admin command is recorded under in the audit log (default: host).
    #[arg(long, global = true, default_value = "host")]
    pub by: String,
    /// Where persistent state (SQLite server.db) is kept; each start backs it up into backups/.
    #[arg(long, default_value = "data", global = true, overrides_with = "data_dir")]
    pub data_dir: PathBuf,
    #[arg(long, default_value = "127.0.0.1", overrides_with = "bind")]
    pub bind: IpAddr,
    /// The DNS name or IP friends reach in exported launcher profiles and advertised asset URLs.
    #[arg(long, global = true)]
    pub advertise: Option<String>,
    /// Authenticated launcher connections over TLS.
    #[arg(long, default_value_t = 7443, global = true)]
    pub auth_port: u16,
    #[arg(long, global = true)]
    pub auth_cert: Option<PathBuf>,
    #[arg(long)]
    pub auth_key: Option<PathBuf>,
    #[arg(long, default_value_t = 8080, global = true)]
    pub http_port: u16,
    /// Enable the staff dashboard JSON API on a separate loopback-only port (off by default; 0 assigns a free port).
    /// TCP stays loopback-only. Hosted HTTPS uses the separate Unix socket/nginx transport.
    #[arg(long, global = true)]
    pub dashboard_port: Option<u16>,
    /// Staff API socket shared with nginx (Unix only); never mounts host-token routes.
    #[arg(long, global = true, conflicts_with = "dashboard_port")]
    pub dashboard_socket: Option<PathBuf>,
    /// Exact browser origin for the socket proxy (HTTPS, or HTTP localhost for local checks).
    #[arg(long, global = true)]
    pub dashboard_origin: Option<String>,
    /// Whether staff must use an authenticator: `required` (the default) or `optional`, a transition setting under which
    /// staff who have not enrolled keep a password-only session. See docs/dashboard.md.
    #[arg(long, global = true, value_enum, default_value = "required")]
    pub staff_mfa: crate::staff_mfa::StaffMfaPolicy,
    /// Let the public (nginx) dashboard transport download backups: an admin with a recent authenticator check, audited.
    /// Off by default: a backup holds every account's data.
    #[arg(long, global = true)]
    pub dashboard_public_backups: bool,
    /// The dashboard's built pages, served on --dashboard-port (else the `dashboard` folder beside this program, if any).
    #[arg(long, global = true)]
    pub dashboard_files: Option<PathBuf>,
    /// Game install (for the patch index and the client's own data files).
    #[arg(long)]
    pub game_dir: Option<PathBuf>,
    #[arg(long, default_value = "logs", overrides_with = "log_dir")]
    pub log_dir: PathBuf,
    /// Disable separate raw packet files; bounded session diagnostics still include decoded packet traces.
    #[arg(long)] pub no_packet_log: bool,
    /// Keep decoded packet traces (players' chat lines and names) out of the session logs too; `packet_log = false` in
    /// the server file sets both.
    #[arg(long)] pub no_packet_trace: bool,
    /// Run as the launcher's own server (Singleplayer): the launcher holds standard input open, and once it closes
    /// (the launcher exited or crashed) the server stops after nobody has played for --owned-idle seconds.
    #[arg(long)] pub owned: bool,
    #[arg(long, default_value_t = 120, requires = "owned")] pub owned_idle: u64,
    #[arg(long)] pub diagnostics_dir: Option<PathBuf>,
    #[arg(long)] pub diagnostic_parent: Option<String>,
    /// Default players for add-account, comma separated (at most 4); a name already
    /// in use gets a number (Duelist2...).
    #[arg(long, value_delimiter = ',', default_value = "Duelist", global = true)]
    pub players: Vec<String>,
    /// Testing aid: each player's LP at the start of every duel (lower it to reach a duel's end quickly). Hosts set
    /// the start-lp setting instead.
    #[arg(long)]
    pub duel_lp: Option<u32>,
    /// Every player's main deck in a duel, as CARD_Prop rows repeated to 40 cards (to test a card's prompts).
    #[arg(long, value_delimiter = ',')]
    pub duel_deck: Vec<u16>,
    /// Every player's extra deck in a duel, as CARD_Prop rows (to test an extra deck summon).
    #[arg(long, value_delimiter = ',')]
    pub duel_extra: Vec<u16>,
    /// Testing aid (#97 spike): NPC duels are tag duels; the player's partner, played by the bot, has this main deck
    /// (CARD_Prop rows repeated to 40), the NPC's partner a copy of the NPC's.
    #[arg(long, value_delimiter = ',')]
    pub duel_tag: Vec<u16>,
    /// Cards every duel starts with: `TEAM:PLACE:ID,...` (between players team 0 goes first, 1 second; against the computer
    /// team 0 is the player, 1 the computer; places hand, mzone, mzone-def, mzone-set, szone, szone-set, grave, banished, deck (on top, the first given on top), extra;
    /// Konami ids), added to that side's deck and moved there as the duel starts: `--duel-field 0:mzone:9709,1:hand:4342`
    /// (to test a card without summoning it first, or without waiting to draw it).
    #[arg(long)]
    pub duel_field: Option<String>,
    /// Duels against the computer replay this duel recording (`data/recordings/…/ID.jsonl.gz`, or a pinned one): its seed,
    /// decks in their dealt order, field, LP and turn order, and the computer's recorded answers, while the player answers
    /// on the client. The same answers bring the same field, turn by turn (to bring a client crash or a display fault back);
    /// an answer that differs is logged, and the computer then thinks for itself. Needs the same engine program and files.
    #[arg(long, value_name = "FILE")]
    pub duel_replay: Option<PathBuf>,
    /// Every duel between players' turn and total clocks in seconds, 0 for off: `--duel-time 0,0` (to test slowly).
    #[arg(long, value_delimiter = ',')]
    pub duel_time: Option<Vec<u32>>,
    /// Check every duel's deck against this regulation (an id) whatever the duel names, so a deck the client let through
    /// can be refused (to test the server's own check; a stock client checks the duel's regulation itself first).
    #[arg(long)]
    pub duel_regulation: Option<u32>,
    /// Check every duel's client view against the rules engine after each step and log an ERROR where they differ (a
    /// testing aid: the protocol monkey's duels run with it; each step costs an extra engine query).
    #[arg(long)]
    pub duel_check: bool,
}

#[derive(Subcommand)]
pub enum Admin {
    /// Offline first deployment only: read the initial admin password from stdin; atomically create an admin in an
    /// empty account directory. Reruns preserve the password; never resets, re-promotes or replaces an account.
    BootstrapAdmin { user:String },
    /// Generate the host's TLS identity once. NAME is the DNS name or IP friends connect to; repeat for aliases.
    InitAuth { #[arg(required = true)] names: Vec<String> },
    /// Export an existing account's private launcher profile. Send it and the public server.crt to that friend.
    Profile { who: String, output: PathBuf, #[arg(long)] request_id: Option<String> },
    /// List every account: its User ID (or that it has a key), role, country and players.
    Accounts,
    /// Make an account found by a secret key, not an address: NAME is its first player (the starting players when
    /// omitted), --also adds up to three more. Prints a private launcher profile (the host in
    /// them is `--advertise`, or the placeholder HOST).
    AddAccount {
        name: Option<String>,
        #[arg(long, value_delimiter = ',')]
        also: Vec<String>,
        #[arg(long)] request_id: Option<String>,
    },
    /// Print a private launcher profile for an existing account, by its User ID or one of its PLAYER names (assigning
    /// a key if needed; existing player data stays in place).
    Key { who: String, #[arg(long)] request_id: Option<String> },
    /// Give an account (its User ID or one of its PLAYER names) a player named NAME.
    AddPlayer { who: String, name: String, #[arg(long)] request_id: Option<String> },
    /// Rename a player.
    Rename { old: String, new: String, #[arg(long)] request_id: Option<String> },
    /// Set the country flag the account WHO (a User ID or a player's name) shows to others (a code from the
    /// client's table, such as FR or JP: `countries` lists them); "auto" goes back to the one the client's language
    /// implies.
    SetCountry { who: String, code: String, #[arg(long)] request_id: Option<String> },
    /// List the country codes the client has flags for.
    Countries,
    /// Give a player a title by its name, as the game shows it (the staff and promotion ones, GAME MASTER or JUMP
    /// FESTA, or any other); `titles` lists them. They wear it in Avatar Settings.
    GrantTitle { player: String, title: String, #[arg(long)] request_id: Option<String> },
    /// List the titles in the client.
    Titles,
    /// Give BOOSTERPASS Points to the account WHO (a User ID or one of its players' names). Works while the server
    /// runs (on the server's PC).
    GiveBp {
        who: String,
        amount: u32,
        /// Reuse the printed request ID after a timeout or lost answer; a committed grant is never repeated.
        #[arg(long)] request_id: Option<String>,
    },
    /// Give PLAYER copies of a card no pack hands out, or another artwork of one (#19): CARD is its English name or Konami
    /// id, --art N which artwork (its first when omitted), --count N how many (1 when omitted, at most 255). Their trunk
    /// has them at its next request (Edit Deck, the shop). Works while the server runs.
    GiveCards {
        player: String,
        card: String,
        #[arg(long)]
        art: Option<u32>,
        #[arg(long)]
        count: Option<u32>,
        #[arg(long)] request_id: Option<String>,
    },
    /// Unlock every card: each artwork of every card topped up to three copies beyond the starting cards, for PLAYER or,
    /// without one, for every player. Each player who got cards gets a letter; the trunk has them at its next request.
    UnlockCards {
        player: Option<String>,
        #[arg(long)] request_id: Option<String>,
    },
    /// Give PLAYER a deck recipe for Load Deck's Official tab (#19): DECK is its title or preset id (`recipes` lists them);
    /// --cards gives the recipe's cards too. The game shows it at their next login or after their next duel.
    GiveRecipe {
        player: String,
        deck: String,
        #[arg(long)]
        cards: bool,
        #[arg(long)] request_id: Option<String>,
    },
    /// List the deck recipes in the client: preset id, title and how many cards.
    Recipes,
    /// A player's card tags (the first player when none): each tagged card they own and its tags (Destiny, Ace, Trump,
    /// Tag A–D). Players set them with the chat's `tag CARD TAG`.
    CardTags {
        player: Option<String>,
    },
    /// Tag one of PLAYER's cards (the first player when none) as the chat's `tag CARD TAG` does: CARD a name or Konami
    /// id, TAG destiny, ace, trump or a-d (every artwork the player owns; Ace is one monster and Trump one card, so
    /// tagging another moves them). `--off` takes the tag off. Works with the server stopped too.
    TagCard {
        card: String,
        tag: String,
        #[arg(long)] player: Option<String>,
        #[arg(long)] off: bool,
        #[arg(long)] request_id: Option<String>,
    },
    /// List a player's decks (the first player when none): name and main, Extra and side deck sizes.
    Decks {
        player: Option<String>,
    },
    /// A player's own banlists (#77): the lists PLAYER's account keeps on the server (the first player when none).
    /// Needs the running server.
    PlayerBanlists { #[arg(long)] player: Option<String> },
    /// Keep an EDOPro banlist (FILE, an lflist.conf: its first list) as one of PLAYER's account's own, as Desktop's
    /// Banlists → Import does. Needs the running server.
    ImportBanlist { file: String, #[arg(long)] player: Option<String>, /// Its name (the file's list's when none).
        #[arg(long)] name: Option<String> },
    /// Write one of PLAYER's account's banlists as an EDOPro lflist.conf (to OUT, else printed). Needs the running server.
    ExportBanlist { name: String, #[arg(long)] player: Option<String>, #[arg(long)] out: Option<String> },
    /// Delete one of PLAYER's account's banlists: players who picked it are back on the server's. Needs the running
    /// server.
    RemoveBanlist { name: String, #[arg(long)] player: Option<String> },
    /// Keep an EDOPro deck as one of PLAYER's decks (the first player when none): DECK is a .ydk file or a ydke:// link.
    /// It is in Load Deck the next time the game lists the decks; passcodes with no card here are left out and listed,
    /// and cards the player doesn't hold are named.
    ImportDeck {
        deck: String,
        #[arg(long)] player: Option<String>,
        /// The deck's name in the game (the file's name when none; "Name (2)" when taken).
        #[arg(long)] name: Option<String>,
        #[arg(long)] request_id: Option<String>,
    },
    /// Rename one of PLAYER's decks (the first player when none) to NAME: each PC the player uses removes the old name's
    /// file and writes the new one at the game's next start.
    RenameDeck {
        deck: String,
        name: String,
        #[arg(long)] player: Option<String>,
        #[arg(long)] request_id: Option<String>,
    },
    /// Delete one of PLAYER's decks (the first player when none), from every PC the player uses at the game's next start.
    DeleteDeck {
        deck: String,
        #[arg(long)] player: Option<String>,
        #[arg(long)] request_id: Option<String>,
    },
    /// Write one of PLAYER's decks as an EDOPro .ydk file (to OUT, else printed) and print its ydke:// link.
    ExportDeck {
        deck: String,
        #[arg(long)] player: Option<String>,
        #[arg(long)] out: Option<std::path::PathBuf>,
    },
    /// Make a BOOSTERPASS code: CODE (16 letters and digits, the game's window) gives BP to each account that enters it
    /// in Main Menu -> BOOSTERPASS, once; --uses N stops it after N accounts. Works while the server runs.
    AddCode {
        code: String,
        bp: u32,
        #[arg(long)]
        uses: Option<u32>,
        /// Reuse after an uncertain response to retrieve the original code without creating another.
        #[arg(long)] request_id: Option<String>,
    },
    /// Remove a BOOSTERPASS code. Works while the server runs.
    RemoveCode { code: String, #[arg(long)] request_id: Option<String> },
    /// List the BOOSTERPASS codes and how often each was used. Works while the server runs.
    Codes,
    /// Make an invite code for the launcher's sign-up (the registration setting's invite mode): --uses N sign-ups (1 when
    /// omitted, 0 for any number), working for --days D (for good when omitted). Works while the server runs.
    Invite {
        #[arg(long, default_value_t = 1)]
        uses: u32,
        #[arg(long)]
        days: Option<u32>,
        /// Reuse after a lost response to retrieve the original invite and expiry.
        #[arg(long)] request_id: Option<String>,
    },
    /// List the invite codes: whether each still works, who issued it and how many accounts used it. Works while the
    /// server runs.
    Invites,
    /// Make a reset code for a player who lost their password and recovery code (check it is them first): it works once,
    /// for 24 hours, in the launcher's "Forgot password". Works while the server runs.
    ResetCode { user: String, #[arg(long, requires = "code_stdin")] request_id: Option<String>,
        /// Read the original code from piped stdin for a safe retry; never put it in command-line arguments.
        #[arg(long)] code_stdin: bool },
    /// Make USER a player, moderator or admin. Works while the server runs.
    SetRole { user: String, role: String, #[arg(long)] request_id: Option<String> },
    /// Local recovery of a staff account's authenticator (a lost phone and lost recovery codes): removes USER's TOTP and
    /// recovery codes and ends its staff sessions, audited. Only the host runs it (never a route of the staff dashboard);
    /// USER enrolls again at the next dashboard sign-in. Works while the server runs.
    StaffMfaReset { user: String },
    /// Show the language-model providers NPCs may play and speak with (#120, #130): each one's id, service, URL, model
    /// and whether a token is saved (never the token), the one NPCs use marked `*`. Admins only.
    Provider,
    /// Add a provider (no --id) or change one, and NPCs use it. --service is openai, anthropic, gemini, openrouter or
    /// compatible (an OpenAI-compatible service at --url, e.g. http://localhost:11434/v1). --token-stdin reads its API
    /// token from piped stdin (never an argument), --clear-token removes the saved one, neither keeps it.
    SaveProvider { #[arg(long)] id: Option<String>, #[arg(long)] name: String, #[arg(long)] service: String, #[arg(long)] url: Option<String>, #[arg(long)] model: String,
        #[arg(long, conflicts_with = "clear_token")] token_stdin: bool,
        #[arg(long)] clear_token: bool,
        #[arg(long)] request_id: Option<String> },
    /// NPCs use the provider ID (`none`: no language model, the duel bot and the lines file).
    UseProvider { id: String, #[arg(long)] request_id: Option<String> },
    /// Copy the provider ID, its key too (to try another model, say).
    DuplicateProvider { id: String, #[arg(long)] request_id: Option<String> },
    /// Remove the provider ID from the list.
    RemoveProvider { id: String, #[arg(long)] request_id: Option<String> },
    /// Set the language-model provider: an OpenAI-compatible URL (http or https, e.g. http://localhost:11434/v1) and the
    /// model. --token-stdin reads a new API token from piped stdin (never an argument), --clear-token removes the saved
    /// one, neither keeps it. The token is kept sealed in the database and never shown again. Works while the server runs.
    SetProvider { url: String, #[arg(long)] model: String,
        /// Read the API token from piped stdin (also for a retry with --request-id).
        #[arg(long, conflicts_with = "clear_token")] token_stdin: bool,
        #[arg(long)] clear_token: bool,
        #[arg(long)] request_id: Option<String> },
    /// Remove the language-model provider: NPCs play and speak as the duel bot and their lines file.
    ClearProvider { #[arg(long)] request_id: Option<String> },
    /// List the models a provider offers (its `/models`): URL, else the saved provider's. The saved token goes only to
    /// the saved URL; --token-stdin reads another from piped stdin. Audited (the host, never the token).
    ProviderModels { url: Option<String>, #[arg(long)] token_stdin: bool, #[arg(long)] id: Option<String> },
    /// Test a provider: reachable, then the token accepted, then the model answering a short chat; testing the saved
    /// provider records which JSON mode it takes. URL and --model default to the saved ones; --token-stdin as above.
    TestProvider { url: Option<String>, #[arg(long)] model: Option<String>, #[arg(long)] token_stdin: bool, #[arg(long)] id: Option<String> },
    /// Print what a friend needs to join: the address (`--advertise`, with `--auth-port`), the server's identity and the
    /// invite link that carries both, for Desktop's Add a server or the Scripts helper's `--sign-in`. --invite also makes
    /// an invite code for one sign-up, working for a week. Works while the server runs.
    Share {
        #[arg(long)]
        invite: bool,
        /// Reuse after a lost invite response; the shared invite keeps its original code and expiry.
        #[arg(long, requires = "invite")] request_id: Option<String>,
    },
    /// Make a password account with a one-time setup code (24 hours). The player chooses a password in Forgot password.
    AddUser { user: String, #[arg(long, requires = "code_stdin")] request_id: Option<String>,
        /// Read the original code from piped stdin for a safe retry.
        #[arg(long)] code_stdin: bool },
    /// Put a backup back as the server's database (the server must be stopped): WHICH is a folder name under
    /// backups/ (`backups` lists them), or "latest". The database it replaces is kept beside it, renamed.
    Restore { which: String },
    /// List the backups, newest first: one at each start, every hour while running, and at each stop.
    Backups,
    /// Write a card profile's client file (issue #60): what the connection DLL reads to show the cards the way the
    /// server plays them (`anime`: the reviewed anime card versions; `official`: an empty file). Needs the game's files
    /// and the engine folder (engine/fetch.sh). Works on the files; the running server serves the same at /card-profile.
    CardProfile { output: PathBuf, #[arg(long, default_value = "anime")] profile: String },
    /// Create a checked backup now. Reuse the printed ID after a lost response.
    Backup { #[arg(long)] request_id: Option<String> },
    /// List the live settings: each one's value, whether it is the default, and when a change applies. Works while
    /// the server runs.
    Settings,
    /// Change a live setting (`settings` lists them), saved in the database: on a running server it applies without a
    /// restart, at the moment the setting says (at once, at the next login or at the next duel).
    Set { name: String, value: String, #[arg(long)] request_id: Option<String> },
    /// Put a live setting back to its default. Works while the server runs.
    Reset { name: String, #[arg(long)] request_id: Option<String> },
    /// Players' problem reports, newest first: the logs their launchers sent when a game broke, or with Report a problem.
    /// The ID is the one a player quotes on GitHub.
    ProblemReports { #[arg(long)] who: Option<String>, #[arg(long, default_value_t = 50)] limit: u32 },
    /// One problem report: its details, the server's lines about the account, then the launcher's log (`--out FILE` saves it).
    ProblemReport { id: String, #[arg(long)] out: Option<std::path::PathBuf> },
    /// The newest administrative changes: when, who, from where, what, on what, before and after.
    Audit {
        #[arg(long, default_value_t = 50)]
        limit: u32,
    },
    /// Stop the running server gracefully: logins close, duels end, everything is saved and backed up.
    Stop {
        /// Reuse the printed request ID and run ID together after a lost response.
        #[arg(long, requires = "run_id")] request_id: Option<String>,
        #[arg(long)] run_id: Option<String>,
    },
    /// Disconnect WHO's game (a User ID or one of its players' names); it shows its own disconnect dialog.
    Kick { who: String, #[arg(long)] request_id: Option<String> },
    /// A debug duel's command for the online player WHO's NPC duel, as their `!dev COMMAND` (#104; `debug-duels` on):
    /// place, summon, move, clear, lp, draw, mill, field (`dev WHO help` lists them). Example: `dev Yugi place blue-eyes
    /// white dragon atk opp`.
    Dev { who: String, #[arg(trailing_var_arg = true, allow_hyphen_values = true, required = true)] command: Vec<String> },
    /// Ban WHO: sign-in refused (for --days, or until `lift`), every device signed out, the game disconnected. The
    /// launcher shows the reason and the end.
    Ban { who: String, #[arg(long, default_value = "")] reason: String, #[arg(long)] days: Option<u32>, #[arg(long)] request_id: Option<String> },
    /// Restrict WHO: sign-in refused (for --days, or until `lift`); a game already signed in plays on until it logs in
    /// again, when the game says "This User ID is currently restricted."
    Restrict { who: String, #[arg(long, default_value = "")] reason: String, #[arg(long)] days: Option<u32>, #[arg(long)] request_id: Option<String> },
    /// Lift WHO's ban or restriction.
    Lift { who: String, #[arg(long)] request_id: Option<String> },
    /// Mute WHO: their chat lines go nowhere (for --minutes, or until `unmute`), and they are told why.
    Mute { who: String, #[arg(long, default_value = "")] reason: String, #[arg(long)] minutes: Option<u32>, #[arg(long)] request_id: Option<String> },
    Unmute { who: String, #[arg(long)] request_id: Option<String> },
    /// List the player reports (`/report` in the game's chat), newest first: --status open, handled or dismissed (all
    /// when omitted). Works while the server runs.
    Reports { #[arg(long)] status: Option<String>, #[arg(long)] limit: Option<u32> },
    /// Mark report ID handled, or dismissed with --dismiss, with an optional --note. A moderator may (`--by NAME`).
    HandleReport { id: u32, #[arg(long)] dismiss: bool, #[arg(long, default_value = "")] note: String },
    /// Set the banlist WHO's game logs in with (an account's, from its next login), by its id or name as `banlists` lists
    /// it, or `default` for the server's `login-regulation`. Players choose their own with `/banlist` in the chat.
    SetBanlist { who: String, banlist: String },
    /// List the game's banlists and the one a player without a choice logs in with.
    Banlists,
    /// List the Stadium's official events with their kind, time and how many players entered. Works while the server runs.
    Events,
    /// Schedule an official event in the Stadium (#18): KIND is gunslinger (win streak), duelist-trial (wins), evolution
    /// (stars, matches), ultimate (stars, matches) or anniversary (wins). NAME is what the host calls it. --start and --end:
    /// `2026-12-01 18:00` (UTC), an RFC 3339 time, `+2h` or `now`. Prizes are BP: --participation-bp to everyone who plays a
    /// duel of it, and --threshold-bp more to everyone whose best score reaches --threshold. --regulation: a banlist by id or
    /// name (`banlists` lists them); entrants must log in with it. Paid by D-Mail when the event ends.
    CreateEvent {
        kind: String, name: String,
        #[arg(long, default_value = "now")] start: String,
        #[arg(long)] end: String,
        #[arg(long)] regulation: Option<String>,
        #[arg(long, default_value_t = 0)] participation_bp: u32,
        #[arg(long, default_value_t = 0)] threshold: u32,
        #[arg(long, default_value_t = 0)] threshold_bp: u32,
    },
    /// Change an official event that has not ended (what is left out stays); `--regulation any` clears its banlist.
    EditEvent {
        id: u32,
        #[arg(long)] name: Option<String>,
        #[arg(long)] start: Option<String>,
        #[arg(long)] end: Option<String>,
        #[arg(long)] regulation: Option<String>,
        #[arg(long)] participation_bp: Option<u32>,
        #[arg(long)] threshold: Option<u32>,
        #[arg(long)] threshold_bp: Option<u32>,
    },
    /// Cancel official event ID: the game stops listing it, nothing is paid.
    CancelEvent { id: u32 },
    /// List the Championships with their state and how many players entered. Works while the server runs.
    Championships,
    /// Schedule the Championship (#17): players enter from --entry-open (default now) to --entry-close by opening its lobby
    /// (the map's Tournament tile); at --start the server draws up to 16 of them (at random, when more entered) and plays the
    /// single-day knockout Final, byes filling empty seats; fewer than two entrants cancels it. Times as in create-event
    /// (`2026-12-01 18:00` UTC, `+2h`, `now`), all within one day. --min-duels: duels a player must have played to enter
    /// (default 0). Prizes in BP: --participation-bp to everyone drawn, --finalist-bp to both finalists, --winner-bp to the
    /// winner, paid by D-Mail. Titles Y.O.C. QUALIFIER ... WINNER come with the rounds.
    CreateChampionship {
        name: String,
        #[arg(long)] entry_open: Option<String>,
        #[arg(long)] entry_close: String,
        #[arg(long)] start: String,
        #[arg(long, default_value_t = 0)] min_duels: u32,
        #[arg(long, default_value_t = 0)] participation_bp: u32,
        #[arg(long, default_value_t = 0)] finalist_bp: u32,
        #[arg(long, default_value_t = 0)] winner_bp: u32,
    },
    /// Change a Championship that has not started (what is left out stays).
    EditChampionship {
        id: u32,
        #[arg(long)] name: Option<String>,
        #[arg(long)] entry_open: Option<String>,
        #[arg(long)] entry_close: Option<String>,
        #[arg(long)] start: Option<String>,
        #[arg(long)] min_duels: Option<u32>,
        #[arg(long)] participation_bp: Option<u32>,
        #[arg(long)] finalist_bp: Option<u32>,
        #[arg(long)] winner_bp: Option<u32>,
    },
    /// Cancel Championship ID before it starts: the game stops listing it.
    CancelChampionship { id: u32 },
    /// Sign WHO out of every device and disconnect their game.
    SignOut { who: String, #[arg(long)] request_id: Option<String> },
    /// Delete WHO's account for good (an admin's): its players with their cards, decks, mail, friends, team, records and
    /// duel logs, its User ID, password and devices; its game is disconnected. The audit log keeps only who deleted which
    /// User ID and when. Backups still hold it until they are replaced. Needs --yes.
    DeleteAccount { who: String, #[arg(long)] yes: bool, #[arg(long)] request_id: Option<String> },
    /// Delete PLAYER for good (an admin's): their cards, decks, mail, friends, team, records and duel logs. Their account
    /// and its other players stay; an account's last player can't be deleted. A game they play is disconnected. Needs --yes.
    DeletePlayer { player: String, #[arg(long)] yes: bool, #[arg(long)] request_id: Option<String> },
    /// Plan maintenance in --in MINUTES (0: now): the game counts down with --message, then only admins and moderators
    /// stay, duels end and sign-ins wait; --off calls it off.
    Maintenance {
        #[arg(long)] request_id: Option<String>,
        #[arg(long = "in")]
        minutes: Option<u32>,
        #[arg(long)]
        message: Option<String>,
        #[arg(long)]
        off: bool,
    },
}

/// Run flags (administrative subcommands are separate actions, not persistent server settings).
#[derive(Clone, Debug)]
pub struct ServerOption { pub name: String, pub help: String, pub default: String, pub toggle: bool }
pub fn server_options() -> Vec<ServerOption> {
    let mut command = Args::command(); command.build();
    command.get_arguments().filter_map(|arg| {
        let name = arg.get_long()?;
        if ["help", "version"].contains(&name) { return None; }
        Some(ServerOption { name: name.into(), help: arg.get_help().map(ToString::to_string).unwrap_or_else(|| name.replace('-', " ")),
            default: arg.get_default_values().iter().map(|v| v.to_string_lossy()).collect::<Vec<_>>().join(","),
            toggle: matches!(arg.get_action(), clap::ArgAction::SetTrue | clap::ArgAction::SetFalse) })
    }).collect()
}
pub fn validate_server_args<'a>(args: impl IntoIterator<Item = &'a str>) -> Result<(), String> {
    let parsed = Args::try_parse_from(std::iter::once("yo3-server").chain(args)).map_err(|e| e.to_string())?;
    if parsed.admin.is_some() { return Err("Administrative commands cannot be saved as server options.".into()); }
    Ok(())
}
