//! The language-model provider NPCs may use (#117, #120): one OpenAI-compatible endpoint the host adds from Desktop or
//! the dashboard (its base URL, a model and an API token), and the client that calls it. Any OpenAI-compatible provider
//! works (OpenAI, OpenRouter, Ollama, LM Studio, vLLM, llama.cpp), so no provider needs code of its own.
//!
//! - **Kept** in server.db's `model_provider.json` domain, one record. The token is sealed with AES-256-GCM (`ring`,
//!   as `staff_mfa.rs` seals seeds) under `data/model-provider.key`: 32 random bytes, readable by the host's user only,
//!   never part of a backup. It never comes back out (the API says only whether one is saved). A backup restored
//!   without the key file keeps the URL and model, and asks for the token again.
//! - **Native JSON:** a call that needs a structured reply sends its JSON schema as `response_format` `json_schema`
//!   with `strict` (structured outputs), so the provider constrains the model to it. A provider that refuses that gets
//!   `json_object`, then plain text, the schema written into the prompt either way; reading JSON out of the text is
//!   the last resort. The provider's test records which of the three the endpoint honours ([`JsonMode`]).
//! - **Anthropic** (`https://api.anthropic.com/v1`) is called on its own Messages API ([`anthropic`]), not its
//!   OpenAI-compatible layer: that layer is for tests (Anthropic's words), doesn't enforce the schema and can't turn a
//!   Claude model's thinking off, which #117's benchmark measured as cut-off and doubled answers.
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

/// The provider as kept: the token sealed.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stored {
    pub url: String,
    pub model: String,
    /// The token sealed under the key file (`v1.<nonce>.<ciphertext>`), if one was given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// How the endpoint takes JSON, as its last test found (json_schema until tested).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub json_mode: Option<JsonMode>,
}

/// The provider kept in a data folder, if one was added.
pub fn load(dir: &Path) -> std::io::Result<Option<Stored>> {
    let Some(value) = crate::store::read(&dir.join(DOMAIN))? else { return Ok(None) };
    if value.as_object().is_none_or(|o| o.is_empty()) { return Ok(None) }
    serde_json::from_value(value).map(Some).map_err(std::io::Error::other)
}

