//! The language-model provider (#120, `model.rs`): set, clear, the models it lists and its test. Admins only: the model
//! list and the test make the server call an address staff type, so they are audited (the host, never the token), and
//! the saved token goes only to the saved URL.
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use utoipa::ToSchema;

use super::{Api, Op, mutation::{Actor, MutationError, MutationErrorCode, fingerprint, validate_id}};
use crate::lock::Locked;
use crate::logins::Role;
use crate::model::{self, JsonMode, Secret, Stored};
use crate::store::{self, AuditRow, Receipt};

/// How long the model list may take.
const MODELS_WAIT: Duration = Duration::from_secs(10);
/// How long each step of the test may take (a local model's first answer loads it).
const TEST_WAIT: Duration = Duration::from_secs(55);
/// The longest a test takes: its two steps (the model list, then the chat with its JSON fallbacks) and a margin. The
/// admin API's callers wait this long for it (a cold qwen3:4b on a CPU took over 30 s), within nginx's 120 s.
pub const TEST_LONGEST: Duration = Duration::from_secs(2 * TEST_WAIT.as_secs() + 5);
/// The longest model name taken.
const MODEL_MAX: usize = 200;

/// A change to the provider.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ProviderRequest {
    /// The provider's URL and model; `token` replaces the saved token (empty: removes it; left out: keeps it).
    Set { url: String, model: String, #[serde(default)] #[schema(value_type = Option<String>)] token: Option<Secret> },
    /// No provider.
    Clear,
}

/// The provider as the API shows it: never its token, only whether one is saved.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ProviderView {
    pub configured: bool,
    pub url: String,
    pub model: String,
    pub token_saved: bool,
    /// A token is kept but the key file can't open it (a backup restored elsewhere): enter it again.
    pub token_unreadable: bool,
    /// How the endpoint takes JSON, as its last test found.
    pub json_mode: Option<JsonMode>,
    /// The model the form shows when the provider lists none.
    pub default_model: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ProviderResult {
    pub request_id: String,
    pub message: String,
    pub provider: ProviderView,
}

/// The models a provider lists: the URL and token given, or the saved ones.
#[derive(Clone, Debug, Default, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ModelsRequest {
    #[serde(default)] pub url: Option<String>,
    #[serde(default)] #[schema(value_type = Option<String>)] pub token: Option<Secret>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ModelList {
    pub models: Vec<String>,
    /// Whether the provider has a list (when not, the form offers `default_model` to change).
    pub listed: bool,
    pub default_model: String,
    pub message: String,
}

/// A provider's test: the URL, model and token given, or the saved ones.
#[derive(Clone, Debug, Default, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct TestRequest {
    #[serde(default)] pub url: Option<String>,
    #[serde(default)] pub model: Option<String>,
    #[serde(default)] #[schema(value_type = Option<String>)] pub token: Option<Secret>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct TestResult {
    #[serde(flatten)]
    pub report: model::TestReport,
    /// The saved provider was tested and its JSON mode recorded.
    pub recorded: bool,
}

/// The NPCs' names, for the picker of the NPCs the model plays and speaks for (the game's and ours).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct NpcList {
    pub names: Vec<String>,
}

impl NpcList {
    pub fn all() -> NpcList { NpcList { names: crate::npc::characters().iter().map(|c| c.name.clone()).collect() } }
}

fn invalid(e: impl ToString) -> MutationError { MutationError::new(MutationErrorCode::InvalidRequest, e.to_string()) }
fn now() -> String { chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true) }

/// What the audit log says of a provider: its URL and model, and whether a token is saved.
fn summary(stored: Option<&Stored>) -> Value {
    stored.map_or(Value::Null, |s| json!({ "url": s.url, "model": s.model, "token": if s.token.is_some() { "saved" } else { "none" } }))
}

/// The URL's host (and port), for the audit rows of calls to it.
fn host(base: &reqwest::Url) -> String {
    format!("{}{}", base.host_str().unwrap_or_default(), base.port().map(|p| format!(":{p}")).unwrap_or_default())
}

