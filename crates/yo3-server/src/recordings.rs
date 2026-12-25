//! Duel recordings: every duel's rules-engine traffic, kept for a while so that a player's "an effect went wrong" can be
//! replayed exactly (`tools/monkey/duel-replay.py --recording FILE`).
//!
//! Each duel writes one gzipped JSON-lines file, `recordings/<YYYY-MM-DD>/<id>.jsonl.gz` in the data folder: a header
//! (`format`, the duel's id, kind, start, players, the card pools it was played with (`anime`, `more`: the `anime-cards`
//! and `more-cards` settings, #146) and the engine's dependency identity, null while it is still worked out: a line
//! `{"identity": …}` follows once it is known, which [`read`] puts in the header), then one line
//! per engine call, `{"call": n, "request": …, "answer": …}`, flushed as it goes so a duel still running or a server that
//! stopped leaves a readable file. The duel bot's `think` calls are left out: the `respond` after each carries the bot's
//! answer, and a replay never repeats them. The `recording-days` setting keeps them that many days (0: none are made).
//!
//! The `bug` chat command pins a player's current or last duel: `recordings/pinned/<id>.jsonl.gz`, a hard link (a copy
//! where the file system has none), which the daily pruning leaves alone. The file holds decks, moves and the engine's
//! answers: no account, password or address.
//!
//! [`Recorded`] reads an NPC duel's recording back for `--duel-replay`, a testing aid that deals the duel again on the
//! client and gives the NPC's recorded answers.
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use flate2::Compression;
use flate2::write::GzEncoder;
use serde_json::{Value as Json, json};

use crate::engine::SharedIdentity;

/// The header's `format`.
pub const FORMAT: &str = "yo3-duel-recording";
/// How long after a duel `bug` still finds it.
pub const BUG_WINDOW: Duration = Duration::from_secs(2 * 3600);

/// The cards a duel was played with: whether its engine had the anime data (`anime`), and the card switches at its start
/// (the groups and the anime effects). The recorded decks and answers replay whatever the settings are later (the engine
/// reads only `anime`, and its identity says whether the anime effects were on); the switches say what was allowed then.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pools {
    pub anime: bool,
    pub cards: yo3_data::added::Switches,
}

impl Pools {
    /// The pools of the two settings before the card groups: `anime-cards` and `more-cards`.
    pub fn new(anime: bool, more: bool) -> Pools { Pools { anime, cards: yo3_data::added::Switches::of_pools(anime, more) } }

    /// An engine that plays the anime data or not (`anime`), with the switches `cards`.
    pub fn of(anime: bool, cards: yo3_data::added::Switches) -> Pools { Pools { anime, cards } }

    /// The switches by their settings' names.
    fn header(&self) -> Json {
        let mut out: serde_json::Map<String, Json> = yo3_data::added::Group::ALL.iter().map(|g| (g.name().to_string(), json!(self.cards.on(*g)))).collect();
        out.insert("anime-effects".into(), json!(self.cards.anime_effects));
        Json::Object(out)
    }
}

/// One side of a recorded duel: a player (their id) or the computer (no id).
#[derive(Clone, Debug, PartialEq)]
pub struct Seat {
    pub player_id: Option<u32>,
    pub name: String,
}

/// A player's current or last recorded duel.
#[derive(Clone, Debug)]
pub struct Latest {
    pub id: String,
    /// The other side: a player (their id) or an NPC (no id), by name.
    pub opponent: Seat,
    pub started: Instant,
}

/// The recordings of one data folder.
#[derive(Debug)]
pub struct Recordings {
    dir: PathBuf,
    latest: Mutex<HashMap<u32, Latest>>,
    /// Ids made in this second, so two duels starting together get different ones.
    made: Mutex<(String, u32)>,
}

impl Recordings {
    /// The recordings under `data_dir/recordings`.
    pub fn at(data_dir: &Path) -> Recordings {
        Recordings { dir: data_dir.join("recordings"), latest: Mutex::default(), made: Mutex::default() }
    }

    fn next_id(&self) -> String {
        let now = chrono::Utc::now().format("%Y%m%d-%H%M%S").to_string();
        let mut made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        if made.0 != now { *made = (now.clone(), 0) }
        made.1 += 1;
        format!("{now}-{:03}", made.1)
    }

