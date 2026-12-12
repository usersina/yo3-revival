//! The language-model providers NPCs may use (#117, #120, #130), and the client that calls them. The host keeps a list
//! of providers from Desktop or the dashboard and picks the one NPCs use, or none (the default). Each names its
//! [`Service`]: OpenAI, Anthropic, Google Gemini and OpenRouter by name with their addresses fixed, and any other
//! OpenAI-compatible service (Ollama, LM Studio, vLLM, llama.cpp, NVIDIA NIM, Cohere…) at an address the host types.
//!
//! - **Kept** in server.db's `model_provider.json` domain: the list and which one is used ([`Providers`]). Each token
//!   is sealed with AES-256-GCM (`ring`, as `staff_mfa.rs` seals seeds) under `data/model-provider.key`: 32 random
//!   bytes, readable by the host's user only, never part of a backup. It never comes back out (the API says only
//!   whether one is saved). A backup restored without the key file keeps the list, and asks for the tokens again. The
//!   single provider of v0.1.47 and before is read as one entry of the list, used.
//! - **Native JSON:** a call that needs a structured reply sends its JSON schema as `response_format` `json_schema`
//!   with `strict` (structured outputs), so the provider constrains the model to it, and asks the model not to think.
//!   A provider that refuses the request (HTTP 400 or 422, whatever its words) is asked again more simply: without
//!   `reasoning_effort`, then `json_object`, then plain text, then without a token cap ([`Shape`]), the schema written
//!   into the prompt from `json_object` on; reading JSON out of the text is the last resort. What worked is remembered
//!   per address and model for the run, and the test records the JSON mode ([`JsonMode`]).
//! - **Anthropic** is called on its own Messages API ([`anthropic`]), not its OpenAI-compatible layer: that layer is for
//!   tests (Anthropic's words), doesn't enforce the schema and can't turn a Claude model's thinking off, which #117's
//!   benchmark measured as cut-off and doubled answers.
//! - **Errors** say what is wrong in a sentence for the host and quote the provider's own words ([`ModelError::explain`]);
//!   the last failure of the provider in use is kept for Settings to show ([`health`]).
//! - **Calls** run on one worker thread with its own runtime; a caller waits with a hard deadline ([`run`]), so a hung
//!   provider can't stall a duel or an admin request.
use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use reqwest::Url;
use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};

/// The key file that seals the provider's token.
pub const KEY_FILE: &str = "model-provider.key";
/// The domain the provider is kept in.
const DOMAIN: &str = "model_provider.json";
/// The model named when the provider lists none (a guess: Ollama's tag for its default Qwen3, docs/guesses.md).
pub const DEFAULT_MODEL: &str = "qwen3";
/// The sealed token's authenticated data: a token sealed for something else does not open here.
const AAD: &[u8] = b"yo3-model-provider-v1";
/// How much of a provider's error body a message quotes.
const EXCERPT: usize = 200;

/// How an endpoint takes a structured reply, best first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum JsonMode {
    /// `response_format: {type: json_schema, json_schema: {strict: true, schema}}`: the provider constrains the model.
    #[default]
    JsonSchema,
    /// `response_format: {type: json_object}`: any JSON object, the schema in the prompt.
    JsonObject,
    /// No `response_format`: the schema in the prompt, the JSON read out of the text.
    Text,
}

impl JsonMode {
    fn next(self) -> Option<JsonMode> {
        match self {
            JsonMode::JsonSchema => Some(JsonMode::JsonObject),
            JsonMode::JsonObject => Some(JsonMode::Text),
            JsonMode::Text => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            JsonMode::JsonSchema => "json_schema",
            JsonMode::JsonObject => "json_object",
            JsonMode::Text => "text",
        }
    }
}

/// A secret (the provider's API token): its `Debug` never shows it.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(transparent)]
pub struct Secret(pub String);

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(..)")
    }
}

/// The service a provider is: four by name, each with its address fixed and its own way of being called, and any other
/// that speaks OpenAI's API, at the address the host gives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize, utoipa::ToSchema)]
pub enum Service {
    /// OpenAI (`https://api.openai.com/v1`): its newer models take `max_completion_tokens`, not `max_tokens`.
    #[serde(rename = "openai")]
    OpenAi,
    /// Anthropic (`https://api.anthropic.com/v1`), called on its own Messages API ([`anthropic`]).
    #[serde(rename = "anthropic")]
    Anthropic,
    /// Google Gemini's OpenAI-compatible API (`https://generativelanguage.googleapis.com/v1beta/openai`): its model list
    /// names models `models/…`, which its chat takes without the prefix.
    #[serde(rename = "gemini")]
    Gemini,
    /// DeepSeek (`https://api.deepseek.com`), OpenAI-compatible; its model list needs the key.
    #[serde(rename = "deepseek")]
    DeepSeek,
    /// OpenRouter (`https://openrouter.ai/api/v1`): its model list says which models are free.
    #[serde(rename = "openrouter")]
    OpenRouter,
    /// Any other OpenAI-compatible API, at the address the host types (a model on this PC with Ollama or LM Studio).
    #[default]
    #[serde(rename = "compatible")]
    Compatible,
}

impl Service {
    pub const ALL: [Service; 6] = [Service::OpenAi, Service::Anthropic, Service::Gemini, Service::DeepSeek, Service::OpenRouter, Service::Compatible];

    /// Its name in the API and in provider ids (`openrouter`).
    pub fn slug(self) -> &'static str {
        match self { Service::OpenAi => "openai", Service::Anthropic => "anthropic", Service::Gemini => "gemini", Service::DeepSeek => "deepseek", Service::OpenRouter => "openrouter", Service::Compatible => "compatible" }
    }

    /// Its name for people.
    pub fn label(self) -> &'static str {
        match self { Service::OpenAi => "OpenAI", Service::Anthropic => "Anthropic", Service::Gemini => "Google Gemini", Service::DeepSeek => "DeepSeek", Service::OpenRouter => "OpenRouter", Service::Compatible => "OpenAI-compatible" }
    }

    /// Its fixed address (none: the host types one).
    pub fn address(self) -> Option<&'static str> {
        match self {
            Service::OpenAi => Some("https://api.openai.com/v1"),
            Service::Anthropic => Some("https://api.anthropic.com/v1"),
            Service::Gemini => Some("https://generativelanguage.googleapis.com/v1beta/openai"),
            Service::DeepSeek => Some("https://api.deepseek.com"),
            Service::OpenRouter => Some("https://openrouter.ai/api/v1"),
            Service::Compatible => None,
        }
    }

    /// The page where its API keys are made.
    pub fn keys_page(self) -> Option<&'static str> {
        match self {
            Service::OpenAi => Some("https://platform.openai.com/api-keys"),
            Service::Anthropic => Some("https://platform.claude.com/settings/keys"),
            Service::Gemini => Some("https://aistudio.google.com/apikey"),
            Service::DeepSeek => Some("https://platform.deepseek.com/api_keys"),
            Service::OpenRouter => Some("https://openrouter.ai/settings/keys"),
            Service::Compatible => None,
        }
    }

    /// Whether it needs an API key (an OpenAI-compatible service on this PC doesn't).
    pub fn needs_key(self) -> bool { self != Service::Compatible }

    /// Whether it lists its models without a key (OpenRouter's list is public; the other named services ask for the
    /// key first).
    pub fn lists_without_key(self) -> bool { matches!(self, Service::OpenRouter | Service::Compatible) }

    /// The service a URL is, for a provider kept before services had names: the one whose address it is, else
    /// OpenAI-compatible.
    pub fn of_url(url: &str) -> Service {
        let url = url.trim().trim_end_matches('/');
        Service::ALL.into_iter().find(|s| s.address().is_some_and(|a| a.eq_ignore_ascii_case(url))).unwrap_or(Service::Compatible)
    }
}

/// One provider as kept: the token sealed.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stored {
    /// Its id in the list (`openrouter`, `openrouter-2`).
    #[serde(default)]
    pub id: String,
    /// Its name in the list, the host's to choose.
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub service: Service,
    /// The address: the service's own, or the one typed for an OpenAI-compatible service (empty until typed).
    pub url: String,
    /// The model (empty until chosen).
    pub model: String,
    /// The token sealed under the key file (`v1.<nonce>.<ciphertext>`), if one was given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// How the endpoint takes JSON, as its last test found (json_schema until tested).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub json_mode: Option<JsonMode>,
}

impl Stored {
    /// The list's entry for `service` before the host sets it up: its name, its address if fixed, no model or key.
    pub fn starter(service: Service) -> Stored {
        Stored { id: service.slug().into(), name: service.label().into(), service, url: service.address().unwrap_or_default().into(), ..Stored::default() }
    }

    /// What it still needs before NPCs can use it, in a few words (none: it is ready).
    pub fn missing(&self) -> Option<&'static str> {
        if base_url(&self.url).is_err() { return Some("an address") }
        if self.service.needs_key() && self.token.is_none() { return Some("an API key") }
        if self.model.trim().is_empty() { return Some("a model") }
        None
    }
}

/// The providers kept: the list and the one NPCs use (none: NPCs play and speak as the duel bot and their lines file).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Providers {
    #[serde(default)]
    pub active: Option<String>,
    #[serde(default)]
    pub list: Vec<Stored>,
}

impl Default for Providers {
    /// A server's list before the host adds one: empty, none used.
    fn default() -> Providers { Providers { active: None, list: vec![] } }
}

impl Providers {
    pub fn get(&self, id: &str) -> Option<&Stored> { self.list.iter().find(|p| p.id == id) }

