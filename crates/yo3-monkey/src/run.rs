//! Running the monkey: the supervised server, plans, the canary, duels and floods, and what is watched meanwhile.
use std::collections::{HashMap, VecDeque};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use yo3_proto::{Message, Value};

use crate::plans::{Plan, Step};
use crate::wire::{Conn, Corpus, Ports, Rng, Target, req, req_with};

pub fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

// ---------------------------------------------------------------------------------------------------------------
// The server under test.

pub struct Supervisor {
    bin: PathBuf,
    cwd: PathBuf,
    scratch: PathBuf,
    ports: Ports,
    extra: Vec<String>,
    child: Option<Child>,
    proxy: Option<Child>,
    /// The server's TLS port (a free one, picked at each start).
    pub auth: u16,
    pub starts: usize,
}

impl Supervisor {
    pub fn new(bin: PathBuf, cwd: PathBuf, scratch: PathBuf, ports: Ports, extra: Vec<String>) -> Supervisor {
        Supervisor { bin, cwd, scratch, ports, extra, child: None, proxy: None, auth: 0, starts: 0 }
    }

    pub fn bin(&self) -> &Path {
        &self.bin
    }
    pub fn log_path(&self) -> PathBuf {
        self.scratch.join("server.log")
    }
    pub fn data_dir(&self) -> PathBuf {
        self.scratch.join("data")
    }
    pub fn packet_dir(&self) -> PathBuf {
        self.scratch.join("logs")
    }