impl Api {
    /// The key that seals the provider's token: `data/model-provider.key`, read or created at first use (a server with
    /// no data folder holds one for its own lifetime, for tests).
    fn provider_key(&self) -> Result<[u8; 32], MutationError> {
        let mut held = self.provider_key.locked();
        if let Some(key) = *held { return Ok(key) }
        let key = match &self.data_dir {
            Some(dir) => crate::staff_mfa::load_key_file(dir, model::KEY_FILE).map_err(|e| MutationError::persistence(format!("{}: {e}", model::KEY_FILE)))?,
            None => { let mut key = [0u8; 32]; getrandom::fill(&mut key).map_err(MutationError::persistence)?; key }
        };
        *held = Some(key);
        Ok(key)
    }

    /// The provider kept now.
    fn stored_provider(&self) -> Result<Option<Stored>, MutationError> {
        match &self.data_dir {
            Some(dir) => model::load(dir).map_err(MutationError::persistence),
            None => Ok(self.provider_memory.locked().clone()),
        }
    }

    fn keep_provider(&self, stored: Option<&Stored>) -> std::io::Result<()> {
        match &self.data_dir {
            Some(dir) => model::save(dir, stored),
            None => { *self.provider_memory.locked() = stored.cloned(); Ok(()) }
        }
    }

    fn provider_view(&self, stored: Option<&Stored>) -> Result<ProviderView, MutationError> {
        let Some(s) = stored else {
            return Ok(ProviderView { default_model: model::DEFAULT_MODEL.into(), message: "No language-model provider: NPCs play and speak as the duel bot and their lines file.".into(), ..ProviderView::default() });
        };
        let key = self.provider_key()?;
        let unreadable = s.token.as_ref().is_some_and(|t| model::open_token(&key, t).is_none());
        let token = if unreadable { "a token that can't be read (the key file changed): enter it again" } else if s.token.is_some() { "a saved token" } else { "no token" };
        Ok(ProviderView { configured: true, url: s.url.clone(), model: s.model.clone(), token_saved: s.token.is_some() && !unreadable, token_unreadable: unreadable,
            json_mode: s.json_mode, default_model: model::DEFAULT_MODEL.into(), message: format!("{} with {} ({token}{})", s.url, s.model, s.json_mode.map(|m| format!("; JSON: {}", m.as_str())).unwrap_or_default()) })
    }

    /// The provider, without its token.
    pub fn read_provider(&self, actor: Actor<'_>) -> Result<ProviderView, MutationError> {
        actor.resolve(&self.accounts.locked(), Role::Admin)?;
        self.provider_view(self.stored_provider()?.as_ref())
    }

    /// The saved provider ready to call, its token opened (none: no provider, or its token can't be opened).
    pub fn provider_endpoint(&self) -> Option<model::Endpoint> {
        let stored = self.stored_provider().ok()??;
        let key = self.provider_key().ok()?;
        let token = match &stored.token { Some(t) => Some(Secret(model::open_token(&key, t)?)), None => None };
        Some(model::Endpoint { base: model::base_url(&stored.url).ok()?, model: stored.model, token, json_mode: stored.json_mode.unwrap_or_default() })
    }