    /// The list in its order: by service as [`Service::ALL`] lists them, then each service's copies by number (the
    /// store keeps a list's records by id, not in order).
    pub fn sort(&mut self) {
        let number = |id: &str| id.rsplit_once('-').and_then(|(_, n)| n.parse::<u32>().ok()).unwrap_or(1);
        self.list.sort_by_key(|p| (Service::ALL.iter().position(|s| *s == p.service), number(&p.id), p.id.clone()));
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Stored> { self.list.iter_mut().find(|p| p.id == id) }

    /// Drops the entries never set up (the list of v0.1.48 to now started with one per service): no key, no model and
    /// the service's own address, unless NPCs use it. The launcher's list then holds only providers the host added.
    pub fn prune(&mut self) {
        let active = self.active.clone();
        self.list.retain(|p| {
            active.as_deref() == Some(p.id.as_str()) || p.token.is_some() || !p.model.trim().is_empty() || p.url.trim() != p.service.address().unwrap_or_default()
        });
    }

    /// The provider NPCs use, if one is chosen and ready.
    pub fn used(&self) -> Option<&Stored> { self.active.as_deref().and_then(|id| self.get(id)).filter(|p| p.missing().is_none()) }

    /// A new entry's id for `service`: its slug, else with the first free number (`openrouter-2`).
    pub fn new_id(&self, service: Service) -> String {
        let slug = service.slug();
        if self.get(slug).is_none() { return slug.into() }
        (2..).map(|n| format!("{slug}-{n}")).find(|id| self.get(id).is_none()).expect("a free id")
    }

    /// A new entry's name from `name`: itself when no entry has it, else with the first free number (`OpenRouter 2`).
    pub fn new_name(&self, name: &str) -> String {
        let taken = |n: &str| self.list.iter().any(|p| p.name.eq_ignore_ascii_case(n));
        let base = name.trim();
        if !taken(base) { return base.into() }
        let stem = base.rsplit_once(' ').filter(|(_, n)| n.parse::<u32>().is_ok()).map_or(base, |(s, _)| s);
        (2..).map(|n| format!("{stem} {n}")).find(|n| !taken(n)).expect("a free name")
    }
}

/// The providers kept in a data folder: the list as saved, the single provider of v0.1.47 and before as its service's
/// entry (used), or the starting list.
pub fn load(dir: &Path) -> std::io::Result<Providers> {
    let Some(value) = crate::store::read(&dir.join(DOMAIN))? else { return Ok(Providers::default()) };
    let Some(object) = value.as_object().filter(|o| !o.is_empty()) else { return Ok(Providers::default()) };
    if object.contains_key("list") || object.contains_key("active") {
        let mut providers: Providers = serde_json::from_value(value).map_err(std::io::Error::other)?;
        providers.prune();
        providers.sort();
        return Ok(providers);
    }
    let mut old: Stored = serde_json::from_value(value).map_err(std::io::Error::other)?;
    old.service = Service::of_url(&old.url);
    old.id = old.service.slug().into();
    old.name = old.service.label().into();
    Ok(Providers { active: Some(old.id.clone()), list: vec![old] })
}

/// Keeps `providers` as the data folder's.
pub fn save(dir: &Path, providers: &Providers) -> std::io::Result<()> {
    crate::store::write(&dir.join(DOMAIN), &json!(providers))
}

/// Seals a token for keeping.
pub fn seal_token(key: &[u8; 32], token: &str) -> String {
    crate::staff_mfa::seal_with(key, AAD, token.as_bytes())
}

/// The token `sealed` holds, if `key` sealed it.
pub fn open_token(key: &[u8; 32], sealed: &str) -> Option<String> {
    crate::staff_mfa::open_with(key, AAD, sealed).and_then(|b| String::from_utf8(b).ok())
}

/// An OpenAI-compatible base URL (`http://localhost:11434/v1`), checked: `http` or `https` (local ones too: Ollama
/// runs on `localhost`), no user name or password in it, no query or fragment; a trailing `/` dropped.
pub fn base_url(url: &str) -> Result<Url, String> {
    let url = url.trim();
    let mut parsed = Url::parse(url).map_err(|e| format!("{url:?} is not a URL ({e})"))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(format!("the provider's URL must start with http:// or https://, not {}://", parsed.scheme()));
    }
    if parsed.host_str().is_none_or(str::is_empty) {
        return Err("the provider's URL has no host".into());
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("put the API token in its own field, not in the URL".into());
    }
    if parsed.query().is_some() || parsed.fragment().is_some() {
        return Err("the provider's URL takes no ?query or #fragment".into());
    }
    let path = parsed.path().trim_end_matches('/').to_string();
    parsed.set_path(&path);
    Ok(parsed)
}

/// The URL's host and port (`localhost:11434`): all a player or a log is told of the provider's address.
pub fn host_of(base: &Url) -> String {
    format!("{}{}", base.host_str().unwrap_or_default(), base.port().map(|p| format!(":{p}")).unwrap_or_default())
}

/// The provider NPCs use in a data folder, ready to call: its token opened under the folder's key file. None when none
/// is used, or its token can't be opened (the key file changed).
pub fn saved_endpoint(dir: &Path) -> Option<Endpoint> {
    let providers = load(dir).ok()?;
    let stored = providers.used()?;
    let token = match &stored.token {
        Some(sealed) => Some(Secret(open_token(&crate::staff_mfa::load_key_file(dir, KEY_FILE).ok()?, sealed)?)),
        None => None,
    };
    Endpoint::of(stored, token)
}

/// The saved provider `id`'s key, unsealed: for the host's own copy of a request (Desktop's Copy), never sent anywhere.
pub fn saved_token(dir: &Path, id: &str) -> Option<Secret> {
    let providers = load(dir).ok()?;
    let sealed = providers.get(id)?.token.as_ref()?;
    Some(Secret(open_token(&crate::staff_mfa::load_key_file(dir, KEY_FILE).ok()?, sealed)?))
}

/// `base` with `tail` appended to its path (`.../v1` + `models`).
fn endpoint(base: &Url, tail: &str) -> Url {
    let mut url = base.clone();
    let path = format!("{}/{tail}", base.path().trim_end_matches('/'));
    url.set_path(&path);
    url
}

/// The provider ready to call.
#[derive(Clone, Debug)]
pub struct Endpoint {
    pub service: Service,
    pub base: Url,
    pub model: String,
    pub token: Option<Secret>,
    pub json_mode: JsonMode,
}

impl Endpoint {
    /// `stored` with its opened `token` (none: its address isn't one).
    pub fn of(stored: &Stored, token: Option<Secret>) -> Option<Endpoint> {
        Some(Endpoint { service: stored.service, base: base_url(&stored.url).ok()?, model: stored.model.clone(), token, json_mode: stored.json_mode.unwrap_or_default() })
    }

    /// An OpenAI-compatible endpoint (tests, the benchmark).
    pub fn compatible(base: Url, model: impl Into<String>, token: Option<Secret>) -> Endpoint {
        Endpoint { service: Service::Compatible, base, model: model.into(), token, json_mode: JsonMode::JsonSchema }
    }
}

/// Why a call gave no answer.
#[derive(Clone, Debug, PartialEq)]
pub enum ModelError {
    /// No connection (the address, the port, TLS).
    Unreachable(String),
    /// The provider refused the token (HTTP 401 or 403).
    KeyRefused,
    /// The provider doesn't have the model.
    NoSuchModel(String),
    /// No answer within the deadline.
    Timeout,
    /// Too many requests (HTTP 429): the account's rate limit, or a free model busy upstream.
    RateLimited(String),
    /// The account has no credit for the call (HTTP 402).
    NoCredit(String),
    /// Another HTTP error, with the provider's words.
    Status(u16, String),
    /// An answer that isn't JSON.
    Garbage(String),
    /// The model used up its tokens (thinking, perhaps) before it answered.
    CutOff,
    /// JSON without the fields the schema requires.
    WrongShape(String),
}

impl std::fmt::Display for ModelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModelError::Unreachable(why) => write!(f, "unreachable: {why}"),
            ModelError::KeyRefused => write!(f, "key refused: the provider did not accept the API token"),
            ModelError::NoSuchModel(why) => write!(f, "no such model: {why}"),
            ModelError::Timeout => write!(f, "no answer in time"),
            ModelError::RateLimited(why) => write!(f, "rate limited (HTTP 429): {why}"),
            ModelError::NoCredit(why) => write!(f, "no credit (HTTP 402): {why}"),
            ModelError::Status(code, body) => write!(f, "HTTP {code}: {body}"),
            ModelError::Garbage(text) => write!(f, "the answer is not JSON: {text}"),
            ModelError::CutOff => write!(f, "no answer: the model used up its tokens before answering (thinking, perhaps)"),
            ModelError::WrongShape(why) => write!(f, "the answer has the wrong shape: {why}"),
        }
    }
}

/// What went wrong, for the host: a sentence that says what to do, and the provider's own words when it gave any.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Explained {
    pub sentence: String,
    pub detail: Option<String>,
}

impl ModelError {
    /// The error in a sentence for the host (what is wrong and what to do), with the provider's words as the detail.
    pub fn explain(&self) -> Explained {
        let (sentence, detail): (&str, Option<&String>) = match self {
            ModelError::Unreachable(why) => ("Nothing answers at that address: check it, and that the model's program is running.", Some(why)),
            ModelError::KeyRefused => ("The service refused the API key: check it, or make a new one on its keys page.", None),
            ModelError::NoSuchModel(why) => ("The service doesn't have that model: pick another from its list.", Some(why)),
            ModelError::Timeout => ("The model took too long to answer. A model on this PC may still be loading: try again, or pick a faster model.", None),
            ModelError::RateLimited(why) => ("The service is busy or the account's rate limit is reached (free models often are): wait a minute, or pick another model.", Some(why)),
            ModelError::NoCredit(why) => ("The account has no credit left for this model: add credit, or pick a free model.", Some(why)),
            ModelError::Status(404, why) => ("Nothing at that address answers chat requests: check the address against the service's own guide.", Some(why)),
            ModelError::Status(code, why) if *code >= 500 => ("The service had a problem of its own: try again later, or pick another model.", Some(why)),
            ModelError::Status(_, why) => ("The service refused the request, even in its simplest form: its words below say why.", Some(why)),
            ModelError::Garbage(text) => ("The model answered, but not with the JSON NPCs need: pick another model.", Some(text)),
            ModelError::CutOff => ("The model spent its answer thinking and never replied: pick a model that answers without thinking first.", None),
            ModelError::WrongShape(why) => ("The model answered, but without what NPCs asked for: pick another model.", Some(why)),
        };
        let detail = match (self, detail) {
            (ModelError::Status(code, why), _) => Some(format!("HTTP {code}: {why}")),
            (_, d) => d.filter(|d| !d.is_empty()).cloned(),
        };
        Explained { sentence: sentence.into(), detail }
    }
}

/// What an error body says, as short as the provider put it: `error.message` (with OpenRouter's upstream words in
/// `error.metadata.raw`) in OpenAI's shape, Gemini's (a list of one) and Anthropic's, else the start of the text.
fn said(body: &str) -> String {
    let Ok(value) = serde_json::from_str::<Json>(body.trim()) else { return excerpt(body) };
    let value = value.as_array().and_then(|a| a.first()).cloned().unwrap_or(value);
    let error = if value["error"].is_object() { &value["error"] } else { &value };
    let message = error["message"].as_str().or_else(|| value["detail"].as_str()).or_else(|| value["error"].as_str()).map(str::trim).filter(|m| !m.is_empty());
    let Some(message) = message else { return excerpt(body) };
    match error["metadata"]["raw"].as_str().map(str::trim).filter(|r| !r.is_empty() && *r != message) {
        Some(raw) => excerpt(&format!("{message}: {raw}")),
        None => excerpt(message),
    }
}

