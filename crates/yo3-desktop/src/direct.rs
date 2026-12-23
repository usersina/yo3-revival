//! The game-local loader that lets `yo3.exe` open directly: set up by Play (`Backend::auto_direct`), removable from the
//! app. Each Play saves the mode and server it played (#33): Singleplayer with how to start your own server, Multiplayer
//! with the vault entry of the device's saved sign-in, which the game's Delete Login Data forgets (`tools/mod/signout.h`).
//! The helper, the connection DLL and the injector are copied to `<app data>/direct/`, a path every update's Play
//! rewrites, so a moved or updated launcher leaves direct start working. Credentials/configuration stay in the current
//! user's private app data; the game folder gets only `winmm.dll` and its receipt, never a changed Konami file.
use std::path::{Path, PathBuf};
use anyhow::{Context, ensure};
use serde::{Deserialize, Serialize};
use crate::{Backend, Settings, private_write};
use crate::multiplayer;
use yo3_launcher::components::hash;
const RECEIPT: &str = "yo3-revival-loader.json";
fn publish(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    use std::io::Write;
    let stage = path.with_extension(format!("{}.stage", std::process::id()));
    let mut file = yo3_tunnel::diagnostics::private_create(&stage)?;
    let result = (|| -> std::io::Result<()> {
        file.write_all(bytes)?; file.sync_all()?;
        // These files contain public code/hashes. Use the owned handle, never chmod a replaceable path as root.
        #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; file.set_permissions(std::fs::Permissions::from_mode(0o644))?; }
        std::fs::hard_link(&stage, path)
    })();
    drop(file); let _ = std::fs::remove_file(stage);
    result.context("Cannot publish the loader without replacing an existing file")
}
fn regular(path: &Path) -> anyhow::Result<Vec<u8>> {
    let meta = std::fs::symlink_metadata(path)?;
    ensure!(meta.is_file() && !meta.file_type().is_symlink() && meta.len() <= 32 * 1024 * 1024, "Refusing unexpected file: {}", path.display());
    Ok(std::fs::read(path)?)
}
#[derive(Serialize, Deserialize)]
struct Receipt { format: u32, executable: String, loader: String }
fn owned(game: &Path) -> anyhow::Result<Receipt> {
    let receipt: Receipt = serde_json::from_slice(&regular(&game.join(RECEIPT))?)?;
    ensure!(receipt.format == 1 && receipt.executable == hash(&regular(&game.join("yo3.exe"))?)
        && receipt.loader == hash(&regular(&game.join("winmm.dll"))?), "Game or loader changed since installation. Refusing to overwrite/remove another mod.");
    Ok(receipt)
}
/// Whether the game folder's `winmm.dll` is a YO3 Revival loader of some release (the `.yo3` section marker, see
/// `yo3_launcher::components::recognize_loader`) that has no matching receipt: an older release's, or one whose receipt
/// was lost (#65). It is ours: Play puts it right, and it is never called another program's.
pub fn own_loader_without_receipt(game: &Path) -> bool {
    let file = game.join("winmm.dll");
    let Ok(bytes) = regular(&file) else { return false };
    if yo3_launcher::components::recognize_loader(&bytes).is_none() { return false }
    !regular(&game.join(RECEIPT)).ok().and_then(|b| serde_json::from_slice::<Receipt>(&b).ok())
        .is_some_and(|receipt| receipt.format == 1 && receipt.loader == hash(&bytes))
}
/// A `winmm.dll` in the game folder that YO3 Revival didn't put there, or that changed since (#65): Windows loads it
/// into the game on every start, beside YO3 Revival's connection DLL, so whatever it does runs there too. One of our own
/// loaders (any release, receipt or not) is never foreign.
pub fn foreign_winmm(game: &Path) -> Option<PathBuf> {
    let file = game.join("winmm.dll");
    std::fs::symlink_metadata(&file).ok()?;
    if own_loader_without_receipt(game) { return None }
    let receipt = regular(&game.join(RECEIPT)).ok().and_then(|bytes| serde_json::from_slice::<Receipt>(&bytes).ok());
    let ours = receipt.zip(regular(&file).ok()).is_some_and(|(receipt, bytes)| receipt.format == 1 && receipt.loader == hash(&bytes));
    (!ours).then_some(file)
}
/// The saved screen size for a game opened directly, when it isn't the game's own (`WIDTHxHEIGHT` or `auto`).
fn direct_resolution(settings: &Settings) -> Option<String> {
    let size = settings.resolution.parse::<yo3_launcher::resolution::Resolution>().ok()?;
    (size != yo3_launcher::resolution::Resolution::Off).then(|| size.to_string())
}
/// Source is selected by the caller from the application's validated bundle, never from elevated command arguments.
pub fn install_files(game: &Path, source: &Path) -> anyhow::Result<()> {
    let executable = hash(&regular(&game.join("yo3.exe"))?); let bytes = regular(source)?; let loader = hash(&bytes);
    let target = game.join("winmm.dll"); let receipt = game.join(RECEIPT);
    if own_loader_without_receipt(game) && std::fs::symlink_metadata(&receipt).is_err() {
        // Our own loader (an earlier release's, or its receipt was lost): replace it with this release's and write the receipt.
        std::fs::remove_file(&target)?;
        return install_files(game, source)
    }
    if std::fs::symlink_metadata(&target).is_err() && std::fs::symlink_metadata(&receipt).is_ok() {
        let previous: Receipt = serde_json::from_slice(&regular(&receipt)?)?;
        ensure!(previous.format == 1 && previous.executable == executable, "Cannot repair an unrecognized or changed loader installation");
        let old = regular(&receipt)?;
        std::fs::remove_file(&receipt)?;
        let result = install_files(game, source);
        if result.is_err() && !receipt.exists() { let _ = publish(&receipt, &old); }
        return result
    }
    if std::fs::symlink_metadata(&target).is_ok() || std::fs::symlink_metadata(&receipt).is_ok() {
        let previous = owned(game).context("An existing WINMM mod or unrecognized receipt was found; it will not be replaced")?;
        if previous.loader == loader { return Ok(()) }
        let old_dll = regular(&target)?; let old_receipt = regular(&receipt)?;
        remove_files(game)?;
        let result = install_files(game, source);
        if result.is_err() {
            if !receipt.exists() { let _ = publish(&receipt, &old_receipt); }
            if !target.exists() { let _ = publish(&target, &old_dll); }
        }
        return result
    }
    let body = serde_json::to_vec(&Receipt { format: 1, executable: executable.clone(), loader })?;
    // Publish with create_new: neither a foreign DLL nor a concurrently created receipt can be clobbered.
    publish(&receipt, &body)?;
    if let Err(error) = publish(&target, &bytes) { let _ = std::fs::remove_file(&receipt); return Err(error) }
    ensure!(hash(&regular(&game.join("yo3.exe"))?) == executable, "Game executable changed during installation");
    Ok(())
}
pub fn remove_files(game: &Path) -> anyhow::Result<()> {
    if own_loader_without_receipt(game) && std::fs::symlink_metadata(game.join(RECEIPT)).is_err() { return Ok(std::fs::remove_file(game.join("winmm.dll"))?) }
    let receipt: Receipt = serde_json::from_slice(&regular(&game.join(RECEIPT))?)?;
    ensure!(receipt.format == 1 && receipt.executable == hash(&regular(&game.join("yo3.exe"))?), "The game or ownership receipt changed; removal refused");
    if std::fs::symlink_metadata(game.join("winmm.dll")).is_ok() { owned(game)?; std::fs::remove_file(game.join("winmm.dll"))?; }
    std::fs::remove_file(game.join(RECEIPT))?; Ok(())
}
#[cfg(not(windows))]
fn wine_command(settings: &Settings, program: &str) -> std::process::Command {
    let mut cmd = std::process::Command::new(yo3_launcher::runtime::wine_tool_of(Some(settings.wine_binary.as_ref()), program));
    if !settings.wine_prefix.is_empty() { cmd.env("WINEPREFIX", &settings.wine_prefix); }
    cmd.env("WINEDEBUG", "-all"); cmd
}
fn windows_path(path: &Path, settings: &Settings) -> anyhow::Result<String> {
    Ok(windows_paths(&[path], settings)?.remove(0))
}
#[cfg(not(windows))]
fn decode_windows_paths(bytes: &[u8], count: usize) -> anyhow::Result<Vec<String>> {
    ensure!(bytes.last() == Some(&0), "Wine returned an incomplete path conversion");
    let paths: Vec<String> = std::str::from_utf8(bytes)?.split_terminator('\0').map(str::to_owned).collect();
    ensure!(paths.len() == count && paths.iter().all(|p| !p.is_empty() && !p.contains(['\r', '\n'])), "Wine returned an unexpected path conversion");
    Ok(paths)
}
fn windows_paths(paths: &[&Path], settings: &Settings) -> anyhow::Result<Vec<String>> {
    #[cfg(windows)] { let _ = settings; paths.iter().map(|p| Ok(yo3_launcher::runtime::native_path(p)?.to_string_lossy().into_owned())).collect() }
    #[cfg(not(windows))] {
        // Worked out from the prefix when every path can be: no Wine started (seconds each time).
        let prefix = (!settings.wine_prefix.is_empty()).then(|| Path::new(&settings.wine_prefix));
        if let Some(named) = paths.iter().map(|p| yo3_launcher::runtime::windows_path_offline(p, prefix)).collect::<Option<Vec<_>>>() { return Ok(named) }
        let result = wine_command(settings, "winepath").args(["-0", "-w"]).args(paths).output()?;
        ensure!(result.status.success(), "Cannot translate the path into the selected Wine prefix");
        decode_windows_paths(&result.stdout, paths.len())
    }
}
/// The registry change `registry` makes, replaced in a test (this thread only) to simulate a failing or working reg.exe.
pub type RegistryChange = fn(&Settings, Option<&Path>) -> anyhow::Result<()>;
thread_local! { static REGISTRY_FOR_TESTS: std::cell::Cell<Option<RegistryChange>> = const { std::cell::Cell::new(None) }; }
#[doc(hidden)]
pub fn set_registry_for_tests(change: Option<RegistryChange>) { REGISTRY_FOR_TESTS.set(change) }

