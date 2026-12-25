//! The admin panel (#36): server-rendered pages over the admin API (`api.rs`), on the server's loopback HTTP port under
//! [`PREFIX`]. On a VPS the host reaches it through an SSH tunnel (`ssh -L 8080:localhost:8080 HOST`, D7).
//!
//! - **Sign-in** with a password account whose role is admin or moderator (`set-role USER admin`). The same throttle as
//!   the launcher's sign-in: a bucket per address, and a doubling wait per User ID after a wrong password.
//! - **Sessions** are a random cookie (`HttpOnly`, `Secure`, `SameSite=Strict`, path `/panel`), kept as a digest. The
//!   staff dashboard's end after 4 idle hours (each request renews them) or 30 days, and are kept in the data folder so a
//!   restart or a release keeps them; this HTML panel's end after 30 idle minutes or 12 hours. Each request checks the
//!   account again: a demoted or banned account, a new password, or "sign out everywhere" ends them at once.
//! - **Trusted devices:** after a right authenticator code the browser gets a second cookie for 30 days, and signing in
//!   there again takes the password alone. It is bound to the account's credential state as sessions are.
//! - **Every change** is a form post carrying the session's CSRF token, from this origin (`Origin`, `Sec-Fetch-Site`),
//!   and runs one API operation as the signed-in account ([`Api::apply_as`]): the API refuses a moderator what only an
//!   admin may do, and the audit log names the account, from "panel".
//! - **Every page** is sent with a strict Content-Security-Policy (no inline script or style), no framing, no caching.
//! - **Only this PC:** a peer that isn't loopback, or a `Host` that isn't localhost (DNS rebinding), is refused. The TLS
//!   gate never forwards these paths (`transport.rs`, `public_http`).
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Mutex;
use std::time::Instant;

use serde_json::{Value, json};

use crate::admin::Response;
use crate::api::{Api, Op};
use crate::lock::Locked;
use crate::logins::{Role, Throttle};

/// Where the panel's pages are.
pub const PREFIX: &str = "/panel";
/// The session cookie's name.
pub const COOKIE: &str = "yo3_panel";
/// How long a session of this HTML panel lasts without a request, and at most.
const IDLE: i64 = 30 * 60;
const LONGEST: i64 = 12 * 3600;
/// The same for the staff dashboard's: each request renews it until it has been idle this long.
const STAFF_IDLE: i64 = 4 * 3600;
const STAFF_LONGEST: i64 = 30 * 86400;
/// How long a browser stays trusted after a right authenticator code: the password alone signs in on it again.
const TRUSTED: i64 = 30 * 86400;
/// The trusted device's cookie.
pub const DEVICE_COOKIE: &str = "yo3_device";
/// Trusted devices kept per account (the oldest goes first).
const DEVICES_PER_ACCOUNT: usize = 10;
/// A session's last request is written down at most this often (the idle time survives a restart within this).
const SAVE_EVERY: i64 = 5 * 60;
/// Where the staff dashboard's sessions and trusted devices are kept, in the data folder.
const STORE: &str = "staff_sessions.json";

/// How long a session may be idle, and how long it may last.
fn lifetime(legacy: bool) -> (i64, i64) { if legacy { (IDLE, LONGEST) } else { (STAFF_IDLE, STAFF_LONGEST) } }
/// The panel's origin in the audit log.
const ORIGIN: &str = "panel";

const CSS: &str = include_str!("panel/panel.css");
const JS: &str = include_str!("panel/panel.js");

/// A signed-in staff account.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Session {
    user_id: u32, user: String, credential: String, csrf: String, started: i64, last: i64,
    #[serde(skip)] flash: Option<(bool, String)>,
    /// When the second factor was last checked in this session (none: never).
    mfa_at: Option<i64>,
    /// A session that may only enroll an authenticator (a staff account that has none, under the Required policy).
    limited: bool,
    /// Opened by the loopback HTML panel's password form: the staff JSON API does not honour it. Never kept.
    legacy: bool,
}

/// A browser that gave a right authenticator code: until `expires`, the account's password alone signs in there.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Device { user_id: u32, credential: String, expires: i64 }

/// What the data folder keeps: the staff dashboard's sessions and trusted devices, by their cookies' digests.
#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Kept { sessions: HashMap<String, Session>, devices: HashMap<String, Device> }

/// A password was right and a code is still owed: held server-side for a few minutes, bound to the credential state.
pub(crate) struct Challenge { pub user_id: u32, pub credential: String, pub expires: i64, pub misses: u8 }
/// How long a signed-in password may wait for its code, and how many wrong codes it takes before it must start again.
const CHALLENGE_TTL: i64 = 5 * 60;
pub(crate) const CHALLENGE_MISSES: u8 = 5;
const CHALLENGES_MAX: usize = 1000;
/// An enrollment-only session ends after this long, whatever it does.
const LIMITED: i64 = 20 * 60;

/// The panel's state: its sessions, its sign-in throttle, the codes still owed and the second factor's throttle.
#[derive(Default)]
pub struct Panel {
    sessions: Mutex<HashMap<String, Session>>, throttle: Mutex<Throttle>,
    pub(crate) challenges: Mutex<HashMap<String, Challenge>>, pub(crate) mfa_throttle: Mutex<Throttle>,
    policy: crate::staff_mfa::StaffMfaPolicy,
    devices: Mutex<HashMap<String, Device>>,
    /// The data folder's document for sessions and devices (none: kept in memory only, for tests).
    store: Option<std::path::PathBuf>,
    /// When a session's `last` was last written down, by its key.
    saved: Mutex<HashMap<String, i64>>,
}

/// A parsed request.
struct Request { method: String, path: String, query: HashMap<String, String>, headers: Vec<(String, String)>, form: HashMap<String, String> }

impl Request {
    fn parse(raw: &str) -> Request {
        let (head, body) = raw.split_once("\r\n\r\n").unwrap_or((raw, ""));
        let mut lines = head.lines();
        let mut first = lines.next().unwrap_or_default().split_whitespace();
        let method = first.next().unwrap_or_default().to_string();
        let target = first.next().unwrap_or("/");
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        let headers = lines.filter_map(|l| l.split_once(':')).map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string())).collect();
        Request { method, path: path.to_string(), query: form(query), headers, form: form(body) }
    }

    fn header(&self, name: &str) -> Option<&str> { self.headers.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str()) }

    fn cookie(&self) -> Option<&str> {
        self.headers.iter().filter(|(k, _)| k == "cookie").flat_map(|(_, v)| v.split(';'))
            .find_map(|c| c.trim().strip_prefix(COOKIE).and_then(|v| v.strip_prefix('=')))
    }

    fn field(&self, name: &str) -> &str { self.form.get(name).map_or("", |v| v.trim()) }

    /// Whether the request came from a page of this origin: `Sec-Fetch-Site` same-origin (or typed: none), and an
    /// `Origin` naming this host. A form post from a browser carries at least one of them.
    /// What a refused request said about where it came from, for the log (no secrets).
    fn whence(&self) -> String {
        format!("Origin {:?}, Sec-Fetch-Site {:?}", self.header("origin").unwrap_or("-"), self.header("sec-fetch-site").unwrap_or("-"))
    }

    fn same_origin(&self) -> bool {
        let site_ok = self.header("sec-fetch-site").map(|s| s == "same-origin" || s == "none");
        let origin_ok = self.header("origin").map(|o| {
            let host = self.header("host").unwrap_or_default();
            o == format!("http://{host}") || o == format!("https://{host}")
        });
        site_ok != Some(false) && origin_ok != Some(false) && (site_ok.is_some() || origin_ok.is_some())
    }

    /// Whether the `Host` names this PC (a page of another site that rebinds its name to 127.0.0.1 is refused).
    fn local_host(&self) -> bool {
        let Some(host) = self.header("host") else { return false };
        let name = if host.starts_with('[') { host.split(']').next().map(|h| format!("{h}]")).unwrap_or_default() }
            else { host.split(':').next().unwrap_or_default().to_string() };
        matches!(name.to_ascii_lowercase().as_str(), "localhost" | "127.0.0.1" | "[::1]")
    }
}