    /// Sets or clears the provider: the change, its audit row and its retry receipt together.
    pub fn change_provider(&self, request: &ProviderRequest, id: &str, actor: Actor<'_>, origin: &str) -> Result<ProviderResult, MutationError> {
        validate_id(id)?;
        let accounts = self.accounts.locked();
        let identity = actor.resolve(&accounts, Role::Admin)?;
        let key = self.provider_key()?;
        // The receipt's fingerprint holds the token keyed, never the token: a retry with the same token matches.
        let keyed = match request {
            ProviderRequest::Set { url, model, token } => ProviderRequest::Set { url: url.clone(), model: model.clone(),
                token: token.as_ref().map(|t| Secret(hmac(&key, &t.0))) },
            ProviderRequest::Clear => ProviderRequest::Clear,
        };
        let hash = fingerprint(&keyed)?;
        let operation = match request { ProviderRequest::Set { .. } => "set-provider", ProviderRequest::Clear => "clear-provider" };
        if let Some(result) = self.replay(&identity.scope, id, operation, &hash)? { return Ok(result) }
        let before = self.stored_provider()?;
        let next = match request {
            ProviderRequest::Clear => None,
            ProviderRequest::Set { url, model: name, token } => {
                let base = model::base_url(url).map_err(invalid)?;
                let name = name.trim();
                if name.is_empty() { return Err(invalid("name the model (the provider's list, or the default)")) }
                if name.len() > MODEL_MAX || name.chars().any(char::is_control) { return Err(invalid("that model name is too long or has control characters")) }
                let url = base.as_str().to_string();
                let token = match token {
                    None => before.as_ref().and_then(|b| b.token.clone()),
                    Some(t) if t.0.trim().is_empty() => None,
                    Some(t) => Some(model::seal_token(&key, t.0.trim())),
                };
                // A tested JSON mode stays only for the same endpoint and model.
                let json_mode = before.as_ref().filter(|b| b.url == url && b.model == name).and_then(|b| b.json_mode);
                Some(Stored { url, model: name.to_string(), token, json_mode })
            }
        };
        let provider = self.provider_view(next.as_ref())?;
        let message = match &next {
            None => "The language-model provider is removed: NPCs play and speak as the duel bot and their lines file.".to_string(),
            Some(_) => format!("Provider saved: {}", provider.message),
        };
        let result = ProviderResult { request_id: id.into(), message, provider };
        let row = AuditRow { at: now(), actor: identity.by, origin: origin.into(), op: operation.into(), target: next.as_ref().or(before.as_ref()).map(|s| s.url.clone()).unwrap_or_default(),
            before: Some(summary(before.as_ref())), after: Some(summary(next.as_ref())), detail: Some(json!({ "request_id": id })) };
        let receipt = Receipt { operation: operation.into(), input: hash, result: json!(result) };
        match &self.data_dir {
            Some(dir) => store::together(dir, || { self.keep_provider(next.as_ref())?; store::audit(dir, &row)?; store::put_receipt(dir, &identity.scope, id, &receipt) }).map_err(MutationError::persistence)?,
            None => { self.keep_provider(next.as_ref()).map_err(MutationError::persistence)?; self.memory.locked().push(row); self.receipts.locked().insert((identity.scope, id.into()), receipt); }
        }
        Ok(result)
    }

    /// The endpoint a models or test request asks about: the URL given, else the saved one; the token given, else the
    /// saved one only for the saved URL (a typed URL never gets the saved token).
    fn asked_endpoint(&self, url: Option<&str>, model_name: Option<&str>, token: Option<&Secret>) -> Result<(model::Endpoint, bool), MutationError> {
        let stored = self.stored_provider()?;
        let url = match url.map(str::trim).filter(|u| !u.is_empty()) {
            Some(u) => u.to_string(),
            None => stored.as_ref().map(|s| s.url.clone()).ok_or_else(|| invalid("give the provider's URL (none is saved)"))?,
        };
        let base = model::base_url(&url).map_err(invalid)?;
        let saved = stored.as_ref().filter(|s| model::base_url(&s.url).ok().as_ref() == Some(&base));
        let token = match token {
            Some(t) if !t.0.trim().is_empty() => Some(Secret(t.0.trim().to_string())),
            _ => match saved.and_then(|s| s.token.as_ref()) {
                Some(sealed) => Some(Secret(model::open_token(&self.provider_key()?, sealed).ok_or_else(|| invalid("the saved token can't be read (the key file changed): enter it again"))?)),
                None => None,
            },
        };
        let name = model_name.map(str::trim).filter(|m| !m.is_empty()).map(str::to_string)
            .or_else(|| saved.map(|s| s.model.clone())).unwrap_or_else(|| model::DEFAULT_MODEL.into());
        let is_saved = saved.is_some_and(|s| s.model == name);
        Ok((model::Endpoint { base, model: name, token, json_mode: JsonMode::JsonSchema }, is_saved))
    }

    /// The models a provider lists, audited (its host).
    pub fn provider_models(&self, request: &ModelsRequest, actor: Actor<'_>, origin: &str) -> Result<ModelList, MutationError> {
        let by = actor.resolve(&self.accounts.locked(), Role::Admin)?.by;
        let (endpoint, _) = self.asked_endpoint(request.url.as_deref(), None, request.token.as_ref())?;
        let listed = model::models(&endpoint.base, endpoint.token.as_ref(), MODELS_WAIT);
        self.note_detail(&by, origin, "provider-models", &host(&endpoint.base), json!({ "listed": listed.as_ref().ok().map(|l| l.as_ref().map(Vec::len)), "error": listed.as_ref().err().map(ToString::to_string) }));
        match listed {
            Ok(Some(models)) if !models.is_empty() => {
                let message = format!("{} models", models.len());
                Ok(ModelList { models, listed: true, default_model: model::DEFAULT_MODEL.into(), message })
            }
            Ok(_) => Ok(ModelList { models: vec![], listed: false, default_model: model::DEFAULT_MODEL.into(),
                message: format!("The provider lists no models: type the model's name ({} by default).", model::DEFAULT_MODEL) }),
            Err(e) => Err(invalid(e)),
        }
    }

