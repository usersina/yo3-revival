//! A separate 32-bit helper probes the game's legacy runtimes without executing the game.
use std::path::Path;
use std::process::Stdio;
use anyhow::Context;

/// The Wine program to use instead of `wine` on the PATH (the launcher's Settings → Advanced): its folder's
/// `winepath` and the rest come with it.
pub const WINE_ENV: &str = "YO3_WINE";

/// The Wine tool `name` ("wine", "winepath"…): beside the chosen Wine program `wine`, else on the PATH.
pub fn wine_tool_of(wine: Option<&std::ffi::OsStr>, name: &str) -> std::ffi::OsString {
    let Some(wine) = wine.filter(|w| !w.is_empty()) else { return name.into() };
    let wine = Path::new(wine);
    if name == "wine" { return wine.as_os_str().to_owned() }
    let beside = wine.with_file_name(format!("{name}{}", wine.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default()));
    if beside.is_file() { beside.into_os_string() } else { name.into() }
}

/// [`wine_tool_of`] for the Wine program this process was given in [`WINE_ENV`].
pub fn wine_tool(name: &str) -> std::ffi::OsString { wine_tool_of(std::env::var_os(WINE_ENV).as_deref(), name) }

/// Absolute paths passed to the original game's Win32 image loader.
pub fn native_path(path: &Path) -> std::io::Result<std::path::PathBuf> {
    // The native image loader rejects ordinary files when passed std's Windows verbatim prefix.
    // Keep extended paths only when simplifying them would select a different file.
    #[cfg(windows)] { dunce::canonicalize(path) }
    #[cfg(not(windows))] { path.canonicalize() }
}

/// The prefix Wine uses: the one given, else `WINEPREFIX`, else `~/.wine`.
#[cfg(not(windows))]
fn prefix_or_default(prefix: Option<&Path>) -> Option<std::path::PathBuf> {
    prefix.map(Path::to_path_buf).or_else(|| std::env::var_os("WINEPREFIX").filter(|p| !p.is_empty()).map(Into::into))
        .or_else(|| std::env::var_os("HOME").map(|home| Path::new(&home).join(".wine")))
}

/// `path` as Wine names it in `prefix`, worked out the way Wine does (ntdll's `find_drive_nt_root`): the deepest folder
/// of the path that is a drive's root (a `dosdevices/x:` link, compared by device and inode), the lowest letter first.
/// None when the answer needs Wine itself: a relative path, a name that isn't UTF-8 or no drive above it.
#[cfg(not(windows))]
pub fn windows_path_offline(path: &Path, prefix: Option<&Path>) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    if !path.is_absolute() { return None }
    let text = path.to_str()?;
    let devices = prefix_or_default(prefix)?.join("dosdevices");
    let drives: Vec<(char, (u64, u64))> = ('a'..='z').filter_map(|letter| {
        let root = std::fs::metadata(devices.join(format!("{letter}:"))).ok().filter(|m| m.is_dir())?;
        Some((letter.to_ascii_uppercase(), (root.dev(), root.ino())))
    }).collect();
    let mut folder = Some(path);
    while let Some(here) = folder {
        if let Ok(meta) = std::fs::metadata(here) {
            let id = (meta.dev(), meta.ino());
            if let Some((letter, _)) = drives.iter().find(|(_, root)| *root == id) {
                let rest = &text[here.to_str()?.trim_end_matches('/').len()..];
                return Some(format!("{letter}:{}", if rest.is_empty() { "\\".to_string() } else { rest.replace('/', "\\") }));
            }
        }
        folder = here.parent();
    }
    None
}