    /// A new recording of a duel between `seats` (`kind`: "npc" or "pvp"), whose engine reports `identity`. Each seat's
    /// player has it as their latest duel. Its header is written at once.
    pub fn start(&self, kind: &str, seats: &[Seat], pools: Pools, identity: Option<SharedIdentity>) -> io::Result<Recorder> {
        self.start_with(kind, seats, None, pools, identity)
    }

    /// [`start`](Self::start), with each seat's engine team (`teams`, in the header): which side a replay
    /// (`--duel-replay`, [`Recorded`]) gives the player.
    pub fn start_with(&self, kind: &str, seats: &[Seat], teams: Option<[u32; 2]>, pools: Pools, identity: Option<SharedIdentity>) -> io::Result<Recorder> {
        let id = self.next_id();
        let day = self.dir.join(format!("{}-{}-{}", &id[0..4], &id[4..6], &id[6..8]));
        std::fs::create_dir_all(&day)?;
        let path = day.join(format!("{id}.jsonl.gz"));
        let file = std::fs::OpenOptions::new().write(true).create_new(true).open(&path)?;
        let mut recorder = Recorder { id: id.clone(), out: Some(GzEncoder::new(BufWriter::new(file), Compression::default())), calls: 0, identity: None };
        let players: Vec<Json> = seats.iter().map(|s| json!({ "player_id": s.player_id, "name": s.name })).collect();
        let known = identity.as_ref().and_then(|i| i.get().cloned());
        if known.is_none() { recorder.identity = identity }
        let header = json!({ "format": FORMAT, "version": 1, "id": id, "kind": kind, "started": chrono::Utc::now().to_rfc3339(),
            "server": env!("CARGO_PKG_VERSION"), "players": players, "teams": teams, "anime": pools.anime,
            "more": !pools.cards.no_boosters(), "cards": pools.header(), "identity": known });
        recorder.line(&header.to_string());
        let mut latest = self.latest.lock().unwrap_or_else(|e| e.into_inner());
        for (i, seat) in seats.iter().enumerate() {
            let Some(player) = seat.player_id else { continue };
            // A tag duel's four seats: both leaders, then both partners.
            let opponent = seats.get(i ^ 1).cloned().unwrap_or(Seat { player_id: None, name: String::new() });
            latest.insert(player, Latest { id: id.clone(), opponent, started: Instant::now() });
        }
        Ok(recorder)
    }

    /// `player`'s current or last recorded duel, if it started within [`BUG_WINDOW`].
    pub fn latest(&self, player: u32) -> Option<Latest> {
        self.latest.lock().unwrap_or_else(|e| e.into_inner()).get(&player).filter(|l| l.started.elapsed() < BUG_WINDOW).cloned()
    }

    /// The file of recording `id`: the pinned one, else the dated one. None for an id that isn't one or isn't there.
    pub fn find(&self, id: &str) -> Option<PathBuf> {
        if !valid_id(id) { return None }
        let pinned = self.dir.join("pinned").join(format!("{id}.jsonl.gz"));
        let dated = self.dir.join(format!("{}-{}-{}", &id[0..4], &id[4..6], &id[6..8])).join(format!("{id}.jsonl.gz"));
        [pinned, dated].into_iter().find(|p| p.is_file())
    }

    /// Keeps recording `id` past the pruning: a hard link in `pinned/` (a copy where links aren't possible). Its path.
    pub fn pin(&self, id: &str) -> io::Result<PathBuf> {
        let source = self.find(id).ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("no recording {id}")))?;
        let pinned = self.dir.join("pinned");
        std::fs::create_dir_all(&pinned)?;
        let target = pinned.join(format!("{id}.jsonl.gz"));
        if source == target || target.is_file() { return Ok(target) }
        if std::fs::hard_link(&source, &target).is_err() { std::fs::copy(&source, &target)?; }
        Ok(target)
    }

    /// Removes the days of recordings older than `days` (0 removes every dated one); pinned ones stay. How many files.
    pub fn prune(&self, days: u32) -> io::Result<usize> {
        let cutoff = (chrono::Utc::now() - chrono::Duration::days(i64::from(days))).format("%Y-%m-%d").to_string();
        let mut removed = 0;
        let entries = match std::fs::read_dir(&self.dir) { Ok(e) => e, Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(0), Err(e) => return Err(e) };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let dated = name.len() == 10 && chrono::NaiveDate::parse_from_str(&name, "%Y-%m-%d").is_ok();
            if !dated || (days > 0 && name >= cutoff) { continue }
            removed += std::fs::read_dir(entry.path()).map(|d| d.count()).unwrap_or(0);
            std::fs::remove_dir_all(entry.path())?;
        }
        Ok(removed)
    }
}