    /// Tests a provider, audited (its host and the outcome); testing the saved provider records its JSON mode.
    pub fn test_provider(&self, request: &TestRequest, actor: Actor<'_>, origin: &str) -> Result<TestResult, MutationError> {
        let by = actor.resolve(&self.accounts.locked(), Role::Admin)?.by;
        let (endpoint, is_saved) = self.asked_endpoint(request.url.as_deref(), request.model.as_deref(), request.token.as_ref())?;
        let report = model::test(&endpoint, TEST_WAIT);
        let mut recorded = false;
        if is_saved && let Some(mode) = report.json_mode {
            let stored = self.stored_provider()?;
            if let Some(mut s) = stored.filter(|s| s.model == endpoint.model) {
                if s.json_mode != Some(mode) {
                    s.json_mode = Some(mode);
                    self.keep_provider(Some(&s)).map_err(MutationError::persistence)?;
                }
                recorded = true;
            }
        }
        self.note_detail(&by, origin, "provider-test", &host(&endpoint.base), json!({ "model": endpoint.model, "failed": report.failed, "json_mode": report.json_mode, "ms": report.ms }));
        Ok(TestResult { report, recorded })
    }

    /// An audit row for a call that changes nothing kept (the model list, a test).
    fn note_detail(&self, actor: &str, origin: &str, op: &str, target: &str, detail: Value) {
        let row = AuditRow { at: now(), actor: actor.into(), origin: origin.into(), op: op.into(), target: target.into(), before: None, after: None, detail: Some(detail) };
        match &self.data_dir {
            Some(dir) => if let Err(e) = store::audit(dir, &row) { tracing::error!("audit row not written ({op}): {e}") },
            None => self.memory.locked().push(row),
        }
    }

    /// The command line's provider operations.
    pub(super) fn named_provider(&self, op: &Op, id: &str, actor: Actor<'_>, origin: &str) -> Result<Value, MutationError> {
        let request = match op {
            Op::SetProvider { url, model, token } => ProviderRequest::Set { url: url.clone(), model: model.clone(), token: token.clone() },
            Op::ClearProvider => ProviderRequest::Clear,
            _ => unreachable!(),
        };
        self.change_provider(&request, id, actor, origin).map(|r| json!(r))
    }

    /// The command line's provider reads and calls (each audits itself when it calls out).
    pub(super) fn provider_feature(&self, op: &Op, actor: Actor<'_>, origin: &str) -> Option<Result<Value, String>> {
        let done = match op {
            Op::Provider => self.read_provider(actor).map(|v| json!(v)),
            Op::ProviderModels { url, token } => self.provider_models(&ModelsRequest { url: url.clone(), token: token.clone() }, actor, origin).map(|l| {
                let mut v = json!(l);
                if l.listed { v["message"] = json!(l.models.join("\n")) }
                v
            }),
            Op::TestProvider { url, model, token } => self.test_provider(&TestRequest { url: url.clone(), model: model.clone(), token: token.clone() }, actor, origin).map(|t| {
                let mut v = json!(t);
                v["message"] = json!(if t.report.failed.is_some() { format!("Test failed: {}", t.report.message) } else { t.report.message.clone() });
                v
            }),
            _ => return None,
        };
        Some(done.map_err(|e| e.to_string()))
    }
}

