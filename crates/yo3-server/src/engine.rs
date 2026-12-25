//! The rules engine: EDOPro's core in the `yo3-engine` program (crates/yo3-engine, built natively), one process per
//! duel, spoken to in JSON lines. Cards go in and come back as Konami card ids. `engine/fetch.sh` fetches the card
//! scripts and database it reads; the program is AGPL like the core, and this server only starts it.
//!
//! The calls block (a step of the core takes milliseconds), but never for longer than [`CALL_TIMEOUT`]: an engine that
//! hangs is killed and the call fails, like one that died. Diagnostic dependency hashing has a separate bounded
//! budget because it reads thousands of files; it does not extend the deadlines for playing a duel.
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use serde_json::{Value as Json, json};

/// What the core did up to its next prompt (or the end of the duel).
#[derive(Debug)]
pub struct Answer {
    /// The core's messages, as ocgcore-wasm 0.1.6 parsed them (`type` = OcgMessageType; see crates/yo3-engine's
    /// decode.rs); every `code` has a `cid`.
    pub messages: Vec<Json>,
    /// "await" (the last message is a prompt), "end", or "error".
    pub status: String,
    pub errors: Vec<String>,
}

/// What the bot's look-ahead tried at one decision (`think_explained`): the position's value as it stands and each
/// option it tried, as the engine answer that plays it, with the value it came to. A value is None where the
/// look-ahead ran out of time before judging the option. An idle prompt's last option is doing nothing more (battle,
/// or the end of the turn), valued as the position as it stays. Empty where the rules decided without trying.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Explained {
    pub now: Option<f64>,
    pub options: Vec<(Json, Option<f64>)>,
}

impl Explained {
    /// From the think reply's `explain`.
    pub fn of(v: &Json) -> Explained {
        Explained {
            now: v["now"].as_f64(),
            options: v["options"].as_array().into_iter().flatten().map(|o| (o["response"].clone(), o["value"].as_f64())).collect(),
        }
    }

    /// The value the look-ahead gave the option that answers `response`.
    pub fn value_of(&self, response: &Json) -> Option<f64> {
        self.options.iter().find(|(r, _)| r == response).and_then(|(_, v)| *v)
    }
}

/// How long one call may take (a step takes milliseconds).
pub const CALL_TIMEOUT: Duration = Duration::from_secs(30);
/// How long an engine's first call may take: it loads the card database and the base scripts, which on a Windows PC with an
/// antivirus scanning each file it reads takes several times as long as on Linux.
pub const FIRST_CALL_TIMEOUT: Duration = Duration::from_secs(90);
/// An engine's identity hashes thousands of card scripts: minutes on a slow Windows PC that never read them before, with
/// an antivirus scanning each. Nothing waits for it but a thread of its own (`shared_identity`) and the duel check.
const IDENTITY_TIMEOUT: Duration = Duration::from_secs(900);

const REQUIRED_FILES: &[&str] = &["vendor/cardinfo.json", "vendor/BabelCDB/cards.cdb", "vendor/CardScripts/constant.lua",
    "vendor/CardScripts/utility.lua"];

/// The engine program's file name.
pub fn program_name() -> String {
    format!("yo3-engine{}", std::env::consts::EXE_SUFFIX)
}

/// The engine program for the engine directory `dir`: `YO3_ENGINE` if set (a program taking the engine directory as
/// its argument), else a `yo3-engine` in `dir` itself (an engine directory may bring its own: tests' stand-ins), else
/// the one beside this program (the release bundles and a source build's `target/` directory), else the nearest one
/// in a directory above it (tests: Cargo up to 1.99 runs them from `target/debug/deps/`, 1.100 from
/// `target/debug/build/<package>/<hash>/out/`, and the program is in `target/debug/`). Where none is found, the one
/// beside this program, for messages to name.
pub fn program(dir: &Path) -> PathBuf {
    program_from(std::env::var_os("YO3_ENGINE"), dir, std::env::current_exe().ok().as_deref())
}

/// How many directories above this program to look for the engine (`target/debug/` from a test in
/// `target/debug/build/<package>/<hash>/out/` is 4).
const ABOVE: usize = 4;

fn program_from(chosen: Option<std::ffi::OsString>, dir: &Path, exe: Option<&Path>) -> PathBuf {
    if let Some(program) = chosen.filter(|p| !p.is_empty()) {
        return PathBuf::from(program);
    }
    let here = exe.and_then(Path::parent).unwrap_or(Path::new("."));
    let beside = here.join(program_name());
    let above = here.ancestors().skip(1).take(ABOVE).map(|d| d.join(program_name()));
    [dir.join(program_name()), beside.clone()].into_iter().chain(above).find(|p| p.is_file()).unwrap_or(beside)
}

/// The engine folder `chosen`, else the one beside the program `exe`, else the one in `here` (the current directory). The
/// program's own comes first: an updated Desktop runs from its install folder while a shortcut still starts it in the
/// first bundle's, whose engine is older.
fn dir_from(chosen: Option<std::ffi::OsString>, exe: Option<&Path>, here: &Path) -> Option<PathBuf> {
    let ready = |dir: &Path| dir.join("vendor/cardinfo.json").is_file();
    if let Some(dir) = chosen.filter(|d| !d.is_empty()).map(PathBuf::from) {
        return ready(&dir).then_some(dir);
    }
    let beside = exe.and_then(Path::parent).map(|d| d.join("engine"));
    [beside, Some(here.join("engine"))].into_iter().flatten().find(|d| ready(d))
}

/// Lists every absent known anchor (the engine `program` among them). Existing unreadable/invalid files and
/// script-directory problems are separate.
pub fn missing_files(dir: &Path, program: &Path) -> Vec<PathBuf> {
    std::iter::once(program.to_path_buf()).chain(REQUIRED_FILES.iter().map(|name|dir.join(name)))
        .filter(|path|matches!(std::fs::metadata(path),Err(error) if error.kind()==io::ErrorKind::NotFound)).collect()
}

/// Checks a finite set of required engine anchors, not every card script.
/// Runtime startup still checks whether the engine can load its data and run.
pub fn files_problem(dir: &Path, program: &Path) -> Option<String> {
    let readable=|path: &Path| -> io::Result<()> {
        if !std::fs::metadata(path)?.is_file() {return Err(io::Error::new(io::ErrorKind::InvalidData,"not a regular file"))}
        let mut file=std::fs::File::open(path)?;
        if !file.metadata()?.is_file() {return Err(io::Error::new(io::ErrorKind::InvalidData,"not a regular file"))}
        if file.read(&mut [0;1])?==0 {return Err(io::Error::new(io::ErrorKind::UnexpectedEof,"file is empty"))}
        Ok(())
    };
    if let Err(error)=readable(program) {return Some(format!("Required engine program unavailable: {} ({error})",program.display()))}
    for name in REQUIRED_FILES {
        let path=dir.join(name);
        if let Err(error)=readable(&path) {return Some(format!("Required engine file unavailable: {} ({error})",path.display()))}
    }
    let scripts=dir.join("vendor/CardScripts/official");
    let entries=match std::fs::read_dir(&scripts) {Ok(entries)=>entries,Err(error)=>return Some(format!("Required card scripts unavailable: {} ({error})",scripts.display()))};
    let mut unreadable=None;
    for entry in entries {
        let entry=match entry {Ok(entry)=>entry,Err(error)=>return Some(format!("Cannot read card script directory: {} ({error})",scripts.display()))};
        let path=entry.path();if path.extension().is_none_or(|extension|extension!="lua") {continue}
        match readable(&path) {Ok(())=>return None,Err(error)=>unreadable=Some(format!("Required card script unavailable: {} ({error})",path.display()))}
    }
    unreadable.or_else(||Some(format!("No readable, nonempty .lua card scripts found in {}",scripts.display())))
}