/// The lines of a recording file, the header first. A duel still running (or a server that stopped mid-duel) leaves the
/// gzip stream without its end: every complete line before it is read.
pub fn read(path: &Path) -> io::Result<Vec<Json>> {
    use std::io::BufRead;
    let mut lines: Vec<Json> = vec![];
    for line in io::BufReader::new(flate2::read::GzDecoder::new(File::open(path)?)).lines() {
        match line {
            Ok(text) => {
                let mut line: Json = serde_json::from_str(&text).map_err(io::Error::other)?;
                // The engine's identity, known after the duel began.
                match lines.first_mut() {
                    Some(header) if line["request"].is_null() && line["identity"].is_object() => header["identity"] = line["identity"].take(),
                    _ => lines.push(line),
                }
            }
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(e),
        }
    }
    Ok(lines)
}

/// A recorded duel against the computer, as a replay needs it (the testing aid `--duel-replay FILE`): its engine's start
/// (seed, LP, both teams' decks in their dealt order, the spawned field, skills) and every answer given, both sides',
/// in order. With the same engine program and files, the same start and answers give the same duel.
#[derive(Clone, Debug)]
pub struct Recorded {
    pub id: String,
    pub seed: u64,
    pub lp: u32,
    /// By engine team (team 0 went first): (main, extra) as Konami ids, as the engine got them.
    pub decks: [(Vec<u16>, Vec<u16>); 2],
    /// The `new` request's `field` and `skills`, as sent.
    pub field: Json,
    pub skills: Json,
    /// The player's engine team, when the header says (recordings from v0.1.44 on): else a replay infers it.
    pub player_team: Option<u32>,
    /// Every `respond` request's answer, in order.
    pub answers: Vec<Json>,
}

impl Recorded {
    /// Reads recording `path` (a `.jsonl.gz` of [`Recordings`]). Refuses a duel between players or one with tag partners.
    pub fn load(path: &Path) -> Result<Recorded, String> {
        let lines = read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let header = lines.first().ok_or("an empty recording")?;
        if header["format"] != FORMAT { return Err(format!("{}: not a duel recording", path.display())) }
        if header["kind"] != "npc" { return Err(format!("a {} duel: only duels against the computer replay", header["kind"])) }
        let new = lines.iter().skip(1).map(|l| &l["request"]).find(|r| r["op"] == "new").ok_or("the recording has no duel start")?;
        let ids = |v: &Json| -> Vec<u16> { v.as_array().into_iter().flatten().filter_map(|c| c.as_u64().map(|c| c as u16)).collect() };
        let deck = |t: usize| -> Result<(Vec<u16>, Vec<u16>), String> {
            let d = &new["decks"][t];
            if !d["partner"].is_null() { return Err("a tag duel: not replayed".into()) }
            Ok((ids(&d["main"]), ids(&d["extra"])))
        };
        let player = header["players"].as_array().and_then(|p| p.iter().position(|s| !s["player_id"].is_null()));
        let player_team = header["teams"].as_array().zip(player).and_then(|(t, p)| t.get(p)?.as_u64()).map(|t| t as u32);
        Ok(Recorded {
            id: header["id"].as_str().unwrap_or_default().to_string(),
            seed: new["seed"].as_u64().ok_or("the duel start has no seed")?,
            lp: new["lp"].as_u64().unwrap_or(8000) as u32,
            decks: [deck(0)?, deck(1)?],
            field: new["field"].clone(),
            skills: new["skills"].clone(),
            player_team,
            answers: lines.iter().skip(1).filter(|l| l["request"]["op"] == "respond").map(|l| l["request"]["response"].clone()).collect(),
        })
    }