/// Keeps `stored` as the data folder's provider (none: removes it).
pub fn save(dir: &Path, stored: Option<&Stored>) -> std::io::Result<()> {
    let value = stored.map_or(json!({}), |s| json!(s));
    crate::store::write(&dir.join(DOMAIN), &value)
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

/// The provider saved in a data folder, ready to call: its token opened under the folder's key file. None when there is
/// none, or its token can't be opened (the key file changed).
pub fn saved_endpoint(dir: &Path) -> Option<Endpoint> {
    let stored = load(dir).ok()??;
    let token = match &stored.token {
        Some(sealed) => Some(Secret(open_token(&crate::staff_mfa::load_key_file(dir, KEY_FILE).ok()?, sealed)?)),
        None => None,
    };
    Some(Endpoint { base: base_url(&stored.url).ok()?, model: stored.model, token, json_mode: stored.json_mode.unwrap_or_default() })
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
    pub base: Url,
    pub model: String,
    pub token: Option<Secret>,
    pub json_mode: JsonMode,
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
    /// Another HTTP error, with the start of its body.
    Status(u16, String),
    /// An answer that isn't JSON.
    Garbage(String),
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
            ModelError::Status(code, body) => write!(f, "HTTP {code}: {body}"),
            ModelError::Garbage(text) => write!(f, "the answer is not JSON: {text}"),
            ModelError::WrongShape(why) => write!(f, "the answer has the wrong shape: {why}"),
        }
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

/// A request with the token as the provider takes it: Anthropic's own API as `x-api-key`, every other as a bearer token.
fn request(method: reqwest::Method, url: Url, token: Option<&Secret>) -> reqwest::RequestBuilder {
    let anthropic = is_anthropic(&url);
    let request = HTTP.request(method, url);
    match token {
        Some(t) if !t.0.is_empty() && anthropic => request.header("x-api-key", &t.0),
        Some(t) if !t.0.is_empty() => request.bearer_auth(&t.0),
        _ => request,
    }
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

/// The model ids `base` lists (`GET {base}/models`, the OpenAI shape `{data: [{id}]}`), sorted; none when the provider
/// has no list (HTTP 404).
pub fn models(base: &Url, token: Option<&Secret>, wait: Duration) -> Result<Option<Vec<String>>, ModelError> {
    let (url, token) = (endpoint(base, "models"), token.cloned());
    run(wait, async move {
        // Anthropic's OpenAI-compatible layer lists its models only on its own API, which asks for its version header
        // (HTTP 400 without it); other providers ignore the header.
        let response = request(reqwest::Method::GET, url, token.as_ref()).header("anthropic-version", anthropic::VERSION).send().await
            .map_err(|e| unreachable(&e))?;
        let status = response.status().as_u16();
        let body = response.text().await.map_err(|e| unreachable(&e))?;
        match status {
            200..=299 => {}
            401 | 403 => return Err(ModelError::KeyRefused),
            404 => return Ok(None),
            _ => return Err(ModelError::Status(status, excerpt(&body))),
        }
        let value: Json = serde_json::from_str(&body).map_err(|_| ModelError::Garbage(excerpt(&body)))?;
        let mut ids: Vec<String> = value["data"].as_array().into_iter().flatten().filter_map(|m| m["id"].as_str().map(str::to_string)).collect();
        ids.sort();
        ids.dedup();
        Ok(Some(ids))
    })
}

/// The providers (their chat URL) that refused `reasoning_effort`: asked without it from then on, for this run.
static THINKING: LazyLock<std::sync::Mutex<std::collections::HashSet<String>>> = LazyLock::new(Default::default);

/// Whether an error body says the provider doesn't take `reasoning_effort` (or its value `none`).
fn refuses_reasoning(body: &str) -> bool {
    body.to_ascii_lowercase().contains("reasoning")
}

/// The chat request. `quiet` asks the model not to think first (`reasoning_effort: none`): a thinking model such as
/// qwen3 spent about 20 s thinking on a CPU before a one-word answer that took 1.2 s without, and a duel's calls have
/// seconds; a provider that refuses the field is asked without it.
fn chat_body(model: &str, chat: &Chat, mode: JsonMode, quiet: bool) -> Json {
    let mut system = chat.system.clone();
    if mode != JsonMode::JsonSchema {
        system.push_str(&format!("\n\nReply with one JSON object only, matching this JSON schema:\n{}", chat.schema));
    }
    let mut body = json!({ "model": model, "messages": [{ "role": "system", "content": system }, { "role": "user", "content": chat.user }] });
    if let Some(max) = chat.max_tokens {
        body["max_tokens"] = json!(max);
    }
    if quiet {
        body["reasoning_effort"] = json!(if chat.think { "low" } else { "none" });
    }
    match mode {
        JsonMode::JsonSchema => body["response_format"] = json!({ "type": "json_schema", "json_schema": { "name": chat.name, "strict": true, "schema": chat.schema } }),
        JsonMode::JsonObject => body["response_format"] = json!({ "type": "json_object" }),
        JsonMode::Text => {}
    }
    body
}

/// Whether an error body says the provider doesn't take this `response_format`.
fn refuses_format(body: &str) -> bool {
    let body = body.to_ascii_lowercase();
    ["response_format", "json_schema", "json_object", "structured output", "structured_output", "response format"].iter().any(|w| body.contains(w))
}

/// Whether an error body says the model is unknown.
fn unknown_model(body: &str) -> bool {
    let body = body.to_ascii_lowercase();
    body.contains("model") && ["not found", "does not exist", "unknown", "invalid model", "no such", "not available", "model_not_found"].iter().any(|w| body.contains(w))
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

/// Asks `chat` of `endpoint`, starting with its JSON mode and falling back while the provider refuses one, within
/// `wait` for all of it.
pub fn chat(endpoint: &Endpoint, chat: &Chat, wait: Duration) -> Result<Answer, ModelError> {
    if is_anthropic(&endpoint.base) {
        return anthropic::chat(endpoint, chat, wait);
    }
    let (url, token, model, mode, chat) = (self::endpoint(&endpoint.base, "chat/completions"), endpoint.token.clone(), endpoint.model.clone(), endpoint.json_mode, chat.clone());
    run(wait, async move {
        let started = Instant::now();
        let mut mode = mode;
        let mut quiet = !THINKING.lock().unwrap_or_else(|e| e.into_inner()).contains(url.as_str());
        loop {
            let body = chat_body(&model, &chat, mode, quiet).to_string();
            let response = request(reqwest::Method::POST, url.clone(), token.as_ref()).header("content-type", "application/json").body(body)
                .send().await.map_err(|e| unreachable(&e))?;
            let status = response.status().as_u16();
            let text = response.text().await.map_err(|e| unreachable(&e))?;
            match status {
                200..=299 => {}
                401 | 403 => return Err(ModelError::KeyRefused),
                400 | 422 if quiet && refuses_reasoning(&text) => {
                    THINKING.lock().unwrap_or_else(|e| e.into_inner()).insert(url.to_string());
                    quiet = false;
                    continue;
                }
                400 | 404 | 422 if refuses_format(&text) && mode.next().is_some() => {
                    mode = mode.next().expect("a next mode");
                    continue;
                }
                400 | 404 | 422 if unknown_model(&text) || status == 404 && text.to_ascii_lowercase().contains("model") => {
                    return Err(ModelError::NoSuchModel(excerpt(&text)));
                }
                _ => return Err(ModelError::Status(status, excerpt(&text))),
            }
            let value: Json = serde_json::from_str(&text).map_err(|_| ModelError::Garbage(excerpt(&text)))?;
            let content = value["choices"][0]["message"]["content"].as_str().unwrap_or_default();
            if content.trim().is_empty() && value["choices"][0]["finish_reason"] == "length" {
                return Err(ModelError::Garbage("no answer: the model used up its tokens before answering (thinking, perhaps)".into()));
            }
            let Some(json) = json_in(content) else {
                tracing::debug!("an answer that is not JSON ({:?}): {content:?}", value["choices"][0]["finish_reason"]);
                return Err(ModelError::Garbage(excerpt(if content.is_empty() { &text } else { content })));
            };
            shaped(&json, &chat.schema)?;
            let usage = Usage { prompt: value["usage"]["prompt_tokens"].as_u64().unwrap_or(0), completion: value["usage"]["completion_tokens"].as_u64().unwrap_or(0) };
            return Ok(Answer { json, mode, usage, ms: started.elapsed().as_millis() as u64 });
        }
    })
}

/// Whether `base` is Anthropic's own API: its calls go to the Messages API ([`anthropic`]).
fn is_anthropic(base: &Url) -> bool {
    base.host_str() == Some("api.anthropic.com")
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

    use super::{Answer, Chat, Endpoint, JsonMode, ModelError, Usage, excerpt, json_in, run, shaped, unknown_model, unreachable};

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
                let request = super::request(reqwest::Method::POST, url.clone(), token.as_ref()).header("anthropic-version", VERSION)
                    .header("content-type", "application/json");
                let response = request.body(body(&model, &chat, &quiet).to_string()).send().await.map_err(|e| unreachable(&e))?;
                let status = response.status().as_u16();
                let text = response.text().await.map_err(|e| unreachable(&e))?;
                match status {
                    200..=299 => {}
                    401 | 403 => return Err(ModelError::KeyRefused),
                    404 => return Err(ModelError::NoSuchModel(excerpt(&text))),
                    400 if unknown_model(&text) => return Err(ModelError::NoSuchModel(excerpt(&text))),
                    400 => match quiet.after(&text) {
                        Some(next) => {
                            QUIET.lock().unwrap_or_else(|e| e.into_inner()).insert(key.clone(), next.clone());
                            quiet = next;
                            continue;
                        }
                        None => return Err(ModelError::Status(status, excerpt(&text))),
                    },
                    _ => return Err(ModelError::Status(status, excerpt(&text))),
                }
                let value: Json = serde_json::from_str(&text).map_err(|_| ModelError::Garbage(excerpt(&text)))?;
                let content: String = value["content"].as_array().into_iter().flatten().filter(|b| b["type"] == "text").filter_map(|b| b["text"].as_str()).collect();
                match value["stop_reason"].as_str() {
                    Some("refusal") => return Err(ModelError::Garbage("the model refused to answer".into())),
                    Some("max_tokens") if content.trim().is_empty() => {
                        return Err(ModelError::Garbage("no answer: the model used up its tokens before answering (thinking, perhaps)".into()));
                    }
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
    pub message: String,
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

/// Tests `endpoint` (its JSON mode ignored: the test starts from json_schema), each step within `wait`.
pub fn test(endpoint: &Endpoint, wait: Duration) -> TestReport {
    let mut report = TestReport::default();
    let fail = |mut report: TestReport, step: &str, why: String| {
        report.failed = Some(step.into());
        report.message = why;
        report
    };
    match models(&endpoint.base, endpoint.token.as_ref(), wait) {
        Ok(list) => {
            report.reachable = true;
            report.models = list.map(|l| l.len());
        }
        Err(ModelError::KeyRefused) => {
            report.reachable = true;
            return fail(report, "token", "Key refused: the provider did not accept the API token.".into());
        }
        Err(ModelError::Unreachable(why)) => return fail(report, "unreachable", format!("Unreachable: {why}")),
        Err(ModelError::Timeout) => return fail(report, "unreachable", "Unreachable: no answer in time.".into()),
        // An answer, if a strange one: the provider is there.
        Err(_) => report.reachable = true,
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
        Err(ModelError::KeyRefused) => fail(report, "token", "Key refused: the provider did not accept the API token.".into()),
        Err(ModelError::Unreachable(why)) => fail(report, "unreachable", format!("Unreachable: {why}")),
        Err(e) => {
            report.token_accepted = true;
            fail(report, "model", match e {
                ModelError::NoSuchModel(why) => format!("No such model: {} ({why})", endpoint.model),
                other => format!("The model did not answer: {other}"),
            })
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
    }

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
            Behaviour { token: None, models: Some(vec!["qwen3:8b", "llama3.2"]), refuses: vec![], content: r#"{"ok": true}"#.into(), status: None, delay_ms: 0, has: None, script: None, refuses_reasoning: false, wants_version: false, between_tools: false }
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
        Endpoint { base: base_url(base).unwrap(), model: model.into(), token: token.map(|t| Secret(t.into())), json_mode: JsonMode::JsonSchema }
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
        assert!(is_anthropic(&base_url("https://api.anthropic.com/v1").unwrap()) && !is_anthropic(&base_url("https://api.deepseek.com").unwrap()));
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
        assert_eq!(models(&base_url(&anthropic.base).unwrap(), None, WAIT).unwrap(), Some(vec!["llama3.2".to_string(), "qwen3:8b".to_string()]));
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
        assert_eq!(models(&base, Some(&Secret("sk-1".into())), WAIT).unwrap(), Some(vec!["llama3.2".to_string(), "qwen3:8b".to_string()]));
        assert_eq!(models(&base, Some(&Secret("wrong".into())), WAIT), Err(ModelError::KeyRefused));
        let none = fake::start(Behaviour { models: None, ..Behaviour::default() });
        assert_eq!(models(&base_url(&none.base).unwrap(), None, WAIT).unwrap(), None);
        let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let gone = base_url(&format!("http://{closed}/v1")).unwrap();
        assert!(matches!(models(&gone, None, WAIT), Err(ModelError::Unreachable(_))));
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
        assert!(sent[1]["messages"][0]["content"].as_str().unwrap().contains("\"enum\":[1,2]"), "the schema goes into the prompt: {sent:?}");
        let g = fake::start(Behaviour { refuses: vec!["json_schema", "json_object"], content: "Sure! ```json\n{\"choice\": 2}\n```".into(), ..Behaviour::default() });
        let answer = chat(&endpoint(&g.base, None, "m"), &ask(), WAIT).unwrap();
        assert_eq!((answer.mode, answer.json["choice"].as_u64()), (JsonMode::Text, Some(2)));
        assert!(g.requests.lock().unwrap()[2].get("response_format").is_none());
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
        assert!(model.message.contains("gpt-9"));
        let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let gone = test(&endpoint(&format!("http://{closed}/v1"), None, "m"), WAIT);
        assert_eq!((gone.reachable, gone.failed.as_deref()), (false, Some("unreachable")));
    }
}