    pub fn start(&mut self) -> anyhow::Result<()> {
        std::fs::create_dir_all(self.data_dir())?;
        let auth = std::net::TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
        self.auth = auth;
        let admin = |args: &[&str]| -> anyhow::Result<()> {
            anyhow::ensure!(Command::new(&self.bin).args(args).arg("--data-dir").arg(self.data_dir())
                .stdout(Stdio::null()).status()?.success(), "prepare authenticated monkey account");
            Ok(())
        };
        if !self.data_dir().join("server.crt").exists() { admin(&["init-auth", "localhost"])?; }
        // The account is made once; after a restart its players' names are taken and this does nothing.
        let _ = Command::new(&self.bin).args(["add-account", "--players", "Yugi,Kaiba", "--data-dir"]).arg(self.data_dir())
            .stdout(Stdio::null()).stderr(Stdio::null()).status();
        let profile = self.scratch.join("client.json"); let ready = self.scratch.join("proxy.json");
        let _ = std::fs::remove_file(&profile); let _ = std::fs::remove_file(&ready);
        admin(&["profile", "Yugi", profile.to_str().unwrap(), "--advertise", "localhost", "--auth-port", &auth.to_string()])?;
        std::fs::copy(self.data_dir().join("server.crt"), self.scratch.join("server.crt"))?;
        let log = std::fs::OpenOptions::new().create(true).append(true).open(self.log_path())?;
        let child = Command::new(&self.bin)
            .args(["--log-dir"])
            .arg(self.packet_dir())
            .arg("--data-dir")
            .arg(self.data_dir())
            .args(["--players", "Yugi,Kaiba"])
            .args(["--auth-port", &auth.to_string(), "--http-port", &self.ports.http.to_string()])
            .args(&self.extra)
            .current_dir(&self.cwd)
            .env("RUST_LOG", "warn")
            .env("NO_COLOR", "1")
            .env("RUST_BACKTRACE", "1")
            .stdin(Stdio::null())
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()?;
        self.child = Some(child);
        for _ in 0..100 {
            if std::net::TcpStream::connect(("127.0.0.1", auth)).is_ok() { break }
            std::thread::sleep(Duration::from_millis(50));
        }
        let launcher = self.bin.with_file_name("yo3-launcher");
        let proxy_log = std::fs::OpenOptions::new().create(true).append(true).open(self.scratch.join("proxy.log"))?;
        self.proxy = Some(Command::new(launcher).arg("--profile").arg(profile).arg("--proxy-only").arg("--ready-file").arg(ready)
            .args(["--gate-port", &self.ports.gate.to_string(), "--front-port", &self.ports.front.to_string(), "--duel-port", &self.ports.duel.to_string()])
            .stdout(Stdio::null()).stderr(proxy_log).spawn()?);
        let mut authenticated = false;
        for _ in 0..100 {
            if let Ok(data) = std::fs::read(self.scratch.join("proxy.json"))
                && let Ok(p) = serde_json::from_slice::<serde_json::Value>(&data)
                && let Some(cookie) = p["cookie"].as_str().and_then(crate::wire::unhex).and_then(|v| <[u8; 32]>::try_from(v).ok())
            {
                crate::wire::authenticate_proxy(&[self.ports.gate, self.ports.front, self.ports.duel], cookie);
                authenticated = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        anyhow::ensure!(authenticated, "authenticated proxy did not start; see proxy.log");
        self.starts += 1;
        Ok(())
    }

    pub fn pid(&self) -> Option<u32> {
        self.child.as_ref().map(|c| c.id())
    }

    /// Some(status) once the server has exited.
    pub fn exited(&mut self) -> Option<String> {
        let c = self.child.as_mut()?;
        match c.try_wait() {
            Ok(Some(s)) => Some(s.to_string()),
            Ok(None) => None,
            Err(e) => Some(format!("wait failed: {e}")),
        }
    }

    pub async fn wait_ready(&self) -> bool {
        for _ in 0..200 {
            if let Ok(data) = std::fs::read(self.scratch.join("proxy.json"))
                && let Ok(p) = serde_json::from_slice::<serde_json::Value>(&data)
                && let Some(cookie) = p["cookie"].as_str().and_then(crate::wire::unhex).and_then(|v| <[u8; 32]>::try_from(v).ok())
            {
                crate::wire::authenticate_proxy(&[self.ports.gate, self.ports.front, self.ports.duel], cookie);
            }
            if Conn::open(&self.ports.addr(Target::Gate)).await.is_ok() && Conn::open(&self.ports.addr(Target::Http)).await.is_ok() {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        false
    }

    pub fn stop(&mut self) {
        if let Some(mut proxy) = self.proxy.take() { let _ = proxy.kill(); let _ = proxy.wait(); }
        if let Some(mut c) = self.child.take() {
            // SIGTERM first so the server can flush, then the hard kill.
            let _ = Command::new("kill").arg(c.id().to_string()).status();
            for _ in 0..30 {
                if matches!(c.try_wait(), Ok(Some(_))) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// What is watched.

/// New lines of the server's log that mean trouble: a panic, an ERROR.
pub struct LogWatch {
    path: PathBuf,
    pos: u64,
    pub warns: HashMap<String, usize>,
    /// Lines containing this count as trouble too (minimize looking for a particular WARN, say).
    pub also: Option<String>,
}

pub fn signature(line: &str) -> String {
    let t: String = line.chars().filter(|c| !c.is_ascii_digit()).collect();
    t.chars().take(160).collect()
}

impl LogWatch {
    pub fn new(path: PathBuf) -> LogWatch {
        let pos = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        LogWatch { path, pos, warns: HashMap::new(), also: None }
    }

    /// The troubling lines since the last call (a panic with its message line).
    pub fn trouble(&mut self) -> Vec<String> {
        let Ok(mut f) = std::fs::File::open(&self.path) else { return vec![] };
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        if len < self.pos {
            self.pos = 0;
        }
        if f.seek(SeekFrom::Start(self.pos)).is_err() {
            return vec![];
        }
        let mut buf = Vec::new();
        let _ = f.take(64 << 20).read_to_end(&mut buf);
        self.pos += buf.len() as u64;
        let text = String::from_utf8_lossy(&buf);
        let lines: Vec<&str> = text.lines().collect();
        let mut out = vec![];
        for (i, line) in lines.iter().enumerate() {
            if line.contains("panicked at") || line.contains("stack overflow") || line.contains("fatal runtime error") {
                out.push(format!("{} | {}", line, lines.get(i + 1).unwrap_or(&"")));
            } else if line.contains(" ERROR ") || self.also.as_ref().is_some_and(|a| line.contains(a.as_str())) {
                out.push(line.to_string());
            } else if line.contains(" WARN ") {
                let key: String = signature(line.split(" WARN ").nth(1).unwrap_or(line));
                *self.warns.entry(key).or_default() += 1;
            }
        }
        out
    }

    pub fn tail(&self, n: usize) -> String {
        let text = std::fs::read_to_string(&self.path).unwrap_or_default();
        let lines: Vec<&str> = text.lines().collect();
        lines[lines.len().saturating_sub(n)..].join("\n")
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Sample {
    pub rss_kb: u64,
    pub fds: usize,
    pub threads: u64,
    pub data_bytes: u64,
    pub log_bytes: u64,
}

fn dir_size(p: &Path) -> u64 {
    let Ok(rd) = std::fs::read_dir(p) else { return 0 };
    rd.flatten()
        .map(|e| match e.metadata() {
            Ok(m) if m.is_dir() => dir_size(&e.path()),
            Ok(m) => m.len(),
            Err(_) => 0,
        })
        .sum()
}

pub fn sample(pid: u32, data: &Path, packets: &Path) -> Sample {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
    let field = |k: &str| status.lines().find_map(|l| l.strip_prefix(k)).and_then(|v| v.split_whitespace().next()).and_then(|v| v.parse().ok()).unwrap_or(0u64);
    Sample {
        rss_kb: field("VmRSS:"),
        threads: field("Threads:"),
        fds: std::fs::read_dir(format!("/proc/{pid}/fd")).map(|d| d.count()).unwrap_or(0),
        data_bytes: dir_size(data),
        log_bytes: dir_size(packets),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Failures.

pub struct Reporter {
    dir: PathBuf,
    state: Mutex<(usize, HashMap<String, usize>)>,
}

impl Reporter {
    pub fn new(dir: PathBuf) -> Reporter {
        let _ = std::fs::create_dir_all(&dir);
        Reporter { dir, state: Mutex::new((0, HashMap::new())) }
    }

    pub fn total(&self) -> usize {
        lock(&self.state).0
    }

    pub fn signatures(&self) -> Vec<(String, usize)> {
        let mut v: Vec<_> = lock(&self.state).1.iter().map(|(k, n)| (k.clone(), *n)).collect();
        v.sort_by_key(|b| std::cmp::Reverse(b.1));
        v
    }

    /// Records a failure: the first three of each kind and signature are saved with the plans around them.
    pub fn fail(&self, kind: &str, detail: &str, plans: &[Arc<Plan>], log_tail: &str) {
        let sig = format!("{kind}: {}", signature(detail));
        let (n, seen) = {
            let mut st = lock(&self.state);
            st.0 += 1;
            let seen = {
                let e = st.1.entry(sig.clone()).or_default();
                *e += 1;
                *e
            };
            (st.0, seen)
        };
        println!("FAIL #{n} [{kind}] {}", detail.lines().next().unwrap_or(""));
        if seen > 3 {
            return;
        }
        let dir = self.dir.join(format!("{n:03}-{}", kind.replace([' ', '/'], "-")));
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("info.txt"), format!("{kind}\n{detail}\n\nplans saved: {}\n", plans.len()));
        let _ = std::fs::write(dir.join("server-tail.txt"), log_tail);
        for (i, p) in plans.iter().enumerate() {
            let _ = std::fs::write(dir.join(format!("plan-{i:02}-seed{}.txt", p.seed)), p.to_text());
        }
        println!("     saved in {}", dir.display());
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Plans.

#[derive(Default, Debug)]
pub struct Outcome {
    pub sent: usize,
    pub received: usize,
    pub error: Option<String>,
}

/// Plays a plan against its port. A write that fails (the server closed on a bad frame) ends the plan, unless a
/// later step reconnects.
pub async fn run_plan(ports: &Ports, plan: &Plan) -> Outcome {
    let addr = ports.addr(plan.target);
    let mut out = Outcome::default();
    let from = (plan.from > 0).then(|| std::net::IpAddr::from([127, 0, 0, plan.from]));
    let mut conn = match Conn::open_from(&addr, from).await {
        Ok(c) => c,
        Err(e) => {
            out.error = Some(format!("connect: {e}"));
            return out;
        }
    };
    let mut dead = false;
    for (i, step) in plan.steps.iter().enumerate() {
        let r = match step {
            Step::Plain(p) if !dead => {
                out.sent += 1;
                conn.send_plain(p).await
            }
            Step::Wire(w) if !dead => {
                out.sent += 1;
                conn.write_raw(w).await
            }
            Step::Drip(w) if !dead => {
                out.sent += 1;
                let mut rng = Rng::new(plan.seed ^ i as u64);
                let mut r = Ok(());
                let head = w.len().min(48);
                let mut at = 0;
                while at < head && r.is_ok() {
                    let n = (rng.below(3) + 1).min(head - at);
                    r = conn.write_raw(&w[at..at + n]).await;
                    at += n;
                    tokio::time::sleep(Duration::from_millis(rng.below(4) as u64)).await;
                }
                if r.is_ok() && head < w.len() {
                    r = conn.write_raw(&w[head..]).await;
                }
                r
            }
            Step::Sleep(ms) => {
                tokio::time::sleep(Duration::from_millis(*ms)).await;
                Ok(())
            }
            Step::Reconnect => {
                out.received += conn.received;
                match Conn::open_from(&addr, from).await {
                    Ok(c) => {
                        conn = c;
                        dead = false;
                        Ok(())
                    }
                    Err(e) => {
                        out.error = Some(format!("reconnect: {e}"));
                        return out;
                    }
                }
            }
            _ => Ok(()),
        };
        if let Err(e) = r {
            dead = true;
            out.error.get_or_insert(e.to_string());
        }
        if i % 8 == 7 {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    }
    // Let what the server answers be read, so its socket never fills.
    let _ = conn.drain(Duration::from_millis(40)).await;
    out.received += conn.received;
    out
}

// ---------------------------------------------------------------------------------------------------------------
// The canary: a well-behaved client that logs in and asks for the player list, timing every round trip.

#[derive(Default)]
pub struct CanaryStats {
    pub rounds: AtomicUsize,
    pub failures: AtomicUsize,
    pub spikes: AtomicUsize,
    times_ms: Mutex<Vec<u32>>,
}

impl CanaryStats {
    pub fn percentile(&self, p: f64) -> u32 {
        let mut v = lock(&self.times_ms).clone();
        v.sort_unstable();
        if v.is_empty() { 0 } else { v[((v.len() - 1) as f64 * p) as usize] }
    }
    pub fn record(&self, ms: u32) {
        self.rounds.fetch_add(1, Ordering::Relaxed);
        let mut t = lock(&self.times_ms);
        if t.len() < 200_000 {
            t.push(ms);
        }
    }
}

/// One round: gate, then the front's login and the player list. Ok with how long it took, or what went wrong.
pub async fn canary_round(ports: &Ports, pid: u32) -> Result<Duration, String> {
    let start = Instant::now();
    let wait = Duration::from_secs(8);
    let mut gate = Conn::open(&ports.addr(Target::Gate)).await.map_err(|e| format!("gate connect: {e}"))?;
    gate.send_version().await.map_err(|e| format!("gate write: {e}"))?;
    gate.expect(0x21FE, wait).await.0.ok_or("gate: no 0x21FE")?;
    let mut c = Conn::open(&ports.addr(Target::Front)).await.map_err(|e| format!("front connect: {e}"))?;
    c.send_version().await.map_err(|e| format!("front write: {e}"))?;
    c.expect(0x219F, wait).await.0.ok_or("front: no version reply 0x219F")?;
    for (ask, answer) in [(req(0x1F47), 0x219A), (req_with(0x1F48, &[("lang", 1)]), 0x2201), (req(0x1F49), 0x2260), (req_with(0x1F4C, &[("player_id", pid)]), 0x2266)] {
        let name = format!("{:#x}", ask.request().unwrap_or(0));
        c.send(&ask).await.map_err(|e| format!("write {name}: {e}"))?;
        if c.expect(answer, wait).await.0.is_none() {
            return Err(format!("no {answer:#x} after {name}"));
        }
    }
    c.send(&req_with(0x1FA4, &[("player_id", pid)])).await.map_err(|e| e.to_string())?;
    c.drain(Duration::from_millis(30)).await;
    let list = req_with(0x2CF0, &[("back_num", 0), ("base_point", 0), ("front_num", 100), ("search_flag", 1), ("search_type", 1)]);
    c.send(&list).await.map_err(|e| e.to_string())?;
    if c.expect(0x2CF7, wait).await.0.is_none() {
        return Err("no player list 0x2CF7".into());
    }
    Ok(start.elapsed())
}

// ---------------------------------------------------------------------------------------------------------------
// Floods and the HTTP port.

/// Opens `n` connections to a port at once, some sending junk, holds them for a while, and drops them.
pub async fn flood(ports: &Ports, target: Target, n: usize, hold: Duration, seed: u64) -> usize {
    let mut handles = vec![];
    for i in 0..n {
        let addr = ports.addr(target);
        let mut rng = Rng::new(seed.wrapping_add(i as u64));
        handles.push(tokio::spawn(async move {
            let Ok(mut c) = Conn::open(&addr).await else { return false };
            match rng.below(4) {
                0 => {
                    let _ = c.send_version().await;
                }
                1 => {
                    let n = rng.below(30);
                    let _ = c.write_raw(&rng.bytes(n)).await;
                }
                _ => {}
            }
            tokio::time::sleep(hold).await;
            true
        }));
    }
    let mut ok = 0;
    for h in handles {
        ok += h.await.unwrap_or(false) as usize;
    }
    ok
}

// ---------------------------------------------------------------------------------------------------------------
// Duels: two protocol clients that match through Auto Duel and then play at random.

#[derive(Default)]
pub struct DuelStats {
    pub pairs: AtomicUsize,
    pub matched: AtomicUsize,
    pub entered: AtomicUsize,
    pub janken: AtomicUsize,
    pub began: AtomicUsize,
    pub ended: AtomicUsize,
    pub actions: AtomicUsize,
    pub left_early: AtomicUsize,
}

const SERVER_DUEL: u32 = 0x200D; // the server's duel messages (request 8205)
const CLIENT_DUEL: u32 = 0x200C;

fn duel_message(name: u32, fields: &[(&str, u32)]) -> Message {
    let mut m = req_with(CLIENT_DUEL, &[("duelRequestName", name)]);
    for (k, v) in fields {
        m = m.with(k, Value::U32(*v));
    }
    m
}

/// One random duel message: a card command, a phase button, a dialog result, a pick, a janken hand, and sometimes
/// nonsense (a wrong name, huge values, a mutated one).
pub fn random_duel_action(rng: &mut Rng, c: &Corpus, chaos: f64) -> Message {
    let small = |rng: &mut Rng, n: u32| if rng.chance(chaos) { crate::plans::random_u32(rng) } else { rng.range(0, n) };
    let m = match rng.below(12) {
        0..=3 => duel_message(2, &[("CommandID", small(rng, 12)), ("index", small(rng, 44)), ("player", small(rng, 2)), ("position", small(rng, 70))]),
        4..=5 => duel_message(3, &[("phase", small(rng, 8))]),
        6..=7 => duel_message(4, &[("DLGResult", small(rng, 6)), ("debug", 0)]),
        8 => duel_message(7, &[("index", small(rng, 44)), ("data", small(rng, 44))]),
        9 => duel_message(0xC, &[("selectHand", small(rng, 4))]),
        10 => duel_message(0xD, &[("choice", small(rng, 3))]),
        _ => duel_message(small(rng, 0x20), &[("x", rng.next() as u32)]),
    };
    let mut m = m;
    if rng.chance(chaos * 0.2) {
        crate::plans::mutate(rng, &mut m, c);
    }
    m
}

pub async fn login_front(ports: &Ports, pid: u32) -> Result<Conn, String> {
    let mut c = Conn::open(&ports.addr(Target::Front)).await.map_err(|e| e.to_string())?;
    c.send_version().await.map_err(|e| e.to_string())?;
    for m in [req(0x1F47), req_with(0x1F48, &[("lang", 1)]), req(0x1F49), req_with(0x1F4C, &[("player_id", pid)]), req_with(0x1FA4, &[("player_id", pid)])] {
        c.send(&m).await.map_err(|e| e.to_string())?;
    }
    c.drain(Duration::from_millis(60)).await;
    Ok(c)
}

#[derive(PartialEq, PartialOrd, Clone, Copy, Debug)]
enum Stage {
    Login,
    Queued,
    Matched,
    Entered,
    Playing,
    Ended,
    /// Went by themselves before the end.
    Left,
}

/// One player's side of a duel, played at random: Auto Duel against another client, or an NPC duel against the server's
/// CPU (`npc`). Returns the furthest stage reached.
struct Seat {
    pid: u32,
    seed: u64,
    play_secs: f64,
    npc: bool,
    match_type: u32,
}

async fn duel_client(ports: Ports, corpus: Arc<Corpus>, stats: Arc<DuelStats>, seat: Seat) -> Stage {
    let Seat { pid, seed, play_secs, npc, match_type } = seat;
    let mut rng = Rng::new(seed);
    let mut stage = Stage::Login;
    let Ok(mut front) = login_front(&ports, pid).await else { return stage };
    let wait = Duration::from_secs(25);
    let (join_id, duel_id) = if npc {
        // 0x17AC {event_id, join_id} with the rule as its item -> 0x17AD {duel_id}.
        let cpu = *rng.pick(&[120u32, 120, 121, 122, 100, 1, 0, 99_999]);
        let rule = Message::record()
            .with("cpu_id", Value::U32(cpu))
            .with("duel_server_id", Value::U32(0))
            .with("match_type", Value::U32(4))
            .with("regulation_id", Value::U32(3))
            .with("surrender", Value::U32(1))
            .with("time_total", Value::U32(0))
            .with("time_turn", Value::U32(0));
        if front.send(&req_with(0x17AC, &[("event_id", 1), ("join_id", 1)]).item(rule)).await.is_err() {
            return stage;
        }
        let (r, _) = front.expect(0x17AD, Duration::from_secs(5)).await;
        let Some(duel_id) = r.and_then(|m| m.get("duel_id").and_then(Value::as_u32)) else { return stage };
        stats.matched.fetch_add(1, Ordering::Relaxed);
        (1, duel_id)
    } else {
        if front.send(&req_with(0x1784, &[("event_id", 2)])).await.is_err() {
            return stage;
        }
        // 0x1784 -> 0x1785 {join_id}
        let (join, _) = front.expect(0x1785, Duration::from_secs(5)).await;
        let join_id = join.and_then(|m| m.get("join_id").and_then(Value::as_u32)).unwrap_or(1);
        let _ = front.send(&req_with(0x1798, &[("event_id", 2), ("join_id", join_id), ("level", 1), ("match_type", match_type)])).await;
        stage = Stage::Queued;
        // The match push 0x1978 holds the duel's id.
        let (pushed, _) = front.expect(0x1978, wait).await;
        let Some(pushed) = pushed else { return stage };
        stats.matched.fetch_add(1, Ordering::Relaxed);
        (join_id, pushed.items.iter().find_map(|i| i.get("duel_id").and_then(Value::as_u32)).unwrap_or(1))
    };
    play_match(front, &ports, &corpus, &stats, (pid, join_id, duel_id), &mut rng, play_secs).await
}

/// A matched player's duel, from its deck to its end or to when this player goes: returns the furthest stage reached.
async fn play_match(mut front: Conn, ports: &Ports, corpus: &Arc<Corpus>, stats: &Arc<DuelStats>, (pid, join_id, duel_id): (u32, u32, u32), rng: &mut Rng, play_secs: f64) -> Stage {
    let mut stage = Stage::Matched;
    // Leave at a random moment: some players go before the duel opens.
    let leave_after = if rng.chance(0.25) { Some(rng.range(0, (play_secs * 1000.0) as u32) as u64) } else { None };
    let began = Instant::now();
    let gone = |began: Instant| leave_after.is_some_and(|ms| began.elapsed() > Duration::from_millis(ms));
    if let Some(deck) = &corpus.deck_update {
        let mut d = deck.clone();
        for (k, v) in d.fields.iter_mut() {
            if k == "duel_id" {
                *v = Value::U32(duel_id);
            }
        }
        let _ = front.send(&d).await;
        let _ = front.expect(0x22CA, Duration::from_secs(5)).await;
    }
    if gone(began) {
        stats.left_early.fetch_add(1, Ordering::Relaxed);
        return Stage::Left;
    }
    let _ = front.send(&req_with(0x17D4, &[("event_id", 0), ("join_id", join_id), ("duel_id", duel_id)])).await;
    let (data, _) = front.expect(0x22C4, Duration::from_secs(10)).await;
    let Some(data) = data else { return stage };
    let item = data.items.first();
    let port = item.and_then(|i| i.get("port")).and_then(Value::as_u32).map(|p| p as u16).unwrap_or(ports.duel);
    let _ = port; // the server advertises the port it listens on; the monkey keeps to the configured one
    let Ok(mut duel) = Conn::open(&ports.addr(Target::Duel)).await else { return stage };
    let _ = duel.send(&req_with(0x200A, &[("player_id", pid), ("autoSet", 1)])).await;
    stats.entered.fetch_add(1, Ordering::Relaxed);
    stage = Stage::Entered;
    let deadline = Instant::now() + Duration::from_secs_f64(play_secs);
    let mut heartbeat = Instant::now();
    let chaos = *rng.pick(&[0.0, 0.0, 0.1, 0.5]);
    while Instant::now() < deadline && !gone(began) {
        // What the server sent: answer the janken as a client does, and act when it waits for input.
        let msgs = tokio::select! {
            m = duel.recv(Duration::from_millis(150)) => m.into_iter().collect::<Vec<_>>(),
            m = front.recv(Duration::from_millis(150)) => {
                if m.as_ref().and_then(|m| m.request()) == Some(0x2009) {
                    stage = Stage::Ended;
                    stats.ended.fetch_add(1, Ordering::Relaxed);
                    break;
                }
                vec![]
            }
        };
        let mut acted = false;
        for m in msgs {
            if m.request() != Some(SERVER_DUEL) {
                continue;
            }
            let int = |k: &str| m.get(k).and_then(Value::as_u32);
            if int("duelRequestName") == Some(21) && stage < Stage::Playing {
                stage = Stage::Playing;
                stats.began.fetch_add(1, Ordering::Relaxed);
            }
            if int("duelRequestName") != Some(17) {
                continue;
            }
            match int("id") {
                Some(1500) => {
                    stats.janken.fetch_add(1, Ordering::Relaxed);
                    let hand = if rng.chance(chaos) { rng.next() as u32 } else { rng.range(0, 2) };
                    let _ = duel.send(&duel_message(0xC, &[("selectHand", hand)])).await;
                    acted = true;
                }
                Some(1502) if int("param1") == Some(1) => {
                    let _ = duel.send(&duel_message(0xD, &[("choice", rng.range(1, 2))])).await;
                    acted = true;
                }
                // A pause marker (an NPC duel waits at the player's empty chance): caught up at once, as the connection
                // DLL answers once it has played the batch, and sometimes the chain stop (three quick clicks) first.
                Some(0x5F3) => {
                    if rng.chance(0.2) {
                        let _ = duel.send(&duel_message(0x7A17, &[])).await;
                    }
                    let _ = duel.send(&duel_message(0x7A18, &[("seq", int("param1").unwrap_or(0))])).await;
                    acted = true;
                }
                Some(4) => {
                    let a = random_duel_action(rng, corpus, chaos);
                    let _ = duel.send(&a).await;
                    stats.actions.fetch_add(1, Ordering::Relaxed);
                    acted = true;
                }
                _ => {}
            }
        }
        if !acted && rng.chance(0.3) {
            let a = random_duel_action(rng, corpus, chaos);
            let _ = duel.send(&a).await;
            stats.actions.fetch_add(1, Ordering::Relaxed);
        }
        if heartbeat.elapsed() > Duration::from_secs(5) {
            heartbeat = Instant::now();
            let _ = duel.send(&req(0x2724)).await;
        }
    }
    if gone(began) {
        stats.left_early.fetch_add(1, Ordering::Relaxed);
        return Stage::Left;
    }
    stage
}

/// A chat line, as the game sends one typed in the Lobby.
fn chat(text: &str) -> Message {
    req_with(0x2134, &[]).item(Message::record().with("chat_type", Value::U32(0)).with("chat_str", Value::text(text)))
}

/// Waits for a line of the server's chat with `text` in it.
async fn heard(front: &mut Conn, text: &str, wait: Duration) -> bool {
    let end = Instant::now() + wait;
    while Instant::now() < end {
        let Some(m) = front.recv(end.saturating_duration_since(Instant::now())).await else { return false };
        if m.request() == Some(0x2455) && m.items.iter().any(|i| i.get("chat_str").and_then(Value::as_str).is_some_and(|s| s.contains(text))) { return true }
    }
    false
}

/// How long a tag duel's people play: past every wait before a duel that opens (someone gone before their duel
/// connection came, the janken's countdown), so one who stays must be in a duel, or out of it, by then.
const TAG_SECS: u32 = 75;

/// One person of a tag duel (`team`: none the host, else what they were asked as): invitations over the chat, Auto Duel,
/// then the duel at random.
async fn tag_client(ports: Ports, corpus: Arc<Corpus>, stats: Arc<DuelStats>, seed: u64, asks: Vec<String>) -> Stage {
    let mut rng = Rng::new(seed);
    let pid = ports.pids[0];
    let Ok(mut front) = login_front(&ports, pid).await else { return Stage::Login };
    if asks.is_empty() {
        if !heard(&mut front, "asks you to a tag duel", Duration::from_secs(20)).await { return Stage::Login }
        let answer = if rng.chance(0.08) { "!tagduel no" } else { "!tagduel yes" };
        tokio::time::sleep(Duration::from_millis(rng.range(0, 800).into())).await;
        if front.send(&chat(answer)).await.is_err() || answer.ends_with("no") { return Stage::Login }
    } else {
        // Everyone is signed in by then.
        tokio::time::sleep(Duration::from_secs(4)).await;
        for a in &asks { let _ = front.send(&chat(a)).await; }
        tokio::time::sleep(Duration::from_secs(4)).await;
        let _ = front.send(&chat("!tagduel start")).await;
    }
    let mut join_id = 1;
    // Some cancel and wait again, or ask what the room looks like.
    for _ in 0..rng.range(1, 3) {
        tokio::time::sleep(Duration::from_millis(rng.range(0, 1500).into())).await;
        if front.send(&req_with(0x1784, &[("event_id", 2)])).await.is_err() { return Stage::Login }
        let (join, _) = front.expect(0x1785, Duration::from_secs(5)).await;
        join_id = join.and_then(|m| m.get("join_id").and_then(Value::as_u32)).unwrap_or(1);
        if rng.chance(0.3) { let _ = front.send(&chat("!tagduel")).await; }
        let _ = front.send(&req_with(0x17A2, &[])).await;
    }
    let _ = front.send(&req_with(0x1798, &[("event_id", 2), ("join_id", join_id), ("level", 1), ("match_type", 1)])).await;
    let (pushed, _) = front.expect(0x1978, Duration::from_secs(30)).await;
    let Some(pushed) = pushed else { return Stage::Queued };
    stats.matched.fetch_add(1, Ordering::Relaxed);
    let duel_id = pushed.items.iter().find_map(|i| i.get("duel_id").and_then(Value::as_u32)).unwrap_or(1);
    play_match(front, &ports, &corpus, &stats, (pid, join_id, duel_id), &mut rng, TAG_SECS.into()).await
}

/// What the tag duel lobby's screens ask (yo3-server's front/tag_lobby.rs).
fn lobby_words(words: &str) -> Message {
    req_with(0x7A19, &[]).with("tag", Value::text(words))
}

/// One person of a tag duel made in the lobby (`asks`: whom the host invites; none, a guest): seats, swaps, computers and
/// invitations at random for a while, then everyone gets ready, the host fills the seats and starts, and the duel is played.
async fn lobby_client(ports: Ports, corpus: Arc<Corpus>, stats: Arc<DuelStats>, seed: u64, asks: Vec<String>) -> Stage {
    let mut rng = Rng::new(seed);
    let pid = ports.pids[0];
    let Ok(mut front) = login_front(&ports, pid).await else { return Stage::Login };
    let _ = front.send(&lobby_words("hello")).await;
    let host = !asks.is_empty();
    if host {
        // Everyone is signed in by then.
        tokio::time::sleep(Duration::from_secs(4)).await;
        let _ = front.send(&lobby_words(if rng.chance(0.5) { "new|1" } else { "new|0" })).await;
        for a in &asks { let _ = front.send(&lobby_words(&format!("invite|-|{a}"))).await; }
    }
    let began = Instant::now();
    let (mut room, mut starting) = (String::new(), None::<Instant>);
    while began.elapsed() < Duration::from_secs(60) {
        if let Some(m) = front.recv(Duration::from_millis(rng.range(100, 700).into())).await {
            if m.request() == Some(0x1978) {
                stats.matched.fetch_add(1, Ordering::Relaxed);
                let duel_id = m.items.iter().find_map(|i| i.get("duel_id").and_then(Value::as_u32)).unwrap_or(1);
                return play_match(front, &ports, &corpus, &stats, (pid, 1, duel_id), &mut rng, TAG_SECS.into()).await
            }
            let Some(said) = (m.request() == Some(0x7A19)).then(|| m.get("tag").and_then(Value::as_str)).flatten() else { continue };
            if said.starts_with("invite|") {
                let _ = front.send(&lobby_words(if rng.chance(0.08) { "answer|no" } else { "answer|yes" })).await;
            } else if said.starts_with("none") { room.clear() } else if said.starts_with("room|") { room = said }
            let phase = room.split('|').nth(2).unwrap_or("");
            if phase != "starting" { starting = None }
            if phase == "starting" && starting.is_none() {
                starting = Some(Instant::now());
                // A few games never answer the start, or their players take it back.
                if rng.chance(0.05) { continue }
                if rng.chance(0.05) { let _ = front.send(&lobby_words("ready|0|Deck")).await; continue }
                let _ = front.send(&req_with(0x1784, &[("event_id", 2)])).await;
                let _ = front.send(&lobby_words("arrived")).await;
            }
            continue
        }
        // The server gives up on a start after fifteen seconds.
        if starting.is_some_and(|at| at.elapsed() > Duration::from_secs(25)) { return Stage::Matched }
        if starting.is_some() { continue }
        let _ = front.send(&lobby_words("here")).await;
        if room.is_empty() { if !host && began.elapsed() > Duration::from_secs(30) { return Stage::Queued } continue }
        let seat = rng.range(0, 4);
        let busy = began.elapsed() < Duration::from_secs(12);
        let words = match rng.range(0, if host { 9 } else { 5 }) {
            0 if busy => format!("sit|{seat}"),
            1 if busy => format!("swap|{}", rng.pick(&["yes", "no"])),
            2 if busy && rng.chance(0.1) => "leave".into(),
            5 if busy => format!("clear|{seat}"),
            6 if busy => format!("open|{}", rng.range(0, 2)),
            7 if busy => format!("npc|{seat}|{}", rng.range(119, 140)),
            _ if !host => "ready|1|Deck".into(),
            // Fill an empty seat, or start: refused until all is ready.
            _ => match room.lines().filter_map(|l| l.strip_prefix("seat|")).find(|l| l.ends_with("|empty")) {
                Some(l) if rng.chance(0.7) => format!("npc|{}|{}", &l[..1], rng.range(120, 140)),
                _ => "start|Deck".into(),
            },
        };
        let _ = front.send(&lobby_words(&words)).await;
    }
    Stage::Queued
}

/// A tag duel of `group` (four signed-in players, by name): two to four of them take part, the computer has the rest. What
/// went wrong: someone who stayed to the end without a duel that opened or ended.
pub async fn tag_group(group: Vec<(Ports, String)>, corpus: &Arc<Corpus>, stats: &Arc<DuelStats>, seed: u64) -> (String, Option<String>) {
    stats.pairs.fetch_add(1, Ordering::Relaxed);
    let mut rng = Rng::new(seed);
    // Which of the three others come, and where.
    let line_up = *rng.pick(&[&["with", "against", "against"][..], &["with", "against", "against"], &["with", "against"], &["against", "against"], &["with"], &["against"]]);
    let lobby = rng.chance(0.5);
    let asks: Vec<String> = line_up.iter().zip(&group[1..]).map(|(word, (_, name))| if lobby { name.clone() } else { format!("!tagduel {word} {name}") }).collect();
    let people = asks.len() + 1;
    let clients: Vec<_> = group.into_iter().take(people).enumerate().map(|(i, (ports, _))| {
        let asks = if i == 0 { asks.clone() } else { vec![] };
        let (corpus, stats, seed) = (corpus.clone(), stats.clone(), rng.next());
        tokio::spawn(async move { if lobby { lobby_client(ports, corpus, stats, seed, asks).await } else { tag_client(ports, corpus, stats, seed, asks).await } })
    }).collect();
    let mut stages = vec![];
    for c in clients { stages.push(c.await.unwrap_or(Stage::Login)); }
    let line = format!("{} {line_up:?}: {stages:?}", if lobby { "lobby" } else { "chat" });
    let stuck = stages.iter().any(|s| matches!(s, Stage::Matched | Stage::Entered));
    let trouble = stuck.then(|| format!("seed {seed}, {line}: someone stayed {TAG_SECS} s and their duel neither opened nor ended"));
    (line, trouble)
}

/// Two clients (Yugi and Kaiba) in one Auto Duel; they match each other, play at random and leave at random moments.
pub async fn duel_pair(ports: &Ports, corpus: &Arc<Corpus>, stats: &Arc<DuelStats>, seed: u64) -> (usize, usize) {
    stats.pairs.fetch_add(1, Ordering::Relaxed);
    let mut rng = Rng::new(seed);
    let secs = rng.range(4, 30) as f64;
    // One in three: a duel against the CPU instead.
    if rng.chance(0.33) {
        let pid = *rng.pick(&ports.pids);
        let a = tokio::spawn(duel_client(ports.clone(), corpus.clone(), stats.clone(), Seat { pid, seed: rng.next(), play_secs: secs, npc: true, match_type: 4 })).await;
        return (a.unwrap_or(Stage::Login) as usize, 0);
    }
    let match_type = *rng.pick(&[1u32, 1, 1, 3, 6]);
    seated_pair((ports, ports.pids[0]), (ports, ports.pids[1]), corpus, stats, &mut rng, secs, match_type).await
}

/// Two simulated players (`soak --players`), each through its own launcher proxy, in one Auto Duel or, one in three,
/// each in a duel against the CPU.
pub async fn duel_between(a: &Ports, b: &Ports, corpus: &Arc<Corpus>, stats: &Arc<DuelStats>, seed: u64) -> (usize, usize) {
    stats.pairs.fetch_add(1, Ordering::Relaxed);
    let mut rng = Rng::new(seed);
    let secs = rng.range(4, 30) as f64;
    if rng.chance(0.33) {
        let npc = |p: &Ports, seed| duel_client(p.clone(), corpus.clone(), stats.clone(), Seat { pid: p.pids[0], seed, play_secs: secs, npc: true, match_type: 4 });
        let (x, y) = tokio::join!(tokio::spawn(npc(a, rng.next())), tokio::spawn(npc(b, rng.next())));
        return (x.unwrap_or(Stage::Login) as usize, y.unwrap_or(Stage::Login) as usize);
    }
    let match_type = *rng.pick(&[1u32, 1, 1, 3, 6]);
    seated_pair((a, a.pids[0]), (b, b.pids[0]), corpus, stats, &mut rng, secs, match_type).await
}

async fn seated_pair(a: (&Ports, u32), b: (&Ports, u32), corpus: &Arc<Corpus>, stats: &Arc<DuelStats>, rng: &mut Rng, secs: f64, match_type: u32) -> (usize, usize) {
    let a = tokio::spawn(duel_client(a.0.clone(), corpus.clone(), stats.clone(), Seat { pid: a.1, seed: rng.next(), play_secs: secs, npc: false, match_type }));
    tokio::time::sleep(Duration::from_millis(rng.range(0, 400) as u64)).await;
    let b = tokio::spawn(duel_client(b.0.clone(), corpus.clone(), stats.clone(), Seat { pid: b.1, seed: rng.next(), play_secs: secs, npc: false, match_type }));
    let (a, b) = (a.await.unwrap_or(Stage::Login), b.await.unwrap_or(Stage::Login));
    (a as usize, b as usize)
}

// ---------------------------------------------------------------------------------------------------------------
// A ring of recent plans, so a failure in a busy run can be saved with what was being sent.

#[derive(Default)]
pub struct Recent {
    ring: Mutex<VecDeque<(Instant, Arc<Plan>)>>,
    pub plans: AtomicU64,
    pub messages: AtomicU64,
}

impl Recent {
    pub fn note(&self, p: Arc<Plan>) {
        self.plans.fetch_add(1, Ordering::Relaxed);
        self.messages.fetch_add(p.messages() as u64, Ordering::Relaxed);
        let mut r = lock(&self.ring);
        r.push_back((Instant::now(), p));
        while r.len() > 120 {
            r.pop_front();
        }
    }
    pub fn since(&self, secs: u64, max: usize) -> Vec<Arc<Plan>> {
        let r = lock(&self.ring);
        let cut = Instant::now().checked_sub(Duration::from_secs(secs));
        r.iter().rev().filter(|(t, _)| cut.is_none_or(|c| *t >= c)).take(max).map(|(_, p)| p.clone()).collect()
    }
}

pub fn stop_flag() -> Arc<AtomicBool> {
    Arc::new(AtomicBool::new(false))
}

impl Supervisor {
    pub fn ports(&self) -> &Ports {
        &self.ports
    }
}