/// The error an HTTP status is whatever the request, if any: the key, credit, the rate limit, the service's own failure.
fn failed(status: u16, body: &str) -> Option<ModelError> {
    match status {
        401 | 403 => Some(ModelError::KeyRefused),
        402 => Some(ModelError::NoCredit(said(body))),
        429 => Some(ModelError::RateLimited(said(body))),
        500..=599 => Some(ModelError::Status(status, said(body))),
        _ => None,
    }
}

/// Tokens added to every call's own cap for a model that thinks before it answers whatever it is asked (Claude 5 models
/// through Anthropic's OpenAI-compatible layer ignore `reasoning_effort`): without it, thinking used up a cap of a few
/// hundred tokens and the answer was cut off or never began (the NPC minds benchmark, #117). Providers bill the tokens
/// used, not the cap, and the call's deadline still bounds the time.
pub const THINKING_ROOM: u32 = 2048;

/// Tokens a call used, as the provider counts them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Usage {
    pub prompt: u64,
    pub completion: u64,
}

/// A structured question: the messages, and the JSON schema the answer follows.
#[derive(Clone, Debug)]
pub struct Chat {
    pub system: String,
    pub user: String,
    /// The schema's name (letters, digits, `_` and `-`, as `json_schema` asks).
    pub name: &'static str,
    pub schema: Json,
    pub max_tokens: Option<u32>,
    /// The model may think before it answers, at low effort (a move played on its own judgement, #129); otherwise it is
    /// asked not to (`reasoning_effort: none`, Anthropic's thinking off).
    pub think: bool,
}

/// A structured answer.
#[derive(Clone, Debug)]
pub struct Answer {
    pub json: Json,
    /// How the endpoint took it (a provider refusing `json_schema` falls back).
    pub mode: JsonMode,
    pub usage: Usage,
    pub ms: u64,
}

type Job = Pin<Box<dyn Future<Output = ()> + Send>>;

/// The worker every call runs on: one thread with its own runtime, so a caller anywhere (a duel's thread, an admin
/// request, the command line) waits on a channel with a deadline instead of on the network.
static WORKER: LazyLock<tokio::sync::mpsc::UnboundedSender<Job>> = LazyLock::new(|| {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Job>();
    std::thread::Builder::new().name("model-client".into()).spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("the model client's runtime");
        runtime.block_on(async move {
            while let Some(job) = rx.recv().await {
                tokio::spawn(job);
            }
        });
    }).expect("the model client's thread");
    tx
});

/// The HTTP client: Mozilla's roots for `https` providers (as Desktop's GitHub client), plain `http` for local ones.
static HTTP: LazyLock<reqwest::Client> = LazyLock::new(|| {
    let _ = yo3_tunnel::tokio_rustls::rustls::crypto::ring::default_provider().install_default();
    let roots = webpki_root_certs::TLS_SERVER_ROOT_CERTS.iter().map(|der| reqwest::Certificate::from_der(der.as_ref()).expect("bundled Mozilla certificate"));
    reqwest::Client::builder().tls_certs_only(roots).connect_timeout(Duration::from_secs(5)).build().expect("the model client")
});

/// Runs `call` on the worker and waits at most `wait` for it.
fn run<T: Send + 'static>(wait: Duration, call: impl Future<Output = Result<T, ModelError>> + Send + 'static) -> Result<T, ModelError> {
    let (tx, rx) = std::sync::mpsc::channel();
    let job: Job = Box::pin(async move {
        let done = tokio::time::timeout(wait, call).await.unwrap_or(Err(ModelError::Timeout));
        let _ = tx.send(done);
    });
    WORKER.send(job).map_err(|_| ModelError::Unreachable("the model client stopped".into()))?;
    let receive = || rx.recv_timeout(wait + Duration::from_millis(250)).unwrap_or(Err(ModelError::Timeout));
    match tokio::runtime::Handle::try_current().map(|h| h.runtime_flavor()) {
        Ok(tokio::runtime::RuntimeFlavor::MultiThread) => tokio::task::block_in_place(receive),
        _ => receive(),
    }
}

fn excerpt(text: &str) -> String {
    let text = text.trim();
    match text.char_indices().nth(EXCERPT) {
        Some((i, _)) => format!("{}…", &text[..i]),
        None => text.to_string(),
    }
}

/// A request with the token as the service takes it: Anthropic's as `x-api-key` with its version header, every other as
/// a bearer token; OpenRouter's also name the app (its `X-Title`, shown in the host's OpenRouter activity).
fn request(service: Service, method: reqwest::Method, url: Url, token: Option<&Secret>) -> reqwest::RequestBuilder {
    headers(service, token.map(|t| t.0.as_str())).into_iter().fold(HTTP.request(method, url), |r, (name, value)| r.header(name, value))
}

/// The headers [`request`] sends, the token as `token` (the key, or what stands for it in [`curl`]).
fn headers(service: Service, token: Option<&str>) -> Vec<(&'static str, String)> {
    let mut headers = Vec::new();
    match service {
        Service::Anthropic => headers.push(("anthropic-version", anthropic::VERSION.to_string())),
        Service::OpenRouter => headers.extend([("X-Title", "YO3 Revival".to_string()), ("HTTP-Referer", "https://github.com/usersina/yo3-revival".to_string())]),
        _ => {}
    }
    match token {
        Some(t) if !t.is_empty() && service == Service::Anthropic => headers.push(("x-api-key", t.to_string())),
        Some(t) if !t.is_empty() => headers.push(("authorization", format!("Bearer {t}"))),
        _ => {}
    }
    headers
}

fn unreachable(e: &reqwest::Error) -> ModelError {
    if e.is_timeout() { return ModelError::Timeout }
    // reqwest's message names the URL, never the token.
    let mut why = e.to_string();
    let mut source = std::error::Error::source(e);
    while let Some(s) = source {
        why = format!("{why}: {s}");
        source = s.source();
    }
    ModelError::Unreachable(excerpt(&why))
}

/// The models a provider lists, sorted: their ids, and those it says are free (OpenRouter's prices).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listed {
    pub ids: Vec<String>,
    pub free: Vec<String>,
}

/// Words in a model id that mark a model that doesn't chat (pictures, speech, embeddings), on the services whose lists
/// mix them in (OpenAI's and Gemini's); OpenRouter says what each model makes.
const NOT_CHAT: [&str; 14] = ["embedding", "tts", "whisper", "dall-e", "moderation", "transcribe", "realtime", "-audio", "image", "imagen", "veo", "aqa", "babbage", "davinci"];

/// The models `base` lists (`GET {base}/models`, the OpenAI shape `{data: [{id}]}`), sorted; none when the provider
/// has no list (HTTP 404). Gemini's `models/` prefix is left out (its chat takes the bare name), and models that make
/// no text are left out of OpenAI's, Gemini's and OpenRouter's lists.
pub fn models(service: Service, base: &Url, token: Option<&Secret>, wait: Duration) -> Result<Option<Listed>, ModelError> {
    let (url, token) = (endpoint(base, "models"), token.cloned());
    run(wait, async move {
        let response = request(service, reqwest::Method::GET, url, token.as_ref()).send().await.map_err(|e| unreachable(&e))?;
        let status = response.status().as_u16();
        let body = response.text().await.map_err(|e| unreachable(&e))?;
        match status {
            200..=299 => {}
            404 => return Ok(None),
            _ => return Err(failed(status, &body).unwrap_or_else(|| ModelError::Status(status, said(&body)))),
        }
        let value: Json = serde_json::from_str(&body).map_err(|_| ModelError::Garbage(excerpt(&body)))?;
        let mut listed = Listed::default();
        for m in value["data"].as_array().into_iter().flatten() {
            let Some(id) = m["id"].as_str() else { continue };
            let id = if service == Service::Gemini { id.trim_start_matches("models/") } else { id };
            let chats = match service {
                Service::OpenAi | Service::Gemini => !NOT_CHAT.iter().any(|w| id.to_ascii_lowercase().contains(w)),
                Service::OpenRouter => m["architecture"]["output_modalities"].as_array().is_none_or(|o| o.iter().any(|x| x == "text")),
                _ => true,
            };
            if !chats { continue }
            let price = |k: &str| m["pricing"][k].as_str().and_then(|p| p.parse::<f64>().ok());
            if service == Service::OpenRouter && price("prompt") == Some(0.0) && price("completion") == Some(0.0) { listed.free.push(id.to_string()) }
            listed.ids.push(id.to_string());
        }
        listed.ids.sort();
        listed.ids.dedup();
        listed.free.sort();
        listed.free.dedup();
        // OpenRouter's own free router first: it sends each request to a free model that is up, where one free model
        // alone is often rate-limited.
        if let Some(i) = listed.free.iter().position(|m| m == "openrouter/free") { let router = listed.free.remove(i); listed.free.insert(0, router) }
        Ok(Some(listed))
    })
}

/// One way of asking for a structured answer, from the best to the plainest: the JSON mode, whether the model is asked
/// not to think (`reasoning_effort`), and whether the token cap is sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    pub mode: JsonMode,
    pub effort: bool,
    pub cap: bool,
}

impl Shape {
    /// Every shape from `start` on: with `reasoning_effort`, then without it, then each plainer JSON mode, then plain
    /// text without the cap.
    fn ladder(start: JsonMode) -> Vec<Shape> {
        let mut shapes = vec![Shape { mode: start, effort: true, cap: true }];
        let mut mode = Some(start);
        while let Some(m) = mode {
            shapes.push(Shape { mode: m, effort: false, cap: true });
            mode = m.next();
        }
        shapes.push(Shape { mode: JsonMode::Text, effort: false, cap: false });
        shapes
    }
}

/// The shape each address and model last answered to: asked that way from then on, for this run.
static SHAPES: LazyLock<std::sync::Mutex<std::collections::HashMap<String, Shape>>> = LazyLock::new(Default::default);