/// Why duels can't be played: the engine's files are missing, or its `program` (normally [`program`]) doesn't run. None when
/// the required anchors pass and `yo3-engine --version` answers. Doesn't start a duel.
pub fn problem(dir: Option<&Path>, program: &Path) -> Option<String> {
    let Some(dir) = dir else {
        return Some("the rules engine is missing (unpack the release bundle again, whole; from source, run engine/fetch.sh and build yo3-engine)".into());
    };
    if let Some(problem)=files_problem(dir, program) {return Some(problem)}
    let mut command=Command::new(program);command.arg("--version");
    #[cfg(windows)] {use std::os::windows::process::CommandExt;command.creation_flags(0x08000000);}
    match command.output() {
        Ok(out) if out.status.success() && String::from_utf8_lossy(&out.stdout).starts_with("yo3-engine") => None,
        Ok(out) => Some(format!("the rules engine program {} does not run ({})", program.display(),
            String::from_utf8_lossy(&out.stderr).lines().next().unwrap_or("no version"))),
        Err(error) => Some(format!("the rules engine program {} does not run ({error})", program.display())),
    }
}

/// What a duel tells a player when Destiny Draw is on (#71) and their Deck holds Destiny cards (the Destiny tag).
pub const DESTINY_NOTE: &str = "Destiny Draw is on: once this duel, when you are in danger at your Draw Phase, you may draw one of your Destiny cards.";
/// The same without any: it can't come this duel.
pub const DESTINY_NO_CARDS_NOTE: &str = "Destiny Draw is on, but no card in this deck has the Destiny tag. Tag one in Edit Deck to use it.";

/// What a game is told when it may not duel because its card versions are not the server's (#60): refused at every way
/// into a duel (Auto Duel, NPC duels, Create Duel and challenges, official and user events, Select Deck).
pub const STALE_GAME_NOTE: &str = "Your game is not showing the card versions this server plays now (the host changed them, or your game started without them): close the game and press Play again to duel.";
/// The note a duel that started in the window between Select Deck's check and the duel's start adds when the profile changed
/// in that moment (the check itself refuses a stale game, `STALE_GAME_NOTE`).
pub const RESTART_NOTE: &str = "The host changed the card versions since your game started: restart the game (Play again) to see them as they are played.";

/// What the anime card versions need beside the engine's other files: the reviewed map, the unofficial card database
/// and the unofficial scripts. None when they are all there.
pub fn anime_problem(dir: &Path) -> Option<String> {
    ["anime-cards.json", "vendor/BabelCDB/cards-unofficial.cdb", "vendor/CardScripts/unofficial/proc_unofficial.lua"]
        .iter().map(|name| dir.join(name)).find(|path| !path.is_file())
        .map(|path| format!("{} is missing (unpack the release bundle again, whole; from source, run engine/fetch.sh)", path.display()))
}

/// Konami ids of client cards EDOPro doesn't have at all (game and promotion exclusives: Ulevo, Meteo the Matchless,
/// Xexex, Eternia, the Arcane Lords' Testament and Armament, Chimaera the Master of Beasts, Emperor of Lightning, Tyr,
/// Lorelei, Aggiba, Skuna). No pack or preset deck holds them; the deck check refuses them, since a duel can't play
/// them. `tests/card_data.rs` checks that this is exactly the set the engine can't find.
pub const NOT_IN_THE_ENGINE: [u16; 12] = [5925, 5929, 6533, 6534, 6958, 6959, 7374, 7375, 7992, 7993, 8610, 8611];

pub struct Engine {
    child: Child,
    stdin: ChildStdin,
    /// The engine's output lines, read by a thread of their own so a call can time out.
    lines: Receiver<io::Result<String>>,
    timeout: Duration,
    identity_timeout: Duration,
    /// The first call's limit (a duel's engine: `FIRST_CALL_TIMEOUT`, as it loads the card data), until an answer came.
    first_timeout: Duration,
    answered: bool,
    recording: Option<(u64, u32)>,
    /// This duel's recording file (`crate::recordings`): every call but the bot's thinking.
    recorder: Option<crate::recordings::Recorder>,
    /// The engine directory and program it was started with (`start_with`), the key of its cached identity.
    started: Option<(PathBuf, PathBuf)>,
    /// Counted in [`running`] (an engine `start` made, not a test's stand-in).
    counted: bool,
    /// A testing aid: cards of the next duel's decks moved to the hand or the field as it starts ([`Engine::spawn_at_start`]).
    field: Vec<Spawn>,
    /// Tag duels (#97 spike): each engine team's partner's (main, extra), as Konami ids.
    partners: Option<[(Vec<u16>, Vec<u16>); 2]>,
    /// Started with the anime card versions (and they were available).
    anime: bool,
    /// The house rules it plays by.
    house: House,
    /// A replayed duel's recorded answers (`--duel-replay`, [`Engine::replay`]) and the next one's index.
    replay: Option<(Vec<Json>, usize)>,
}
static RECORDING_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// How far revival reaches past "must first be properly Summoned" (the `revival-rule` setting, docs/rules-privacy.md
/// "House rules"; the engine's `house_rules.lua`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Revival {
    /// The official ruling: a monster that must first be properly Summoned (Fusion, Synchro, Ritual, "must first be
    /// Special Summoned by...") comes back from the Graveyard only if it was.
    Official,
    /// "Ignoring its Summoning conditions" also lifts "must first be properly Summoned" (Illusion Gate takes a Geh only
    /// ever sent to the Graveyard); every other revival keeps the limit.
    IgnoringMeansAll,
    /// The anime's habit: any revival from the Graveyard or banishment lifts it (Monster Reborn revives a discarded Ritual
    /// monster); a card's own written conditions still apply, and the hand and the Deck keep the limit. The default (the
    /// owner's choice, 2026-11-26).
    #[default]
    GraveyardIsGraveyard,
}

impl Revival {
    pub const NAMES: [&'static str; 3] = ["official", "ignoring-means-all", "graveyard-is-graveyard"];

    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }

    pub fn parse(text: &str) -> Option<Revival> {
        [Revival::Official, Revival::IgnoringMeansAll, Revival::GraveyardIsGraveyard].into_iter().find(|r| r.name() == text)
    }
}
/// The house rules a duel's engine plays by (docs/rules-privacy.md, "House rules").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct House {
    /// The `revival-rule` setting.
    pub revival: Revival,
    /// The `face-up-defense-summons` setting: a Normal Summon may be in face-up Defense Position (the anime's rule, the
    /// core's own duel mode flag), its player asked.
    pub defense_summons: bool,
    /// With the anime data on, the game's cards keep their own effects (`anime-effects` off while an Episodes group is
    /// on): the anime-only cards play, no anime version does.
    pub game_versions: bool,
}

