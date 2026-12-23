//! Private, per-game readiness exchange for the automatically loaded game-local bootstrap.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use std::io::{Read, Write};
use anyhow::ensure;
#[cfg(windows)] use anyhow::Context;
use subtle::ConstantTimeEq;
use crate::{Ports, Proxy, hex};
use yo3_tunnel::Token;

fn create_private(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    let mut options = std::fs::OpenOptions::new(); options.create_new(true).write(true);
    #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; options.mode(0o600); }
    options.open(path)?.write_all(bytes)?; Ok(())
}
fn acknowledgement(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new(); std::fs::File::open(path)?.take(65).read_to_end(&mut bytes)?; Ok(bytes)
}
pub struct ReadyFiles { ready: PathBuf, ack: PathBuf, game_pid: u32, ports: Ports, cookie: String, server: String }
impl ReadyFiles {
    pub fn prepare(ready: &Path, ack: &Path, game_pid: u32, ports: Ports, cookie: &Token, server: &str) -> anyhow::Result<Self> {
        ensure!(std::fs::symlink_metadata(ack).is_err(), "A stale acknowledgement already exists; start a new game session");
        // Acquire ownership only after create_new succeeds; an existing user file is never overwritten/removed.
        let body = Self::payload(game_pid, ports, &hex(cookie), server, "prepared");
        create_private(ready, &body)?;
        Ok(Self { ready: ready.into(), ack: ack.into(), game_pid, ports, cookie: hex(cookie), server: server.into() })
    }
    fn payload(game_pid: u32, ports: Ports, cookie: &str, server: &str, state: &str) -> Vec<u8> {
        serde_json::json!({"state":state,"game_pid":game_pid,"helper_pid":std::process::id(),"abi":yo3_tunnel::MOD_ABI,
            "ports":ports,"cookie":cookie,"server":server}).to_string().into_bytes()
    }
    pub fn authenticated(&self) -> anyhow::Result<()> { self.state("authenticated") }
    /// The sign-in failed; the game's login shows why (direct::Refusal).
    pub fn refused(&self) -> anyhow::Result<()> { self.state("refused") }
    fn state(&self, state: &str) -> anyhow::Result<()> {
        let mut random = [0; 8]; getrandom::fill(&mut random)?;
        let temporary = self.ready.with_extension(format!("{}.next", hex(&random)));
        create_private(&temporary, &Self::payload(self.game_pid, self.ports, &self.cookie, &self.server, state))?;
        let result = std::fs::rename(&temporary, &self.ready); if result.is_err() { let _ = std::fs::remove_file(&temporary); } result?; Ok(())
    }
}
impl Drop for ReadyFiles {
    fn drop(&mut self) {
        if let Ok(bytes) = acknowledgement(&self.ack)
            && bool::from(bytes.as_slice().ct_eq(self.cookie.as_bytes())) { let _ = std::fs::remove_file(&self.ack); }
        let owns = std::fs::read(&self.ready).ok().and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
            .is_some_and(|v| v["helper_pid"] == std::process::id() && v["game_pid"] == self.game_pid && v["cookie"] == self.cookie);
        if owns { let _ = std::fs::remove_file(&self.ready); }
    }
}
pub async fn wait_for_ack(path: &Path, cookie: &Token, timeout: Duration, alive: impl Fn() -> anyhow::Result<bool>) -> anyhow::Result<()> {
    let expected = hex(cookie); let start = Instant::now();
    loop {
        ensure!(alive()?, "Game exited before connection-mod readiness");
        match acknowledgement(path) {
            Ok(bytes) if bytes.len() >= 64 => { ensure!(bytes.len() == 64 && bool::from(bytes.as_slice().ct_eq(expected.as_bytes())), "Connection-mod readiness belongs to a different/stale session"); return Ok(()) }
            Ok(_) => {}, Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}, Err(e) => return Err(e.into()),
        }
        ensure!(start.elapsed() < timeout, "Connection mod did not acknowledge readiness; restart or use the launcher");
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
}
/// Only create an error file. Never replace an existing file supplied on a command line.
pub fn report_error(path: &Path, error: &str) {
    let message: String = error.chars().take(1000).collect();
    let _ = create_private(path, serde_json::json!({"state":"error","error":message,"helper_pid":std::process::id()}).to_string().as_bytes());
}