const LOADER_KEY: &str = "HKCU\\Software\\YO3 Revival";

/// Deletes the LoaderConfig value with `run` (reg.exe's arguments; whether it succeeded). reg.exe fails to delete a
/// value that is not there, which is what deleting wanted: only a value still there afterwards is an error.
pub fn delete_registry_value(run: &mut dyn FnMut(&[&str]) -> anyhow::Result<bool>) -> anyhow::Result<()> {
    if run(&["delete", LOADER_KEY, "/v", "LoaderConfig", "/f"])? { return Ok(()) }
    ensure!(!run(&["query", LOADER_KEY, "/v", "LoaderConfig"])?, "Cannot remove the direct-start configuration for this user");
    Ok(())
}

fn registry(settings: &Settings, config: Option<&Path>) -> anyhow::Result<()> {
    if let Some(change) = REGISTRY_FOR_TESTS.get() { return change(settings, config) }
    let mut run = |args: &[&str]| -> anyhow::Result<bool> {
        #[cfg(windows)] let mut cmd = std::process::Command::new("reg.exe");
        #[cfg(not(windows))] let mut cmd = { let mut c = wine_command(settings, "wine"); c.arg("reg.exe"); c };
        cmd.args(args);
        crate::hide_console(&mut cmd);
        Ok(cmd.output()?.status.success())
    };
    let Some(config) = config else { return delete_registry_value(&mut run) };
    ensure!(run(&["add", LOADER_KEY, "/v", "LoaderConfig", "/t", "REG_SZ", "/d", &windows_path(config, settings)?, "/f"])?, "Cannot update direct-start configuration for this user");
    #[cfg(not(windows))] {
        ensure!(wine_command(settings, "wine").args(["reg.exe", "add", "HKCU\\Software\\Wine\\AppDefaults\\yo3.exe\\DllOverrides", "/v", "winmm", "/d", "native,builtin", "/f"]).output()?.status.success(), "Cannot enable the game-local loader in this Wine prefix");
    }
    Ok(())
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State { Disabled, Enabled, NeedsRepair(String), Conflict(String) }
/// What opening `yo3.exe` directly plays: what was last played from the launcher (#33).
#[derive(Clone)]
pub enum Target {
    /// Singleplayer: your own server, started by the helper when it isn't running.
    Local,
    /// A Multiplayer server: the device's saved sign-in ("Stay signed in"), if it keeps one.
    SignedIn(multiplayer::Server),
}