impl House {
    /// The official rules.
    pub const OFFICIAL: House = House { revival: Revival::Official, defense_summons: false, game_versions: false };

    /// The house rules of the settings `now`.
    pub fn of(now: &crate::settings::Settings) -> House {
        House { revival: now.revival_rule, defense_summons: now.defense_summons, game_versions: !now.cards.anime_effects }
    }
}

/// A dependency identity that comes when it is known.
pub type SharedIdentity = std::sync::Arc<std::sync::OnceLock<Json>>;
/// Each engine's dependency identity, by (directory, program, anime): the files don't change while the server runs, so
/// the recordings' is asked once.
type IdentityKey = (PathBuf, PathBuf, bool, House);
#[derive(Default)]
struct Identities(std::sync::Mutex<Vec<(IdentityKey, SharedIdentity)>>);
static IDENTITIES: Identities = Identities(std::sync::Mutex::new(Vec::new()));

impl Identities {
    /// The identity of `key`, known or still to come: the first caller has `ask` answer it on a thread of its own. One that
    /// failed is asked again by the next duel.
    fn get(&'static self, key: IdentityKey, ask: impl FnOnce() -> io::Result<Json> + Send + 'static) -> SharedIdentity {
        let mut known = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, shared)) = known.iter().find(|(k, _)| *k == key) { return shared.clone() }
        let shared = SharedIdentity::default();
        known.push((key.clone(), shared.clone()));
        drop(known);
        let (dispatch, answer) = (tracing::dispatcher::get_default(Clone::clone), shared.clone());
        let forget = move || self.0.lock().unwrap_or_else(|e| e.into_inner()).retain(|(k, _)| *k != key);
        let failed = forget.clone();
        let started = std::thread::Builder::new().name("engine-identity".into()).spawn(move || tracing::dispatcher::with_default(&dispatch, || match ask() {
            Ok(identity) => { let _ = answer.set(identity); }
            Err(e) => { tracing::warn!("duel recording: no engine identity: {e}"); failed(); }
        }));
        if let Err(e) = started { tracing::warn!("duel recording: no engine identity: {e}"); forget(); }
        shared
    }
}

impl Engine {
    /// The engine directory: `YO3_ENGINE_DIR`, else `engine/` beside this program (a release bundle's server or an
    /// updated Desktop, wherever it was started), else `engine/` under the current directory (`cargo run` in the
    /// repository). None until `fetch.sh` has run there.
    pub fn dir() -> Option<PathBuf> {
        dir_from(std::env::var_os("YO3_ENGINE_DIR"), std::env::current_exe().ok().as_deref(), Path::new(""))
    }

    /// A duel's engine with the game's cards as the client has them.
    pub fn start(dir: &Path) -> io::Result<Engine> {
        Engine::start_with(dir, false)
    }

    /// `start`, with `anime`: the cards `engine/anime-cards.json` approves play as their anime versions (issue #60, the
    /// `anime-cards` setting), the others as they are. A bundle without the map or the anime data plays as the game
    /// does, with a warning: a host's setting never stops duels.
    pub fn start_with(dir: &Path, anime: bool) -> io::Result<Engine> {
        Engine::start_rules(dir, anime, Revival::Official)
    }

    /// `start_with`, playing by the `revival-rule` house rule `revival`.
    pub fn start_rules(dir: &Path, anime: bool, revival: Revival) -> io::Result<Engine> {
        Engine::start_house(dir, anime, House { revival, ..House::OFFICIAL })
    }

    /// `start_with`, playing by the house rules `house`.
    pub fn start_house(dir: &Path, anime: bool, house: House) -> io::Result<Engine> {
        Engine::start_process(dir, anime, house, false)
    }

    /// `start_house`; in the `background`, Windows gives it less of the processor than the duels.
    fn start_process(dir: &Path, anime: bool, house: House, background: bool) -> io::Result<Engine> {
        if RUNNING.load(std::sync::atomic::Ordering::Relaxed) >= HARD_CAP { return Err(io::Error::other("too many rules engines running")) }
        let anime = anime && match anime_problem(dir) {
            None => true,
            Some(problem) => { tracing::warn!("anime card versions are on but not available, duels play the game's cards: {problem}"); false }
        };
        let program = program(dir);
        let mut command = Command::new(&program);
        command.arg(dir);
        // Always set: a variable of the server's own environment must not turn the versions on by itself.
        if anime { command.env("YO3_ANIME", "1"); } else { command.env_remove("YO3_ANIME"); }
        if anime && house.game_versions { command.env("YO3_ANIME_EFFECTS", "0"); } else { command.env_remove("YO3_ANIME_EFFECTS"); }
        command.env("YO3_REVIVAL", house.revival.name());
        if house.defense_summons { command.env("YO3_DEFENSE_SUMMONS", "1"); } else { command.env_remove("YO3_DEFENSE_SUMMONS"); }
        // CREATE_NO_WINDOW, and BELOW_NORMAL_PRIORITY_CLASS in the background.
        #[cfg(windows)] {use std::os::windows::process::CommandExt;command.creation_flags(0x08000000 | if background {0x4000} else {0});}
        // It ends with the server (yo3-engine's main.rs), also in the middle of its minutes of reading.
        if background { command.env("YO3_ENGINE_BACKGROUND", "1"); } else { command.env_remove("YO3_ENGINE_BACKGROUND"); }
        let mut engine = Engine::spawn(command, CALL_TIMEOUT)?;
        engine.identity_timeout = IDENTITY_TIMEOUT;
        engine.first_timeout = FIRST_CALL_TIMEOUT;
        engine.counted = true;
        engine.anime = anime;
        engine.house = house;
        engine.started = Some((dir.to_path_buf(), program));
        RUNNING.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Ok(engine)
    }

    /// Runs `command` as the engine (JSON lines on its stdin and stdout), each call allowed `timeout`.
    pub fn spawn(mut command: Command, timeout: Duration) -> io::Result<Engine> {
        let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
        let stderr = child.stderr.take().expect("piped stderr");
        let dispatch = tracing::dispatcher::get_default(Clone::clone);
        if let Err(error) = std::thread::Builder::new().name("engine-errors".into()).spawn(move || {
            tracing::dispatcher::with_default(&dispatch, || capture_errors(stderr));
        }) { let _ = child.kill(); let _ = child.wait(); return Err(error) }
        let stdin = child.stdin.take().expect("piped stdin");
        let stdout = BufReader::new(child.stdout.take().expect("piped stdout"));
        let (tx, lines) = channel();
        std::thread::spawn(move || {
            for line in stdout.lines() {
                let failed = line.is_err();
                if tx.send(line).is_err() || failed {
                    break;
                }
            }
        });
        Ok(Engine { child, stdin, lines, timeout, identity_timeout: timeout, first_timeout: timeout, answered: false, recording: None, recorder: None, started: None, counted: false, field: vec![], partners: None, anime: false, house: House::OFFICIAL, replay: None })
    }