pub struct Attachment { pub pid: u32, pub game: PathBuf, pub ready: PathBuf, pub ack: PathBuf }

/// The game opened directly (#33): once the loader has the connection DLL ready, sign in for the mode last played (your
/// own server started on demand for Singleplayer), and let the game's login show a refusal. Until the game exits,
/// Delete Login Data's request forgets this device's sign-in.
#[cfg(windows)]
pub async fn serve(request: Attachment, loaded: crate::Loaded, profile: &Path, proxy: Proxy, log: yo3_tunnel::diagnostics::Session,
    reports: bool) -> anyhow::Result<()> {
    use crate::direct::{self, Failure, Refusal};
    use crate::vault::{SystemVault, Vault};
    let owner = GameProcess::open(request.pid, &request.game)?;
    // The game's own patch index, for its startup check while the sign-in is refused (Proxy::local_index).
    if let Some(dir) = request.game.parent() { proxy.local_index_from(dir) }
    let files = ReadyFiles::prepare(&request.ready, &request.ack, request.pid, proxy.ports, &proxy.cookie, &proxy.server_id)?;
    wait_for_ack(&request.ack, &proxy.cookie, Duration::from_secs(60), || owner.alive()).await?;
    yo3_tunnel::diagnostics::event("Connection DLL acknowledged readiness; signing in");
    // What else runs inside the game (#68): the DLL's report is beside the ready file. It is logged here; a game opened
    // directly isn't held for it (there is no window of ours to tell the player in).
    let survey = request.ready.with_extension("survey.json");
    if let Some(report) = crate::survey::Survey::read(&survey) {
        for finding in report.assessment().all() { yo3_tunnel::diagnostics::event(&format!("Survey: {}", crate::survey::describe(finding))) }
    }
    let _ = std::fs::remove_file(&survey);
    let crate::Loaded { endpoint, credential, vault, start, anime_art } = loaded;
    // Held until this helper ends: your own server's standard input, so it stops 30 s after the game.
    let mut server = None;
    let mut outcome = Ok(());
    if let Some(start) = &start {
        match direct::ensure_server(&endpoint, start, direct::SERVER_START).await {
            Ok(started) => { if started.is_some() { yo3_tunnel::diagnostics::event("Started your server for this game") } server = started }
            Err(error) => outcome = Err(Failure::new(Refusal::FailedToConnect, format!("{error:#}"))),
        }
    }
    let read = |account: &str| SystemVault.get(account).ok().flatten();
    let session = match outcome {
        Ok(()) => direct::sign_in(&endpoint, &credential, &read).await,
        Err(failure) => Err(failure),
    };
    let session = match session {
        Ok(session) => {
            proxy.activate(session); files.authenticated()?; direct::record_problem(profile, None);
            yo3_tunnel::diagnostics::event("Authenticated; direct-start game released");
            Some(session)
        }
        Err(failure) => {
            yo3_tunnel::diagnostics::event(&format!("Sign-in refused ({:?}): {}", failure.refusal, failure.reason));
            proxy.refuse(failure.refusal); files.refused()?; direct::record_problem(profile, Some(&failure));
            None
        }
    };
    // Held until this helper ends: another server's Play leaves this game's card files alone.
    let mut _cards = None;
    // What Play prepares before the game starts (#133): the game asks for it as it opens its first card file, and waits.
    if let Some(game_dir) = request.game.parent() {
        let base = crate::added::base_for(profile.parent().unwrap_or(Path::new(".")));
        let (content, hold) = crate::added::for_direct_start(&proxy, &base, game_dir, anime_art.as_deref(), session.is_some()).await;
        if let Some(problem) = &content.problem { yo3_tunnel::diagnostics::event(&format!("The game is told: {problem}")) }
        _cards = hold;
        proxy.content(content);
    } else { proxy.content(crate::Content::default()) }
    let sign_outs = proxy.sign_outs();
    let mut typed = proxy.typed_logins().context("the login form's channel is gone")?;
    let mut session = session;
    // Your own server can stop under a game that waits: the one reused here may have been counting down after the
    // game before (its owner gone). Then it starts again, owned by this helper, with a new sign-in.
    let mut watch = tokio::time::interval(Duration::from_secs(5));
    watch.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let result = async {
        while owner.alive()? {
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_millis(250)) => {}
                _ = watch.tick(), if start.is_some() && session.is_some() => {
                    if endpoint.info().await.is_ok() { continue }
                    let restarted = match direct::ensure_server(&endpoint, start.as_ref().unwrap(), direct::SERVER_START).await {
                        Ok(started) => { if started.is_some() { server = started } direct::sign_in(&endpoint, &credential, &read).await.map_err(|f| f.reason) }
                        Err(error) => Err(format!("{error:#}")),
                    };
                    match restarted {
                        Ok(again) => { proxy.activate(again); session = Some(again); yo3_tunnel::diagnostics::event("Your server had stopped: started it again") }
                        Err(reason) => yo3_tunnel::diagnostics::event(&format!("Your server had stopped and could not start again: {reason}")),
                    }
                }
                Some(login) = typed.recv() => {
                    // The game's own login form (#34): its next login (0x1F47) waits for this.
                    match direct::form_sign_in(&endpoint, &proxy, &login, vault.as_deref(), &SystemVault, &mut session, credential.owns_session()).await {
                        Ok(()) => {
                            direct::record_problem(profile, None);
                            yo3_tunnel::diagnostics::event(&format!("Signed in from the game's login form{}", if login.stay { "; this device stays signed in" } else { "" }));
                        }
                        Err(failure) => yo3_tunnel::diagnostics::event(&format!("The game's login form: refused ({:?}): {}", failure.refusal, failure.reason)),
                    }
                }
                _ = sign_outs.notified() => match direct::sign_out(&endpoint, vault.as_deref(), &SystemVault).await {
                    Ok(true) => yo3_tunnel::diagnostics::event("Delete Login Data: this device's saved sign-in is forgotten"),
                    Ok(false) => {}
                    Err(error) => yo3_tunnel::diagnostics::event(&format!("Delete Login Data failed: {error:#}")),
                },
            }
        }
        Ok(())
    }.await;
    // A direct-start game that broke sends its log to the server before the sign-out (problems.rs).
    if let Some(session) = session && reports {
        let failure = result.as_ref().err().map(|e| format!("{e:#}"));
        crate::problems::send_if_broken(&endpoint, &session, &log, failure.as_deref()).await;
    }
    if let Some(session) = session && credential.owns_session() { let _ = endpoint.logout(&session).await; }
    drop(server);
    result
}
#[cfg(not(windows))]
pub async fn serve(_: Attachment, _: crate::Loaded, _: &Path, _: Proxy, _: yo3_tunnel::diagnostics::Session, _: bool) -> anyhow::Result<()> {
    anyhow::bail!("Direct game attachment uses the Windows helper, including the supplied helper under Wine")
}