/// HMAC-SHA256 of `text` under `key`, in hex.
fn hmac(key: &[u8; 32], text: &str) -> String {
    let tag = ring::hmac::sign(&ring::hmac::Key::new(ring::hmac::HMAC_SHA256, key), text.as_bytes());
    tag.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slow_test_is_waited_for_within_nginxs_proxy_timeout() {
        assert!(TEST_LONGEST > Duration::from_secs(30), "a cold local model takes longer than the other operations' 30 s");
        let nginx = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../deploy/nginx/proxy.conf")).unwrap();
        let read: u64 = nginx.lines().find_map(|l| l.strip_prefix("proxy_read_timeout ")?.strip_suffix("s;")?.parse().ok()).unwrap();
        assert!(TEST_LONGEST < Duration::from_secs(read), "the dashboard's Test must answer before nginx gives up");
    }
    use crate::model::fake::{self, Behaviour};
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    struct Fixture { dir: PathBuf, api: Api }

    impl Fixture {
        fn new(name: &str) -> Fixture {
            let dir = std::env::temp_dir().join(format!("yo3-provider-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            store::initialize(&dir).unwrap();
            let accounts = crate::accounts::Directory::open(vec![], &dir.join("accounts.json")).unwrap();
            let api = Api::new(Arc::new(Mutex::new(accounts)), Arc::new(crate::settings::Live::open(None, vec![]).unwrap()), Some(dir.clone()), Default::default(), "server");
            Fixture { dir, api }
        }

        fn set(&self, id: &str, url: &str, model: &str, token: Option<&str>) -> Result<ProviderResult, MutationError> {
            self.api.change_provider(&ProviderRequest::Set { url: url.into(), model: model.into(), token: token.map(|t| Secret(t.into())) }, id, Actor::Host { by: "host" }, "server")
        }

        /// Everything the database and the audit log hold, as text.
        fn everything(&self) -> String {
            let conn = rusqlite::Connection::open(self.dir.join("server.db")).unwrap();
            let mut text = String::new();
            for table in ["items", "domains", "audit", "operation_receipts"] {
                let mut statement = conn.prepare(&format!("SELECT * FROM {table}")).unwrap();
                let columns = statement.column_count();
                let rows = statement.query_map([], |r| Ok((0..columns).map(|i| r.get::<_, rusqlite::types::Value>(i).map(|v| format!("{v:?}")).unwrap_or_default()).collect::<Vec<_>>().join("|"))).unwrap();
                for row in rows { text.push_str(&row.unwrap()); text.push('\n'); }
            }
            text
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) { store::close(&self.dir); let _ = std::fs::remove_dir_all(&self.dir); }
    }

    const ID: &str = "provider-request-0001";

    #[test]
    fn the_token_is_sealed_and_never_comes_back_out() {
        let f = Fixture::new("sealed");
        let done = f.set(ID, "http://localhost:11434/v1/", "qwen3:8b", Some("sk-very-secret")).unwrap();
        assert_eq!((done.provider.url.as_str(), done.provider.model.as_str(), done.provider.token_saved), ("http://localhost:11434/v1", "qwen3:8b", true));
        let view = f.api.read_provider(Actor::Host { by: "host" }).unwrap();
        assert!(view.configured && view.token_saved && !view.token_unreadable);
        assert!(!json!(view).to_string().contains("sk-very-secret") && !json!(done).to_string().contains("sk-very-secret"));
        let everything = f.everything();
        assert!(everything.contains("qwen3:8b") && everything.contains("v1."), "the record is kept, its token sealed");
        assert!(!everything.contains("sk-very-secret"), "no table holds the token: {everything}");
        assert!(!format!("{:?}", f.api.audit(10).unwrap()).contains("sk-very-secret"));
        assert_eq!(f.api.provider_endpoint().unwrap().token.unwrap().0, "sk-very-secret", "the server itself can open it");
        // A retry with the same token gives the same answer.
        assert_eq!(f.set(ID, "http://localhost:11434/v1/", "qwen3:8b", Some("sk-very-secret")).unwrap(), done);
        assert!(f.set(ID, "http://localhost:11434/v1/", "qwen3:8b", Some("another")).is_err(), "the same request id with another token");
    }

    #[test]
    fn leaving_the_token_out_keeps_it_and_an_empty_one_removes_it() {
        let f = Fixture::new("keep");
        f.set("provider-request-0001", "http://h/v1", "a", Some("sk-1")).unwrap();
        assert!(f.set("provider-request-0002", "http://h/v1", "b", None).unwrap().provider.token_saved);
        assert!(!f.set("provider-request-0003", "http://h/v1", "b", Some(" ")).unwrap().provider.token_saved);
        let cleared = f.api.change_provider(&ProviderRequest::Clear, "provider-request-0004", Actor::Host { by: "host" }, "server").unwrap();
        assert!(!cleared.provider.configured);
        assert!(!f.api.read_provider(Actor::Host { by: "host" }).unwrap().configured);
        assert!(f.set("provider-request-0005", "ftp://h", "a", None).is_err() && f.set("provider-request-0006", "http://h/v1", " ", None).is_err());
        let ops: Vec<String> = f.api.audit(10).unwrap().into_iter().map(|r| r.op).collect();
        assert_eq!(ops.iter().filter(|o| *o == "set-provider").count(), 3);
        assert!(ops.contains(&"clear-provider".to_string()));
    }

    #[test]
    fn without_its_key_file_the_token_is_asked_for_again() {
        let f = Fixture::new("key");
        f.set(ID, "http://h/v1", "m", Some("sk-1")).unwrap();
        std::fs::remove_file(f.dir.join(model::KEY_FILE)).unwrap();
        let fresh = Api::new(f.api.accounts.clone(), f.api.settings.clone(), Some(f.dir.clone()), Default::default(), "server");
        let view = fresh.read_provider(Actor::Host { by: "host" }).unwrap();
        assert!(view.configured && !view.token_saved && view.token_unreadable, "{view:?}");
        assert_eq!((view.url.as_str(), view.model.as_str()), ("http://h/v1", "m"), "the URL and model stay");
        assert!(fresh.provider_endpoint().is_none());
    }

    #[test]
    fn a_moderator_may_not_touch_the_provider() {
        let f = Fixture::new("roles");
        let user = {
            let mut d = f.api.accounts.locked();
            let user = d.register(crate::logins::Login::new("Croquet", "HASH".into(), "RECOVERY".into()), None, crate::logins::Registration::Open).unwrap();
            d.set_role("Croquet", Role::Moderator).unwrap();
            user
        };
        let staff = Actor::Staff { user_id: user };
        assert!(f.api.read_provider(staff).is_err());
        assert!(f.api.change_provider(&ProviderRequest::Clear, ID, staff, "dashboard").is_err());
        assert!(f.api.provider_models(&ModelsRequest::default(), staff, "dashboard").is_err());
    }

    #[test]
    fn the_models_and_the_test_use_the_saved_token_only_for_the_saved_url() {
        let f = Fixture::new("calls");
        let good = fake::start(Behaviour { token: Some("sk-1".into()), has: Some(vec!["qwen3:8b"]), refuses: vec!["json_schema"], ..Behaviour::default() });
        let other = fake::start(Behaviour { token: Some("sk-1".into()), ..Behaviour::default() });
        f.set(ID, &good.base, "qwen3:8b", Some("sk-1")).unwrap();
        let host = Actor::Host { by: "host" };
        let listed = f.api.provider_models(&ModelsRequest::default(), host, "server").unwrap();
        assert_eq!((listed.listed, listed.models.len()), (true, 2));
        let typed = f.api.provider_models(&ModelsRequest { url: Some(other.base.clone()), token: None }, host, "server");
        assert!(typed.unwrap_err().to_string().contains("key refused"), "another URL never gets the saved token");
        let tested = f.api.test_provider(&TestRequest::default(), host, "server").unwrap();
        assert!(tested.report.failed.is_none() && tested.recorded, "{tested:?}");
        assert_eq!(f.api.read_provider(host).unwrap().json_mode, Some(JsonMode::JsonObject), "the saved provider's JSON mode is recorded");
        let wrong = f.api.test_provider(&TestRequest { model: Some("gpt-9".into()), ..TestRequest::default() }, host, "server").unwrap();
        assert_eq!((wrong.report.failed.as_deref(), wrong.recorded), (Some("model"), false));
        let rows = f.api.audit(20).unwrap();
        let calls: Vec<&AuditRow> = rows.iter().filter(|r| r.op == "provider-models" || r.op == "provider-test").collect();
        assert_eq!(calls.len(), 4, "every call out is audited");
        assert!(calls.iter().all(|r| !format!("{r:?}").contains("sk-1")));
        let empty = fake::start(Behaviour { models: None, ..Behaviour::default() });
        let none = f.api.provider_models(&ModelsRequest { url: Some(empty.base.clone()), token: None }, host, "server").unwrap();
        assert_eq!((none.listed, none.default_model.as_str()), (false, model::DEFAULT_MODEL));
    }
}