    pub fn identity(&mut self) -> io::Result<Json> {
        let identity = self.line_with_timeout(json!({"op":"identity"}), self.identity_timeout)?;
        let fingerprints = ["sidecar", "core", "bindings", "scripts", "database", "card_ids"];
        if !identity["node"].is_string() || fingerprints.iter().any(|k| !identity[*k].as_str()
            .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())))
        { return Err(io::Error::other("the engine did not supply its diagnostic dependency identity")); }
        Ok(identity)
    }

    /// Record exact final deck order, seeds, responses and engine answers in the existing diagnostic session.
    /// Chunking keeps large states below the session logger's line limit. No account credentials are involved.
    pub fn record(&mut self) {
        self.recording = Some((RECORDING_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed), 0));
        if let Err(e) = self.identity() { tracing::error!("duel check: recording identity unavailable: {e}"); }
    }

    /// This engine's dependency identity for the duel's recording, asked once per engine directory, program and anime
    /// setting: another engine works it out in the background, so a duel never waits for it (2026-12-25: on a Windows PC
    /// that never read the scripts before, the wait passed its limit and the first duel ended in a draw). None for a test's
    /// stand-in.
    pub fn shared_identity(&self) -> Option<SharedIdentity> {
        let (dir, program) = self.started.clone()?;
        let (anime, house) = (self.anime, self.house);
        Some(IDENTITIES.get((dir.clone(), program, anime, house), move || Engine::start_process(&dir, anime, house, true)?.identity()))
    }

    /// Records every later call of this duel in `recorder` (`crate::recordings`).
    pub fn record_to(&mut self, recorder: crate::recordings::Recorder) {
        self.recorder = Some(recorder);
    }

    /// This duel's recording id, if it is recorded.
    pub fn recording_id(&self) -> Option<&str> {
        self.recorder.as_ref().map(crate::recordings::Recorder::id)
    }

    fn record_line(&self, direction: &str, data: &str) {
        if let Some((duel, call)) = self.recording {
            let parts = data.len().div_ceil(1000);
            for (part, chunk) in data.as_bytes().chunks(1000).enumerate() {
                // Short hex groups preserve arbitrary JSON/64-bit seeds through credential redaction, without
                // exempting diagnostic lines from that filter. This payload only contains rules-engine traffic.
                let data: Vec<String> = chunk.chunks(8).map(|b| b.iter().map(|v| format!("{v:02x}")).collect()).collect();
                tracing::info!("[YO3 ENGINE] {}", json!({"duel":duel,"call":call,"direction":direction,"part":part,"parts":parts,"encoding":"hex","data":data}));
            }
        }
    }

    /// A testing aid: the next duel moves these cards (each must be in its team's deck or Extra Deck) to their places as it
    /// starts, before the opening hands (`YO3Skill.Spawn`). The engine reports the moves, so the client follows them.
    pub fn spawn_at_start(&mut self, mut cards: Vec<Spawn>) {
        // Each card for the Deck goes on top of it: the last sent ends on top, so those go in reverse, and the first
        // given is the first drawn.
        let deck: Vec<Spawn> = cards.iter().filter(|s| s.place == SpawnPlace::Deck).rev().copied().collect();
        cards.retain(|s| s.place != SpawnPlace::Deck);
        cards.extend(deck);
        self.field = cards;
    }

    /// The next duel is a tag duel: each engine team's partner's (main, extra) decks as Konami ids (#97 spike).
    pub fn tag_partners(&mut self, partners: [(Vec<u16>, Vec<u16>); 2]) {
        self.partners = Some(partners);
    }

    /// Starts a duel with `lp` each; team 0 goes first. Decks are (main, extra) as Konami card ids.
    pub fn new_duel(&mut self, seed: u64, lp: u32, decks: [(&[u16], &[u16]); 2]) -> io::Result<Answer> {
        self.new_duel_named(seed, lp, decks, &HashMap::new())
    }

    /// `new_duel` with the English names of the decks' cards (the client's `names`, by Konami id, as many as given):
    /// the engine finds a print its card list lacks (the client's second Dark Magician, 5165) by name.
    pub fn new_duel_named(&mut self, seed: u64, lp: u32, decks: [(&[u16], &[u16]); 2], names: &HashMap<u16, String>) -> io::Result<Answer> {
        self.new_duel_with(seed, lp, decks, names, &[])
    }

    /// `new_duel_named` with `skills`: (engine team, skill name) pairs, an NPC's hidden powers (see crate::npc).
    pub fn new_duel_with(&mut self, seed: u64, lp: u32, decks: [(&[u16], &[u16]); 2], names: &HashMap<u16, String>,
        skills: &[(u32, String)]) -> io::Result<Answer> {
        self.new_duel_each(seed, [lp; 2], decks, names, skills)
    }

    /// `new_duel_with` with each team's own LP (a tag duel of one against two).
    pub fn new_duel_each(&mut self, seed: u64, lps: [u32; 2], decks: [(&[u16], &[u16]); 2], names: &HashMap<u16, String>,
        skills: &[(u32, String)]) -> io::Result<Answer> {
        let lp = if lps[0] == lps[1] { json!(lps[0]) } else { json!(lps) };
        let used: std::collections::BTreeMap<String, &String> = decks
            .iter()
            .flat_map(|(main, extra)| main.iter().chain(extra.iter()))
            .filter_map(|cid| names.get(cid).map(|name| (cid.to_string(), name)))
            .collect();
        let partners = self.partners.take();
        let decks: Vec<Json> = decks.iter().enumerate().map(|(t, (main, extra))| {
            let mut deck = json!({ "main": main, "extra": extra });
            if let Some(p) = &partners { deck["partner"] = json!({ "main": p[t].0, "extra": p[t].1 }); }
            deck
        }).collect();
        let skills: Vec<Json> = skills.iter().map(|(team, skill)| json!({ "player": team, "skill": skill })).collect();
        let field: Vec<Json> = std::mem::take(&mut self.field).iter().map(Spawn::json).collect();
        self.call(json!({ "op": "new", "seed": seed, "lp": lp, "decks": decks, "names": used, "skills": skills, "field": field }))
    }

    /// How the engine loads each card `(Konami id, English name)`: one answer per card, `{cid, passcode}` (null: the
    /// engine has no such card) with `data` (its card data: type, level, attack, defense, attribute, race, alias,
    /// name), `missing_scripts` and `errors` (the core's, loading it). For the card check (`tests/card_data.rs`).
    pub fn cards(&mut self, cards: &[(u16, &str)]) -> io::Result<Vec<Json>> {
        let cards: Vec<Json> = cards.iter().map(|(cid, name)| json!({ "cid": cid, "name": name })).collect();
        let mut v = self.line(json!({ "op": "cards", "cards": cards }))?;
        match v.get("status").and_then(Json::as_str) {
            Some("cards") => Ok(v.get_mut("cards").map(Json::take).and_then(|c| serde_json::from_value(c).ok()).unwrap_or_default()),
            _ => Err(io::Error::other(format!("engine: no card check ({})", v.get("error").and_then(Json::as_str).unwrap_or("unknown")))),
        }
    }

    /// Whether this engine was started with the anime card versions (and their files were there).
    pub fn plays_anime(&self) -> bool {
        self.anime
    }

    /// Whether this engine says it plays the anime card versions (it was started with them and had the map).
    pub fn anime_on(&mut self) -> io::Result<bool> {
        Ok(self.line(json!({ "op": "cards", "cards": [] }))?["anime"] == true)
    }

    /// Starts recorded duel `r` as it started (`--duel-replay`): its seed, LP, decks in their dealt order, field and skills,
    /// as the recording's `new` request had them. Give its answers with [`Engine::replay`].
    pub fn new_duel_replayed(&mut self, r: &crate::recordings::Recorded, names: &HashMap<u16, String>) -> io::Result<Answer> {
        let used: std::collections::BTreeMap<String, &String> = r.decks.iter()
            .flat_map(|(main, extra)| main.iter().chain(extra.iter()))
            .filter_map(|cid| names.get(cid).map(|name| (cid.to_string(), name)))
            .collect();
        let decks: Vec<Json> = r.decks.iter().map(|(main, extra)| json!({ "main": main, "extra": extra })).collect();
        self.call(json!({ "op": "new", "seed": r.seed, "lp": r.lp, "decks": decks, "names": used, "skills": r.skills, "field": r.field }))
    }

    /// Plays a recorded duel's `answers` back (`--duel-replay`): [`think`](Engine::think) gives the next recorded answer
    /// instead of the bot's, and each [`respond`](Engine::respond) is checked against it. The first answer that differs
    /// ends the replay (logged): the duel goes on, and the bot thinks again.
    pub fn replay(&mut self, answers: Vec<Json>) {
        self.replay = Some((answers, 0));
    }

    /// The recorded answer to the pending prompt, while a replay lasts.
    pub fn replay_next(&self) -> Option<&Json> {
        self.replay.as_ref().and_then(|(answers, next)| answers.get(*next))
    }

    /// Answers the core's prompt (an OcgResponse object).
    pub fn respond(&mut self, response: Json) -> io::Result<Answer> {
        if let Some((answers, next)) = &mut self.replay {
            match answers.get(*next) {
                Some(recorded) if *recorded == response => *next += 1,
                Some(recorded) => {
                    tracing::warn!("duel replay: answer {} differs from the recording's ({recorded}): {response}; the replay ends here", *next + 1);
                    self.replay = None;
                }
                None => {
                    tracing::info!("duel replay: all {} recorded answers given; the duel goes on", answers.len());
                    self.replay = None;
                }
            }
        }
        self.call(json!({ "op": "respond", "response": response }))
    }

    /// The duel bot's answer to the pending prompt, for an NPC playing `style` (crates/yo3-engine's bot::Style: its
    /// aggression, caution, whether it sees the opponent's cards; null for the default), or with `{"policy":"simple"}`
    /// the old placeholder CPU's, a baseline to measure the bot by. Give it with [`Engine::respond`].
    pub fn think(&mut self, style: Json) -> io::Result<Json> {
        if let Some(recorded) = self.replay_next() { return Ok(recorded.clone()) }
        let request = if style["policy"] == "simple" { json!({ "op": "think", "policy": "simple" }) } else { json!({ "op": "think", "style": style }) };
        let mut v = self.line(request)?;
        match v.get("status").and_then(Json::as_str) {
            Some("thought") => Ok(v.get_mut("response").map(Json::take).unwrap_or_default()),
            _ => Err(io::Error::other(format!("engine: no answer ({})", v.get("error").and_then(Json::as_str).unwrap_or("unknown")))),
        }
    }

    /// [`think`](Engine::think) with `"explain": true`: the bot's answer and what its look-ahead tried at this decision
    /// ([`Explained`]). The answer is the one `think` gives (the same request but for the flag). A replay's recorded
    /// answer comes with nothing tried.
    pub fn think_explained(&mut self, style: Json) -> io::Result<(Json, Explained)> {
        if let Some(recorded) = self.replay_next() { return Ok((recorded.clone(), Explained::default())) }
        let mut request = if style["policy"] == "simple" { json!({ "op": "think", "policy": "simple" }) } else { json!({ "op": "think", "style": style }) };
        request["explain"] = json!(true);
        let mut v = self.line(request)?;
        match v.get("status").and_then(Json::as_str) {
            Some("thought") => Ok((v.get_mut("response").map(Json::take).unwrap_or_default(), Explained::of(&v["explain"]))),
            _ => Err(io::Error::other(format!("engine: no answer ({})", v.get("error").and_then(Json::as_str).unwrap_or("unknown")))),
        }
    }

    /// Tells the bot what was played at the pending prompt when it was not the bot's own answer (a language model's
    /// choice, #121), so its memory of its last decision (the attacker whose target comes next) follows the duel. Call
    /// it before [`respond`](Engine::respond). Not recorded, like `think`; nothing in a replay (its answers are the bot's).
    pub fn played(&mut self, response: &Json) -> io::Result<()> {
        if self.replay_next().is_some() { return Ok(()) }
        let v = self.line(json!({ "op": "played", "response": response }))?;
        match v.get("status").and_then(Json::as_str) {
            Some("played") => Ok(()),
            _ => Err(io::Error::other(format!("engine: played not taken ({})", v.get("error").and_then(Json::as_str).unwrap_or("unknown")))),
        }
    }

    /// Where every card is now, by engine team: `[{hand, mzone, szone, grave, removed, extra, deck}]` (see the sidecar's
    /// `state()`). Read only: the duel goes on as it was. For the duel check (`crate::duelcheck`).
    pub fn state(&mut self) -> io::Result<Json> {
        let mut v = self.line(json!({ "op": "state" }))?;
        match v.get("status").and_then(Json::as_str) {
            Some("state") => Ok(v.get_mut("teams").map(Json::take).unwrap_or_default()),
            _ => Err(io::Error::other(format!("engine: no state ({})", v.get("error").and_then(Json::as_str).unwrap_or("unknown")))),
        }
    }

    /// Sends one request line and reads the answer line, within the timeout.
    fn line(&mut self, request: Json) -> io::Result<Json> {
        let timeout = if self.answered { self.timeout } else { self.first_timeout };
        let answer = self.line_with_timeout(request, timeout);
        self.answered |= answer.is_ok();
        answer
    }

    fn line_with_timeout(&mut self, request: Json, timeout: Duration) -> io::Result<Json> {
        if let Some((_, call)) = &mut self.recording { *call += 1; }
        self.record_line("request", &request.to_string());
        writeln!(self.stdin, "{request}")?;
        self.stdin.flush()?;
        let line = match self.lines.recv_timeout(timeout) {
            Ok(line) => line?,
            Err(RecvTimeoutError::Timeout) => {
                let _ = self.child.kill();
                return Err(io::Error::new(io::ErrorKind::TimedOut, "the engine did not answer in time"));
            }
            Err(RecvTimeoutError::Disconnected) => return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "the engine exited")),
        };
        self.record_line("answer", &line);
        if let Some(recorder) = &mut self.recorder { recorder.call(&request, &line); }
        serde_json::from_str(&line).map_err(io::Error::other)
    }

    fn call(&mut self, request: Json) -> io::Result<Answer> {
        let mut v = self.line(request)?;
        let mut take_list = |k: &str| match v.get_mut(k).map(Json::take) {
            Some(Json::Array(items)) => items,
            _ => vec![],
        };
        let messages = take_list("messages");
        let errors = take_list("errors").iter().filter_map(|e| e.as_str().map(String::from)).collect();
        let status = v.get("status").and_then(Json::as_str).unwrap_or("error").to_string();
        if status == "error" {
            let why = v.get("error").and_then(Json::as_str).unwrap_or("unknown");
            return Err(io::Error::other(format!("engine: {why}")));
        }
        Ok(Answer { messages, status, errors })
    }
}