/// Where the helper keeps the last direct start's problem (`yo3_launcher::direct::record_problem`, beside the profile).
const PROBLEM: &str = "profiles/problem-direct.json";

/// A direct start that went wrong, as the helper recorded it: shown once on the launcher's main screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectProblem { pub refusal: String, pub reason: String, pub at: String }

impl DirectProblem {
    /// One plain sentence for the player, from the refusal (`yo3_launcher::direct::Refusal`).
    pub fn summary(&self) -> &'static str {
        match self.refusal.as_str() {
            "Restricted" => "When the game was opened directly, its server refused the sign-in: this account is restricted.",
            "NeedsUpdate" => "When the game was opened directly, its server asked for a newer YO3 Revival. Update it in Settings, About.",
            "SignedOut" => "When the game was opened directly, its saved sign-in had ended. Press PLAY in Multiplayer to sign in again.",
            _ => "When the game was opened directly, it couldn't connect to its server.",
        }
    }
}

/// What Play's automatic setup did (`Backend::auto_direct`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AutoDirect { Ready, NeedsPermission, Skipped(String) }
/// What Desktop's start did to direct start (`Backend::refresh_direct`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refresh {
    /// Direct start isn't set up here (or the game folder's `winmm.dll` is another mod's).
    NotSetUp,
    /// Already this version's.
    Current,
    /// This version's helper, connection DLL and injector are in place, and the game folder's loader too.
    Refreshed,
    /// As `Refreshed`, but the game folder's loader changed and the folder needs permission: the next PLAY asks.
    LoaderNeedsPlay,
    /// The game is open (its files are in use): the next start of Desktop, or PLAY, does it.
    GameOpen,
}
/// One direct-start change at a time (PLAY's, the tick's, Desktop's start): they copy the same files under the same names.
static SETUP: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn setup_lock() -> std::sync::MutexGuard<'static, ()> { SETUP.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) }
#[derive(Serialize, Deserialize, PartialEq, Eq)]
struct Stamp { game: String, prefix: String, paths: Vec<PathBuf>, hashes: Vec<String>, ini: String }
impl Backend {
    fn direct_helper(&self) -> anyhow::Result<PathBuf> {
        #[cfg(windows)] { Ok(self.runtime.launcher.clone()) }
        #[cfg(not(windows))] {
            let bundled = self.runtime.launcher.with_file_name("yo3-launcher-windows.exe");
            let manifest = bundled.with_file_name("bundle.json");
            if manifest.is_file() {
                let value: serde_json::Value = serde_json::from_slice(&std::fs::read(manifest)?)?;
                ensure!(value["components"]["direct_launcher"]["sha256"].as_str() == Some(hash(&regular(&bundled)?).as_str()), "The direct-launch helper differs from its release manifest. Restore the complete application bundle.");
                return Ok(bundled)
            }
            if bundled.is_file() { return Ok(bundled) }
            ensure!(yo3_tunnel::BUILD_VERSION.ends_with("-dev"), "The Windows direct-launch helper is missing. Restore the complete application bundle.");
            Ok(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/x86_64-pc-windows-gnu/release/yo3-launcher.exe").canonicalize()?)
        }
    }
    /// The helper, connection DLL and injector at the stable path the loader names (`<app data>/direct/`), copied from
    /// this version's bundle when they differ (with its manifest, which the helper checks them against).
    fn stable_components(&self) -> anyhow::Result<[PathBuf; 3]> {
        let folder = self.root.join("direct");
        std::fs::create_dir_all(&folder)?;
        let helper = self.direct_helper()?;
        let sources = [(helper, "yo3-launcher.exe"), (self.runtime.dll.clone(), "yo3-auth.dll"), (self.runtime.injector.clone(), "yo3-auth-launch.exe")];
        let manifest = self.runtime.injector.with_file_name("bundle.json");
        let mut copies = Vec::new();
        for (source, name) in sources.iter().map(|(s, n)| (s.as_path(), *n)).chain(manifest.is_file().then_some((manifest.as_path(), "bundle.json"))) {
            let bytes = regular(source)?; let target = folder.join(name);
            if !regular(&target).is_ok_and(|have| have == bytes) {
                let stage = folder.join(format!(".{name}.{}", std::process::id()));
                std::fs::write(&stage, &bytes)?;
                #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; std::fs::set_permissions(&stage, std::fs::Permissions::from_mode(0o755))?; }
                if let Err(error) = std::fs::rename(&stage, &target) { let _ = std::fs::remove_file(&stage); return Err(error).context("Cannot update the direct-start copy (is the game open?)") }
            }
            copies.push(target);
        }
        if !manifest.is_file() { let _ = std::fs::remove_file(folder.join("bundle.json")); }
        Ok([copies[0].clone(), copies[1].clone(), copies[2].clone()])
    }
    /// How your own server starts for Singleplayer's direct start: Play's own command (`server_command`), run by the
    /// helper, which is a Windows program (under Wine on Linux, which starts the Linux server just the same).
    fn singleplayer_start(&self, settings: &Settings) -> anyhow::Result<yo3_launcher::direct::ServerStart> {
        let bind = crate::network::effective_bind(settings, crate::network::resolve_bind(settings, &crate::network::bindings()?)?);
        let cmd = self.server_command(settings, bind)?;
        let mut args = Vec::new(); let mut given = cmd.get_args();
        while let Some(arg) = given.next() {
            // The launcher's own diagnostics session is not the game's.
            if arg == "--diagnostic-parent" { given.next(); continue }
            args.push(arg.to_str().context("A server path is not valid Unicode")?.to_owned());
        }
        let env: std::collections::BTreeMap<String, String> = cmd.get_envs().filter_map(|(k, v)| Some((k.to_str()?.to_owned(), v?.to_str()?.to_owned()))).collect();
        #[cfg(windows)] { Ok(yo3_launcher::direct::ServerStart { program: windows_path(&self.runtime.server, settings)?, args, env, heartbeat: None }) }
        // Wine starts a Linux program detached, with Wine's own environment and no standard input: `env` sets the
        // environment, and the wrapper keeps the input open while the helper touches its heartbeat.
        #[cfg(not(windows))] {
            let server = self.runtime.server.to_str().context("The server's path is not valid Unicode")?.to_owned();
            let heartbeat = self.root.join("profiles/server-owner");
            let unix = heartbeat.to_str().context("The app data path is not valid Unicode")?.to_owned();
            let args = ["-c".to_owned(), yo3_launcher::direct::WRAPPER.to_owned(), "sh".to_owned(), unix, "/usr/bin/env".to_owned()].into_iter()
                .chain(env.iter().map(|(k, v)| format!("{k}={v}"))).chain([server]).chain(args).collect();
            Ok(yo3_launcher::direct::ServerStart { program: windows_path(Path::new("/bin/sh"), settings)?, args, env: Default::default(),
                heartbeat: Some(windows_path(&heartbeat, settings)?) })
        }
    }
    /// Linux: the direct-start helper runs under Wine and reads Wine's own credential store, so the device token this
    /// launcher keeps for `server` (the Secret Service) is copied there, or removed there when there is none. Windows
    /// has the one Credential Manager: nothing to do.
    pub fn mirror_sign_in(&self, settings: &Settings, server: &multiplayer::Server) {
        use multiplayer::Vault;
        let account = multiplayer::vault_account(server);
        let token = multiplayer::SystemVault.get(&account).ok().flatten();
        if let Err(error) = self.mirror_entry(settings, &account, token.as_deref()) { self.diagnostics.warn(&format!("Direct start could not keep the saved sign-in: {error:#}")); }
    }
    /// Copies a credential store entry (`None`: its removal) into the store direct start's helper reads: on Windows the
    /// same one (nothing to do), under Wine the prefix's own, through the Windows helper's `--vault-set`.
    pub fn mirror_entry(&self, settings: &Settings, account: &str, secret: Option<&str>) -> anyhow::Result<()> {
        #[cfg(windows)] { let _ = (settings, account, secret); Ok(()) }
        #[cfg(not(windows))] {
            let mut cmd = wine_command(settings, "wine");
            cmd.arg(self.root.join("direct/yo3-launcher.exe")).arg(if secret.is_some() { "--vault-set" } else { "--vault-delete" }).arg(account)
                .stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
            let mut child = cmd.spawn()?;
            if let Some(secret) = secret { use std::io::Write; child.stdin.take().context("no input")?.write_all(secret.as_bytes())?; }
            drop(child.stdin.take());
            ensure!(child.wait()?.success(), "the Wine credential store refused it");
            Ok(())
        }
    }
    /// The last direct start's problem (a server that would not start, a refused sign-in), for the launcher to show.
    /// A wrong password isn't one: the game's own dialog already said so, and the player typed it.
    pub fn direct_problem(&self) -> Option<DirectProblem> {
        let value: serde_json::Value = serde_json::from_slice(&std::fs::read(self.root.join(PROBLEM)).ok()?).ok()?;
        let problem = DirectProblem { refusal: value["refusal"].as_str()?.into(), reason: value["reason"].as_str().unwrap_or_default().into(),
            at: value["at"].as_str().unwrap_or_default().into() };
        (problem.refusal != "WrongPassword").then_some(problem)
    }
    /// The launcher showed `problem`: forget it, unless a newer direct start wrote another since.
    pub fn clear_direct_problem(&self, problem: &DirectProblem) {
        let file = self.root.join(PROBLEM);
        let current: Option<serde_json::Value> = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok());
        if current.is_none_or(|v| v["at"].as_str().unwrap_or_default() == problem.at) { let _ = std::fs::remove_file(file); }
    }
    fn direct_stamp(&self, settings: &Settings) -> anyhow::Result<Stamp> {
        let paths = vec![self.loader_source()?, self.runtime.dll.clone(), self.runtime.injector.clone(), self.direct_helper()?];
        let hashes = paths.iter().map(|p| regular(p).map(|bytes| hash(&bytes))).collect::<anyhow::Result<_>>()?;
        Ok(Stamp { game: settings.game_dir.clone(), prefix: settings.wine_prefix.clone(), paths, hashes, ini: hash(&regular(&self.root.join("profiles/loader.ini"))?) })
    }
    pub fn direct_state(&self, settings: &Settings) -> State {
        let game = Path::new(&settings.game_dir); let receipt = game.join(RECEIPT);
        if !receipt.exists() {
            if own_loader_without_receipt(game) { return State::NeedsRepair("YO3 Revival's own loader is in the game folder, but its receipt is missing. Play puts it right.".into()) }
            if std::fs::symlink_metadata(game.join("winmm.dll")).is_ok() { return State::Conflict("An unowned WINMM mod is installed. Keep it intact; use Play here or resolve the mod conflict manually.".into()) }
            return if self.root.join("profiles/loader.ini").exists() { State::NeedsRepair("The game-local loader is missing.".into()) } else { State::Disabled }
        }
        if game.join("winmm.dll").exists() && let Err(error) = owned(game) { return State::Conflict(format!("{error:#}")) }
        let result = (|| -> anyhow::Result<()> {
            ensure!(game.join("winmm.dll").is_file(), "The owned loader is missing.");
            let saved: Stamp = serde_json::from_slice(&regular(&self.root.join("profiles/direct-setup.json"))?)?;
            ensure!(saved == self.direct_stamp(settings)?, "The game location or connection components changed.");
            ensure!(self.root.join("direct/yo3-launcher.exe").is_file(), "The direct-start copy of the connection helper is missing.");
            yo3_launcher::Profile::read_with(&self.root.join("profiles/direct.json"), self.vault())?; Ok(())
        })();
        match result { Ok(()) => State::Enabled, Err(error) => State::NeedsRepair(format!("{error:#}")) }
    }
    pub fn loader_source(&self) -> anyhow::Result<PathBuf> {
        let bundle = self.runtime.injector.parent().context("Application folder missing")?;
        let source = if bundle.join("yo3-bootstrap.dll").is_file() { bundle.join("yo3-bootstrap.dll") } else { bundle.join("winmm.dll") };
        yo3_launcher::components::inspect_mod(&source).context("The automatic loader is missing or incompatible; extract the complete application bundle")?;
        if bundle.join("bundle.json").is_file() {
            let manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(bundle.join("bundle.json"))?)?;
            ensure!(manifest["components"]["loader"]["sha256"].as_str() == Some(hash(&regular(&source)?).as_str()), "Loader differs from the release manifest");
        }
        Ok(source)
    }
    /// Saves what opening `yo3.exe` directly plays (`profiles/direct.json`, read by the helper).
    pub fn direct_profile(&self, settings: &Settings, target: Target) -> anyhow::Result<()> {
        let file = self.root.join("profiles/direct.json");
        // Clear stale credentials first; a failed selection change must never reconnect to the previous account.
        if file.exists() { std::fs::remove_file(&file)?; }
        let mut body = match target {
            Target::SignedIn(server) => {
                // No password and no token here: the token stays in the vault, under this entry.
                ensure!(!server.key().is_empty(), "The server's identity is missing");
                serde_json::json!({"server":server.address,"server_name":server.server_name,"identity":server.key(),"vault":multiplayer::vault_account(&server)})
            }
            Target::Local => {
                let server = self.local_connection(settings, &settings.local_account)?;
                server.validate()?;
                let identity = server.identity.clone().unwrap_or(yo3_tunnel::identity_from_pem(server.certificate.as_bytes())?);
                let mut body = serde_json::json!({"server":server.address,"server_name":server.server_name,"identity":identity,
                    "start":self.singleplayer_start(settings)?});
                // The key in the credential store (#23), copied to the one the helper reads (under Wine, the prefix's);
                // the file keeps it only when neither can.
                let mut fields = self.key_fields(&identity, &server.key);
                if let Some(entry) = fields["key_vault"].as_str().map(str::to_owned)
                    && let Err(error) = self.mirror_entry(settings, &entry, Some(&server.key)) {
                    self.diagnostics.warn(&format!("Direct start keeps the account key in its owner-only file: {error:#}"));
                    fields = serde_json::json!({ "key": server.key });
                }
                if let (Some(body), serde_json::Value::Object(fields)) = (body.as_object_mut(), fields) { body.extend(fields) }
                body
            }
        };
        // The screen size the game opened directly is drawn at (#16): the loader reads it before the game makes its window.
        if let (Some(body), Some(size)) = (body.as_object_mut(), direct_resolution(settings)) { body.insert("resolution".into(), size.into()); }
        // Destiny Draw's animation turned off: the loader tells the connection DLL.
        if let (Some(body), false) = (body.as_object_mut(), settings.destiny_movie) { body.insert("destiny_movie".into(), "off".into()); }
        // The anime artwork folder (#60) for the helper, which prepares it and gives it to the game when it asks (#133).
        if let (Some(named), Some(body)) = (self.direct_art(settings), body.as_object_mut()) { body.insert("anime_art".into(), named.into()); }
        private_write(&file, body.to_string().as_bytes(), true)?;
        Ok(())
    }
    /// Points direct start at your own server (Singleplayer), when direct start is set up.
    pub fn sync_direct(&self, settings: &Settings) -> anyhow::Result<()> {
        self.sync_direct_target(settings, Target::Local)
    }
    pub fn sync_direct_target(&self, settings: &Settings, target: Target) -> anyhow::Result<()> {
        if self.root.join("profiles/loader.ini").is_file() { self.direct_profile(settings, target)?; }
        Ok(())
    }
    pub fn enable_direct(&self, settings: &Settings) -> anyhow::Result<()> {
        ensure!(!self.game_running(), "Close the game before changing direct-start setup");
        let _setup = setup_lock();
        self.set_up_direct(settings, Target::Local, true)
    }
    /// The tick "Open the game without the launcher" (setup and Settings): sets it up now, asking Windows for permission
    /// when the game folder is protected. Direct start points at your server: it runs for the setup and stops after unless
    /// it was already up. A refused permission is an error ending in "cancelled" (`was_refused`).
    pub fn turn_on_direct(&self, settings: &Settings) -> anyhow::Result<()> {
        let was_live = self.live(settings).is_some();
        self.start_server(settings)?;
        let done = self.enable_direct(settings);
        if !was_live { let _ = self.stop_server(settings); }
        done
    }
    /// Multiplayer's Allow: direct start in a protected game folder for the server just played, with its saved sign-in.
    pub fn enable_direct_signed_in(&self, settings: &Settings, server: &multiplayer::Server) -> anyhow::Result<()> {
        ensure!(!self.game_running(), "Close the game before changing direct-start setup");
        let _setup = setup_lock();
        self.set_up_direct(settings, Target::SignedIn(server.clone()), true)?;
        self.mirror_sign_in(settings, server);
        Ok(())
    }

    /// Play's automatic setup, just before it starts the game: sets up (or refreshes) opening `yo3.exe` directly with
    /// the connection just used, never asking for permission. A game folder that needs it, another mod's `winmm.dll`
    /// or any other problem leaves direct start as it was and says why.
    pub fn auto_direct(&self, settings: &Settings) -> AutoDirect {
        self.auto_direct_target(settings, Target::Local)
    }
    pub fn auto_direct_target(&self, settings: &Settings, target: Target) -> AutoDirect {
        let _setup = setup_lock();
        let result = match self.direct_state(settings) {
            State::Conflict(reason) => return AutoDirect::Skipped(reason),
            // Already in place: only the saved connection follows this Play (no Wine registry round trip).
            State::Enabled => self.direct_profile(settings, target),
            _ => self.set_up_direct(settings, target, false),
        };
        match result {
            Ok(()) => AutoDirect::Ready,
            Err(error) if error.downcast_ref::<std::io::Error>().is_some_and(|e| e.kind() == std::io::ErrorKind::PermissionDenied) => AutoDirect::NeedsPermission,
            Err(error) => AutoDirect::Skipped(format!("{error:#}")),
        }
    }

    fn set_up_direct(&self, settings: &Settings, target: Target, elevate: bool) -> anyhow::Result<()> {
        let game = Path::new(&settings.game_dir); crate::validate_game(game)?;
        yo3_launcher::components::preflight(&game.join("yo3.exe"), &self.runtime.injector, &self.runtime.dll)?;
        let source = self.loader_source()?;
        let helper = self.direct_helper()?;
        ensure!(helper.is_file(), "The Windows connection helper is missing. Extract the complete bundle.");
        self.check_game(settings)?;
        let [helper, dll, injector] = self.stable_components()?;
        // After the helper's copy is in place: under Wine it copies Singleplayer's key into the prefix's store (#23).
        self.direct_profile(settings, target)?;
        let file = self.write_loader_ini(settings, &helper, &injector, &dll)?;
        let state = self.root.join("profiles");
        if let Err(error) = install_files(game, &source) {
            if elevate && error.downcast_ref::<std::io::Error>().is_some_and(|e| e.kind() == std::io::ErrorKind::PermissionDenied) {
                ensure!(crate::privileged::request_loader(game, false)? == crate::privileged::PermissionResult::Applied, "Direct-start installation cancelled");
            } else { return Err(error) }
        }
        registry(settings, Some(&file))?;
        private_write(&state.join("direct-setup.json"), &serde_json::to_vec(&self.direct_stamp(settings)?)?, true)?;
        Ok(())
    }
    /// `profiles/loader.ini`, what the game folder's loader reads (UTF-16): where the helper, injector, connection DLL,
    /// profile, state and logs are, and the DLL's hash, which the loader checks before it loads it.
    fn write_loader_ini(&self, settings: &Settings, helper: &Path, injector: &Path, dll: &Path) -> anyhow::Result<PathBuf> {
        let state = self.root.join("profiles"); let file = state.join("loader.ini");
        let mut ini = String::from("[revival]\r\n");
        let profile = state.join("direct.json"); let logs = self.root.join("logs/sessions");
        let values = windows_paths(&[helper, injector, dll, &profile, &state, &logs], settings)?;
        for (key, value) in ["launcher", "injector", "dll", "profile", "state", "logs"].into_iter().zip(values) {
            ensure!(!value.contains(['\r', '\n']), "Invalid setup path"); ini.push_str(&format!("{key}={value}\r\n"));
        }
        ini.push_str(&format!("sha256={}\r\n", hash(&regular(dll)?)));
        let bytes: Vec<u8> = std::iter::once(0xfeffu16).chain(ini.encode_utf16()).flat_map(u16::to_le_bytes).collect();
        private_write(&file, &bytes, true)?;
        Ok(file)
    }
    /// Desktop's start, after an update: a game opened directly gets this version's helper, connection DLL and injector
    /// (and `loader.ini` naming the DLL's hash) without waiting for a PLAY, so a player who only opens `yo3.exe` gets the
    /// fixes too (#133's added cards came with v0.1.55's helper, which needed a PLAY first). What it plays stays:
    /// `direct.json` keeps its server and only gets the anime artwork folder named as this version names it. The game
    /// folder's loader is refreshed only when that needs no permission, else the next PLAY asks, as before. Nothing
    /// happens when direct start isn't set up here, belongs to another mod, or the game is open (its files are in use).
    pub fn refresh_direct(&self, settings: &Settings) -> anyhow::Result<Refresh> {
        let game = Path::new(&settings.game_dir);
        if !self.root.join("profiles/loader.ini").is_file() || !game.join(RECEIPT).exists() { return Ok(Refresh::NotSetUp) }
        let _setup = setup_lock();
        match self.direct_state(settings) {
            State::Enabled => return Ok(Refresh::Current),
            State::Disabled | State::Conflict(_) => return Ok(Refresh::NotSetUp),
            State::NeedsRepair(_) => {}
        }
        if self.game_running() || !crate::singleplayer::game_pids(settings).is_empty() { return Ok(Refresh::GameOpen) }
        let [helper, dll, injector] = self.stable_components()?;
        self.write_loader_ini(settings, &helper, &injector, &dll)?;
        let profile = self.root.join("profiles/direct.json");
        let mut body: serde_json::Value = serde_json::from_slice(&regular(&profile)?).context("The direct-start profile is unreadable")?;
        if let (Some(fields), Some(art)) = (body.as_object_mut(), self.direct_art(settings)) { fields.insert("anime_art".into(), art.into()); }
        private_write(&profile, body.to_string().as_bytes(), true)?;
        match install_files(game, &self.loader_source()?) {
            Ok(()) => {}
            Err(error) if error.downcast_ref::<std::io::Error>().is_some_and(|e| e.kind() == std::io::ErrorKind::PermissionDenied) => return Ok(Refresh::LoaderNeedsPlay),
            Err(error) => return Err(error),
        }
        private_write(&self.root.join("profiles/direct-setup.json"), &serde_json::to_vec(&self.direct_stamp(settings)?)?, true)?;
        Ok(Refresh::Refreshed)
    }
    /// The anime artwork folder (#60) as a game opened directly names it: a Windows path (the helper is a Windows
    /// program, under Wine on Linux), made here so it exists to be filled. `None` when it can't be made or named.
    fn direct_art(&self, settings: &Settings) -> Option<String> {
        let art = yo3_launcher::art::folder_in(&self.root);
        yo3_launcher::art::prepare(&art).ok()?;
        windows_path(&art, settings).ok()
    }
    pub fn disable_direct(&self, settings: &Settings) -> anyhow::Result<()> {
        ensure!(!self.game_running(), "Close the game before changing direct-start setup");
        let _setup = setup_lock();
        let game = Path::new(&settings.game_dir);
        if (game.join(RECEIPT).exists() || std::fs::symlink_metadata(game.join("winmm.dll")).is_ok()) && let Err(error) = remove_files(game) {
            if error.downcast_ref::<std::io::Error>().is_some_and(|e| e.kind() == std::io::ErrorKind::PermissionDenied) {
                ensure!(crate::privileged::request_loader(Path::new(&settings.game_dir), true)? == crate::privileged::PermissionResult::Applied, "Direct-start removal cancelled");
            } else { return Err(error) }
        }
        // The private files go before the registry: a registry that cannot be changed leaves a value naming a missing
        // configuration (the loader then asks for Play), never a half-removed setup that blocks a game-folder change.
        for name in ["loader.ini", "direct.json", "direct-setup.json", "problem-direct.json"] { let _ = std::fs::remove_file(self.root.join("profiles").join(name)); }
        let _ = std::fs::remove_dir_all(self.root.join("direct"));
        registry(settings, None)
    }
}