/// Runs a Wine command to its end with its output in files, not pipes: a Wine program that starts the prefix's services
/// (the first Wine program since the last one ended) hands them its output pipes, so a reader waits for those services
/// to quit, about 7 s after the program itself is done, and on every call, as they have quit again by the next. Its output
/// and errors, read once it exits.
#[cfg(not(windows))]
async fn run_wine(mut cmd: tokio::process::Command, limit: std::time::Duration) -> anyhow::Result<Option<(std::process::ExitStatus, Vec<u8>, Vec<u8>)>> {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let base = std::env::temp_dir().join(format!("yo3-wine-{}-{}", std::process::id(), NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let (out_file, err_file) = (base.with_extension("out"), base.with_extension("err"));
    struct Gone(std::path::PathBuf, std::path::PathBuf);
    impl Drop for Gone { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); let _ = std::fs::remove_file(&self.1); } }
    let _gone = Gone(out_file.clone(), err_file.clone());
    let open = |file: &Path| std::fs::OpenOptions::new().write(true).create_new(true).open(file);
    cmd.stdout(open(&out_file)?).stderr(open(&err_file)?).kill_on_drop(true);
    let mut child = cmd.spawn()?;
    let Ok(status) = tokio::time::timeout(limit, child.wait()).await else { return Ok(None) };
    Ok(Some((status?, std::fs::read(&out_file)?, std::fs::read(&err_file)?)))
}

/// `path` as the game under Wine names it: worked out from the prefix when it can be ([`windows_path_offline`]), else
/// Wine's `winepath`.
#[cfg(not(windows))]
pub async fn windows_path(path: &Path, prefix: Option<&Path>) -> anyhow::Result<String> {
    if let Some(named) = windows_path_offline(path, prefix) { return Ok(named) }
    let mut cmd = tokio::process::Command::new(wine_tool("winepath"));
    cmd.arg("-w").arg(path);
    if let Some(prefix) = prefix { cmd.env("WINEPREFIX", prefix); }
    // A first start of a Wine prefix can take most of a minute on a busy PC. The timeout's own words ("deadline has elapsed")
    // are left out: the sentence says what happened.
    let (status, out, _) = run_wine(cmd, std::time::Duration::from_secs(60)).await
        .context("Wine path setup could not start. Install Wine, then retry the check")?
        .ok_or_else(|| anyhow::anyhow!("Wine took too long to start. Close the game and any stuck Wine windows, then retry the check"))?;
    anyhow::ensure!(status.success(), "Wine path setup failed. Check that Wine is installed and its prefix is writable");
    Ok(String::from_utf8(out)?.trim().to_string())
}

const SLOW_CHECK: &str = "The game's check took too long. Close any stuck game or Wine windows, then retry the check. Export logs if this repeats";
const NO_CHECKER: &str = "Cannot start the runtime checker (yo3-auth-launch.exe). Restore the complete application bundle; check security-software detection history if the file disappeared";