    /// The player's engine team: the header's, else the team whose decks don't hold the computer's deck `npc` (Konami
    /// ids, main and extra together: the field's cards joined the decks, so a team's cards hold its deck). None when
    /// both or neither do (a mirror match: give a recording with `teams`).
    pub fn player_team(&self, npc: &[u16]) -> Option<u32> {
        if self.player_team.is_some() { return self.player_team }
        let holds = |t: usize| {
            let mut cards: HashMap<u16, i32> = HashMap::new();
            for c in self.decks[t].0.iter().chain(&self.decks[t].1) { *cards.entry(*c).or_default() += 1 }
            npc.iter().all(|c| { let n = cards.entry(*c).or_default(); *n -= 1; *n >= 0 })
        };
        match (holds(0), holds(1)) { (true, false) => Some(1), (false, true) => Some(0), _ => None }
    }
}

/// A recording id: `YYYYMMDD-HHMMSS-NNN` (digits and dashes only, so it can't name another path).
pub fn valid_id(id: &str) -> bool {
    let b = id.as_bytes();
    b.len() >= 19 && b.len() <= 24 && b[8] == b'-' && b[15] == b'-'
        && b.iter().enumerate().all(|(i, c)| if i == 8 || i == 15 { *c == b'-' } else { c.is_ascii_digit() })
}

/// One duel's recording file, written call by call. A write that fails stops the recording (logged once), never the duel.
pub struct Recorder {
    id: String,
    out: Option<GzEncoder<BufWriter<File>>>,
    calls: u32,
    /// The engine's identity while the header lacks it.
    identity: Option<SharedIdentity>,
}

impl Recorder {
    pub fn id(&self) -> &str { &self.id }

    fn line(&mut self, text: &str) {
        let Some(out) = &mut self.out else { return };
        if let Err(e) = out.write_all(text.as_bytes()).and_then(|_| out.write_all(b"\n")).and_then(|_| out.flush()) {
            tracing::warn!("duel recording {} stopped: {e}", self.id);
            self.out = None;
        }
    }

    /// The engine's identity on a line of its own, once it is known.
    fn late_identity(&mut self) {
        let Some(identity) = self.identity.as_ref().and_then(|i| i.get()).map(|i| json!({ "identity": i }).to_string()) else { return };
        self.identity = None;
        self.line(&identity);
    }