fn capture_errors(mut source: impl Read) {
    let mut buffer = [0; 4096]; let mut line = Vec::new(); let mut overflow = false; let mut private = false;
    let mut emit = |bytes: &[u8], overflow: bool| {
        let text = String::from_utf8_lossy(bytes);
        if text.contains("-----BEGIN") && text.contains("PRIVATE KEY-----") { private = true; }
        let message = if overflow { "[overlong diagnostic line omitted]".into() } else if private { "[private key omitted]".into() }
            else { yo3_tunnel::diagnostics::redact_secrets(&text, &[]) };
        if text.contains("-----END") && text.contains("PRIVATE KEY-----") { private = false; }
        tracing::warn!("[YO3 ENGINE STDERR] {message}");
    };
    loop {
        let n = match source.read(&mut buffer) { Ok(0) => break, Ok(n) => n, Err(error) => { tracing::warn!("Could not read engine stderr: {error}"); break } };
        for byte in &buffer[..n] {
            if *byte == b'\n' { emit(&line, overflow); line.clear(); overflow = false; }
            else if line.len() < 16000 { line.push(*byte); } else { overflow = true; }
        }
    }
    if !line.is_empty() || overflow { emit(&line, overflow); }
}

/// How many rules engines (one per duel) run now: the duel cap (#27, the `max-duels` setting) counts them.
static RUNNING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Beyond any setting: a server never runs more engines than this.
const HARD_CAP: usize = 2000;