/// The chat request in `shape`. `effort` asks the model not to think first (`reasoning_effort: none`): a thinking model
/// such as qwen3 spent about 20 s thinking on a CPU before a one-word answer that took 1.2 s without, and a duel's calls
/// have seconds. OpenAI's cap is `max_completion_tokens` (its newer models refuse `max_tokens`).
fn chat_body(service: Service, model: &str, chat: &Chat, shape: Shape) -> Json {
    let mut system = chat.system.clone();
    if shape.mode != JsonMode::JsonSchema {
        system.push_str(&format!("\n\nReply with one JSON object only, matching this JSON schema:\n{}", chat.schema));
    }
    let mut body = json!({ "model": model, "messages": [{ "role": "system", "content": system }, { "role": "user", "content": chat.user }] });
    if let Some(max) = chat.max_tokens.filter(|_| shape.cap) {
        body[if service == Service::OpenAi { "max_completion_tokens" } else { "max_tokens" }] = json!(max);
    }
    if shape.effort {
        body["reasoning_effort"] = json!(if chat.think { "low" } else { "none" });
    }
    match shape.mode {
        JsonMode::JsonSchema => body["response_format"] = json!({ "type": "json_schema", "json_schema": { "name": chat.name, "strict": true, "schema": chat.schema } }),
        JsonMode::JsonObject => body["response_format"] = json!({ "type": "json_object" }),
        JsonMode::Text => {}
    }
    body
}

/// Whether an error body says the model is unknown.
fn unknown_model(body: &str) -> bool {
    let body = body.to_ascii_lowercase();
    body.contains("model") && ["not found", "does not exist", "unknown", "invalid model", "not a valid model", "no such", "not available", "model_not_found"].iter().any(|w| body.contains(w))
}

/// The JSON object a reply's text holds: the whole text; else the last whole object in it (words or code fences around
/// it, or a model that answered, reconsidered in words and answered again: Claude Opus 4.6); else one object cut short
/// only of its closing brackets, closed (Claude Sonnet 5 through Anthropic's OpenAI-compatible layer sometimes ends its
/// answer without the last `}`, #117's benchmark).
fn json_in(text: &str) -> Option<Json> {
    let text = text.trim();
    if let Ok(v @ Json::Object(_)) = serde_json::from_str(text) { return Some(v) }
    let mut last = None;
    let mut at = 0;
    while let Some(start) = text[at..].find('{').map(|i| at + i) {
        let mut objects = serde_json::Deserializer::from_str(&text[start..]).into_iter::<Json>();
        match objects.next() {
            Some(Ok(v @ Json::Object(_))) => {
                last = Some(v);
                at = start + objects.byte_offset();
            }
            // An object the text ends inside: the objects in it are its parts, not answers.
            Some(Err(e)) if e.is_eof() => break,
            _ => at = start + 1,
        }
    }
    last.or_else(|| closed(&text[text.find('{')?..]))
}

/// `text`, one JSON object missing only its closing brackets (no string left open), with them added.
fn closed(text: &str) -> Option<Json> {
    let (mut open, mut in_string, mut escaped) = (Vec::new(), false, false);
    for c in text.chars() {
        match (in_string, c) {
            (true, _) if escaped => escaped = false,
            (true, '\\') => escaped = true,
            (true, '"') => in_string = false,
            (true, _) => {}
            (false, '"') => in_string = true,
            (false, '{') => open.push('}'),
            (false, '[') => open.push(']'),
            (false, '}' | ']') if open.pop() != Some(c) => return None,
            _ => {}
        }
    }
    if in_string || open.is_empty() { return None }
    let whole: String = text.chars().chain(open.into_iter().rev()).collect();
    match serde_json::from_str(&whole) {
        Ok(v @ Json::Object(_)) => Some(v),
        _ => None,
    }
}

/// `answer` has every field `schema` requires (its top level).
fn shaped(answer: &Json, schema: &Json) -> Result<(), ModelError> {
    let missing: Vec<&str> = schema["required"].as_array().into_iter().flatten().filter_map(Json::as_str).filter(|k| answer.get(*k).is_none()).collect();
    if missing.is_empty() { Ok(()) } else { Err(ModelError::WrongShape(format!("no {}", missing.join(", ")))) }
}

/// Asks `chat` of `endpoint` within `wait` for all of it: Anthropic's on its Messages API, every other on the chat
/// completions API down the [`Shape`] ladder while the provider refuses the request. The outcome counts in [`health`].
pub fn chat(endpoint: &Endpoint, chat: &Chat, wait: Duration) -> Result<Answer, ModelError> {
    let result = match endpoint.service {
        Service::Anthropic => anthropic::chat(endpoint, chat, wait),
        _ => completions(endpoint, chat, wait),
    };
    note(endpoint, &result);
    result
}

fn completions(endpoint: &Endpoint, chat: &Chat, wait: Duration) -> Result<Answer, ModelError> {
    let (service, url, token, model, chat) = (endpoint.service, self::endpoint(&endpoint.base, "chat/completions"), endpoint.token.clone(), endpoint.model.clone(), chat.clone());
    let key = format!("{url} {model}");
    let ladder = Shape::ladder(endpoint.json_mode);
    let remembered = SHAPES.lock().unwrap_or_else(|e| e.into_inner()).get(&key).copied();
    let from = remembered.and_then(|r| ladder.iter().position(|s| *s == r)).unwrap_or(0);
    run(wait, async move {
        let started = Instant::now();
        let mut first_refusal: Option<ModelError> = None;
        for shape in &ladder[from..] {
            let body = chat_body(service, &model, &chat, *shape).to_string();
            let response = request(service, reqwest::Method::POST, url.clone(), token.as_ref()).header("content-type", "application/json").body(body)
                .send().await.map_err(|e| unreachable(&e))?;
            let status = response.status().as_u16();
            let text = response.text().await.map_err(|e| unreachable(&e))?;
            if let Some(e) = failed(status, &text) { return Err(e) }
            match status {
                200..=299 => {}
                400 | 404 | 422 if unknown_model(&text) => return Err(ModelError::NoSuchModel(said(&text))),
                // A refusal of this request, whatever the provider's words: asked again more simply.
                400 | 404 | 405 | 413 | 415 | 422 => {
                    tracing::debug!("{} refused {shape:?} (HTTP {status}): {}", url.host_str().unwrap_or_default(), said(&text));
                    first_refusal.get_or_insert(ModelError::Status(status, said(&text)));
                    continue;
                }
                _ => return Err(ModelError::Status(status, said(&text))),
            }
            let value: Json = serde_json::from_str(&text).map_err(|_| ModelError::Garbage(excerpt(&text)))?;
            // OpenRouter answers some upstream failures with HTTP 200 and an error object.
            if value["error"].is_object() && value["choices"].is_null() {
                let code = value["error"]["code"].as_u64().and_then(|c| u16::try_from(c).ok()).unwrap_or(502);
                return Err(failed(code, &text).unwrap_or_else(|| ModelError::Status(code, said(&text))));
            }
            let content = value["choices"][0]["message"]["content"].as_str().unwrap_or_default();
            if content.trim().is_empty() && value["choices"][0]["finish_reason"] == "length" { return Err(ModelError::CutOff) }
            let Some(json) = json_in(content) else {
                tracing::debug!("an answer that is not JSON ({:?}): {content:?}", value["choices"][0]["finish_reason"]);
                return Err(ModelError::Garbage(excerpt(if content.is_empty() { &text } else { content })));
            };
            shaped(&json, &chat.schema)?;
            SHAPES.lock().unwrap_or_else(|e| e.into_inner()).insert(key.clone(), *shape);
            let usage = Usage { prompt: value["usage"]["prompt_tokens"].as_u64().unwrap_or(0), completion: value["usage"]["completion_tokens"].as_u64().unwrap_or(0) };
            return Ok(Answer { json, mode: shape.mode, usage, ms: started.elapsed().as_millis() as u64 });
        }
        Err(first_refusal.unwrap_or(ModelError::Status(400, "refused".into())))
    })
}

/// How a provider's calls went in this run: those since its last answer that failed, and the last failure.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Health {
    pub answered: u64,
    /// Calls that failed since the last one answered.
    pub failing: u64,
    pub last_error: Option<ModelError>,
}

static HEALTH: LazyLock<std::sync::Mutex<std::collections::HashMap<String, Health>>> = LazyLock::new(Default::default);

fn health_key(endpoint: &Endpoint) -> String { format!("{} {}", endpoint.base, endpoint.model) }

fn note<T>(endpoint: &Endpoint, result: &Result<T, ModelError>) {
    let mut all = HEALTH.lock().unwrap_or_else(|e| e.into_inner());
    let h = all.entry(health_key(endpoint)).or_default();
    match result {
        Ok(_) => { h.answered += 1; h.failing = 0; h.last_error = None }
        Err(e) => { h.failing += 1; h.last_error = Some(e.clone()) }
    }
}

/// How `endpoint`'s calls went in this run (none: no call yet).
pub fn health(endpoint: &Endpoint) -> Option<Health> {
    HEALTH.lock().unwrap_or_else(|e| e.into_inner()).get(&health_key(endpoint)).cloned()
}