/// The player said no to Windows' permission prompt (or closed it): not a problem to report, the tick just stays off.
pub fn was_refused(error: &str) -> bool { error.contains("installation cancelled") || error.contains("removal cancelled") }

pub fn elevated_install(game: &Path, remove: bool) -> anyhow::Result<()> {
    if remove { return remove_files(game) }
    crate::validate_game(game)?;
    let runtime = crate::Runtime::discover()?; let bin = runtime.injector.parent().context("Missing bundle")?;
    let source = if bin.join("yo3-bootstrap.dll").is_file() { bin.join("yo3-bootstrap.dll") } else { bin.join("winmm.dll") };
    yo3_launcher::components::inspect_mod(&source)?;
    if bin.join("bundle.json").is_file() {
        let manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(bin.join("bundle.json"))?)?;
        ensure!(manifest["components"]["loader"]["sha256"].as_str() == Some(hash(&regular(&source)?).as_str()), "Bundled loader integrity check failed");
    }
    install_files(game, &source)
}

#[cfg(all(test, not(windows)))]
mod tests {
    #[test]
    fn a_packaged_direct_helper_must_exist_and_match_its_manifest() {
        use super::*;
        let root = std::env::temp_dir().join(format!("yo3-direct-helper-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut backend = Backend::new(root.clone()).unwrap();
        std::sync::Arc::get_mut(&mut backend).unwrap().runtime.launcher = root.join("yo3-launcher");
        let helper = root.join("yo3-launcher-windows.exe");
        std::fs::write(root.join("bundle.json"), serde_json::json!({"components":{"direct_launcher":{"sha256":hash(b"verified helper")}}}).to_string()).unwrap();
        assert!(backend.direct_helper().is_err(), "a bundle cannot borrow a helper from the developer checkout");
        std::fs::write(&helper, b"verified helper").unwrap();
        assert_eq!(backend.direct_helper().unwrap(), helper);
        std::fs::write(&helper, b"changed helper").unwrap();
        assert!(backend.direct_helper().is_err(), "direct start must reject mismatched helper code");
        drop(backend); std::fs::remove_dir_all(root).unwrap();
    }
    /// The screen size reaches a game opened directly (#16): the profile names the size the last Play used, and only when it
    /// isn't the game's own. The loader reads it before the game makes its window.
    #[test]
    fn the_direct_profile_carries_the_saved_screen_size_when_it_is_not_the_games_own() {
        use super::*;
        let root = std::env::temp_dir().join(format!("yo3-direct-resolution-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let backend = Backend::new(root.clone()).unwrap();
        std::fs::create_dir_all(root.join("profiles")).unwrap();
        let server = multiplayer::Server { name: "Beta".into(), address: "beta.example:7443".into(), server_name: "beta.example".into(),
            identities: vec!["a".repeat(64)], official: true, description: String::new(), saved_user: Some("me".into()), last_used: 0 };
        let read = |backend: &Backend| serde_json::from_slice::<serde_json::Value>(&std::fs::read(backend.root.join("profiles/direct.json")).unwrap()).unwrap();
        for (saved, expected) in [("1440x1080", Some("1440x1080")), ("auto", Some("auto")), ("off", None), ("", None), ("banana", None)] {
            backend.direct_profile(&Settings { resolution: saved.into(), ..Settings::default() }, Target::SignedIn(server.clone())).unwrap();
            assert_eq!(read(&backend)["resolution"].as_str(), expected, "{saved:?}");
        }
        // Destiny Draw's animation, on unless turned off: the profile speaks only of "off".
        for (on, expected) in [(true, None), (false, Some("off"))] {
            backend.direct_profile(&Settings { destiny_movie: on, ..Settings::default() }, Target::SignedIn(server.clone())).unwrap();
            assert_eq!(read(&backend)["destiny_movie"].as_str(), expected);
        }
        drop(backend); std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn a_multiplayer_direct_profile_names_the_vault_entry_and_holds_no_secret() {
        use super::*;
        let root = std::env::temp_dir().join(format!("yo3-direct-signed-in-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let backend = Backend::new(root.clone()).unwrap();
        std::fs::create_dir_all(root.join("profiles")).unwrap();
        let identity = "a".repeat(64);
        let server = multiplayer::Server { name: "Beta".into(), address: "beta.example:7443".into(), server_name: "beta.example".into(),
            identities: vec![identity.clone()], official: true, description: String::new(), saved_user: Some("me".into()), last_used: 0 };
        backend.direct_profile(&Settings::default(), Target::SignedIn(server.clone())).unwrap();
        let text = std::fs::read_to_string(root.join("profiles/direct.json")).unwrap();
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["vault"], multiplayer::vault_account(&server));
        assert_eq!(value["identity"], identity);
        for secret in ["key", "session", "password", "token"] { assert!(value.get(secret).is_none(), "{secret} in {text}") }
        let loaded = yo3_launcher::Profile::read(&root.join("profiles/direct.json")).unwrap();
        assert!(matches!(loaded.credential, yo3_launcher::Credential::Device(_)));
        drop(backend); std::fs::remove_dir_all(root).unwrap();
    }
    /// #133: a player who only opens `yo3.exe` never pressed PLAY after updating, so the game kept the old helper, which
    /// didn't prepare the added cards. Desktop's start now puts this version's files in place, keeping what it plays.
    #[test]
    fn desktops_start_gives_a_game_opened_directly_this_versions_files_and_keeps_what_it_plays() {
        use super::*;
        let built = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/mod/build/winmm.dll");
        if !built.is_file() { eprintln!("skipped: no loader at {} (tools/mod/build.sh)", built.display()); return }
        // The release job's loader is stamped with the release (v0.1.56) while this test binary is a dev build.
        if let Err(e) = yo3_launcher::components::inspect_mod(&built) { eprintln!("skipped: the built loader is another build's: {e:#}"); return }
        let root = std::env::temp_dir().join(format!("yo3-direct-refresh-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (bin, game, prefix) = (root.join("bin"), root.join("game"), root.join("prefix"));
        for dir in [&bin, &game, &prefix] { std::fs::create_dir_all(dir).unwrap() }
        std::fs::write(game.join("yo3.exe"), b"the game").unwrap();
        // A prefix's z: drive, as Wine makes it: paths are named without starting Wine.
        std::fs::create_dir_all(prefix.join("dosdevices")).unwrap();
        std::os::unix::fs::symlink("/", prefix.join("dosdevices/z:")).unwrap();
        std::fs::copy(&built, bin.join("winmm.dll")).unwrap();
        for (name, bytes) in [("yo3-launcher-windows.exe", "new helper"), ("yo3-auth.dll", "new dll"), ("yo3-auth-launch.exe", "new injector")] {
            std::fs::write(bin.join(name), bytes).unwrap();
        }
        let mut backend = Backend::new(root.join("app")).unwrap();
        let runtime = &mut std::sync::Arc::get_mut(&mut backend).unwrap().runtime;
        (runtime.launcher, runtime.dll, runtime.injector) = (bin.join("yo3-launcher"), bin.join("yo3-auth.dll"), bin.join("yo3-auth-launch.exe"));
        let settings = Settings { game_dir: game.to_string_lossy().into(), wine_prefix: prefix.to_string_lossy().into(), direct_start: true, ..Settings::default() };
        assert_eq!(backend.refresh_direct(&settings).unwrap(), Refresh::NotSetUp);

        // An older version's direct start: its own copies, its loader.ini, a profile naming the artwork as a Linux path.
        let app = &backend.root;
        std::fs::create_dir_all(app.join("direct")).unwrap();
        for (name, bytes) in [("yo3-launcher.exe", "old helper"), ("yo3-auth.dll", "old dll"), ("yo3-auth-launch.exe", "old injector")] {
            std::fs::write(app.join("direct").join(name), bytes).unwrap();
        }
        std::fs::create_dir_all(app.join("profiles")).unwrap();
        std::fs::write(app.join("profiles/loader.ini"), b"an older version's").unwrap();
        std::fs::write(app.join("profiles/direct-setup.json"), b"{}").unwrap();
        install_files(&game, &bin.join("winmm.dll")).unwrap();
        let server = multiplayer::Server { name: "Beta".into(), address: "beta.example:7443".into(), server_name: "beta.example".into(),
            identities: vec!["a".repeat(64)], official: true, description: String::new(), saved_user: Some("me".into()), last_used: 0 };
        backend.direct_profile(&settings, Target::SignedIn(server.clone())).unwrap();
        let read = || serde_json::from_slice::<serde_json::Value>(&std::fs::read(app.join("profiles/direct.json")).unwrap()).unwrap();
        let mut old = read(); old["anime_art"] = "/home/player/.local/share/yo3/anime-art".into();
        std::fs::write(app.join("profiles/direct.json"), old.to_string()).unwrap();
        assert!(matches!(backend.direct_state(&settings), State::NeedsRepair(_)));

        assert_eq!(backend.refresh_direct(&settings).unwrap(), Refresh::Refreshed);
        for (name, bytes) in [("yo3-launcher.exe", "new helper"), ("yo3-auth.dll", "new dll"), ("yo3-auth-launch.exe", "new injector")] {
            assert_eq!(std::fs::read(app.join("direct").join(name)).unwrap(), bytes.as_bytes(), "{name}");
        }
        let ini = std::fs::read(app.join("profiles/loader.ini")).unwrap();
        let ini = String::from_utf16(&ini.chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()).unwrap();
        assert!(ini.contains(&format!("sha256={}", hash(b"new dll"))), "the loader checks the new DLL: {ini}");
        let profile = read();
        assert_eq!((profile["server"].as_str(), profile["vault"].clone()), (Some("beta.example:7443"), serde_json::json!(multiplayer::vault_account(&server))), "what it plays stays");
        assert_eq!(profile["anime_art"].as_str(), backend.direct_art(&settings).as_deref());
        assert!(!profile["anime_art"].as_str().unwrap().starts_with('/'), "a Windows path for the helper: {profile}");
        assert_eq!(backend.direct_state(&settings), State::Enabled);
        assert_eq!(backend.refresh_direct(&settings).unwrap(), Refresh::Current);
        drop(backend); std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn wine_batch_results_keep_unicode_paths_in_order_and_refuse_missing_or_extra_fields() {
        let text = "C:\\game folder\0Z:\\日本語\\mod.dll\0";
        assert_eq!(super::decode_windows_paths(text.as_bytes(), 2).unwrap(), ["C:\\game folder", "Z:\\日本語\\mod.dll"]);
        assert!(super::decode_windows_paths(text.as_bytes(), 1).is_err());
        assert!(super::decode_windows_paths(b"C:\\game\0", 2).is_err());
        assert!(super::decode_windows_paths(b"\xff\0", 1).is_err());
    }
}

#[cfg(test)]
mod problem_tests {
    use super::*;

    #[test]
    fn a_direct_starts_problem_is_shown_once_and_a_newer_one_survives() {
        let root = std::env::temp_dir().join(format!("yo3-direct-problem-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let backend = Backend::new(root.clone()).unwrap();
        let profile = root.join("profiles/direct.json");
        std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
        assert_eq!(backend.direct_problem(), None);
        let failure = |refusal, reason: &str| yo3_launcher::direct::Failure::new(refusal, reason);
        yo3_launcher::direct::record_problem(&profile, Some(&failure(yo3_launcher::direct::Refusal::WrongPassword, "the server refused the sign-in")));
        assert_eq!(backend.direct_problem(), None, "the game's own dialog said it");
        yo3_launcher::direct::record_problem(&profile, Some(&failure(yo3_launcher::direct::Refusal::FailedToConnect, "your server didn't start")));
        let shown = backend.direct_problem().expect("recorded by the helper");
        assert_eq!((shown.summary(), shown.reason.as_str()), ("When the game was opened directly, it couldn't connect to its server.", "your server didn't start"));
        let newer = DirectProblem { at: "a later start".into(), ..shown.clone() };
        backend.clear_direct_problem(&newer);
        assert_eq!(backend.direct_problem().as_ref(), Some(&shown), "a newer problem than the one shown is kept");
        backend.clear_direct_problem(&shown);
        assert_eq!(backend.direct_problem(), None);
        for refusal in ["Restricted", "NeedsUpdate", "SignedOut", "FailedToConnect"] {
            let summary = DirectProblem { refusal: refusal.into(), reason: String::new(), at: String::new() }.summary();
            assert!(summary.starts_with("When the game was opened directly") && !summary.contains('/'), "{summary}");
        }
        drop(backend);
        std::fs::remove_dir_all(root).unwrap();
    }
}