/// The rules engines running now.
pub fn running() -> usize { RUNNING.load(std::sync::atomic::Ordering::Relaxed) }

impl Drop for Engine {
    fn drop(&mut self) {
        if self.counted { RUNNING.fetch_sub(1, std::sync::atomic::Ordering::Relaxed); }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REQUIRED_ENGINE_FILES: &[&str] = &["vendor/cardinfo.json", "vendor/BabelCDB/cards.cdb",
        "vendor/CardScripts/constant.lua", "vendor/CardScripts/utility.lua"];
    fn files_fixture(name: &str) -> PathBuf {
        let dir=std::env::temp_dir().join(format!("yo3-engine-files-{name}-{}",std::process::id()));let _=std::fs::remove_dir_all(&dir);
        let program=format!("bin/{}",program_name());
        for name in REQUIRED_ENGINE_FILES.iter().copied().chain(["vendor/CardScripts/official/c1.lua",program.as_str()]) {
            let path=dir.join(name);std::fs::create_dir_all(path.parent().unwrap()).unwrap();std::fs::write(path,b"fixture").unwrap();
        }
        dir
    }
    /// A duel's recording never waits for the engine's identity: it comes later, is worked out once, and is asked again
    /// after a failure.
    #[test]
    fn an_identity_is_worked_out_in_the_background_and_asked_once() {
        let known: &'static Identities = Box::leak(Box::default());
        let key = |name: &str| (PathBuf::from(name), PathBuf::from("engine"), false, House::OFFICIAL);
        let wait = |done: &dyn Fn() -> bool| {
            let until = std::time::Instant::now() + Duration::from_secs(10);
            while !done() { assert!(std::time::Instant::now() < until); std::thread::sleep(Duration::from_millis(5)); }
        };
        let (go, held) = channel::<()>();
        let first = known.get(key("a"), move || { held.recv().unwrap(); Ok(json!({"node":"native"})) });
        assert!(first.get().is_none(), "the duel goes on while the files are hashed");
        let second = known.get(key("a"), || panic!("asked twice"));
        go.send(()).unwrap();
        wait(&|| second.get().is_some());
        assert_eq!(first.get().unwrap()["node"], "native");

        known.get(key("b"), || Err(io::Error::other("no files")));
        wait(&|| !known.0.lock().unwrap().iter().any(|(k, _)| *k == key("b")));
        let again = known.get(key("b"), || Ok(json!({"node":"native"})));
        wait(&|| again.get().is_some());
    }

    #[test]
    #[cfg(unix)]
    fn an_engine_program_that_does_not_run_is_a_problem_naming_it() {
        use std::os::unix::fs::PermissionsExt;
        let dir=files_fixture("program");let program=dir.join("bin").join(program_name());
        std::fs::write(&program,b"#!/bin/sh\nprintf 'yo3-engine 0.0.0\\n'\n").unwrap();
        std::fs::set_permissions(&program,std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(problem(Some(&dir),&program).is_none(),"a program answering its version runs");
        std::fs::write(&program,b"#!/bin/sh\necho 'built without the core' >&2; exit 2\n").unwrap();
        let failure=problem(Some(&dir),&program);std::fs::remove_dir_all(dir).unwrap();
        assert!(failure.is_some_and(|m|m.contains(&program.to_string_lossy().to_string()) && m.contains("built without the core")));
    }
    #[test]
    fn required_engine_files_reject_missing_empty_and_nonfile_anchors_with_their_paths() {
        let dir=files_fixture("anchors");assert!(files_problem(&dir,&dir.join("bin").join(program_name())).is_none());
        for name in REQUIRED_ENGINE_FILES {
            let path=dir.join(name);std::fs::remove_file(&path).unwrap();
            assert!(files_problem(&dir,&dir.join("bin").join(program_name())).unwrap().contains(&path.to_string_lossy().to_string()),"name the missing file: {name}");
            std::fs::write(&path,b"").unwrap();
            assert!(files_problem(&dir,&dir.join("bin").join(program_name())).unwrap().contains(&path.to_string_lossy().to_string()),"reject an empty file: {name}");
            std::fs::remove_file(&path).unwrap();std::fs::create_dir(&path).unwrap();
            assert!(files_problem(&dir,&dir.join("bin").join(program_name())).unwrap().contains(&path.to_string_lossy().to_string()),"reject a directory in place of a file: {name}");
            std::fs::remove_dir(&path).unwrap();std::fs::write(&path,b"restored").unwrap();assert!(files_problem(&dir,&dir.join("bin").join(program_name())).is_none());
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn all_missing_engine_anchors_are_listed_without_mislabeling_existing_invalid_files() {
        let dir=files_fixture("missing-list");assert!(missing_files(&dir,&dir.join("bin").join(program_name())).is_empty());
        let expected=["vendor/cardinfo.json","vendor/BabelCDB/cards.cdb"]
            .into_iter().map(|name|dir.join(name)).collect::<Vec<_>>();
        for path in &expected {std::fs::remove_file(path).unwrap();}
        std::fs::write(dir.join("vendor/CardScripts/utility.lua"),b"").unwrap();
        let nonfile=dir.join("vendor/CardScripts/constant.lua");std::fs::remove_file(&nonfile).unwrap();std::fs::create_dir(nonfile).unwrap();
        assert_eq!(missing_files(&dir,&dir.join("bin").join(program_name())),expected,"report every known absent path, but not empty files or directories that already exist");
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn official_scripts_require_a_readable_nonempty_lua_file_rather_than_just_a_directory() {
        let dir=files_fixture("scripts");let scripts=dir.join("vendor/CardScripts/official");
        std::fs::remove_dir_all(&scripts).unwrap();assert!(files_problem(&dir,&dir.join("bin").join(program_name())).unwrap().contains(&scripts.to_string_lossy().to_string()));
        std::fs::create_dir(&scripts).unwrap();assert!(files_problem(&dir,&dir.join("bin").join(program_name())).unwrap().contains(".lua"));
        std::fs::write(scripts.join("README.txt"),b"scripts were removed").unwrap();assert!(files_problem(&dir,&dir.join("bin").join(program_name())).is_some());
        std::fs::create_dir(scripts.join("directory.lua")).unwrap();assert!(files_problem(&dir,&dir.join("bin").join(program_name())).is_some());
        std::fs::write(scripts.join("empty.lua"),b"").unwrap();assert!(files_problem(&dir,&dir.join("bin").join(program_name())).is_some());
        std::fs::write(scripts.join("c1.lua"),b"return {}").unwrap();assert!(files_problem(&dir,&dir.join("bin").join(program_name())).is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    #[cfg(unix)]
    fn an_unreadable_required_engine_file_is_reported_with_its_path() {
        use std::os::unix::fs::PermissionsExt;
        let dir=files_fixture("unreadable");let path=dir.join("vendor/cardinfo.json");
        std::fs::set_permissions(&path,std::fs::Permissions::from_mode(0o000)).unwrap();
        let permission_enforced=std::fs::File::open(&path).is_err();let failure=files_problem(&dir,&dir.join("bin").join(program_name()));let absent=missing_files(&dir,&dir.join("bin").join(program_name()));
        std::fs::set_permissions(&path,std::fs::Permissions::from_mode(0o600)).unwrap();std::fs::remove_dir_all(dir).unwrap();
        // An elevated test process can bypass POSIX read permissions; do not confuse that with a checker failure.
        if permission_enforced {assert!(failure.unwrap().contains(&path.to_string_lossy().to_string()));}
        assert!(absent.is_empty(),"an unreadable existing file must not be reported as absent");
    }
    #[test]
    #[cfg(target_os="linux")]
    fn nonfile_engine_anchors_do_not_wait_for_pipe_writers() {
        let dir=files_fixture("fifo");let path=dir.join("vendor/cardinfo.json");std::fs::remove_file(&path).unwrap();
        assert!(Command::new("mkfifo").arg(&path).status().unwrap().success());
        let checked=dir.clone();let (send,received)=channel();
        let check=std::thread::spawn(move ||send.send(files_problem(&checked,&checked.join("bin").join(program_name()))).unwrap());
        let result=received.recv_timeout(Duration::from_secs(1));let finished=result.is_ok();
        if !finished {
            // Linux permits opening a FIFO read/write without a peer. Unblock the old checker before failing.
            let release=std::fs::OpenOptions::new().read(true).write(true).open(&path).unwrap();
            check.join().unwrap();drop(release);
        } else {check.join().unwrap();}
        std::fs::remove_dir_all(dir).unwrap();
        assert!(finished,"the file-type check must reject a FIFO before a blocking open");
        assert!(result.unwrap().unwrap().contains(&path.to_string_lossy().to_string()));
    }

    #[test]
    #[cfg(unix)]
    fn engine_stderr_is_saved_in_diagnostics_instead_of_only_the_terminal() {
        let root=std::env::temp_dir().join(format!("yo3-engine-stderr-{}",std::process::id()));let _=std::fs::remove_dir_all(&root);
        let session=yo3_tunnel::diagnostics::Session::start(&root,"server",None).unwrap();let writer=session.clone();
        let subscriber=tracing_subscriber::fmt().without_time().with_ansi(false).with_writer(move||writer.writer()).finish();
        let mut command=Command::new("sh");command.args(["-c","printf 'source.lua:17: effect failed\\n' >&2; read -r request; printf '%s\\n' '{\"status\":\"end\",\"messages\":[],\"errors\":[]}'"]);
        let mut engine=tracing::subscriber::with_default(subscriber,||Engine::spawn(command,Duration::from_secs(2))).unwrap();
        engine.new_duel(1,8000,[(&[4007;40],&[]),(&[4007;40],&[])]).unwrap();drop(engine);
        let deadline=std::time::Instant::now()+Duration::from_secs(2);
        let text=loop {
            let text=yo3_tunnel::diagnostics::records(&root).unwrap().into_iter().filter(|r|r.name.ends_with(".log")).map(|r|std::fs::read_to_string(root.join(r.name)).unwrap()).collect::<String>();
            if text.contains("source.lua:17: effect failed") || std::time::Instant::now()>=deadline {break text}
            std::thread::sleep(Duration::from_millis(10));
        };
        assert!(text.contains("source.lua:17: effect failed"),"engine errors must survive Scripts hosting: {text}");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    #[cfg(unix)]
    fn cold_diagnostic_fingerprints_have_their_own_budget_without_unbounding_duel_steps() {
        let hash = "0".repeat(64);
        let identity = json!({"node":"native 0.0.9", "sidecar":hash, "core":hash, "bindings":hash,
            "scripts":hash, "database":hash, "card_ids":hash});
        let mut fixture = Command::new("sh");
        fixture.arg("-c").arg(format!("read -r request; sleep 0.15; printf '%s\\n' '{identity}'; read -r request; printf '%s\\n' '{{\"status\":\"await\",\"messages\":[],\"errors\":[]}}'; read -r request; exec sleep 10"));
        let mut engine = Engine::spawn(fixture, Duration::from_millis(50)).unwrap();
        engine.identity_timeout = Duration::from_secs(2);
        engine.identity().expect("cold dependency hashing must not use the short duel-step deadline");
        engine.new_duel(1, 8000, [(&[4007; 40], &[]), (&[4007; 40], &[])]).unwrap();
        let started = std::time::Instant::now();
        assert_eq!(engine.state().unwrap_err().kind(), io::ErrorKind::TimedOut);
        assert!(started.elapsed() < Duration::from_secs(1), "duel steps keep the original deadline");
    }

    #[test]
    fn the_engine_program_is_the_one_chosen_else_beside_this_program_else_above_it() {
        let dir = files_fixture("program-lookup");
        let deps = dir.join("bin/deps");
        std::fs::create_dir_all(&deps).unwrap();
        let exe = deps.join("server");
        let data = dir.join("data");
        std::fs::create_dir_all(&data).unwrap();
        assert_eq!(program_from(Some("/x/engine".into()), &data, Some(&exe)), PathBuf::from("/x/engine"));
        assert_eq!(program_from(None, &data, Some(&exe)), dir.join("bin").join(program_name()), "a test's: above deps/");
        std::fs::write(deps.join(program_name()), b"").unwrap();
        assert_eq!(program_from(None, &data, Some(&exe)), deps.join(program_name()), "beside before above");
        std::fs::write(data.join(program_name()), b"").unwrap();
        assert_eq!(program_from(None, &data, Some(&exe)), data.join(program_name()), "the engine directory's own first");
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(program_from(None, &data, Some(&exe)), deps.join(program_name()), "none: the one beside, for messages");
    }

    #[test]
    fn a_test_built_by_cargo_1_100_finds_the_engine_in_target_debug() {
        // Cargo 1.100 (the release workflow's) runs integration tests from target/debug/build/<package>/<hash>/out/; the
        // engine program is still built in target/debug/. Looking only one directory up failed every engine test there.
        let dir = files_fixture("cargo-1-100");
        let out = dir.join("debug/build/yo3-server/0123abcd/out");
        std::fs::create_dir_all(&out).unwrap();
        std::fs::write(dir.join("debug").join(program_name()), b"").unwrap();
        let data = dir.join("data");
        assert_eq!(program_from(None, &data, Some(&out.join("card_data-0123abcd"))), dir.join("debug").join(program_name()));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_engine_directory_is_the_one_chosen_else_beside_this_program_else_here() {
        // Live (v0.0.10's Scripts bundle): its server started from another directory found no engine/, so every duel
        // ended at once as a draw.
        let dir = files_fixture("dir-lookup");
        let bundle = dir.join("bundle");
        std::fs::create_dir_all(bundle.join("engine/vendor")).unwrap();
        let exe = bundle.join("yo3-server");
        assert_eq!(dir_from(None, Some(&exe), &dir), None, "no engine data yet");
        std::fs::write(bundle.join("engine/vendor/cardinfo.json"), b"{}").unwrap();
        assert_eq!(dir_from(None, Some(&exe), &dir), Some(bundle.join("engine")), "beside the server");
        assert_eq!(dir_from(Some(dir.join("elsewhere").into()), Some(&exe), &dir), None, "the chosen one only");
        assert_eq!(dir_from(Some(bundle.join("engine").into()), None, &dir), Some(bundle.join("engine")));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_updated_program_uses_its_own_engine_before_the_one_where_it_was_started() {
        // Reported on v0.1.56 (Windows 10): Desktop, updated from the v0.1.41 bundle and opened by a shortcut starting in
        // that bundle's folder, read its 1560 added cards rather than its own install's 3295: Unlock all cards and the
        // EDOPro import stopped at row 6393, while the server it started (given YO3_ENGINE_DIR) had them all.
        let dir = files_fixture("dir-updated");
        let (first, install) = (dir.join("first"), dir.join("first/updates/installs/v0.1.56"));
        for engine in [first.join("engine"), install.join("engine")] {
            std::fs::create_dir_all(engine.join("vendor")).unwrap();
            std::fs::write(engine.join("vendor/cardinfo.json"), b"{}").unwrap();
        }
        let exe = install.join("yo3-revival.exe");
        assert_eq!(dir_from(None, Some(&exe), &first), Some(install.join("engine")), "beside the program first");
        assert_eq!(dir_from(None, Some(&dir.join("target/release/yo3-server")), &first), Some(first.join("engine")), "here when none is beside it (cargo run)");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_missing_engine_directory_is_a_problem() {
        assert!(problem(None, Path::new("yo3-engine")).unwrap().contains("rules engine is missing"));
    }
}

/// Where a spawned card goes (`Engine::spawn_at_start`): the hand, a Monster Zone face-up in Attack or Defense or Set, a
/// Spell & Trap Zone face-up or Set, the Graveyard or banished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnPlace { Hand, Monster, MonsterDefense, MonsterSet, Spell, SpellSet, Grave, Banished, Deck, Extra }

impl SpawnPlace {
    const NAMES: [(&'static str, SpawnPlace); 10] = [("hand", SpawnPlace::Hand), ("mzone", SpawnPlace::Monster),
        ("mzone-def", SpawnPlace::MonsterDefense), ("mzone-set", SpawnPlace::MonsterSet), ("szone", SpawnPlace::Spell),
        ("szone-set", SpawnPlace::SpellSet), ("grave", SpawnPlace::Grave), ("banished", SpawnPlace::Banished),
        ("deck", SpawnPlace::Deck), ("extra", SpawnPlace::Extra)];

    /// The core's location and position bits.
    fn bits(self) -> (u32, u32) {
        match self {
            SpawnPlace::Hand => (0x02, 0x1),
            SpawnPlace::Monster => (0x04, 0x1),
            SpawnPlace::MonsterDefense => (0x04, 0x4),
            SpawnPlace::MonsterSet => (0x04, 0x8),
            SpawnPlace::Spell => (0x08, 0x1),
            SpawnPlace::SpellSet => (0x08, 0xA),
            SpawnPlace::Grave => (0x10, 0x1),
            SpawnPlace::Banished => (0x20, 0x1),
            SpawnPlace::Deck => (0x01, 0x8),
            SpawnPlace::Extra => (0x40, 0x8),
        }
    }
}

/// A card a duel starts with in a place (`Engine::spawn_at_start`): its team (0 goes first), place and Konami id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spawn { pub team: u32, pub place: SpawnPlace, pub cid: u16 }

impl Spawn {
    fn json(&self) -> Json {
        let (location, position) = self.place.bits();
        json!({ "player": self.team, "location": location, "position": position, "cid": self.cid })
    }

    /// `TEAM:PLACE:CID[,...]` (team 0 or 1, the player and their opponent; places `hand`, `mzone`, `mzone-def`,
    /// `mzone-set`, `szone`, `szone-set`, `grave`, `banished`, `deck` (on top of the Deck, the first given on top) and
    /// `extra`), as `--duel-field` takes them.
    pub fn parse_list(text: &str) -> Result<Vec<Spawn>, String> {
        text.split(',').filter(|s| !s.trim().is_empty()).map(|one| {
            let parts: Vec<&str> = one.trim().split(':').collect();
            let [team, place, cid] = parts[..] else { return Err(format!("{one:?}: TEAM:PLACE:CID")) };
            let team = match team { "0" => 0, "1" => 1, _ => return Err(format!("{one:?}: the team is 0 (you) or 1 (the opponent)")) };
            let place = SpawnPlace::NAMES.iter().find(|(n, _)| *n == place).map(|(_, p)| *p)
                .ok_or_else(|| format!("{one:?}: the place is one of {}", SpawnPlace::NAMES.map(|(n, _)| n).join(", ")))?;
            let cid = cid.parse().map_err(|_| format!("{one:?}: the card is a Konami id"))?;
            Ok(Spawn { team, place, cid })
        }).collect()
    }
}

#[cfg(test)]
mod spawn_tests {
    use super::*;
    #[test]
    fn a_field_list_reads_teams_places_and_ids() {
        let list = Spawn::parse_list("0:mzone:9709, 1:hand:4342").unwrap();
        assert_eq!(list, [Spawn { team: 0, place: SpawnPlace::Monster, cid: 9709 }, Spawn { team: 1, place: SpawnPlace::Hand, cid: 4342 }]);
        assert_eq!(list[0].json()["location"], 4);
        for bad in ["2:mzone:1", "0:field:1", "0:mzone", "0:mzone:x"] { assert!(Spawn::parse_list(bad).is_err(), "{bad}") }
    }
}