/// A form or query string's fields (`application/x-www-form-urlencoded`).
pub(crate) fn form(text: &str) -> HashMap<String, String> {
    text.split('&').filter(|p| !p.is_empty()).map(|p| {
        let (k, v) = p.split_once('=').unwrap_or((p, ""));
        (decode(k), decode(v))
    }).collect()
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => match std::str::from_utf8(&bytes[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) {
                Some(b) => { out.push(b); i += 2 }
                None => out.push(b'%'),
            },
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Text for a URL's query.
fn encode(text: &str) -> String {
    text.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Text for HTML.
fn esc(text: &str) -> String {
    text.chars().map(|c| match c { '&' => "&amp;".into(), '<' => "&lt;".into(), '>' => "&gt;".into(), '"' => "&quot;".into(), '\'' => "&#39;".into(), c => c.to_string() }).collect()
}

/// A JSON value as text for a page (strings bare, null as empty).
fn text(v: &Value) -> String {
    match v { Value::Null => String::new(), Value::String(s) => s.clone(), other => other.to_string() }
}

/// The headers every answer carries.
pub(crate) fn security_headers() -> Vec<(&'static str, String)> {
    vec![
        ("Content-Security-Policy", "default-src 'none'; style-src 'self'; script-src 'self'; img-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'".into()),
        ("X-Frame-Options", "DENY".into()),
        ("X-Content-Type-Options", "nosniff".into()),
        // Not no-referrer: with it a browser sends `Origin: null` on the panel's own form posts, which the origin check
        // must refuse (a sandboxed page sends that too).
        ("Referrer-Policy", "same-origin".into()),
        ("Cross-Origin-Opener-Policy", "same-origin".into()),
        ("Cross-Origin-Resource-Policy", "same-origin".into()),
        ("Cache-Control", "no-store".into()),
    ]
}

fn answer(status: &'static str, content_type: &'static str, body: Vec<u8>, extra: Vec<(&'static str, String)>) -> Response {
    let mut headers = security_headers();
    headers.extend(extra);
    Response { status, content_type, headers, body }
}

fn redirect(to: &str, extra: Vec<(&'static str, String)>) -> Response {
    let mut headers = vec![("Location", to.to_string())];
    headers.extend(extra);
    answer("303 See Other", "text/plain; charset=utf-8", Vec::new(), headers)
}

fn refused(status: &'static str, why: &str) -> Response {
    answer(status, "text/html; charset=utf-8", page_shell("Refused", &format!("<main class=\"narrow\"><h1>Refused</h1><p>{}</p></main>", esc(why))).into_bytes(), vec![])
}

fn page_shell(title: &str, body: &str) -> String {
    format!("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
<title>{} · YO3 admin</title><link rel=\"stylesheet\" href=\"{PREFIX}/panel.css\"><script src=\"{PREFIX}/panel.js\" defer></script></head><body>{body}</body></html>", esc(title))
}

/// The pages in the menu: path, title, and whether only admins see it.
const PAGES: &[(&str, &str)] = &[
    ("/", "Dashboard"), ("/accounts", "Accounts"), ("/invites", "Invites and codes"), ("/news", "News and maintenance"),
    ("/settings", "Settings"), ("/moderation", "Moderation"), ("/audit", "Audit log"), ("/backups", "Backups"), ("/logs", "Logs"),
];

/// Who is looking at a page.
#[derive(Clone)]
pub(crate) struct Viewer {
    pub user_id: u32, pub user: String, pub role: Role, pub csrf: String, pub authenticated_at: i64, pub expires: i64,
    /// The account has an active authenticator.
    pub mfa_enabled: bool,
    /// An enrollment-only session.
    pub limited: bool,
    pub mfa_at: Option<i64>,
    pub recovery_left: u32,
    pub policy: crate::staff_mfa::StaffMfaPolicy,
}

impl Viewer {
    pub(crate) fn fresh(&self)->bool{(0..=300).contains(&crate::logins::now().saturating_sub(self.authenticated_at))}
    /// When the second factor's recent check ends, if it is recent.
    pub(crate) fn mfa_recent_until(&self) -> Option<i64> {
        let at = self.mfa_at?;
        let now = crate::logins::now();
        ((0..=crate::staff_mfa::RECENT).contains(&now.saturating_sub(at))).then_some(at + crate::staff_mfa::RECENT)
    }
    /// Whether a sensitive operation may go ahead: a full session (opened with the authenticator, or on a device it
    /// trusts). Only the transition policy (Optional) lets an account that has not enrolled through, as before MFA.
    pub(crate) fn sensitive_ok(&self) -> bool {
        if self.limited { return false }
        self.mfa_enabled || self.policy == crate::staff_mfa::StaffMfaPolicy::Optional
    }
    /// Whether one of the riskiest operations may go ahead (a role, the authenticator itself, a backup's download): the
    /// authenticator was checked in the last five minutes.
    pub(crate) fn fresh_ok(&self) -> bool {
        if self.limited { return false }
        if self.mfa_enabled { return self.mfa_recent_until().is_some() }
        self.policy == crate::staff_mfa::StaffMfaPolicy::Optional
    }
    /// The same for downloads, which already asked for a sign-in within five minutes before the second factor existed.
    pub(crate) fn step_up_ok(&self) -> bool {
        if self.limited { return false }
        if self.mfa_enabled { return self.mfa_recent_until().is_some() }
        self.policy == crate::staff_mfa::StaffMfaPolicy::Optional && self.fresh()
    }
    fn admin(&self) -> bool { self.role == Role::Admin }
    /// The hidden field every form carries.
    fn token(&self) -> String { format!("<input type=\"hidden\" name=\"csrf\" value=\"{}\"><input type=\"hidden\" name=\"request_id\" value=\"{}\">", esc(&self.csrf), crate::logins::new_token()) }
}

/// How a session is opened.
#[derive(Clone, Copy, Default)]
pub(crate) struct Opening { pub mfa_at: Option<i64>, pub limited: bool, pub legacy: bool }

impl Panel {
    /// Required for every staff account: see [`crate::staff_mfa::StaffMfaPolicy`].
    pub fn new() -> Panel { Panel::default() }

    pub fn with_policy(policy: crate::staff_mfa::StaffMfaPolicy) -> Panel { Panel { policy, ..Panel::default() } }

    /// Keeps the staff dashboard's sessions and trusted devices in `data_dir`, and takes back those it kept before (a
    /// restart or a release signs no one out).
    pub fn with_store(policy: crate::staff_mfa::StaffMfaPolicy, data_dir: &std::path::Path) -> Panel {
        let file = data_dir.join(STORE);
        let kept: Kept = crate::store::read(&file).ok().flatten().and_then(|doc| serde_json::from_value(doc).ok()).unwrap_or_default();
        let now = crate::logins::now();
        let sessions: HashMap<String, Session> = kept.sessions.into_iter().filter(|(_, s)| !s.legacy && alive(s, now)).collect();
        let devices = kept.devices.into_iter().filter(|(_, d)| d.expires > now).collect();
        let saved = sessions.iter().map(|(k, s)| (k.clone(), s.last)).collect();
        Panel { policy, sessions: Mutex::new(sessions), devices: Mutex::new(devices), saved: Mutex::new(saved), store: Some(file), ..Panel::default() }
    }

    /// Writes the dashboard's sessions and trusted devices down (the HTML panel's are never kept).
    fn keep(&self) {
        let Some(file) = &self.store else { return };
        let sessions: HashMap<String, Session> = self.sessions.locked().iter().filter(|(_, s)| !s.legacy).map(|(k, s)| (k.clone(), s.clone())).collect();
        {
            let mut saved = self.saved.locked();
            saved.clear();
            saved.extend(sessions.iter().map(|(k, s)| (k.clone(), s.last)));
        }
        let kept = Kept { sessions, devices: self.devices.locked().clone() };
        if let Err(e) = crate::store::write(file, &serde_json::to_value(&kept).unwrap_or_default()) {
            tracing::warn!("[panel] the staff sessions could not be kept: {e}");
        }
    }

    /// Trusts this browser for 30 days after a right code: the new device cookie (the one it brought, if any, replaced).
    pub(crate) fn trust(&self, brought: &str, user_id: u32, credential: String) -> String {
        let token = crate::logins::new_token();
        let now = crate::logins::now();
        {
            let mut devices = self.devices.locked();
            devices.retain(|_, d| d.expires > now);
            if !brought.is_empty() { devices.remove(&crate::logins::digest(brought)); }
            let mut mine: Vec<(String, i64)> = devices.iter().filter(|(_, d)| d.user_id == user_id).map(|(k, d)| (k.clone(), d.expires)).collect();
            mine.sort_by_key(|(_, expires)| *expires);
            for (key, _) in mine.iter().take((mine.len() + 1).saturating_sub(DEVICES_PER_ACCOUNT)) { devices.remove(key); }
            devices.insert(crate::logins::digest(&token), Device { user_id, credential, expires: now + TRUSTED });
        }
        self.keep();
        token
    }

    /// Whether `cookie` is a device this account trusts in its present credential state (a new password, a reset or
    /// "sign out everywhere" since: no).
    pub(crate) fn trusted(&self, cookie: &str, user_id: u32, credential: &str) -> bool {
        if cookie.is_empty() { return false }
        let now = crate::logins::now();
        self.devices.locked().get(&crate::logins::digest(cookie)).is_some_and(|d| d.user_id == user_id && d.credential == credential && d.expires > now)
    }

    pub(crate) fn policy(&self) -> crate::staff_mfa::StaffMfaPolicy { self.policy }

    /// Signs `user_id` in: the new session's cookie value.
    fn open(&self, user_id: u32, user: &str, credential: String, opening: Opening) -> String {
        let token = crate::logins::new_token();
        let now = crate::logins::now();
        let mut sessions = self.sessions.locked();
        sessions.retain(|_, s| alive(s, now));
        sessions.insert(crate::logins::digest(&token), Session { user_id, user: user.into(), credential, csrf: crate::logins::new_token(), started: now, last: now, flash: None,
            mfa_at: opening.mfa_at, limited: opening.limited, legacy: opening.legacy });
        drop(sessions);
        if !opening.legacy { self.keep() }
        token
    }

    /// Signs the account in as the staff dashboard does, after its password (and code, if it has an authenticator).
    pub(crate) fn open_staff(&self, user_id: u32, user: &str, credential: String, opening: Opening, api: &Api) -> Option<(String, Viewer)> {
        let token = self.open(user_id, user, credential, opening);
        let viewer = self.view_as(&crate::logins::digest(&token), api, opening.legacy)?.0;
        Some((token, viewer))
    }

    /// A session carries on after the account's own change (enrolling) moved its credential: the other sessions end.
    pub(crate) fn rebind(&self, cookie: &str, api: &Api, mfa_at: Option<i64>) -> Option<Viewer> {
        let key = crate::logins::digest(cookie);
        {
            let d = api.accounts.locked();
            let mut sessions = self.sessions.locked();
            let s = sessions.get_mut(&key)?;
            let login = d.login_by_id(s.user_id)?;
            s.credential = credential(login);
            s.limited = false;
            if mfa_at.is_some() { s.mfa_at = mfa_at }
            let (user_id, kept) = (s.user_id, key.clone());
            sessions.retain(|k, other| *k == kept || other.user_id != user_id || other.credential == credential(login));
        }
        self.keep();
        self.view(&key, api).map(|(v, _)| v)
    }

    /// For tests: makes the session's last second-factor check `secs` older.
    #[doc(hidden)]
    pub fn backdate_mfa(&self, cookie: &str, secs: i64) {
        if let Some(s) = self.sessions.locked().get_mut(&crate::logins::digest(cookie)) { s.mfa_at = s.mfa_at.map(|t| t - secs) }
    }

    /// For tests: makes the session `secs` older (its start and its last request).
    #[doc(hidden)]
    pub fn backdate_session(&self, cookie: &str, secs: i64) {
        if let Some(s) = self.sessions.locked().get_mut(&crate::logins::digest(cookie)) { s.started -= secs; s.last -= secs }
    }

    /// For tests: the second factor was just checked in this session.
    #[doc(hidden)]
    pub fn stamp_for_tests(&self, cookie: &str) { self.stamp_mfa(cookie) }

    /// The second factor was just checked in this session.
    pub(crate) fn stamp_mfa(&self, cookie: &str) {
        if let Some(s) = self.sessions.locked().get_mut(&crate::logins::digest(cookie)) { s.mfa_at = Some(crate::logins::now()) }
        self.keep();
    }

    /// The account and credential state a challenge was issued for, while it is still open.
    pub(crate) fn challenge_of(&self, token: &str) -> Option<(u32, String)> {
        let now = crate::logins::now();
        self.challenges.locked().get(&crate::logins::digest(token)).filter(|c| c.expires > now).map(|c| (c.user_id, c.credential.clone()))
    }

    /// A wrong code: the fifth ends the challenge, and the password must be entered again.
    pub(crate) fn challenge_missed(&self, token: &str) {
        let key = crate::logins::digest(token);
        let mut held = self.challenges.locked();
        if let Some(c) = held.get_mut(&key) { c.misses += 1; if c.misses >= CHALLENGE_MISSES { held.remove(&key); } }
    }

    pub(crate) fn challenge_done(&self, token: &str) { self.challenges.locked().remove(&crate::logins::digest(token)); }

    /// Holds a password that was right until its code comes: the challenge's token.
    pub(crate) fn challenge(&self, user_id: u32, credential: String) -> String {
        let token = crate::logins::new_token();
        let now = crate::logins::now();
        let mut held = self.challenges.locked();
        held.retain(|_, c| c.expires > now);
        if held.len() >= CHALLENGES_MAX
            && let Some(oldest) = held.iter().min_by_key(|(_, c)| c.expires).map(|(k, _)| k.clone()) { held.remove(&oldest); }
        held.insert(crate::logins::digest(&token), Challenge { user_id, credential, expires: now + CHALLENGE_TTL, misses: 0 });
        token
    }

    /// The loopback HTML panel's view of a session.
    fn view(&self, key: &str, api: &Api) -> Option<(Viewer, Option<(bool, String)>)> {
        self.view_as(key, api, true)
    }

    /// `legacy`: the loopback HTML panel asks (it refuses an enrollment-only session); the staff API refuses what the
    /// HTML panel's password form opened.
    fn view_as(&self, key: &str, api: &Api, legacy: bool) -> Option<(Viewer, Option<(bool, String)>)> {
        let now = crate::logins::now();
        let mut sessions = self.sessions.locked();
        let s = sessions.get_mut(key)?;
        if !alive(s, now) { sessions.remove(key); drop(sessions); self.keep(); return None }
        if s.legacy != legacy && (legacy && s.limited || !legacy && s.legacy) { return None }
        let d = api.accounts.locked();
        let login = d.login_by_id(s.user_id).filter(|l| l.staff() && l.refusal(now).is_none()
            && l.user.eq_ignore_ascii_case(&s.user) && credential(l) == s.credential);
        let Some(login) = login else { drop(d); sessions.remove(key); drop(sessions); self.keep(); return None };
        s.last = now;
        let (idle, longest) = lifetime(s.legacy);
        let mfa = login.mfa.as_ref().filter(|m| m.active());
        let seen = (Viewer { user_id: s.user_id, user: login.user.clone(), role: login.role, csrf: s.csrf.clone(),
            authenticated_at:s.started, expires: (now + idle).min(s.started + longest),
            mfa_enabled: mfa.is_some(), limited: s.limited, mfa_at: s.mfa_at, recovery_left: mfa.map_or(0, |m| m.recovery.len() as u32), policy: self.policy },
            s.flash.take());
        let write = !s.legacy && self.store.is_some() && self.saved.locked().get(key).is_none_or(|at| now - at >= SAVE_EVERY);
        drop(d);
        drop(sessions);
        if write { self.keep() }
        Some(seen)
    }

    /// The staff JSON API's view of a session cookie.
    pub(crate) fn session(&self, cookie: &str, api: &Api) -> Option<Viewer> {
        self.view_as(&crate::logins::digest(cookie), api, false).map(|(viewer, _)| viewer)
    }

    pub(crate) fn close(&self, cookie: &str) { self.sessions.locked().remove(&crate::logins::digest(cookie)); self.keep() }

    fn flash(&self, key: &str, ok: bool, message: impl Into<String>) {
        if let Some(s) = self.sessions.locked().get_mut(key) { s.flash = Some((ok, message.into())) }
    }
}

/// The panel's answer to `raw` (a whole HTTP request) from `peer`, if it is one of its paths.
pub async fn handle(raw: &str, peer: IpAddr, panel: &Panel, api: &Api) -> Option<Response> {
    let r = Request::parse(raw);
    let rest = r.path.strip_prefix(PREFIX)?;
    if !rest.is_empty() && !rest.starts_with('/') { return None }
    if !peer.is_loopback() { return Some(refused("403 Forbidden", "The admin panel answers this PC only.")) }
    if !r.local_host() { return Some(refused("403 Forbidden", "Open the panel at http://localhost (through the SSH tunnel on a server).")) }
    let rest = if rest.is_empty() { "/" } else { rest };
    match (r.method.as_str(), rest) {
        ("GET", "/panel.css") => return Some(answer("200 OK", "text/css; charset=utf-8", CSS.as_bytes().to_vec(), vec![])),
        ("GET", "/panel.js") => return Some(answer("200 OK", "text/javascript; charset=utf-8", JS.as_bytes().to_vec(), vec![])),
        ("GET", "/login") => return Some(login_page(None, "")),
        ("POST", "/login") => return Some(sign_in(&r, peer, panel, api).await),
        _ => {}
    }
    // Everything else needs a session of a staff account in good standing.
    let key = r.cookie().map(crate::logins::digest);
    let viewer = key.as_ref().and_then(|key| panel.view(key, api));
    let Some((viewer, flash)) = viewer else {
        return Some(if r.method == "GET" { redirect(&format!("{PREFIX}/login"), vec![]) } else { refused("403 Forbidden", "Your session has ended: sign in again.") });
    };
    let key = key.unwrap_or_default();
    if r.method == "POST" {
        if !r.same_origin() || !crate::admin::same(r.field("csrf"), &viewer.csrf) {
            tracing::warn!("[panel] {} refused: not from the panel's own page ({})", r.path, r.whence());
            return Some(refused("403 Forbidden", "This form didn't come from the panel's own page. Reload the page and try again."));
        }
        return Some(post(rest, &r, &viewer, &key, panel, api));
    }
    if r.method != "GET" { return Some(refused("405 Method Not Allowed", "Use the panel's pages.")) }
    if rest == "/backups/download" { return Some(download(&r, &viewer, api)) }
    let body = match rest {
        "/" => dashboard(&viewer, api),
        "/accounts" => accounts(&r, api),
        "/account" => account(&r, &viewer, api),
        "/invites" => invites(&viewer, api),
        "/news" => news(&viewer, api),
        "/settings" => settings(&viewer, api),
        "/moderation" => moderation(api),
        "/audit" => audit(api),
        "/backups" => backups(&viewer, api),
        "/logs" => logs(&r, api),
        _ => return Some(answer("404 Not Found", "text/html; charset=utf-8", page_shell("Not found", "<main class=\"narrow\"><h1>Not found</h1></main>").into_bytes(), vec![])),
    };
    let title = PAGES.iter().find(|(p, _)| *p == rest).map_or(if rest == "/account" { "Account" } else { "" }, |(_, t)| t);
    Some(answer("200 OK", "text/html; charset=utf-8", layout(title, rest, &viewer, flash, &body).into_bytes(), vec![]))
}

fn layout(title: &str, at: &str, viewer: &Viewer, flash: Option<(bool, String)>, body: &str) -> String {
    let menu: String = PAGES.iter().map(|(path, name)| {
        let current = if *path == at || (at == "/account" && *path == "/accounts") { " aria-current=\"page\"" } else { "" };
        format!("<a href=\"{PREFIX}{path}\"{current}>{}</a>", esc(name))
    }).collect();
    let flash = flash.map_or(String::new(), |(ok, m)| format!("<p class=\"flash {}\" role=\"status\">{}</p>", if ok { "ok" } else { "error" }, esc(&m)));
    let role = if viewer.admin() { "admin" } else { "moderator" };
    page_shell(title, &format!("<header><span class=\"brand\">YO3 Revival · admin</span><nav>{menu}</nav>\
<form method=\"post\" action=\"{PREFIX}/logout\" class=\"who\">{}<span>{} ({role})</span><button>Sign out</button></form></header>\
<main><h1>{}</h1>{flash}{body}</main>", viewer.token(), esc(&viewer.user), esc(title)))
}

fn login_page(error: Option<&str>, user: &str) -> Response {
    let error = error.map_or(String::new(), |e| format!("<p class=\"flash error\" role=\"alert\">{}</p>", esc(e)));
    let body = format!("<main class=\"narrow\"><h1>YO3 Revival admin</h1>{error}<form method=\"post\" action=\"{PREFIX}/login\" class=\"stack\">\
<label>User ID <input name=\"user\" autocomplete=\"username\" required value=\"{}\" autofocus></label>\
<label>Password <input name=\"password\" type=\"password\" autocomplete=\"current-password\" required></label>\
<label>Authenticator or recovery code (if the account has one) <input name=\"code\" autocomplete=\"one-time-code\"></label>\
<button>Sign in</button></form><p class=\"muted\">An admin or moderator account, with a password. On a server run on its own: \
<code>yo3-server set-role USER admin</code>.</p></main>", esc(user));
    answer(if error.is_empty() { "200 OK" } else { "401 Unauthorized" }, "text/html; charset=utf-8", page_shell("Sign in", &body).into_bytes(), vec![])
}

/// One text for every refused sign-in: an unknown User ID, a wrong password and a player's account look the same.
const WRONG: &str = "Wrong User ID or password, or this account can't use the admin panel.";

async fn sign_in(r: &Request, peer: IpAddr, panel: &Panel, api: &Api) -> Response {
    if !r.same_origin() {
        tracing::warn!("[panel] a sign-in was refused: not from the panel's own page ({})", r.whence());
        return refused("403 Forbidden", "Sign in from the panel's own page.");
    }
    match authenticate(r.field("user"), r.form.get("password").cloned().unwrap_or_default(), r.field("code"), peer, panel, api).await {
        Ok((token, _)) => redirect(&format!("{PREFIX}/"), vec![("Set-Cookie", session_cookie_for(&token, false, true))]),
        Err(SignInError::Throttled(wait)) => login_page(Some(&format!("Too many tries: wait {wait} seconds and try again.")), r.field("user")),
        Err(SignInError::Wrong) => login_page(Some(WRONG), r.field("user")),
        Err(SignInError::CodeNeeded) => login_page(Some("This account has an authenticator: type its code (or a recovery code) too."), r.field("user")),
    }
}

/// Password or recovery changes invalidate existing staff cookies as well as devices.
pub(crate) fn credential_of(login: &crate::logins::Login) -> String { credential(login) }
fn credential(login: &crate::logins::Login) -> String { crate::logins::digest(&format!("{}:{}:{}", login.password, login.recovery, login.staff_epoch)) }

pub(crate) enum SignInError { Wrong, Throttled(u64), CodeNeeded }

/// The session cookie: the staff dashboard's lasts as long as its session may (`legacy`: the HTML panel's).
pub(crate) fn session_cookie(token: &str, clear: bool) -> String { session_cookie_for(token, clear, false) }

fn session_cookie_for(token: &str, clear: bool, legacy: bool) -> String {
    format!("{COOKIE}={token}; Path={PREFIX}; HttpOnly; Secure; SameSite=Strict; Max-Age={}", if clear { 0 } else { lifetime(legacy).1 })
}

/// The trusted device's cookie, for 30 days.
pub(crate) fn device_cookie(token: &str) -> String {
    format!("{DEVICE_COOKIE}={token}; Path={PREFIX}; HttpOnly; Secure; SameSite=Strict; Max-Age={TRUSTED}")
}

/// Whether a session is still open at `now`: within its idle time and its longest, and an enrollment-only one within its
/// own short time.
fn alive(s: &Session, now: i64) -> bool {
    let (idle, longest) = lifetime(s.legacy);
    now - s.last < idle && now - s.started < longest && !(s.limited && now - s.started >= LIMITED)
}

/// The first factor, for the dashboard and the HTML panel: a staff account's password, throttled. Never trust a role
/// snapshot captured before password verification.
pub(crate) async fn verify_password(user: &str, password: String, peer: IpAddr, panel: &Panel, api: &Api) -> Result<(u32, crate::logins::Login), SignInError> {
    let found = api.accounts.locked().login_of(user);
    let from = crate::logins::Origin::new(peer, found.as_ref().is_some_and(|(id, _)| api.accounts.locked().plays_from(*id, peer)));
    {
        let limits = api.settings.now().limits;
        let mut throttle = panel.throttle.locked();
        throttle.set_limits(limits);
        let at = Instant::now();
        let wait = throttle.address(peer, at).err().or_else(|| throttle.user_wait(user, from, at));
        if let Some(wait) = wait { return Err(SignInError::Throttled(wait.as_secs().max(1))) }
    }
    let hash = found.as_ref().map(|(_, l)| l.password.clone()).filter(|h| !h.is_empty());
    let matched = crate::logins::verify_password(password, hash).await;
    let current = api.accounts.locked().login_of(user);
    let now = crate::logins::now();
    let valid = current.filter(|(_, l)| matched && l.staff() && l.refusal(now).is_none()
        && found.as_ref().is_some_and(|(_, old)| credential(old) == credential(l)));
    let Some(valid) = valid else {
        panel.throttle.locked().failed(user, from, Instant::now());
        tracing::warn!("[panel] a sign-in was refused");
        return Err(SignInError::Wrong)
    };
    panel.throttle.locked().succeeded(user, from);
    Ok(valid)
}

/// What the dashboard's password step leads to.
pub(crate) enum Next {
    /// The account has an authenticator: this challenge token awaits its code (no session yet).
    Code(String),
    /// A session: with the authenticator not yet enrolled it may only enroll (`limited`).
    Session(String, Viewer),
}

/// The dashboard's sign-in: password, then either a code to come or (an account with no authenticator) a limited
/// enrollment session, or under the Optional policy a password-only one.
/// `device`: the trusted device cookie the browser brought (empty: none); on a device the account trusts, the password
/// alone opens a full session (the riskiest operations still ask for a fresh code).
pub(crate) async fn begin_sign_in(user: &str, password: String, device: &str, peer: IpAddr, panel: &Panel, api: &Api) -> Result<Next, SignInError> {
    let (user_id, login) = verify_password(user, password, peer, panel, api).await?;
    if login.mfa.as_ref().is_some_and(|m| m.active()) {
        if panel.trusted(device, user_id, &credential(&login)) {
            let (token, viewer) = panel.open_staff(user_id, &login.user, credential(&login), Opening::default(), api).ok_or(SignInError::Wrong)?;
            tracing::info!("[panel] {} signed in on a trusted device", login.user);
            api.note(&login.user, "dashboard", "staff-sign-in-trusted-device", &login.user);
            return Ok(Next::Session(token, viewer));
        }
        return Ok(Next::Code(panel.challenge(user_id, credential(&login))))
    }
    let limited = panel.policy() == crate::staff_mfa::StaffMfaPolicy::Required;
    let (token, viewer) = panel.open_staff(user_id, &login.user, credential(&login), Opening { limited, ..Opening::default() }, api).ok_or(SignInError::Wrong)?;
    tracing::info!("[panel] {} signed in{}", login.user, if limited { " (enrollment only)" } else { "" });
    api.note(&login.user, "dashboard", if limited { "staff-sign-in-enrollment-only" } else { "staff-sign-in" }, &login.user);
    Ok(Next::Session(token, viewer))
}

/// Shared by the existing forms: the loopback HTML panel. An account with an authenticator also gives its code.
pub(crate) async fn authenticate(user: &str, password: String, code: &str, peer: IpAddr, panel: &Panel, api: &Api) -> Result<(String, Viewer), SignInError> {
    let (user_id, login) = verify_password(user, password, peer, panel, api).await?;
    let mut mfa_at = None;
    if login.mfa.as_ref().is_some_and(|m| m.active()) {
        if code.is_empty() { return Err(SignInError::CodeNeeded) }
        match panel.use_code(api, user_id, peer, code) {
            Ok(_) => mfa_at = Some(crate::logins::now()),
            Err(crate::staff_mfa::CodeError::Throttled(wait)) => return Err(SignInError::Throttled(wait)),
            Err(_) => return Err(SignInError::Wrong),
        }
    }
    // A code that moved the credential (it did not) or a change since the password check: look again.
    let current = api.accounts.locked().login_by_id(user_id).cloned().ok_or(SignInError::Wrong)?;
    let (token, viewer) = panel.open_staff(user_id, &current.user, credential(&current), Opening { mfa_at, legacy: true, ..Opening::default() }, api).ok_or(SignInError::Wrong)?;
    tracing::info!("[panel] {} signed in", login.user);
    api.note(&login.user, ORIGIN, "panel-sign-in", &login.user);
    Ok((token, viewer))
}

/// Runs `op` as the viewer: its result, or why not.
fn run(api: &Api, viewer: &Viewer, op: &Op) -> Result<Value, String> { api.apply_as(op, &viewer.user, ORIGIN, Some(viewer.role)) }

/// What an operation's result says to the host.
fn said(result: &Value) -> String {
    result["message"].as_str().map(str::to_string).unwrap_or_else(|| "Done.".into())
}

fn number(text: &str) -> Result<Option<u32>, String> {
    if text.is_empty() { return Ok(None) }
    text.parse().map(Some).map_err(|_| format!("{text:?} is not a whole number"))
}

/// A form post: one operation, then back to the page it came from with what happened.
fn post(at: &str, r: &Request, viewer: &Viewer, key: &str, panel: &Panel, api: &Api) -> Response {
    if at == "/logout" {
        panel.sessions.locked().remove(key);
        return redirect(&format!("{PREFIX}/login"), vec![("Set-Cookie", format!("{COOKIE}=; Path={PREFIX}; HttpOnly; Secure; SameSite=Strict; Max-Age=0"))]);
    }
    let back = |page: &str| format!("{PREFIX}{page}");
    let (page, outcome): (String, Result<String, String>) = match at {
        "/account" => {
            let mut return_to_list = false;
            let who = r.field("who").to_string();
            let reason = r.field("reason").to_string();
            let op = (|| Ok::<Op, String>(match r.field("action") {
                "kick" => Op::Kick { who: who.clone() },
                "sign-out" => Op::SignOut { who: who.clone() },
                "ban" => Op::Ban { who: who.clone(), reason, days: number(r.field("days"))? },
                "restrict" => Op::Restrict { who: who.clone(), reason, days: number(r.field("days"))? },
                "lift" => Op::Lift { who: who.clone() },
                "mute" => Op::Mute { who: who.clone(), reason, minutes: number(r.field("minutes"))? },
                "unmute" => Op::Unmute { who: who.clone() },
                "reset-code" => Op::ResetCode { user: who.clone(), code: r.field("access_code").to_string().into() },
                "rename" => Op::Rename { old: r.field("old").into(), new: r.field("new").into() },
                "give-bp" => Op::GiveBp { who: who.clone(), amount: number(r.field("amount"))?.ok_or("give how many BP?")? },
                "set-role" => Op::SetRole { user: who.clone(), role: r.field("role").into() },
                "give-cards" => Op::GiveCards { player: r.field("player").into(), card: r.field("card").into(), art: number(r.field("art"))?,
                    count: number(r.field("count"))? },
                "give-recipe" => Op::GiveRecipe { player: r.field("player").into(), deck: r.field("deck").into(), cards: r.field("cards") == "on" },
                "set-country" => Op::SetCountry { who: who.clone(), code: r.field("code").into() },
                "delete-account" => {
                    // The User ID typed out (a key account's number), so no slip of the mouse deletes an account (#39).
                    let a = run(api, viewer, &Op::Account { who: who.clone() })?;
                    let typed = r.field("confirm").trim().trim_start_matches('#');
                    let matches = a["login"].as_str().map_or_else(|| a["user_id"].as_u64().is_some_and(|id| typed == id.to_string()), |user| typed.eq_ignore_ascii_case(user));
                    if !matches { return Err("type the User ID (a key account's number) to confirm".into()) }
                    Op::DeleteAccount { who: who.clone() }
                }
                other => return Err(format!("unknown action {other:?}")),
            }))();
            let outcome = op.and_then(|op| api.apply_request(&op, &viewer.user, ORIGIN, Some(viewer.role), r.field("request_id")).map(|v| said(&v)));
            // A renamed player's page is under its new name.
            let shown = if r.field("action") == "rename" && outcome.is_ok() && who.eq_ignore_ascii_case(r.field("old")) { r.field("new").to_string() } else { who.clone() };
            // A deleted account has no page any more: back to the list.
            if r.field("action") == "delete-account" && outcome.is_ok() { return_to_list = true }
            if return_to_list { (back("/accounts"), outcome) } else { (format!("{}?who={}", back("/account"), encode(&shown)), outcome) }
        }
        "/invites" => {
            let outcome = match r.field("action") {
                "invite" => number(r.field("uses")).and_then(|uses| Ok((uses, number(r.field("days"))?)))
                    .and_then(|(uses, days)| api.apply_request(&Op::Invite { uses, days }, &viewer.user, ORIGIN, Some(viewer.role), r.field("request_id"))).map(|v| said(&v)),
                "add-code" => number(r.field("bp")).and_then(|bp| Ok((bp.ok_or("how many BP?")?, number(r.field("uses"))?)))
                    .and_then(|(bp, uses)| api.apply_request(&Op::AddCode { code: r.field("code").into(), bp, uses },
                        &viewer.user, ORIGIN, Some(viewer.role), r.field("request_id"))).map(|v| said(&v)),
                "remove-code" => api.apply_request(&Op::RemoveCode { code: r.field("code").into() },
                    &viewer.user, ORIGIN, Some(viewer.role), r.field("request_id")).map(|v| said(&v)),
                other => Err(format!("unknown action {other:?}")),
            };
            (back("/invites"), outcome)
        }
        "/news" => {
            let outcome = match r.field("action") {
                "news" => {
                    let entries: Vec<Value> = (0..10).filter_map(|i| {
                        let (title, body) = (r.field(&format!("title{i}")), r.field(&format!("body{i}")));
                        (!title.is_empty() || !body.is_empty()).then(|| json!({ "title": title, "body": body }))
                    }).collect();
                    api.apply_request(&Op::Set { name: "news".into(), value: Value::Array(entries).to_string() }, &viewer.user, ORIGIN, Some(viewer.role), r.field("request_id")).map(|v| said(&v))
                }
                "maintenance" => number(r.field("minutes")).and_then(|minutes| {
                    let message = Some(r.field("message").to_string()).filter(|m| !m.is_empty());
                    api.apply_request(&Op::Maintenance { minutes: Some(minutes.ok_or("in how many minutes? (0: now)")?), message, off: false }, &viewer.user, ORIGIN, Some(viewer.role), r.field("request_id"))
                }).map(|v| said(&v)),
                "maintenance-off" => api.apply_request(&Op::Maintenance { minutes: None, message: None, off: true }, &viewer.user, ORIGIN, Some(viewer.role), r.field("request_id")).map(|v| said(&v)),
                other => Err(format!("unknown action {other:?}")),
            };
            (back("/news"), outcome)
        }
        "/settings" => {
            let name = r.field("name").to_string();
            let op = if r.field("action") == "reset" { Op::Reset { name } } else { Op::Set { name, value: r.field("value").into() } };
            (back("/settings"), api.apply_request(&op, &viewer.user, ORIGIN, Some(viewer.role), r.field("request_id")).map(|v| said(&v)))
        }
        "/backups" => (back("/backups"), api.apply_request(&Op::BackUp,&viewer.user,ORIGIN,Some(viewer.role),r.field("request_id")).map(|v| said(&v))),
        _ => return refused("404 Not Found", "No such form."),
    };
    match &outcome {
        Ok(m) => panel.flash(key, true, m.clone()),
        Err(e) => panel.flash(key, false, format!("Not done: {e}")),
    }
    redirect(&page, vec![])
}

fn ago(seconds: u64) -> String {
    match seconds {
        s if s < 120 => format!("{s} s"),
        s if s < 7200 => format!("{} min", s / 60),
        s if s < 172_800 => format!("{} h", s / 3600),
        s => format!("{} days", s / 86_400),
    }
}

fn bytes(n: u64) -> String {
    if n >= 1 << 30 { format!("{:.1} GB", n as f64 / f64::from(1u32 << 30)) } else if n >= 1 << 20 { format!("{:.1} MB", n as f64 / f64::from(1u32 << 20)) } else { format!("{:.0} KB", n as f64 / 1024.0) }
}

fn failed(e: &str) -> String { format!("<p class=\"flash error\">{}</p>", esc(e)) }

fn dashboard(viewer: &Viewer, api: &Api) -> String {
    let s = match run(api, viewer, &Op::Status) { Ok(s) => s, Err(e) => return failed(&e) };
    let tile = |label: &str, value: String, warn: bool| format!("<div class=\"tile{}\"><span>{}</span><strong>{}</strong></div>", if warn { " warn" } else { "" }, esc(label), esc(&value));
    let backup_age = s["backup_age_seconds"].as_u64();
    let backup_stale = backup_age.is_none_or(|a| a > 2 * 3600);
    let mut out = String::from("<section class=\"tiles\">");
    out += &tile("Players online", text(&s["online"]), false);
    out += &tile("Duels", text(&s["duels"]), false);
    out += &tile("Rules engines", text(&s["engines"]), false);
    out += &tile("Memory", s["memory_bytes"].as_u64().map_or("unknown".into(), bytes), false);
    out += &tile("Uptime", s["uptime_seconds"].as_u64().map_or("-".into(), ago), false);
    out += &tile("Version", text(&s["release"]), false);
    out += &tile("Last backup", backup_age.map_or("none yet".into(), |a| format!("{} ago", ago(a))), backup_stale);
    out += &tile("Saving", if s["saving"] == true { "OK".into() } else { "FAILING".into() }, s["saving"] != true);
    out += "</section>";
    if let Some(problem) = s["engine_problem"].as_str() { out += &failed(&format!("Duels won't work: {problem}")) }
    out += &format!("<p class=\"muted\">Players connect on {}.</p>", esc(&text(&s["listen"])));
    out += "<h2>Online now</h2>";
    let players = s["players"].as_array().cloned().unwrap_or_default();
    if players.is_empty() { out += "<p class=\"muted\">Nobody is online.</p>" } else {
        out += "<table><thead><tr><th>Player</th><th>Duelling</th></tr></thead><tbody>";
        for p in players {
            out += &format!("<tr><td><a href=\"{PREFIX}/account?who={}\">{}</a></td><td>{}</td></tr>", encode(&text(&p["name"])), esc(&text(&p["name"])), if p["duelling"] == true { "yes" } else { "" });
        }
        out += "</tbody></table>";
    }
    out += &format!("<h2>Recent problems</h2>{}", log_table(s["recent_problems"].as_array().map(Vec::as_slice).unwrap_or_default(), "No warnings or errors since the server started."));
    out += &format!("<p><a href=\"{PREFIX}/logs\">All logs</a></p>");
    out
}

fn log_table(lines: &[Value], empty: &str) -> String {
    if lines.is_empty() { return format!("<p class=\"muted\">{}</p>", esc(empty)) }
    let rows: String = lines.iter().map(|l| format!("<li class=\"log {}\">{}</li>", esc(&text(&l["level"]).to_ascii_lowercase()), esc(&text(&l["text"])))).collect();
    format!("<ul class=\"logs\">{rows}</ul>")
}

fn standing_badge(a: &Value) -> String {
    let mut out = String::new();
    match a["standing"].as_str() {
        Some("banned") => out += "<span class=\"badge bad\">banned</span>",
        Some("restricted") => out += "<span class=\"badge warn\">restricted</span>",
        _ => {}
    }
    if a["muted"] == true { out += "<span class=\"badge warn\">muted</span>" }
    out
}

fn accounts(r: &Request, api: &Api) -> String {
    let q = r.query.get("q").map_or("", |q| q.trim()).to_string();
    let all = match api.apply(&Op::Accounts, "") { Ok(v) => v.as_array().cloned().unwrap_or_default(), Err(e) => return failed(&e) };
    let needle = q.to_lowercase();
    let names = |a: &Value| a["players"].as_array().into_iter().flatten().map(|p| text(&p["name"])).collect::<Vec<_>>();
    let shown: Vec<&Value> = all.iter().filter(|a| needle.is_empty() || text(&a["login"]).to_lowercase().contains(&needle)
        || names(a).iter().any(|n| n.to_lowercase().contains(&needle)) || text(&a["user_id"]) == needle).collect();
    let mut out = format!("<form method=\"get\" action=\"{PREFIX}/accounts\" class=\"inline\"><label>Find <input name=\"q\" value=\"{}\" placeholder=\"User ID or player name\"></label><button>Search</button></form>", esc(&q));
    out += &format!("<p class=\"muted\">{} of {} accounts.</p>", shown.len(), all.len());
    out += "<table><thead><tr><th>Account</th><th>User ID</th><th>Players</th><th>Role</th><th>BP</th><th>Standing</th></tr></thead><tbody>";
    for a in shown.iter().take(500) {
        let who = a["login"].as_str().map(str::to_string).or_else(|| names(a).first().cloned()).unwrap_or_else(|| text(&a["user_id"]));
        let id = if a["login"].is_null() { if a["has_key"] == true { "<span class=\"muted\">key account</span>".to_string() } else { "-".into() } } else { esc(&text(&a["login"])) };
        out += &format!("<tr><td><a href=\"{PREFIX}/account?who={}\">#{}</a></td><td>{id}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            encode(&who), esc(&text(&a["user_id"])), esc(&names(a).join(", ")), esc(&text(&a["role"])), esc(&text(&a["bp"])), standing_badge(a));
    }
    out + "</tbody></table>"
}

fn account(r: &Request, viewer: &Viewer, api: &Api) -> String {
    let who = r.query.get("who").cloned().unwrap_or_default();
    let a = match run(api, viewer, &Op::Account { who: who.clone() }) { Ok(a) => a, Err(e) => return failed(&e) };
    let password = !a["login"].is_null();
    let name = if password { text(&a["login"]) } else { a["players"][0]["name"].as_str().unwrap_or(&who).to_string() };
    let standing = match a["standing"]["kind"].as_str() {
        Some("banned") | Some("restricted") => {
            let until = a["standing"]["until"].as_i64().and_then(|t| chrono::DateTime::from_timestamp(t, 0)).map_or("until lifted".into(), |t| format!("until {}", t.format("%Y-%m-%d %H:%M UTC")));
            format!("{} {until}: {}", text(&a["standing"]["kind"]), text(&a["standing"]["reason"]))
        }
        _ if password => "active".into(),
        _ => "a key account (no sign-in, standing or mute)".into(),
    };
    let muted = if a["muted"].is_null() { "no".to_string() } else {
        let until = a["muted"]["until"].as_i64().and_then(|t| chrono::DateTime::from_timestamp(t, 0)).map_or("until unmuted".into(), |t| format!("until {}", t.format("%Y-%m-%d %H:%M UTC")));
        format!("{until}: {}", text(&a["muted"]["reason"]))
    };
    let mut out = format!("<dl class=\"facts\"><dt>Account</dt><dd>#{}</dd><dt>User ID</dt><dd>{}</dd><dt>Role</dt><dd>{}</dd><dt>BP</dt><dd>{}</dd>\
<dt>Country</dt><dd>{}</dd><dt>Standing</dt><dd>{}</dd><dt>Muted</dt><dd>{}</dd><dt>Signed-in devices</dt><dd>{}</dd><dt>Reset code waiting</dt><dd>{}</dd></dl>",
        esc(&text(&a["user_id"])), if password { esc(&name) } else { "-".into() }, esc(&text(&a["role"])), esc(&text(&a["bp"])),
        esc(&Some(text(&a["country"])).filter(|c| !c.is_empty()).unwrap_or_else(|| "auto".into())), esc(&standing), esc(&muted),
        esc(&text(&a["devices"])), if a["reset_pending"] == true { "yes" } else { "no" });
    out += "<h2>Players</h2><table><thead><tr><th>Player</th><th>Level</th><th>Cards</th><th>Decks bought</th><th>Decks kept</th><th>Items</th><th>Won / lost / drawn</th><th>Online</th></tr></thead><tbody>";
    for p in a["players"].as_array().into_iter().flatten() {
        let record = p["record"].as_array().map_or("-".into(), |r| r.iter().map(text).collect::<Vec<_>>().join(" / "));
        out += &format!("<tr><td>{}</td><td>{}</td><td>{} ({} kinds)</td><td>{}</td><td>{}</td><td>{}</td><td>{record}</td><td>{}</td></tr>",
            esc(&text(&p["name"])), esc(&text(&p["level"])), esc(&text(&p["cards"])), esc(&text(&p["kinds"])), esc(&text(&p["decks"])),
            esc(&text(&p["uploaded_decks"])), esc(&text(&p["items"])), if p["online"] == true { "yes" } else { "" });
    }
    out += "</tbody></table><p class=\"muted\">Cards are those beyond the starting deck.</p>";
    let form = |action: &str, label: &str, fields: &str, confirm: Option<&str>, danger: bool| {
        let confirm = confirm.map_or(String::new(), |c| format!(" data-confirm=\"{}\"", esc(c)));
        format!("<form method=\"post\" action=\"{PREFIX}/account\" class=\"action\"{confirm}>{}<input type=\"hidden\" name=\"who\" value=\"{}\">\
<input type=\"hidden\" name=\"action\" value=\"{action}\">{fields}<button{}>{}</button></form>", viewer.token(), esc(&name), if danger { " class=\"danger\"" } else { "" }, esc(label))
    };
    let reason = "<label>Reason <input name=\"reason\" maxlength=\"200\"></label>";
    out += "<h2>Moderation</h2><div class=\"actions\">";
    out += &form("kick", "Disconnect", "", None, false);
    if password {
        out += &form("mute", "Mute", &format!("<label>Minutes <input name=\"minutes\" inputmode=\"numeric\" placeholder=\"until unmuted\"></label>{reason}"), None, false);
        out += &form("unmute", "Unmute", "", None, false);
        out += &form("restrict", "Restrict", &format!("<label>Days <input name=\"days\" inputmode=\"numeric\" placeholder=\"until lifted\"></label>{reason}"), None, false);
        out += &form("ban", "Ban", &format!("<label>Days <input name=\"days\" inputmode=\"numeric\" placeholder=\"until lifted\"></label>{reason}"), Some(&format!("Ban {name}? Their game is disconnected and every device signed out.")), true);
        out += &form("lift", "Lift ban or restriction", "", None, false);
        out += &form("sign-out", "Sign out everywhere", "", Some(&format!("Sign {name} out on every device?")), false);
        out += &form("reset-code", "Make a reset code", &format!("<input type=\"hidden\" name=\"access_code\" value=\"{}\">", crate::logins::new_code()), Some(&format!("Make a password reset code for {name}?")), false);
    }
    let players: String = a["players"].as_array().into_iter().flatten().map(|p| format!("<option>{}</option>", esc(&text(&p["name"])))).collect();
    if !players.is_empty() { out += &form("rename", "Rename", &format!("<label>Player <select name=\"old\">{players}</select></label><label>New name <input name=\"new\" required maxlength=\"16\"></label>"), None, false); }
    out += "</div>";
    if viewer.admin() {
        out += "<h2>Admin</h2><div class=\"actions\">";
        out += &form("give-bp", "Give BP", "<label>BP <input name=\"amount\" inputmode=\"numeric\" required></label>", None, false);
        out += &form("set-country", "Set country", "<label>Code <input name=\"code\" maxlength=\"4\" placeholder=\"auto\" required></label>", None, false);
        // Delete account (#39): the User ID typed out (a key account's number), then the browser's confirm.
        let id = if password { name.clone() } else { format!("#{}", text(&a["user_id"])) };
        out += &form("delete-account", "Delete account", &format!("<label>Type {} to confirm <input name=\"confirm\" required autocomplete=\"off\" maxlength=\"40\"></label>", esc(&id)),
            Some(&format!("Delete {name} for good? Its players, cards, decks, mail, friends, team and records go, and its game is disconnected. This can't be undone.")), true);
        // Cards no pack hands out, other artworks and deck recipes (#19): per player, so each form names one.
        if !players.is_empty() {
            let player = format!("<label>Player <select name=\"player\">{players}</select></label>");
            out += &form("give-cards", "Give cards", &format!("{player}<label>Card <input name=\"card\" required maxlength=\"80\" placeholder=\"name or Konami id\"></label>\
<label>Artwork <input name=\"art\" inputmode=\"numeric\" placeholder=\"1\"></label><label>Copies <input name=\"count\" inputmode=\"numeric\" placeholder=\"1\"></label>"),
                Some("Give these cards to the player chosen? The panel can't take them back."), false);
            let titles: String = run(api, viewer, &Op::Recipes).ok().and_then(|v| v["recipes"].as_array().cloned()).unwrap_or_default().iter()
                .map(|r| format!("<option value=\"{}\">{}</option>", esc(&text(&r["title"])), esc(&text(&r["id"])))).collect();
            out += &format!("<datalist id=\"recipes\">{titles}</datalist>");
            out += &form("give-recipe", "Give deck recipe", &format!("{player}<label>Deck <input name=\"deck\" list=\"recipes\" required maxlength=\"80\" placeholder=\"title or preset id\"></label>\
<label><input type=\"checkbox\" name=\"cards\"> with its cards</label>"), Some("Give this deck recipe to the player chosen? The panel can't take it back."), false);
        }
        if password {
            out += &form("set-role", "Set role", "<label>Role <select name=\"role\"><option>player</option><option>moderator</option><option>admin</option></select></label>",
                Some(&format!("Change {name}'s role?")), false);
        }
        out += "</div>";
    }
    out
}

fn invites(viewer: &Viewer, api: &Api) -> String {
    let mut out = String::new();
    let field = |label: &str, name: &str, hint: &str| format!("<label>{} <input name=\"{name}\" inputmode=\"numeric\" placeholder=\"{}\"></label>", esc(label), esc(hint));
    out += &format!("<h2>Invite codes</h2><p class=\"muted\">Players enter one when they make their account in the launcher (registration: invite).</p>\
<form method=\"post\" action=\"{PREFIX}/invites\" class=\"inline\">{}<input type=\"hidden\" name=\"action\" value=\"invite\">{}{}<button>Make an invite code</button></form>",
        viewer.token(), field("Sign-ups", "uses", "1"), field("Days", "days", "no end"));
    match run(api, viewer, &Op::Invites) {
        Err(e) => out += &failed(&e),
        Ok(v) => {
            let now = crate::logins::now();
            let list = v["invites"].as_array().cloned().unwrap_or_default();
            if list.is_empty() { out += "<p class=\"muted\">No invite codes yet.</p>" } else {
                out += "<table><thead><tr><th>Code</th><th>State</th><th>Sign-ups left</th><th>Ends</th><th>Issued by</th><th>Used by</th></tr></thead><tbody>";
                for i in list.iter().rev() {
                    let usable = i["uses"].as_u64() != Some(0) && i["expires"].as_i64().is_none_or(|t| t > now);
                    let ends = i["expires"].as_i64().and_then(|t| chrono::DateTime::from_timestamp(t, 0)).map_or("no end".into(), |t| t.format("%Y-%m-%d %H:%M UTC").to_string());
                    out += &format!("<tr><td><code>{}</code></td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{} account(s)</td></tr>", esc(&text(&i["code"])),
                        if usable { "usable" } else { "used up or ended" }, esc(&i["uses"].as_u64().map_or("unlimited".into(), |n| n.to_string())), esc(&ends),
                        esc(&text(&i["issued_by"])), i["used_by"].as_array().map_or(0, Vec::len));
                }
                out += "</tbody></table>";
            }
        }
    }
    out += "<h2>BOOSTERPASS codes</h2><p class=\"muted\">Players enter them in the game's Main Menu → BOOSTERPASS for BP, once per account.</p>";
    if viewer.admin() {
        out += &format!("<form method=\"post\" action=\"{PREFIX}/invites\" class=\"inline\">{}<input type=\"hidden\" name=\"action\" value=\"add-code\">\
<label>Code <input name=\"code\" placeholder=\"random\" maxlength=\"32\"></label>{}{}<button>Add a code</button></form>", viewer.token(), field("BP", "bp", "500"), field("Accounts", "uses", "any number"));
    }
    match run(api, viewer, &Op::Codes) {
        Err(e) => out += &failed(&e),
        Ok(v) => {
            let list = v.as_array().cloned().unwrap_or_default();
            if list.is_empty() { out += "<p class=\"muted\">No codes yet.</p>" } else {
                out += "<table><thead><tr><th>Code</th><th>BP</th><th>Claimed</th><th>Left</th><th></th></tr></thead><tbody>";
                for c in list {
                    let used = c["claims"].as_array().map_or(0, Vec::len) as u64;
                    let left = c["uses"].as_u64().map_or("unlimited".into(), |n| n.saturating_sub(used).to_string());
                    let remove = if viewer.admin() { format!("<form method=\"post\" action=\"{PREFIX}/invites\" data-confirm=\"Remove this code?\">{}<input type=\"hidden\" name=\"action\" value=\"remove-code\">\
<input type=\"hidden\" name=\"code\" value=\"{}\"><button class=\"danger small\">Remove</button></form>", viewer.token(), esc(&text(&c["code"]))) } else { String::new() };
                    out += &format!("<tr><td><code>{}</code></td><td>{}</td><td>{used}</td><td>{}</td><td>{remove}</td></tr>", esc(&text(&c["code"])), esc(&text(&c["bp"])), esc(&left));
                }
                out += "</tbody></table>";
            }
        }
    }
    out
}

/// A setting's value from the Settings operation's rows.
fn setting(rows: &[Value], name: &str) -> String {
    rows.iter().find(|r| r["name"] == name).map(|r| text(&r["value"])).unwrap_or_default()
}

fn news(viewer: &Viewer, api: &Api) -> String {
    let rows = match run(api, viewer, &Op::Settings) { Ok(v) => v["settings"].as_array().cloned().unwrap_or_default(), Err(e) => return failed(&e) };
    let entries: Vec<Value> = serde_json::from_str(&setting(&rows, "news")).unwrap_or_default();
    let disabled = if viewer.admin() { "" } else { " disabled" };
    let mut out = format!("<h2>The game's Information list</h2><p class=\"muted\">Up to ten entries; players online see a change at once.</p>\
<form method=\"post\" action=\"{PREFIX}/news\" class=\"stack\">{}<input type=\"hidden\" name=\"action\" value=\"news\"><fieldset{disabled}>", viewer.token());
    for i in 0..10 {
        let e = entries.get(i);
        if e.is_none() && i > entries.len() { break }
        out += &format!("<div class=\"entry\"><label>Title <input name=\"title{i}\" maxlength=\"128\" value=\"{}\"></label><label>Text <textarea name=\"body{i}\" maxlength=\"2048\" rows=\"3\">{}</textarea></label></div>",
            esc(&e.map(|e| text(&e["title"])).unwrap_or_default()), esc(&e.map(|e| text(&e["body"])).unwrap_or_default()));
    }
    out += "<button>Save the news</button></fieldset></form>";
    if !viewer.admin() { out += "<p class=\"muted\">Only an admin changes the news.</p>" }
    let at: i64 = setting(&rows, "maintenance-at").parse().unwrap_or(0);
    let now = crate::logins::now();
    let state = if at == 0 { "No maintenance is planned.".to_string() } else {
        let when = chrono::DateTime::from_timestamp(at, 0).map_or(String::new(), |t| t.format("%Y-%m-%d %H:%M UTC").to_string());
        if at > now { format!("Maintenance starts at {when}, in {}: the game counts down until then.", ago((at - now) as u64)) }
        else { format!("Maintenance since {when}: only admins and moderators can sign in.") }
    };
    out += &format!("<h2>Maintenance</h2><p>{}</p><p class=\"muted\">Message: {}</p>", esc(&state), esc(&setting(&rows, "maintenance-message")));
    out += &format!("<form method=\"post\" action=\"{PREFIX}/news\" class=\"inline\" data-confirm=\"Start the maintenance countdown?\">{}<input type=\"hidden\" name=\"action\" value=\"maintenance\"><fieldset{disabled}>\
<label>In minutes <input name=\"minutes\" inputmode=\"numeric\" required placeholder=\"0: now\"></label><label>Message <input name=\"message\" maxlength=\"200\" placeholder=\"keep the current one\"></label>\
<button>Plan maintenance</button></fieldset></form>", viewer.token());
    if at != 0 {
        out += &format!("<form method=\"post\" action=\"{PREFIX}/news\" class=\"inline\">{}<input type=\"hidden\" name=\"action\" value=\"maintenance-off\"><fieldset{disabled}><button>Call maintenance off</button></fieldset></form>", viewer.token());
    }
    out
}

fn settings(viewer: &Viewer, api: &Api) -> String {
    let rows = match run(api, viewer, &Op::Settings) { Ok(v) => v["settings"].as_array().cloned().unwrap_or_default(), Err(e) => return failed(&e) };
    let disabled = if viewer.admin() { "" } else { " disabled" };
    let mut out = String::from(if viewer.admin() { "<p class=\"muted\">Each change applies without a restart, as its row says, and goes in the audit log.</p>" }
        else { "<p class=\"muted\">Only an admin changes settings.</p>" });
    out += "<table class=\"settings\"><thead><tr><th>Setting</th><th>Value</th><th></th></tr></thead><tbody>";
    for row in rows {
        let name = text(&row["name"]);
        if ["news", "maintenance-at", "maintenance-message"].contains(&name.as_str()) {
            out += &format!("<tr><td><strong>{}</strong><br><span class=\"muted\">{}</span></td><td colspan=\"2\"><a href=\"{PREFIX}/news\">On the News and maintenance page</a></td></tr>", esc(&name), esc(&text(&row["help"])));
            continue;
        }
        let value = text(&row["value"]);
        let input = match row["choices"].as_array() {
            Some(choices) => format!("<select name=\"value\">{}</select>", choices.iter().map(|c| { let c = text(c); format!("<option{}>{}</option>", if c == value { " selected" } else { "" }, esc(&c)) }).collect::<String>()),
            None => format!("<input name=\"value\" value=\"{}\">", esc(&value)),
        };
        let state = if row["set"] == true { "set" } else { "default" };
        let reset = if row["set"] == true { format!("<form method=\"post\" action=\"{PREFIX}/settings\">{}<input type=\"hidden\" name=\"name\" value=\"{}\"><input type=\"hidden\" name=\"action\" value=\"reset\"><fieldset{disabled}><button class=\"small\">Default</button></fieldset></form>", viewer.token(), esc(&name)) } else { String::new() };
        out += &format!("<tr><td><strong>{}</strong> <span class=\"badge\">{state}</span><br><span class=\"muted\">{} (applies {})</span></td>\
<td><form method=\"post\" action=\"{PREFIX}/settings\" class=\"inline\">{}<input type=\"hidden\" name=\"name\" value=\"{}\"><fieldset{disabled}>{input}<button class=\"small\">Save</button></fieldset></form></td><td>{reset}</td></tr>",
            esc(&name), esc(&text(&row["help"])), esc(&text(&row["applies"])), viewer.token(), esc(&name));
    }
    out + "</tbody></table>"
}

const MODERATION_OPS: &[&str] = &["kick", "ban", "restrict", "lift", "mute", "unmute", "sign-out", "reset-code", "rename", "maintenance", "set-role"];

fn audit_table(rows: &[Value]) -> String {
    if rows.is_empty() { return "<p class=\"muted\">Nothing yet.</p>".into() }
    let mut out = String::from("<table><thead><tr><th>When (UTC)</th><th>Who</th><th>From</th><th>What</th><th>On</th><th>Change</th></tr></thead><tbody>");
    for r in rows {
        let value = |v: &Value| if v.is_null() { String::new() } else { v.to_string() };
        let change = if r["before"].is_null() && r["after"].is_null() { value(&r["detail"]) } else { format!("{} → {}", value(&r["before"]), value(&r["after"])) };
        out += &format!("<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td class=\"wrap\">{}</td></tr>", esc(&text(&r["at"]).replace('T', " ").replace('Z', "")),
            esc(&text(&r["actor"])), esc(&text(&r["origin"])), esc(&text(&r["op"])), esc(&text(&r["target"])), esc(&change));
    }
    out + "</tbody></table>"
}

fn moderation(api: &Api) -> String {
    let all = match api.apply(&Op::Accounts, "") { Ok(v) => v.as_array().cloned().unwrap_or_default(), Err(e) => return failed(&e) };
    let flagged: Vec<&Value> = all.iter().filter(|a| a["standing"].as_str().is_some_and(|s| s != "active") || a["muted"] == true).collect();
    let mut out = String::from("<h2>Banned, restricted or muted now</h2>");
    if flagged.is_empty() { out += "<p class=\"muted\">Nobody.</p>" } else {
        out += "<table><thead><tr><th>User ID</th><th>Players</th><th>Standing</th></tr></thead><tbody>";
        for a in flagged {
            let names: Vec<String> = a["players"].as_array().into_iter().flatten().map(|p| text(&p["name"])).collect();
            out += &format!("<tr><td><a href=\"{PREFIX}/account?who={}\">{}</a></td><td>{}</td><td>{}</td></tr>", encode(&text(&a["login"])), esc(&text(&a["login"])), esc(&names.join(", ")), standing_badge(a));
        }
        out += "</tbody></table>";
    }
    let rows = api.audit(500).unwrap_or_default();
    let rows: Vec<Value> = rows.into_iter().filter(|r| MODERATION_OPS.contains(&r.op.as_str())).take(50).map(|r| json!(r)).collect();
    out + "<h2>Recent moderation</h2>" + &audit_table(&rows)
}

fn audit(api: &Api) -> String {
    match api.audit(200) {
        Ok(rows) => format!("<p class=\"muted\">The newest 200 changes, from the panel, the command line and the API.</p>{}", audit_table(&rows.into_iter().map(|r| json!(r)).collect::<Vec<_>>())),
        Err(e) => failed(&e),
    }
}

fn backups(viewer: &Viewer, api: &Api) -> String {
    let list = match run(api, viewer, &Op::Backups) { Ok(v) => v["backups"].as_array().cloned().unwrap_or_default(), Err(e) => return failed(&e) };
    let mut out = String::from("<p class=\"muted\">The server backs its database up at start, every hour and at stop, and keeps the newest few. \
Copies off this machine are the host's job (see the hosting guide).</p>");
    if viewer.admin() {
        out += &format!("<form method=\"post\" action=\"{PREFIX}/backups\" class=\"inline\">{}<button>Back up now</button></form>", viewer.token());
    }
    if list.is_empty() { return out + "<p class=\"muted\">No backups yet.</p>" }
    out += "<table><thead><tr><th>Backup</th><th>Taken (UTC)</th><th>Size</th><th></th></tr></thead><tbody>";
    for b in list {
        let name = text(&b["name"]);
        let link = if viewer.admin() { format!("<a href=\"{PREFIX}/backups/download?name={}\" download>Download</a>", encode(&name)) } else { String::new() };
        out += &format!("<tr><td><code>{}</code></td><td>{}</td><td>{}</td><td>{link}</td></tr>", esc(&name), esc(&text(&b["at"]).replace('T', " ").replace('Z', "")),
            b["bytes"].as_u64().map_or(String::new(), bytes));
    }
    out + "</tbody></table>"
}

/// A backup's database file, for an admin; the download is in the audit log.
fn download(r: &Request, viewer: &Viewer, api: &Api) -> Response {
    if !viewer.admin() { return refused("403 Forbidden", "Only an admin downloads backups.") }
    if !viewer.fresh(){return refused("403 Forbidden","Sign out and sign in again before downloading a backup.")}
    let request=crate::api::backups::DownloadBackupRequest{name:r.query.get("name").cloned().unwrap_or_default()};
    match api.open_backup_download(&request,&crate::logins::new_token(),crate::api::Actor::Staff{user_id:viewer.user_id},ORIGIN) {
        Ok(mut snapshot)=>{
            // This legacy response buffers its body. The generated dashboard endpoint streams without this limit.
            if snapshot.bytes>64*1024*1024{return refused("413 Payload Too Large","Use the React dashboard or copy the snapshot through SSH for backups larger than 64 MB.")}
            let mut body=Vec::new();
            match std::io::Read::read_to_end(&mut snapshot.file,&mut body){
                Ok(_)=>answer("200 OK","application/vnd.sqlite3",body,vec![("Content-Disposition",format!("attachment; filename=\"{}\"",snapshot.filename))]),
                Err(_)=>refused("500 Internal Server Error","The snapshot could not be read. Check the server logs."),
            }
        }
        Err(e)=>refused(match e.code {crate::api::MutationErrorCode::NotFound=>"404 Not Found",crate::api::MutationErrorCode::Forbidden=>"403 Forbidden",crate::api::MutationErrorCode::InvalidRequest=>"400 Bad Request",_=>"503 Service Unavailable"},&e.message),
    }
}

fn logs(r: &Request, api: &Api) -> String {
    let problems = r.query.get("problems").is_some_and(|v| v == "1");
    let lines = api.apply(&Op::Logs { limit: Some(500), problems }, "").map(|v| v["lines"].as_array().cloned().unwrap_or_default());
    let filter = if problems { format!("<a href=\"{PREFIX}/logs\">Show everything</a>") } else { format!("<a href=\"{PREFIX}/logs?problems=1\">Only warnings and errors</a>") };
    match lines {
        Ok(lines) => format!("<p class=\"muted\">The newest 500 lines since the server started, newest first. The whole log is in the server's log folder. {filter}</p>{}",
            log_table(&lines, "No lines yet.")),
        Err(e) => failed(&e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensitive_downloads_require_a_sign_in_within_five_minutes_without_future_timestamps() {
        let now=crate::logins::now();
        let mut viewer=Viewer{user_id:1,user:"Admin".into(),role:Role::Admin,csrf:"csrf".into(),authenticated_at:now-299,expires:now+600,mfa_enabled:false,limited:false,mfa_at:None,recovery_left:0,policy:crate::staff_mfa::StaffMfaPolicy::Optional};
        assert!(viewer.fresh());viewer.authenticated_at=now-301;assert!(!viewer.fresh());viewer.authenticated_at=now+30;assert!(!viewer.fresh());
    }
    #[test]
    fn forms_are_decoded_and_html_escaped() {
        let f = form("a=1+2&b=%3Cscript%3E&c=%E2%9C%93&d=%zz&e");
        assert_eq!((f["a"].as_str(), f["b"].as_str(), f["c"].as_str(), f["d"].as_str(), f["e"].as_str()), ("1 2", "<script>", "✓", "%zz", ""));
        assert_eq!(esc("<a href=\"x\">'&'</a>"), "&lt;a href=&quot;x&quot;&gt;&#39;&amp;&#39;&lt;/a&gt;");
        assert_eq!(encode("Yugi Mutō&x"), "Yugi%20Mut%C5%8D%26x");
        assert_eq!(decode("%4"), "%4");
    }

    #[test]
    fn only_a_local_host_name_and_this_origin_pass() {
        let req = |headers: &str| Request::parse(&format!("POST /panel/x HTTP/1.1\r\n{headers}\r\n\r\n"));
        assert!(req("Host: localhost:8080").local_host());
        assert!(req("Host: 127.0.0.1").local_host());
        assert!(req("Host: [::1]:8080").local_host());
        assert!(!req("Host: evil.example:8080").local_host());
        assert!(!req("Host: localhost.evil.example").local_host());
        assert!(!req("").local_host());
        assert!(req("Host: localhost:8080\r\nOrigin: http://localhost:8080").same_origin());
        assert!(req("Host: localhost:8080\r\nSec-Fetch-Site: same-origin").same_origin());
        assert!(!req("Host: localhost:8080\r\nOrigin: http://evil.example").same_origin());
        assert!(!req("Host: localhost:8080\r\nOrigin: http://localhost:8080\r\nSec-Fetch-Site: cross-site").same_origin());
        assert!(!req("Host: localhost:8080").same_origin(), "neither header: not from a browser page of ours");
        assert!(!req("Host: localhost:8080\r\nOrigin: null").same_origin(), "a sandboxed or opaque page");
    }
}