pub(crate) mod anthropic {
    //! Anthropic's Messages API (`POST {base}/messages`): the schema as `output_config.format`, which Anthropic enforces,
    //! and the model asked not to think. Which thinking settings a model takes differs (Claude Opus 5 and Haiku 5.5 take
    //! `disabled`, Sonnet 5.5 asks for `between_tools`, Opus 5.5 always thinks, older models think only when asked), so
    //! a call starts with the quietest and follows what Anthropic's refusal says, remembered per model for the run.
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex};
    use std::time::{Duration, Instant};

    use serde_json::{Value as Json, json};

    use super::{Answer, Chat, Endpoint, JsonMode, ModelError, Service, Usage, excerpt, failed, json_in, run, said, shaped, unknown_model, unreachable};

    /// The API version every request names.
    pub const VERSION: &str = "2023-06-01";

    /// How a model is asked not to think: `thinking` (none: the field left out) and `effort: low`.
    #[derive(Clone, Debug, PartialEq)]
    struct Quiet {
        thinking: Option<Json>,
        effort: bool,
    }

    impl Quiet {
        /// The first try: thinking off, or adaptive (the model decides how much, at low effort) when it may `think`.
        fn first(think: bool) -> Quiet {
            Quiet { thinking: Some(json!({ "type": if think { "adaptive" } else { "disabled" } })), effort: true }
        }
    }

    /// The test's first request body (see [`super::curl`]).
    pub(super) fn test_body(model: &str) -> Json {
        body(model, &super::test_chat(), &Quiet::first(false))
    }

    impl Quiet {
        /// What to try after Anthropic refused this with `body`; None when the refusal is about something else.
        fn after(&self, body: &str) -> Option<Quiet> {
            let body = body.to_ascii_lowercase();
            if body.contains("between_tools") && self.thinking.as_ref().is_some_and(|t| t["type"] == "disabled") {
                return Some(Quiet { thinking: Some(json!({ "type": "between_tools" })), ..self.clone() });
            }
            if body.contains("thinking") && self.thinking.is_some() {
                return Some(Quiet { thinking: None, ..self.clone() });
            }
            if body.contains("effort") && self.effort {
                return Some(Quiet { effort: false, ..self.clone() });
            }
            None
        }
    }

    /// What each model (by base URL and model) took, for this run.
    static QUIET: LazyLock<Mutex<HashMap<String, Quiet>>> = LazyLock::new(Default::default);

    /// The schema without the keywords Anthropic's structured outputs refuse (string, number and array bounds): the
    /// callers check those themselves (a line is cut to its cap, a confidence clamped).
    pub fn schema(schema: &Json) -> Json {
        match schema {
            Json::Object(map) => Json::Object(map.iter()
                .filter(|(k, _)| !["minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum", "multipleOf", "minLength", "maxLength", "minItems", "maxItems"].contains(&k.as_str()))
                .map(|(k, v)| (k.clone(), self::schema(v))).collect()),
            Json::Array(items) => Json::Array(items.iter().map(self::schema).collect()),
            other => other.clone(),
        }
    }

    fn body(model: &str, chat: &Chat, quiet: &Quiet) -> Json {
        let mut output = json!({ "format": { "type": "json_schema", "schema": schema(&chat.schema) } });
        if quiet.effort {
            output["effort"] = json!("low");
        }
        let mut body = json!({ "model": model, "max_tokens": chat.max_tokens.unwrap_or(1024), "system": chat.system,
            "messages": [{ "role": "user", "content": chat.user }], "output_config": output });
        if let Some(thinking) = &quiet.thinking {
            body["thinking"] = thinking.clone();
        }
        body
    }

    pub fn chat(endpoint: &Endpoint, chat: &Chat, wait: Duration) -> Result<Answer, ModelError> {
        let url = super::endpoint(&endpoint.base, "messages");
        let (token, model, chat) = (endpoint.token.clone(), endpoint.model.clone(), chat.clone());
        let key = format!("{url} {model} {}", chat.think);
        run(wait, async move {
            let started = Instant::now();
            let mut quiet = QUIET.lock().unwrap_or_else(|e| e.into_inner()).get(&key).cloned().unwrap_or_else(|| Quiet::first(chat.think));
            loop {
                let request = super::request(Service::Anthropic, reqwest::Method::POST, url.clone(), token.as_ref()).header("content-type", "application/json");
                let response = request.body(body(&model, &chat, &quiet).to_string()).send().await.map_err(|e| unreachable(&e))?;
                let status = response.status().as_u16();
                let text = response.text().await.map_err(|e| unreachable(&e))?;
                if let Some(e) = failed(status, &text) { return Err(e) }
                match status {
                    200..=299 => {}
                    404 => return Err(ModelError::NoSuchModel(said(&text))),
                    400 if unknown_model(&text) => return Err(ModelError::NoSuchModel(said(&text))),
                    400 => match quiet.after(&text) {
                        Some(next) => {
                            QUIET.lock().unwrap_or_else(|e| e.into_inner()).insert(key.clone(), next.clone());
                            quiet = next;
                            continue;
                        }
                        None => return Err(ModelError::Status(status, said(&text))),
                    },
                    _ => return Err(ModelError::Status(status, said(&text))),
                }
                let value: Json = serde_json::from_str(&text).map_err(|_| ModelError::Garbage(excerpt(&text)))?;
                let content: String = value["content"].as_array().into_iter().flatten().filter(|b| b["type"] == "text").filter_map(|b| b["text"].as_str()).collect();
                match value["stop_reason"].as_str() {
                    Some("refusal") => return Err(ModelError::Garbage("the model refused to answer".into())),
                    Some("max_tokens") if content.trim().is_empty() => return Err(ModelError::CutOff),
                    _ => {}
                }
                let Some(json) = json_in(&content) else {
                    tracing::debug!("an answer that is not JSON ({:?}): {content:?}", value["stop_reason"]);
                    return Err(ModelError::Garbage(excerpt(if content.is_empty() { &text } else { &content })));
                };
                shaped(&json, &chat.schema)?;
                let usage = Usage { prompt: value["usage"]["input_tokens"].as_u64().unwrap_or(0), completion: value["usage"]["output_tokens"].as_u64().unwrap_or(0) };
                return Ok(Answer { json, mode: JsonMode::JsonSchema, usage, ms: started.elapsed().as_millis() as u64 });
            }
        })
    }
}

/// What a provider's test found, step by step: reachable, then the token accepted, then the model answering a
/// schema-bound question.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct TestReport {
    pub reachable: bool,
    /// How many models the provider listed (none: it has no list).
    pub models: Option<usize>,
    pub token_accepted: bool,
    pub model_answered: bool,
    /// How the endpoint takes JSON (json_schema, json_object or text), once the model answered.
    pub json_mode: Option<JsonMode>,
    /// The model's answer time, in milliseconds.
    pub ms: Option<u64>,
    /// The step that failed: `unreachable`, `token` or `model`.
    pub failed: Option<String>,
    /// What the test found: the answer's time, or what is wrong and what to do, in a sentence for the host.
    pub message: String,
    /// The provider's own words about a failure, when it gave any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// The test's question: a tiny schema-bound one, enough for a thinking model to answer.
fn test_chat() -> Chat {
    Chat {
        system: "You are a connection check. Answer in JSON.".into(),
        user: "Reply with ok set to true.".into(),
        name: "check",
        schema: json!({ "type": "object", "properties": { "ok": { "type": "boolean" } }, "required": ["ok"], "additionalProperties": false }),
        max_tokens: Some(256 + THINKING_ROOM),
        think: false,
    }
}

/// The test's first chat request as a curl command, as [`test`] sends it: the same address, headers and body. `token`
/// is the key, or what stands for it on screen.
pub fn curl(service: Service, base: &Url, model: &str, token: Option<&str>) -> String {
    let (path, body) = match service {
        Service::Anthropic => ("messages", anthropic::test_body(model)),
        _ => ("chat/completions", chat_body(service, model, &test_chat(), Shape { mode: JsonMode::JsonSchema, effort: true, cap: true })),
    };
    let quote = |s: &str| format!("'{}'", s.replace('\'', r"'\''"));
    let mut lines = vec![format!("curl {}", quote(endpoint(base, path).as_str()))];
    for (name, value) in headers(service, token) { lines.push(format!("  -H {}", quote(&format!("{name}: {value}")))) }
    lines.push(format!("  -H {}", quote("content-type: application/json")));
    lines.push(format!("  -d {}", quote(&serde_json::to_string_pretty(&body).unwrap_or_default())));
    lines.join(" \\\n")
}

/// Tests `endpoint` (its JSON mode ignored: the test starts from json_schema), each step within `wait`.
pub fn test(endpoint: &Endpoint, wait: Duration) -> TestReport {
    let mut report = TestReport::default();
    let fail = |mut report: TestReport, step: &str, e: &ModelError| {
        let explained = e.explain();
        report.failed = Some(step.into());
        report.message = explained.sentence;
        report.detail = explained.detail;
        report
    };
    match models(endpoint.service, &endpoint.base, endpoint.token.as_ref(), wait) {
        Ok(list) => {
            report.reachable = true;
            report.models = list.map(|l| l.ids.len());
        }
        Err(e @ ModelError::KeyRefused) => {
            report.reachable = true;
            return fail(report, "token", &e);
        }
        Err(e @ (ModelError::Unreachable(_) | ModelError::Timeout)) => return fail(report, "unreachable", &e),
        // An answer, if a strange one: the provider is there.
        Err(_) => report.reachable = true,
    }
    if endpoint.service.needs_key() && endpoint.token.as_ref().is_none_or(|t| t.0.trim().is_empty()) {
        report.failed = Some("token".into());
        report.message = format!("{} needs an API key: paste one from its keys page.", endpoint.service.label());
        return report;
    }
    let first = Endpoint { json_mode: JsonMode::JsonSchema, ..endpoint.clone() };
    match chat(&first, &test_chat(), wait) {
        Ok(answer) => {
            report.token_accepted = true;
            report.model_answered = true;
            report.json_mode = Some(answer.mode);
            report.ms = Some(answer.ms);
            report.message = format!("{} answered in {} ms (JSON: {}).", endpoint.model, answer.ms, answer.mode.as_str());
            report
        }
        Err(e @ ModelError::KeyRefused) => fail(report, "token", &e),
        Err(e @ ModelError::Unreachable(_)) => fail(report, "unreachable", &e),
        Err(e) => {
            report.token_accepted = true;
            fail(report, "model", &e)
        }
    }
}

#[cfg(test)]
pub(crate) mod fake {
    //! A fake OpenAI-compatible provider for tests, on its own thread and runtime.
    use std::net::SocketAddr;
    use std::sync::{Arc, Mutex};

    use axum::extract::State;
    use axum::http::{HeaderMap, StatusCode};
    use axum::routing::{get, post};
    use serde_json::{Value as Json, json};

    /// How the fake behaves.
    #[derive(Clone, Debug)]
    pub struct Behaviour {
        /// The token it accepts (none: any).
        pub token: Option<String>,
        pub models: Option<Vec<&'static str>>,
        /// The `response_format` types it refuses with HTTP 400.
        pub refuses: Vec<&'static str>,
        /// The chat's reply text (the message content); `{mode}` is replaced by the request's format type.
        pub content: String,
        /// Answers with this HTTP status and body instead.
        pub status: Option<(u16, &'static str)>,
        pub delay_ms: u64,
        /// The models it has (none: any).
        pub has: Option<Vec<&'static str>>,
        /// Makes the reply text from each chat request instead of `content` (a fake model that reads the schema).
        pub script: Option<Script>,
        /// Refuses `reasoning_effort` with HTTP 400, as a provider without it does.
        pub refuses_reasoning: bool,
        /// Lists its models only with Anthropic's `anthropic-version` header (HTTP 400 without it), as Anthropic does.
        pub wants_version: bool,
        /// On the Messages API, refuses `thinking: disabled` and asks for `between_tools`, as Claude Sonnet 5.5 does.
        pub between_tools: bool,
        /// Refuses a chat request with HTTP 400 and this body when the test holds (a provider's own words for it).
        pub refuse_if: Vec<(Refuses, &'static str)>,
        /// The model list's `data` as given (prices, what each model makes) instead of `models`.
        pub listing: Option<Json>,
    }

    /// Whether a chat request is one the fake refuses.
    pub type Refuses = fn(&Json) -> bool;

    /// A reply made from the request.
    #[derive(Clone)]
    pub struct Script(pub Arc<dyn Fn(&Json) -> String + Send + Sync>);

    impl std::fmt::Debug for Script {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("Script(..)")
        }
    }