#[cfg(windows)]
struct GameProcess(windows_sys::Win32::Foundation::HANDLE);
#[cfg(windows)]
impl GameProcess {
    fn open(pid: u32, expected: &Path) -> anyhow::Result<Self> {
        use std::os::windows::ffi::OsStringExt;
        use windows_sys::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE};
        ensure!(pid != 0 && pid != std::process::id(), "Invalid game process");
        let process = Self(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE, 0, pid) });
        ensure!(!process.0.is_null(), "Game process is unavailable");
        let mut buffer = vec![0; 32768]; let mut length = buffer.len() as u32;
        ensure!(unsafe { QueryFullProcessImageNameW(process.0, 0, buffer.as_mut_ptr(), &mut length) } != 0, "Cannot verify game process executable");
        let actual = std::path::PathBuf::from(std::ffi::OsString::from_wide(&buffer[..length as usize]));
        ensure!(actual.canonicalize()?.to_string_lossy().to_lowercase() == expected.canonicalize()?.to_string_lossy().to_lowercase(), "Attachment process does not match the configured game executable");
        Ok(process)
    }
    fn alive(&self) -> anyhow::Result<bool> {
        let status = unsafe { windows_sys::Win32::System::Threading::WaitForSingleObject(self.0, 0) };
        ensure!(status == 0 || status == 258, "Cannot check game process state"); Ok(status == 258)
    }
}
#[cfg(windows)]
impl Drop for GameProcess { fn drop(&mut self) { if !self.0.is_null() { unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0); } } } }