    /// One engine call: its request and the engine's answer line (JSON, written as it came). `think` and `played` are left out.
    pub fn call(&mut self, request: &Json, answer: &str) {
        if matches!(request["op"].as_str(), Some("think" | "played" | "identity")) { return }
        self.late_identity();
        self.calls += 1;
        let answer = if serde_json::from_str::<Json>(answer).is_ok() { answer.to_string() } else { Json::String(answer.into()).to_string() };
        self.line(&format!("{{\"call\":{},\"request\":{request},\"answer\":{answer}}}", self.calls));
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.late_identity();
        // A duel over before the engine's identity is known (the first one on a slow PC): its file stays open until then,
        // or until nobody works it out any more, which leaves this the only holder.
        if let Some(identity) = self.identity.take() && self.out.is_some() {
            let mut last = Recorder { id: self.id.clone(), out: self.out.take(), calls: self.calls, identity: None };
            let waiting = std::thread::Builder::new().name("recording-identity".into()).spawn(move || {
                while identity.get().is_none() && std::sync::Arc::strong_count(&identity) > 1 { std::thread::sleep(Duration::from_millis(200)); }
                if identity.get().is_some() {
                    last.identity = Some(identity);
                    last.late_identity();
                }
                drop(last);
            });
            if let Err(e) = waiting { tracing::warn!("duel recording {} without its engine's identity: {e}", self.id); }
        }
        if let Some(out) = self.out.take() && let Err(e) = out.finish().and_then(|mut w| w.flush()) {
            tracing::warn!("duel recording {} not finished: {e}", self.id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("yo3-recordings-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn lines(path: &Path) -> Vec<Json> { read(path).unwrap() }

    /// The engine's identity can come after the duel began, after its last call, or after the whole duel: the reader finds
    /// it in the header.
    #[test]
    fn an_identity_known_later_is_read_from_the_header() {
        let recordings = Recordings::at(&scratch("identity"));
        let seats = [Seat { player_id: Some(1), name: "A".into() }, Seat { player_id: None, name: "B".into() }];
        for (comes, calls) in [("in the duel", 2), ("after the last call", 1), ("after the duel", 1)] {
            let identity = SharedIdentity::default();
            let mut r = recordings.start("npc", &seats, Pools::new(false, true), Some(identity.clone())).unwrap();
            let path = recordings.find(r.id()).unwrap();
            r.call(&json!({ "op": "new" }), "{}");
            assert!(lines(&path)[0]["identity"].is_null());
            let known = || identity.set(json!({ "node": "native" })).unwrap();
            if comes != "after the duel" { known() }
            if calls == 2 { r.call(&json!({ "op": "respond" }), "{}"); }
            drop(r);
            if comes == "after the duel" { known() }
            let until = Instant::now() + Duration::from_secs(10);
            while lines(&path)[0]["identity"].is_null() && Instant::now() < until { std::thread::sleep(Duration::from_millis(20)); }
            let read = lines(&path);
            assert_eq!((read[0]["identity"]["node"].as_str(), read.len()), (Some("native"), calls + 1), "{comes}");
        }
    }

    /// `--duel-replay`'s reading: the start as the engine got it, every answer in order (the bot's thinking is not in the
    /// file), and the player's team from the header's `teams`.
    #[test]
    fn a_recording_reads_back_as_a_replay_with_the_players_team() {
        let dir = scratch("replay");
        let recordings = Recordings::at(&dir);
        let seats = [Seat { player_id: Some(1001), name: "Yugi".into() }, Seat { player_id: None, name: "Kaiba".into() }];
        let mut r = recordings.start_with("npc", &seats, Some([1, 0]), Pools::new(false, true), None).unwrap();
        let field = json!([{ "player": 1, "location": 4, "position": 1, "cid": 4054 }]);
        r.call(&json!({ "op": "new", "seed": 99, "lp": 4000, "decks": [{ "main": [1, 2], "extra": [3] }, { "main": [4], "extra": [] }],
            "names": {}, "skills": [{ "player": 0, "skill": "x" }], "field": field }), r#"{"status":"await","messages":[]}"#);
        r.call(&json!({ "op": "respond", "response": { "type": 8, "index": null } }), r#"{"status":"await","messages":[]}"#);
        r.call(&json!({ "op": "state" }), r#"{"status":"state","teams":[]}"#);
        r.call(&json!({ "op": "respond", "response": { "type": 1, "index": 2 } }), r#"{"status":"await","messages":[]}"#);
        let path = recordings.find(r.id()).unwrap();
        drop(r);
        let replay = Recorded::load(&path).unwrap();
        assert_eq!((replay.seed, replay.lp, replay.player_team), (99, 4000, Some(1)));
        assert_eq!(replay.decks, [(vec![1, 2], vec![3]), (vec![4], vec![])]);
        assert_eq!((replay.field.clone(), replay.skills[0]["skill"].clone()), (field, json!("x")));
        assert_eq!(replay.answers, vec![json!({ "type": 8, "index": null }), json!({ "type": 1, "index": 2 })]);

        let pvp = recordings.start("pvp", &[seats[0].clone(), Seat { player_id: Some(2), name: "B".into() }], Pools::new(false, true), None).unwrap();
        let pvp_path = recordings.find(pvp.id()).unwrap();
        drop(pvp);
        assert!(Recorded::load(&pvp_path).unwrap_err().contains("only duels against the computer"));
    }

    /// A recording from before `teams` (v0.1.43 and older): the player is the side whose cards don't hold the computer's
    /// deck; a mirror match can't tell.
    #[test]
    fn an_older_recording_finds_the_player_by_the_computers_deck() {
        let mut replay = Recorded { id: String::new(), seed: 1, lp: 8000, decks: [(vec![5, 5, 6, 9], vec![7]), (vec![1, 2, 2], vec![])],
            field: Json::Null, skills: Json::Null, player_team: None, answers: vec![] };
        assert_eq!(replay.player_team(&[5, 6, 5, 7]), Some(1), "the computer's deck (the field's card 9 joined it) is team 0's");
        assert_eq!(replay.player_team(&[2, 1]), Some(0));
        assert_eq!(replay.player_team(&[5, 5, 5]), None, "neither holds three 5s");
        replay.decks[1] = replay.decks[0].clone();
        assert_eq!(replay.player_team(&[5, 6]), None, "a mirror match");
    }

    #[test]
    fn a_duel_is_recorded_call_by_call_and_readable_while_it_runs() {
        let dir = scratch("calls");
        let recordings = Recordings::at(&dir);
        let seats = [Seat { player_id: Some(1001), name: "Yugi".into() }, Seat { player_id: None, name: "Pegasus".into() }];
        let mut r = recordings.start("npc", &seats, Pools::new(true, false), Some(SharedIdentity::new(json!({ "core": "abc" }).into()))).unwrap();
        r.call(&json!({ "op": "new", "seed": 7 }), r#"{"status":"await","messages":[]}"#);
        r.call(&json!({ "op": "think" }), r#"{"status":"thought","response":{}}"#);
        r.call(&json!({ "op": "respond", "response": { "type": 1 } }), r#"{"status":"await","messages":[{"type":40}]}"#);
        let path = recordings.find(r.id()).expect("its file");
        let read = lines(&path);
        assert_eq!(read[0]["format"], FORMAT);
        assert_eq!((read[0]["kind"].as_str(), read[0]["anime"].as_bool(), read[0]["identity"]["core"].as_str()), (Some("npc"), Some(true), Some("abc")));
        assert_eq!(read[0]["more"].as_bool(), Some(false), "the pools it was played with (#146)");
        assert_eq!((read[0]["cards"]["legacy-episodes"].as_bool(), read[0]["cards"]["future-boosters"].as_bool()), (Some(true), Some(false)), "the card switches");
        assert_eq!(read.len(), 3, "the header and two calls, the bot's thinking left out: {read:?}");
        assert_eq!((read[1]["call"].as_u64(), read[1]["request"]["seed"].as_u64()), (Some(1), Some(7)));
        assert_eq!((read[2]["call"].as_u64(), read[2]["answer"]["messages"][0]["type"].as_u64()), (Some(2), Some(40)));
        drop(r);
        assert_eq!(lines(&path).len(), 3);
        let latest = recordings.latest(1001).expect("the player's latest duel");
        assert_eq!((latest.opponent.name.as_str(), latest.opponent.player_id), ("Pegasus", None));
        assert!(recordings.latest(1002).is_none());
    }

    #[test]
    fn both_players_of_a_table_have_the_duel_and_each_other_as_the_opponent() {
        let dir = scratch("pvp");
        let recordings = Recordings::at(&dir);
        let seats = [Seat { player_id: Some(1), name: "A".into() }, Seat { player_id: Some(2), name: "B".into() }];
        let first = recordings.start("pvp", &seats, Pools::new(false, true), None).unwrap();
        let second = recordings.start("pvp", &seats, Pools::new(false, true), None).unwrap();
        assert_ne!(first.id(), second.id(), "two duels in one second get their own ids");
        assert_eq!(recordings.latest(1).unwrap().opponent, seats[1]);
        assert_eq!(recordings.latest(2).unwrap().opponent, seats[0]);
        assert_eq!(recordings.latest(2).unwrap().id, second.id());
    }

    #[test]
    fn a_pinned_recording_outlives_the_pruning_and_ids_cant_name_other_paths() {
        let dir = scratch("prune");
        let recordings = Recordings::at(&dir);
        let seat = [Seat { player_id: Some(1), name: "A".into() }];
        let kept = recordings.start("npc", &seat, Pools::new(false, true), None).unwrap().id().to_string();
        let gone = recordings.start("npc", &seat, Pools::new(false, true), None).unwrap().id().to_string();
        let old = dir.join("recordings/2020-01-01");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("20200101-000000-001.jsonl.gz"), b"x").unwrap();
        assert_eq!(recordings.prune(14).unwrap(), 1, "only the old day goes");
        assert!(!old.exists() && recordings.find(&kept).is_some());
        recordings.pin(&kept).unwrap();
        assert_eq!(recordings.prune(0).unwrap(), 2, "0 clears every dated recording");
        assert!(recordings.find(&kept).is_some(), "the pinned one stays");
        assert!(recordings.find(&gone).is_none());
        for bad in ["../../server.db", "20200101-000000-00a", "2020010100000000001", "", "20200101-000000-001/../x"] {
            assert!(!valid_id(bad) && recordings.find(bad).is_none(), "{bad:?}");
        }
        assert!(valid_id(&kept));
    }
}