    impl Default for Behaviour {
        fn default() -> Behaviour {
            Behaviour { token: None, models: Some(vec!["qwen3:8b", "llama3.2"]), refuses: vec![], content: r#"{"ok": true}"#.into(), status: None, delay_ms: 0, has: None, script: None, refuses_reasoning: false, wants_version: false, between_tools: false, refuse_if: vec![], listing: None }
        }
    }

    /// A running fake: its base URL, and every chat request it received.
    pub struct Fake {
        pub base: String,
        pub requests: Arc<Mutex<Vec<Json>>>,
    }

    struct Shared {
        behaviour: Behaviour,
        requests: Arc<Mutex<Vec<Json>>>,
    }

    fn authorised(b: &Behaviour, headers: &HeaderMap) -> bool {
        b.token.as_ref().is_none_or(|t| headers.get("authorization").and_then(|v| v.to_str().ok()) == Some(&format!("Bearer {t}")))
    }

    pub fn start(behaviour: Behaviour) -> Fake {
        let requests = Arc::new(Mutex::new(vec![]));
        let shared = Arc::new(Shared { behaviour, requests: requests.clone() });
        let (tx, rx) = std::sync::mpsc::channel::<SocketAddr>();
        std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
            runtime.block_on(async move {
                let app = axum::Router::new()
                    .route("/v1/models", get(|State(s): State<Arc<Shared>>, headers: HeaderMap| async move {
                        if !authorised(&s.behaviour, &headers) { return (StatusCode::UNAUTHORIZED, "bad key".to_string()) }
                        if s.behaviour.wants_version && headers.get("anthropic-version").is_none() {
                            return (StatusCode::BAD_REQUEST, r#"{"type":"error","error":{"type":"invalid_request_error","message":"anthropic-version: header is required"}}"#.to_string());
                        }
                        if let Some(data) = &s.behaviour.listing { return (StatusCode::OK, json!({ "data": data }).to_string()) }
                        match &s.behaviour.models {
                            Some(list) => (StatusCode::OK, json!({ "object": "list", "data": list.iter().map(|id| json!({ "id": id, "object": "model" })).collect::<Vec<_>>() }).to_string()),
                            None => (StatusCode::NOT_FOUND, "404 page not found".to_string()),
                        }
                    }))
                    .route("/v1/chat/completions", post(|State(s): State<Arc<Shared>>, headers: HeaderMap, body: String| async move {
                        let b = &s.behaviour;
                        let request: Json = serde_json::from_str(&body).unwrap_or_default();
                        s.requests.lock().unwrap().push(request.clone());
                        if b.delay_ms > 0 { tokio::time::sleep(std::time::Duration::from_millis(b.delay_ms)).await }
                        if !authorised(b, &headers) { return (StatusCode::UNAUTHORIZED, r#"{"error":{"message":"Incorrect API key provided"}}"#.to_string()) }
                        if let Some((code, body)) = b.status { return (StatusCode::from_u16(code).unwrap(), body.to_string()) }
                        let model = request["model"].as_str().unwrap_or_default();
                        if b.has.as_ref().is_some_and(|h| !h.contains(&model)) {
                            return (StatusCode::NOT_FOUND, format!(r#"{{"error":{{"message":"model '{model}' not found"}}}}"#));
                        }
                        if b.refuses_reasoning && request.get("reasoning_effort").is_some() {
                            return (StatusCode::BAD_REQUEST, r#"{"error":{"message":"Unrecognized request argument supplied: reasoning_effort"}}"#.to_string());
                        }
                        if let Some((_, body)) = b.refuse_if.iter().find(|(test, _)| test(&request)) { return (StatusCode::BAD_REQUEST, body.to_string()) }
                        let mode = request["response_format"]["type"].as_str().unwrap_or("text");
                        if b.refuses.contains(&mode) {
                            return (StatusCode::BAD_REQUEST, format!(r#"{{"error":{{"message":"response_format type {mode} is not supported"}}}}"#));
                        }
                        let content = match &b.script {
                            Some(script) => (script.0)(&request),
                            None => b.content.replace("{mode}", mode),
                        };
                        (StatusCode::OK, json!({ "choices": [{ "message": { "role": "assistant", "content": content } }], "usage": { "prompt_tokens": 42, "completion_tokens": 7 } }).to_string())
                    }))
                    .route("/v1/messages", post(|State(s): State<Arc<Shared>>, headers: HeaderMap, body: String| async move {
                        let b = &s.behaviour;
                        let request: Json = serde_json::from_str(&body).unwrap_or_default();
                        s.requests.lock().unwrap().push(request.clone());
                        if headers.get("anthropic-version").is_none() { return (StatusCode::BAD_REQUEST, "anthropic-version: header is required".to_string()) }
                        if b.between_tools && request["thinking"]["type"] == "disabled" {
                            return (StatusCode::BAD_REQUEST, r#"{"type":"error","error":{"type":"invalid_request_error","message":"To turn thinking off on this model, send \"thinking\": {\"type\": \"between_tools\"} instead of {\"type\": \"disabled\"}."}}"#.to_string());
                        }
                        let content = match &b.script {
                            Some(script) => (script.0)(&request),
                            None => b.content.clone(),
                        };
                        (StatusCode::OK, json!({ "content": [{ "type": "thinking", "thinking": "" }, { "type": "text", "text": content }], "stop_reason": "end_turn",
                            "usage": { "input_tokens": 40, "output_tokens": 6 } }).to_string())
                    }))
                    .with_state(shared);
                let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
                tx.send(listener.local_addr().unwrap()).unwrap();
                axum::serve(listener, app).await.unwrap();
            });
        });
        let address = rx.recv().unwrap();
        Fake { base: format!("http://{address}/v1"), requests }
    }
}

#[cfg(test)]
mod tests {
    use super::fake::{self, Behaviour};
    use super::*;

    const WAIT: Duration = Duration::from_secs(5);

    fn endpoint(base: &str, token: Option<&str>, model: &str) -> Endpoint {
        Endpoint::compatible(base_url(base).unwrap(), model, token.map(|t| Secret(t.into())))
    }

    fn ask() -> Chat {
        Chat { system: "Pick.".into(), user: "Which?".into(), name: "pick", schema: json!({ "type": "object", "properties": { "choice": { "type": "integer", "enum": [1, 2] } }, "required": ["choice"], "additionalProperties": false }), max_tokens: None, think: false }
    }

    #[test]
    fn the_json_in_an_answer_is_found_as_models_write_it() {
        let found = |text: &str| json_in(text).map(|v| v["choice"].clone());
        assert_eq!(found(r#"{"choice": 1}"#), Some(json!(1)));
        assert_eq!(found("Here you are:\n```json\n{\"choice\": 2, \"say\": \"a {brace}\"}\n```"), Some(json!(2)));
        // Claude Opus 4.6: an answer, a second thought in words, another answer: the last one counts.
        assert_eq!(found("{\"choice\":2,\"say\":\"x\"}\n\nWait, let me reconsider. Option {3} is worse.\n\n{\"choice\":1,\"say\":\"y\"}"), Some(json!(1)));
        // Claude Sonnet 5: the last brace missing.
        assert_eq!(found(r#"{"choice":1,"confidence":[{"option":1,"p":0.8}],"say":"Setting the stage."#), None, "a string left open is not closed");
        assert_eq!(found(r#"{"choice":1,"confidence":[{"option":1,"p":0.8}],"say":"Setting the stage.""#), Some(json!(1)));
        assert_eq!(found(r#"{"choice":3,"confidence":[{"option":1,"p":0.8}"#), Some(json!(3)));
        assert_eq!(found("I would end the turn"), None);
        assert_eq!(found(r#"{"choice": 1]"#), None, "a wrong bracket is not mended");
    }

    #[test]
    fn anthropic_is_asked_on_its_own_api_with_the_schema_enforced_and_no_thinking() {
        assert_eq!((Service::of_url("https://api.anthropic.com/v1/"), Service::of_url("https://api.deepseek.com/")), (Service::Anthropic, Service::DeepSeek));
        let f = fake::start(Behaviour { content: r#"{"ok": true}"#.into(), ..Behaviour::default() });
        let mut asked = ask_ok();
        asked.schema["properties"]["note"] = json!({ "type": "string", "maxLength": 90 });
        asked.max_tokens = Some(300);
        let answer = anthropic::chat(&endpoint(&f.base, Some("sk-ant"), "claude-haiku-5-5"), &asked, WAIT).unwrap();
        assert_eq!((answer.json["ok"].clone(), answer.usage), (json!(true), Usage { prompt: 40, completion: 6 }), "the text block, not the thinking one");
        let sent = f.requests.lock().unwrap()[0].clone();
        assert_eq!(sent["output_config"], json!({ "format": { "type": "json_schema", "schema": anthropic::schema(&asked.schema) }, "effort": "low" }));
        assert!(sent["output_config"]["format"]["schema"]["properties"]["note"].get("maxLength").is_none(), "bounds Anthropic refuses are left out");
        assert_eq!((sent["thinking"].clone(), sent["system"].clone(), sent["max_tokens"].clone()), (json!({ "type": "disabled" }), json!(asked.system), json!(300)));
        assert_eq!(sent["messages"], json!([{ "role": "user", "content": asked.user }]));
        // A model that turns thinking off another way says so: asked again its way, and remembered.
        let picky = fake::start(Behaviour { between_tools: true, ..Behaviour::default() });
        let e = endpoint(&picky.base, None, "claude-sonnet-5-5");
        assert!(anthropic::chat(&e, &ask_ok(), WAIT).is_ok());
        assert!(anthropic::chat(&e, &ask_ok(), WAIT).is_ok());
        let thinking: Vec<Json> = picky.requests.lock().unwrap().iter().map(|r| r["thinking"]["type"].clone()).collect();
        assert_eq!(thinking, [json!("disabled"), json!("between_tools"), json!("between_tools")]);
    }

    #[test]
    fn anthropics_models_are_listed_with_its_version_header() {
        let anthropic = fake::start(Behaviour { wants_version: true, ..Behaviour::default() });
        assert_eq!(models(Service::Anthropic, &base_url(&anthropic.base).unwrap(), None, WAIT).unwrap().unwrap().ids, ["llama3.2", "qwen3:8b"]);
        assert!(models(Service::Compatible, &base_url(&anthropic.base).unwrap(), None, WAIT).is_err(), "only Anthropic gets its header");
    }

    #[test]
    fn the_model_is_asked_not_to_think_unless_the_provider_refuses_it() {
        let quiet = fake::start(Behaviour::default());
        chat(&endpoint(&quiet.base, None, "m"), &ask_ok(), WAIT).unwrap();
        assert_eq!(quiet.requests.lock().unwrap()[0]["reasoning_effort"], "none");
        let refusing = fake::start(Behaviour { refuses_reasoning: true, ..Behaviour::default() });
        let e = endpoint(&refusing.base, None, "m");
        assert!(chat(&e, &ask_ok(), WAIT).is_ok(), "asked again without it");
        assert!(chat(&e, &ask_ok(), WAIT).is_ok());
        let sent: Vec<bool> = refusing.requests.lock().unwrap().iter().map(|r| r.get("reasoning_effort").is_some()).collect();
        assert_eq!(sent, [true, false, false], "remembered: one refusal, then never sent to that provider");
    }

    #[test]
    fn a_chat_that_may_think_asks_for_low_effort_thinking() {
        let thinking = Chat { think: true, ..ask_ok() };
        let open = fake::start(Behaviour::default());
        chat(&endpoint(&open.base, None, "m"), &thinking, WAIT).unwrap();
        assert_eq!(open.requests.lock().unwrap()[0]["reasoning_effort"], "low");
        let claude = fake::start(Behaviour { content: r#"{"ok": true}"#.into(), ..Behaviour::default() });
        anthropic::chat(&endpoint(&claude.base, Some("sk-ant"), "claude-haiku-5-5"), &thinking, WAIT).unwrap();
        let sent = claude.requests.lock().unwrap()[0].clone();
        assert_eq!((sent["thinking"].clone(), sent["output_config"]["effort"].clone()), (json!({ "type": "adaptive" }), json!("low")));
    }

    fn ask_ok() -> Chat {
        Chat { system: "Check.".into(), user: "ok?".into(), name: "check", schema: json!({ "type": "object", "properties": { "ok": { "type": "boolean" } }, "required": ["ok"] }), max_tokens: None, think: false }
    }

    #[test]
    fn a_base_url_is_http_or_https_without_secrets_or_queries() {
        assert_eq!(base_url("http://localhost:11434/v1/").unwrap().as_str(), "http://localhost:11434/v1");
        assert_eq!(base_url(" https://openrouter.ai/api/v1 ").unwrap().as_str(), "https://openrouter.ai/api/v1");
        assert_eq!(super::endpoint(&base_url("http://h/v1").unwrap(), "models").as_str(), "http://h/v1/models");
        assert!(base_url("ftp://h/v1").unwrap_err().contains("http"));
        assert!(base_url("http://user:secret@h/v1").unwrap_err().contains("token"));
        assert!(base_url("http://h/v1?key=1").is_err() && base_url("not a url").is_err());
    }

    #[test]
    fn a_token_opens_only_with_its_key_and_never_shows_in_debug() {
        let (key, other) = ([7u8; 32], [8u8; 32]);
        let sealed = seal_token(&key, "sk-secret");
        assert!(!sealed.contains("sk-secret"));
        assert_eq!(open_token(&key, &sealed).as_deref(), Some("sk-secret"));
        assert_eq!(open_token(&other, &sealed), None);
        assert_eq!(open_token(&key, &crate::staff_mfa::seal(&key, 1, b"sk-secret")), None, "a seed sealed for staff doesn't open here");
        assert_eq!(format!("{:?}", Secret("sk-secret".into())), "Secret(..)");
    }

    #[test]
    fn the_models_are_listed_with_the_token_and_a_missing_list_is_none() {
        let f = fake::start(Behaviour { token: Some("sk-1".into()), ..Behaviour::default() });
        let base = base_url(&f.base).unwrap();
        assert_eq!(models(Service::Compatible, &base, Some(&Secret("sk-1".into())), WAIT).unwrap().unwrap().ids, ["llama3.2", "qwen3:8b"]);
        assert_eq!(models(Service::Compatible, &base, Some(&Secret("wrong".into())), WAIT), Err(ModelError::KeyRefused));
        let none = fake::start(Behaviour { models: None, ..Behaviour::default() });
        assert_eq!(models(Service::Compatible, &base_url(&none.base).unwrap(), None, WAIT).unwrap(), None);
        let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let gone = base_url(&format!("http://{closed}/v1")).unwrap();
        assert!(matches!(models(Service::Compatible, &gone, None, WAIT), Err(ModelError::Unreachable(_))));
    }

    #[test]
    fn a_chat_sends_its_schema_natively_and_counts_the_tokens() {
        let f = fake::start(Behaviour { content: r#"{"choice": 2}"#.into(), ..Behaviour::default() });
        let answer = chat(&endpoint(&f.base, None, "qwen3:8b"), &ask(), WAIT).unwrap();
        assert_eq!((answer.json["choice"].as_u64(), answer.mode, answer.usage), (Some(2), JsonMode::JsonSchema, Usage { prompt: 42, completion: 7 }));
        let sent = f.requests.lock().unwrap()[0].clone();
        assert_eq!(sent["response_format"]["type"], "json_schema");
        assert_eq!(sent["response_format"]["json_schema"]["strict"], true);
        assert_eq!(sent["response_format"]["json_schema"]["schema"]["properties"]["choice"]["enum"], json!([1, 2]));
        assert_eq!(sent["model"], "qwen3:8b");
    }

    #[test]
    fn a_provider_refusing_json_schema_gets_json_object_then_plain_text() {
        let f = fake::start(Behaviour { refuses: vec!["json_schema"], content: r#"{"choice": 1}"#.into(), ..Behaviour::default() });
        let answer = chat(&endpoint(&f.base, None, "m"), &ask(), WAIT).unwrap();
        assert_eq!(answer.mode, JsonMode::JsonObject);
        let sent = f.requests.lock().unwrap().clone();
        assert!(sent[2]["messages"][0]["content"].as_str().unwrap().contains("\"enum\":[1,2]"), "the schema goes into the prompt: {sent:?}");
        let g = fake::start(Behaviour { refuses: vec!["json_schema", "json_object"], content: "Sure! ```json\n{\"choice\": 2}\n```".into(), ..Behaviour::default() });
        let answer = chat(&endpoint(&g.base, None, "m"), &ask(), WAIT).unwrap();
        assert_eq!((answer.mode, answer.json["choice"].as_u64()), (JsonMode::Text, Some(2)));
        assert!(g.requests.lock().unwrap()[3].get("response_format").is_none());
    }

    #[test]
    fn a_slow_broken_or_misshapen_answer_is_an_error_within_the_deadline() {
        let slow = fake::start(Behaviour { delay_ms: 3000, ..Behaviour::default() });
        let started = Instant::now();
        assert_eq!(chat(&endpoint(&slow.base, None, "m"), &ask(), Duration::from_millis(300)).unwrap_err(), ModelError::Timeout);
        assert!(started.elapsed() < Duration::from_millis(1000), "{:?}", started.elapsed());
        let broken = fake::start(Behaviour { status: Some((500, "upstream exploded")), ..Behaviour::default() });
        assert_eq!(chat(&endpoint(&broken.base, None, "m"), &ask(), WAIT).unwrap_err(), ModelError::Status(500, "upstream exploded".into()));
        let garbage = fake::start(Behaviour { content: "I pick the second one".into(), ..Behaviour::default() });
        assert!(matches!(chat(&endpoint(&garbage.base, None, "m"), &ask(), WAIT), Err(ModelError::Garbage(_))));
        let wrong = fake::start(Behaviour { content: r#"{"pick": 2}"#.into(), ..Behaviour::default() });
        assert_eq!(chat(&endpoint(&wrong.base, None, "m"), &ask(), WAIT).unwrap_err(), ModelError::WrongShape("no choice".into()));
        let refused = fake::start(Behaviour { token: Some("sk-1".into()), ..Behaviour::default() });
        assert_eq!(chat(&endpoint(&refused.base, Some("nope"), "m"), &ask(), WAIT).unwrap_err(), ModelError::KeyRefused);
        let unknown = fake::start(Behaviour { has: Some(vec!["qwen3:8b"]), ..Behaviour::default() });
        assert!(matches!(chat(&endpoint(&unknown.base, None, "gpt-9"), &ask(), WAIT), Err(ModelError::NoSuchModel(_))));
    }

    #[test]
    fn the_test_names_the_step_that_failed_and_the_json_mode_that_works() {
        let f = fake::start(Behaviour { token: Some("sk-1".into()), has: Some(vec!["qwen3:8b"]), refuses: vec!["json_schema"], ..Behaviour::default() });
        let ok = test(&endpoint(&f.base, Some("sk-1"), "qwen3:8b"), WAIT);
        assert!(ok.reachable && ok.token_accepted && ok.model_answered && ok.failed.is_none(), "{ok:?}");
        assert_eq!((ok.models, ok.json_mode), (Some(2), Some(JsonMode::JsonObject)));
        let key = test(&endpoint(&f.base, Some("wrong"), "qwen3:8b"), WAIT);
        assert_eq!((key.reachable, key.failed.as_deref()), (true, Some("token")), "{key:?}");
        let model = test(&endpoint(&f.base, Some("sk-1"), "gpt-9"), WAIT);
        assert_eq!((model.token_accepted, model.failed.as_deref()), (true, Some("model")), "{model:?}");
        assert!(model.detail.as_deref().is_some_and(|d| d.contains("gpt-9")), "the provider's words: {model:?}");
        let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let gone = test(&endpoint(&format!("http://{closed}/v1"), None, "m"), WAIT);
        assert_eq!((gone.reachable, gone.failed.as_deref()), (false, Some("unreachable")));
    }

    #[test]
    fn a_refusal_in_any_words_is_asked_again_more_simply_and_remembered() {
        // Gemini's words (#130): thinking can't be turned off, and its schema check refuses additionalProperties.
        let gemini = fake::start(Behaviour { refuse_if: vec![
            (|r| r.get("reasoning_effort").is_some(), r#"[{"error":{"code":400,"message":"Budget 0 is invalid. This model only works in thinking mode.","status":"INVALID_ARGUMENT"}}]"#),
            (|r| r["response_format"]["type"] == "json_schema", r#"[{"error":{"code":400,"message":"Invalid JSON payload received. Unknown name \"additionalProperties\" at 'generation_config.response_schema': Cannot find field.","status":"INVALID_ARGUMENT"}}]"#),
        ], ..Behaviour::default() });
        let e = endpoint(&gemini.base, None, "gemini-3.5-flash-lite");
        assert_eq!(chat(&e, &ask_ok(), WAIT).unwrap().mode, JsonMode::JsonObject);
        assert_eq!(gemini.requests.lock().unwrap().len(), 3, "with reasoning_effort, json_schema without it, then json_object");
        assert!(chat(&e, &ask_ok(), WAIT).is_ok());
        assert_eq!(gemini.requests.lock().unwrap().len(), 4, "the shape that answered is asked first from then on");
        // A provider that refuses every shape: its first words are the error, and the host is told what they mean.
        let never = fake::start(Behaviour { refuse_if: vec![(|_| true, r#"{"error":{"message":"Extra inputs are not permitted"}}"#)], ..Behaviour::default() });
        let error = chat(&endpoint(&never.base, None, "m"), &ask_ok(), WAIT).unwrap_err();
        assert_eq!(error, ModelError::Status(400, "Extra inputs are not permitted".into()));
        assert_eq!(never.requests.lock().unwrap().len(), Shape::ladder(JsonMode::JsonSchema).len());
        assert!(never.requests.lock().unwrap().last().unwrap().get("max_tokens").is_none(), "the plainest shape sends no cap");
        assert_eq!(error.explain().detail.as_deref(), Some("HTTP 400: Extra inputs are not permitted"));
    }

    #[test]
    fn a_rate_limit_no_credit_and_an_error_in_a_good_answer_are_named_with_the_providers_words() {
        const BUSY: &str = r#"{"error":{"message":"Provider returned error","code":429,"metadata":{"raw":"google/gemma-4-31b-it:free is temporarily rate-limited upstream.","provider_name":"Google AI Studio"}}}"#;
        let busy = fake::start(Behaviour { status: Some((429, BUSY)), ..Behaviour::default() });
        let e = chat(&endpoint(&busy.base, None, "m"), &ask_ok(), WAIT).unwrap_err();
        assert_eq!(e, ModelError::RateLimited("Provider returned error: google/gemma-4-31b-it:free is temporarily rate-limited upstream.".into()));
        assert!(e.explain().sentence.contains("wait a minute") && e.explain().detail.unwrap().contains("rate-limited upstream"));
        assert_eq!(busy.requests.lock().unwrap().len(), 1, "a rate limit isn't a refusal of the request's shape");
        let broke = fake::start(Behaviour { status: Some((402, r#"{"error":{"message":"Insufficient credits"}}"#)), ..Behaviour::default() });
        assert_eq!(chat(&endpoint(&broke.base, None, "m"), &ask_ok(), WAIT).unwrap_err(), ModelError::NoCredit("Insufficient credits".into()));
        let hidden = fake::start(Behaviour { status: Some((200, r#"{"error":{"message":"Upstream timed out","code":502}}"#)), ..Behaviour::default() });
        assert_eq!(chat(&endpoint(&hidden.base, None, "m"), &ask_ok(), WAIT).unwrap_err(), ModelError::Status(502, "Upstream timed out".into()));
        for e in [ModelError::KeyRefused, ModelError::Timeout, ModelError::CutOff, ModelError::Status(404, "x".into()), ModelError::Status(503, "x".into())] {
            assert!(e.explain().sentence.ends_with('.'), "{e:?}");
        }
    }

    #[test]
    fn the_curl_command_is_the_tests_first_request() {
        let base = base_url("https://openrouter.ai/api/v1").unwrap();
        let shown = curl(Service::OpenRouter, &base, "openrouter/free", Some("••••"));
        assert!(shown.starts_with("curl 'https://openrouter.ai/api/v1/chat/completions' \\\n"), "{shown}");
        for part in ["-H 'authorization: Bearer ••••'", "-H 'X-Title: YO3 Revival'", "\"json_schema\"", "\"model\": \"openrouter/free\"", "\"reasoning_effort\": \"none\""] {
            assert!(shown.contains(part), "{part} in {shown}");
        }
        let anthropic = curl(Service::Anthropic, &base_url("https://api.anthropic.com/v1").unwrap(), "claude-haiku-5-5", Some("k"));
        assert!(anthropic.contains("/v1/messages'") && anthropic.contains("-H 'x-api-key: k'") && anthropic.contains("anthropic-version") && !anthropic.contains("Bearer"));
        let local = curl(Service::Compatible, &base_url("http://localhost:11434/v1").unwrap(), "it's", None);
        assert!(!local.contains("authorization") && local.contains(r"it'\''s"), "no key, no header; quotes escaped: {local}");
    }

    #[test]
    fn each_service_lists_the_models_that_chat() {
        let gemini = fake::start(Behaviour { models: Some(vec!["models/gemini-3.5-flash-lite", "models/text-embedding-004", "models/imagen-4"]), ..Behaviour::default() });
        assert_eq!(models(Service::Gemini, &base_url(&gemini.base).unwrap(), None, WAIT).unwrap().unwrap().ids, ["gemini-3.5-flash-lite"]);
        let openai = fake::start(Behaviour { models: Some(vec!["gpt-5-mini", "whisper-1", "text-embedding-3-small", "gpt-image-1"]), ..Behaviour::default() });
        assert_eq!(models(Service::OpenAi, &base_url(&openai.base).unwrap(), None, WAIT).unwrap().unwrap().ids, ["gpt-5-mini"]);
        let listing = json!([
            { "id": "openrouter/free", "pricing": { "prompt": "0", "completion": "0" }, "architecture": { "output_modalities": ["text"] } },
            { "id": "mistralai/mistral-nemo", "pricing": { "prompt": "0.00000002", "completion": "0.00000003" }, "architecture": { "output_modalities": ["text"] } },
            { "id": "google/gemma-4-31b-it:free", "pricing": { "prompt": "0", "completion": "0" }, "architecture": { "output_modalities": ["text"] } },
            { "id": "google/lyria-3-pro-preview", "pricing": { "prompt": "0", "completion": "0" }, "architecture": { "output_modalities": ["audio"] } },
        ]);
        let router = fake::start(Behaviour { listing: Some(listing), ..Behaviour::default() });
        let listed = models(Service::OpenRouter, &base_url(&router.base).unwrap(), None, WAIT).unwrap().unwrap();
        assert_eq!(listed.ids, ["google/gemma-4-31b-it:free", "mistralai/mistral-nemo", "openrouter/free"]);
        assert_eq!(listed.free, ["openrouter/free", "google/gemma-4-31b-it:free"], "OpenRouter's free router first");
    }

    #[test]
    fn the_providers_words_are_read_from_each_services_error_shape() {
        assert_eq!(said(r#"{"error":{"message":"Incorrect API key provided"}}"#), "Incorrect API key provided");
        assert_eq!(said(r#"[{"error":{"code":400,"message":"Budget 0 is invalid.","status":"INVALID_ARGUMENT"}}]"#), "Budget 0 is invalid.");
        assert_eq!(said(r#"{"type":"error","error":{"type":"invalid_request_error","message":"model: claude-x"}}"#), "model: claude-x");
        assert_eq!(said(r#"{"detail":"Not Found"}"#), "Not Found");
        assert_eq!(said("404 page not found"), "404 page not found");
    }

    #[test]
    fn the_list_starts_empty_and_names_copies_with_a_number() {
        let mut p = Providers::default();
        assert!(p.list.is_empty() && p.active.is_none() && p.used().is_none(), "nothing until the host adds one");
        assert_eq!(Stored::starter(Service::OpenRouter).url, "https://openrouter.ai/api/v1");
        assert_eq!(Stored::starter(Service::DeepSeek).url, "https://api.deepseek.com");
        assert_eq!(Stored::starter(Service::DeepSeek).missing(), Some("an API key"));
        assert_eq!(Stored::starter(Service::Compatible).missing(), Some("an address"));
        p.list.push(Stored::starter(Service::OpenRouter));
        assert_eq!((p.new_id(Service::OpenRouter), p.new_name("OpenRouter"), p.new_name("Mine")), ("openrouter-2".into(), "OpenRouter 2".into(), "Mine".into()));
        let mut two = p.clone();
        two.list.push(Stored { id: "openrouter-2".into(), name: "OpenRouter 2".into(), ..Stored::starter(Service::OpenRouter) });
        assert_eq!((two.new_id(Service::OpenRouter), two.new_name("OpenRouter 2")), ("openrouter-3".into(), "OpenRouter 3".into()));
        let local = Stored { url: "http://localhost:11434/v1".into(), model: "qwen3".into(), ..Stored::starter(Service::Compatible) };
        assert_eq!(local.missing(), None, "a model on this PC needs no key");
    }

    #[test]
    fn the_single_provider_kept_before_is_its_services_entry_and_used() {
        let dir = std::env::temp_dir().join(format!("yo3-model-old-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        crate::store::initialize(&dir).unwrap();
        crate::store::write(&dir.join(DOMAIN), &json!({ "url": "https://openrouter.ai/api/v1", "model": "openrouter/free", "token": "v1.x.y", "json_mode": "json_object" })).unwrap();
        let p = load(&dir).unwrap();
        assert_eq!(p.active.as_deref(), Some("openrouter"));
        let used = p.used().unwrap();
        assert_eq!((used.service, used.model.as_str(), used.token.as_deref(), used.json_mode), (Service::OpenRouter, "openrouter/free", Some("v1.x.y"), Some(JsonMode::JsonObject)));
        assert_eq!(p.list.len(), 1, "only the provider it had");
        crate::store::write(&dir.join(DOMAIN), &json!({ "url": "http://localhost:11434/v1", "model": "qwen3" })).unwrap();
        assert_eq!(load(&dir).unwrap().used().unwrap().service, Service::Compatible);
        crate::store::write(&dir.join(DOMAIN), &json!({})).unwrap();
        assert_eq!(load(&dir).unwrap(), Providers::default(), "a provider removed before: the empty list");
        save(&dir, &p).unwrap();
        assert_eq!(load(&dir).unwrap(), p);
        // A list of v0.1.48 to now: one entry per service, most never set up. Only what the host added stays, and the
        // one used.
        let mut old = Providers { active: Some("anthropic".into()), list: Service::ALL.into_iter().map(Stored::starter).collect() };
        old.get_mut("openrouter").unwrap().token = Some("v1.x.y".into());
        old.get_mut("compatible").unwrap().url = "http://localhost:11434/v1".into();
        old.list.push(Stored { id: "openai-2".into(), model: "gpt-5".into(), ..Stored::starter(Service::OpenAi) });
        save(&dir, &old).unwrap();
        let kept: Vec<String> = load(&dir).unwrap().list.into_iter().map(|s| s.id).collect();
        assert_eq!(kept, ["openai-2", "anthropic", "openrouter", "compatible"]);
        crate::store::close(&dir);
        let _ = std::fs::remove_dir_all(dir);
    }
}