pub async fn check(game: &Path, injector: &Path, prefix: Option<&Path>) -> anyhow::Result<()> {
    let game = native_path(game)?; let injector = native_path(injector)?;
    #[cfg(windows)]
    let (status, stderr) = {
        let _ = prefix;
        let mut cmd = tokio::process::Command::new(injector); cmd.arg("--check-runtime").arg(game);
        cmd.creation_flags(0x08000000); // Keep the console-only checker out of the desktop flow.
        cmd.stdin(Stdio::null()).kill_on_drop(true);
        let out = tokio::time::timeout(std::time::Duration::from_secs(45), cmd.output()).await
            .map_err(|_| anyhow::anyhow!(SLOW_CHECK))?.context(NO_CHECKER)?;
        (out.status, out.stderr)
    };
    #[cfg(not(windows))]
    let (status, stderr) = {
        let mut cmd = tokio::process::Command::new(wine_tool("wine"));
        cmd.arg(injector).arg("--check-runtime").arg(windows_path(&game, prefix).await?);
        if let Some(prefix) = prefix { cmd.env("WINEPREFIX", prefix); }
        cmd.stdin(Stdio::null());
        let (status, _, stderr) = run_wine(cmd, std::time::Duration::from_secs(45)).await.context(NO_CHECKER)?
            .ok_or_else(|| anyhow::anyhow!(SLOW_CHECK))?;
        (status, stderr)
    };
    if !status.success() {
        // Diagnostics are bounded before being shown; no credentials are supplied to this probe.
        let mut tail = &stderr[stderr.len().saturating_sub(8192)..];
        if stderr.len() > 8192 { tail = &tail[tail.iter().position(|b| *b == b'\n').map_or(tail.len(), |n| n+1)..]; }
        let detail = yo3_tunnel::diagnostics::redact(&String::from_utf8_lossy(tail), &[], None);
        let summary = if detail.contains("d3dx9_40.dll") {
            "The game needs its legacy DirectX runtime. Install DirectX End-User Runtimes (June 2010), then retry the check."
        } else if detail.contains("MSVCR90.dll") || detail.contains("MSVCP90.dll") || detail.contains("stage=runtime-manifest") {
            "The game could not load Microsoft Visual C++ 2008 (x86). Install or repair it, then retry the check."
        } else { "Game runtime check failed. Check the details or export logs for help." };
        anyhow::bail!("{summary}\nRuntime checker ({}): {}", status, if detail.trim().is_empty() {
            "The runtime checker exited without details. Check security-software detection history and export logs for help."
        } else { detail.trim() });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_chosen_wine_brings_its_own_tools() {
        let dir = std::env::temp_dir().join(format!("yo3-wine-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let wine = dir.join("wine");
        assert_eq!(wine_tool_of(None, "winepath"), "winepath");
        assert_eq!(wine_tool_of(Some(wine.as_os_str()), "wine"), wine.as_os_str());
        assert_eq!(wine_tool_of(Some(wine.as_os_str()), "winepath"), "winepath", "none beside it: the PATH's");
        std::fs::write(dir.join("winepath"), b"").unwrap();
        assert_eq!(wine_tool_of(Some(wine.as_os_str()), "winepath"), dir.join("winepath").as_os_str());
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// A prefix of drive links as `wineboot` makes them: C: its own folder, Z: the whole file system.
    #[cfg(not(windows))]
    fn prefix(name: &str, z: bool) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("yo3-prefix-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("dosdevices")).unwrap(); std::fs::create_dir_all(dir.join("drive_c/windows")).unwrap();
        std::os::unix::fs::symlink("../drive_c", dir.join("dosdevices/c:")).unwrap();
        if z { std::os::unix::fs::symlink("/", dir.join("dosdevices/z:")).unwrap(); }
        dir
    }

    #[cfg(not(windows))]
    #[test]
    fn paths_are_named_as_wine_names_them_without_starting_wine() {
        let dir = prefix("named", true);
        let named = |p: &Path| windows_path_offline(p, Some(&dir));
        assert_eq!(named(&dir.join("drive_c/windows/a.dll")).as_deref(), Some("C:\\windows\\a.dll"), "the deepest drive wins over Z:");
        assert_eq!(named(&dir.join("drive_c")).as_deref(), Some("C:\\"));
        assert_eq!(named(&dir.join("drive_c/not yet/made.json")).as_deref(), Some("C:\\not yet\\made.json"), "a file not made yet");
        let outside = std::env::temp_dir().join("yo3 ユーギ王/x.json");
        assert_eq!(named(&outside), Some(format!("Z:{}", outside.to_str().unwrap().replace('/', "\\"))));
        assert_eq!(named(Path::new("relative/x")), None, "Wine's own answer");
        std::fs::remove_dir_all(&dir).unwrap();
        let dir = prefix("no-z", false);
        assert_eq!(windows_path_offline(Path::new("/usr/bin/env"), Some(&dir)), None, "no drive above it: Wine's own answer");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The same answers as Wine's `winepath`, on a real prefix: YO3_TEST_WINEPREFIX=/path/to/a/private/prefix.
    #[cfg(not(windows))]
    #[test]
    fn paths_match_winepath_on_a_real_prefix() {
        let Some(prefix) = std::env::var_os("YO3_TEST_WINEPREFIX") else { return };
        let prefix = Path::new(&prefix);
        let home = std::env::var_os("HOME").unwrap();
        for path in [prefix.join("drive_c/windows/system32/kernel32.dll"), prefix.join("drive_c/not made/x.json"), prefix.join("drive_c"),
            Path::new(&home).join(".local/share/yo3-revival/logs/sessions/x.survey.json"), std::env::temp_dir().join("yo3 ユーギ王 Öffnen/x")] {
            let mut cmd = std::process::Command::new("winepath");
            let out = cmd.arg("-w").arg(&path).env("WINEPREFIX", prefix).stderr(Stdio::null()).output().unwrap();
            let wine = String::from_utf8(out.stdout).unwrap().trim().to_string();
            assert_eq!(windows_path_offline(&path, Some(prefix)).as_deref(), Some(wine.as_str()), "{}", path.display());
        }
    }
}
