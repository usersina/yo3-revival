//! The language-model providers (#120, #130, `model.rs`): the list, the one NPCs use, the models a provider lists and its
//! test. Admins only: the model list and the test make the server call an address staff type, so they are audited (the
//! host, never the token), and a saved token goes only to its own provider's address.
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use utoipa::ToSchema;

use super::{Api, Op, mutation::{Actor, MutationError, MutationErrorCode, fingerprint, validate_id}};
use crate::lock::Locked;
use crate::logins::Role;
use crate::model::{self, Explained, JsonMode, Providers, Secret, Service, Stored};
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
/// The longest provider name taken.
const NAME_MAX: usize = 40;

/// A change to the providers.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ProviderRequest {
    /// The provider NPCs use, by its URL and model (v0.1.47's form, kept for the command line): changes the one used,
    /// else adds one, and uses it. `token` replaces its saved token (empty: removes it; left out: keeps it).
    Set { url: String, model: String, #[serde(default)] #[schema(value_type = Option<String>)] token: Option<Secret> },
    /// Adds a provider (`id` left out) or changes one, and uses it. `url` only for an OpenAI-compatible service (the
    /// others have their own); `token` as for `set`.
    Save {
        #[serde(default)] id: Option<String>,
        name: String,
        service: Service,
        #[serde(default)] url: Option<String>,
        model: String,
        #[serde(default)] #[schema(value_type = Option<String>)] token: Option<Secret>,
    },
    /// NPCs use this provider (left out: none, the duel bot and the lines file).
    Use { #[serde(default)] id: Option<String> },
    /// A copy of a provider, its key too, named with a number; not used until picked.
    Duplicate { id: String },
    /// Removes a provider from the list; if NPCs used it, they use none.
    Remove { id: String },
    /// NPCs use none, and the one they used forgets its model and key (v0.1.47's Remove).
    Clear,
}

/// A service the form offers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ServiceInfo {
    pub service: Service,
    pub label: String,
    /// Its fixed address (none: typed).
    pub address: Option<String>,
    /// Where its API keys are made.
    pub keys_page: Option<String>,
    pub needs_key: bool,
}

impl ServiceInfo {
    pub fn all() -> Vec<ServiceInfo> {
        Service::ALL.into_iter().map(|s| ServiceInfo { service: s, label: s.label().into(), address: s.address().map(Into::into), keys_page: s.keys_page().map(Into::into), needs_key: s.needs_key() }).collect()
    }
}

/// One provider of the list as the API shows it: never its token, only whether one is saved.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ProviderEntry {
    pub id: String,
    pub name: String,
    pub service: Service,
    pub url: String,
    pub model: String,
    pub token_saved: bool,
    /// A token is kept but the key file can't open it (a backup restored elsewhere): enter it again.
    pub token_unreadable: bool,
    /// How the endpoint takes JSON, as its last test found.
    pub json_mode: Option<JsonMode>,
    /// What it still needs before NPCs can use it (`an API key`); none: ready.
    pub missing: Option<String>,
    /// Its calls since the last one that answered failed (this server's run): how many, and the last failure.
    pub failing: u64,
    pub problem: Option<Explained>,
}

/// The providers as the API shows them. The first fields describe the one NPCs use (as v0.1.47's single provider did).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ProviderView {
    /// NPCs use a provider.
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
    /// The id of the provider NPCs use (none: none).
    #[serde(default)]
    pub active: Option<String>,
    #[serde(default)]
    pub providers: Vec<ProviderEntry>,
    #[serde(default)]
    pub services: Vec<ServiceInfo>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ProviderResult {
    pub request_id: String,
    pub message: String,
    pub provider: ProviderView,
    /// The provider the change added or changed (a copy's new id).
    #[serde(default)]
    pub changed: Option<String>,
}

/// The models a provider lists: the saved provider `id`'s (else the one used), or at the URL and with the token given.
#[derive(Clone, Debug, Default, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ModelsRequest {
    #[serde(default)] pub url: Option<String>,
    #[serde(default)] #[schema(value_type = Option<String>)] pub token: Option<Secret>,
    #[serde(default)] pub id: Option<String>,
    #[serde(default)] pub service: Option<Service>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ModelList {
    pub models: Vec<String>,
    /// Whether the provider has a list (when not, the form offers `default_model` to change).
    pub listed: bool,
    pub default_model: String,
    pub message: String,
    /// The models the provider says are free (OpenRouter's).
    #[serde(default)]
    pub free: Vec<String>,
}

/// A provider's test: as for the models, with the model given (else the saved one).
#[derive(Clone, Debug, Default, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct TestRequest {
    #[serde(default)] pub url: Option<String>,
    #[serde(default)] pub model: Option<String>,
    #[serde(default)] #[schema(value_type = Option<String>)] pub token: Option<Secret>,
    #[serde(default)] pub id: Option<String>,
    #[serde(default)] pub service: Option<Service>,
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

/// What the audit log says of the providers: the one used, and each one's service, URL and model, and whether a token
/// is saved.
fn summary(providers: &Providers) -> Value {
    json!({ "active": providers.active, "providers": providers.list.iter().map(|s| json!({ "id": s.id, "service": s.service, "url": s.url, "model": s.model,
        "token": if s.token.is_some() { "saved" } else { "none" } })).collect::<Vec<_>>() })
}

/// The URL's host (and port), for the audit rows of calls to it.
fn host(base: &reqwest::Url) -> String {
    format!("{}{}", base.host_str().unwrap_or_default(), base.port().map(|p| format!(":{p}")).unwrap_or_default())
}

/// A provider's name as typed: trimmed, not empty, not too long, no control characters, no other provider's.
fn checked_name(providers: &Providers, id: Option<&str>, name: &str) -> Result<String, MutationError> {
    let name = name.trim();
    if name.is_empty() { return Err(invalid("give the provider a name")) }
    if name.chars().count() > NAME_MAX || name.chars().any(char::is_control) { return Err(invalid(format!("a provider's name is at most {NAME_MAX} characters, without control characters"))) }
    if providers.list.iter().any(|p| Some(p.id.as_str()) != id && p.name.eq_ignore_ascii_case(name)) { return Err(invalid(format!("another provider is named {name}: pick another name"))) }
    Ok(name.into())
}

fn checked_model(name: &str) -> Result<String, MutationError> {
    let name = name.trim();
    if name.is_empty() { return Err(invalid("pick a model (the provider's list), or type its name")) }
    if name.len() > MODEL_MAX || name.chars().any(char::is_control) { return Err(invalid("that model name is too long or has control characters")) }
    Ok(name.into())
}

impl Api {
    /// The key that seals the providers' tokens: `data/model-provider.key`, read or created at first use (a server with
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

    /// The providers kept now.
    fn stored_providers(&self) -> Result<Providers, MutationError> {
        match &self.data_dir {
            Some(dir) => model::load(dir).map_err(MutationError::persistence),
            None => Ok(self.provider_memory.locked().clone().unwrap_or_default()),
        }
    }

    fn keep_providers(&self, providers: &Providers) -> std::io::Result<()> {
        match &self.data_dir {
            Some(dir) => model::save(dir, providers),
            None => { *self.provider_memory.locked() = Some(providers.clone()); Ok(()) }
        }
    }

    /// `stored` ready to call, its token opened (none: its address isn't one, or its token can't be opened).
    fn endpoint_of(&self, stored: &Stored) -> Option<model::Endpoint> {
        let token = match &stored.token { Some(t) => Some(Secret(model::open_token(&self.provider_key().ok()?, t)?)), None => None };
        model::Endpoint::of(stored, token)
    }

    fn entry(&self, key: &[u8; 32], s: &Stored) -> ProviderEntry {
        let unreadable = s.token.as_ref().is_some_and(|t| model::open_token(key, t).is_none());
        let health = s.missing().is_none().then(|| self.endpoint_of(s)).flatten().and_then(|e| model::health(&e)).filter(|h| h.failing > 0);
        ProviderEntry { id: s.id.clone(), name: s.name.clone(), service: s.service, url: s.url.clone(), model: s.model.clone(), token_saved: s.token.is_some() && !unreadable,
            token_unreadable: unreadable, json_mode: s.json_mode, missing: if unreadable { Some("its API key again".into()) } else { s.missing().map(Into::into) },
            failing: health.as_ref().map_or(0, |h| h.failing), problem: health.and_then(|h| h.last_error).map(|e| e.explain()) }
    }

    fn provider_view(&self, providers: &Providers) -> Result<ProviderView, MutationError> {
        let key = self.provider_key()?;
        let entries: Vec<ProviderEntry> = providers.list.iter().map(|s| self.entry(&key, s)).collect();
        let mut view = ProviderView { default_model: model::DEFAULT_MODEL.into(), active: providers.active.clone(), services: ServiceInfo::all(), ..ProviderView::default() };
        match providers.active.as_deref().and_then(|id| entries.iter().find(|e| e.id == id)) {
            None => view.message = "No language-model provider is used: NPCs play and speak as the duel bot and their lines file.".into(),
            Some(e) => {
                let token = if e.token_unreadable { "a token that can't be read (the key file changed): enter it again" } else if e.token_saved { "a saved token" } else { "no token" };
                view = ProviderView { configured: true, url: e.url.clone(), model: e.model.clone(), token_saved: e.token_saved, token_unreadable: e.token_unreadable, json_mode: e.json_mode,
                    message: format!("{} ({}): {} at {} ({token}{})", e.name, e.service.label(), e.model, e.url, e.json_mode.map(|m| format!("; JSON: {}", m.as_str())).unwrap_or_default()), ..view };
            }
        }
        view.providers = entries;
        Ok(view)
    }

    /// The providers, without their tokens.
    pub fn read_provider(&self, actor: Actor<'_>) -> Result<ProviderView, MutationError> {
        actor.resolve(&self.accounts.locked(), Role::Admin)?;
        self.provider_view(&self.stored_providers()?)
    }

    /// The provider NPCs use, ready to call, its token opened (none: none used, or its token can't be opened).
    pub fn provider_endpoint(&self) -> Option<model::Endpoint> {
        let providers = self.stored_providers().ok()?;
        self.endpoint_of(providers.used()?)
    }

    /// The change `request` makes to `providers`: the provider it added or changed, and the message.
    fn apply_provider(&self, key: &[u8; 32], request: &ProviderRequest, providers: &mut Providers) -> Result<(Option<String>, String), MutationError> {
        let token_of = |given: &Option<Secret>, kept: Option<String>| match given {
            None => kept,
            Some(t) if t.0.trim().is_empty() => None,
            Some(t) => Some(model::seal_token(key, t.0.trim())),
        };
        match request {
            ProviderRequest::Set { url, model: name, token } => {
                let base = model::base_url(url).map_err(invalid)?;
                let (url, name) = (base.as_str().to_string(), checked_model(name).map_err(|_| invalid("name the model (the provider's list, or the default)"))?);
                let service = Service::of_url(&url);
                let id = match providers.active.clone().filter(|id| providers.get(id).is_some()) {
                    Some(id) => id,
                    None => {
                        let (id, name) = (providers.new_id(service), providers.new_name(service.label()));
                        providers.list.push(Stored { id: id.clone(), name, ..Stored::starter(service) });
                        id
                    }
                };
                let entry = providers.get_mut(&id).expect("the entry");
                let json_mode = entry.json_mode.filter(|_| entry.url == url && entry.model == name);
                *entry = Stored { url, model: name, token: token_of(token, entry.token.clone()), json_mode, service, ..entry.clone() };
                providers.active = Some(id.clone());
                let used = providers.get(&id).expect("the entry");
                Ok((Some(id.clone()), format!("Provider saved: {} with {}", used.url, used.model)))
            }
            ProviderRequest::Save { id, name, service, url, model: model_name, token } => {
                let before = match id { Some(id) => Some(providers.get(id).cloned().ok_or_else(|| invalid(format!("no provider has the id {id}")))?), None => None };
                let name = checked_name(providers, id.as_deref(), name)?;
                let url = match service.address() {
                    Some(fixed) => fixed.to_string(),
                    None => {
                        let typed = url.as_deref().map(str::trim).filter(|u| !u.is_empty()).ok_or_else(|| invalid("type the service's address (http://localhost:11434/v1 for Ollama on this PC)"))?;
                        model::base_url(typed).map_err(invalid)?.as_str().to_string()
                    }
                };
                let model_name = checked_model(model_name)?;
                // A key goes only where it was given: a provider moved to another address keeps it only if retyped.
                let kept = before.as_ref().filter(|b| b.url == url).and_then(|b| b.token.clone());
                let entry = Stored { id: id.clone().unwrap_or_else(|| providers.new_id(*service)), name, service: *service, url: url.clone(), model: model_name.clone(),
                    token: token_of(token, kept), json_mode: before.as_ref().filter(|b| b.url == url && b.model == model_name).and_then(|b| b.json_mode) };
                if entry.service.needs_key() && entry.token.is_none() {
                    return Err(invalid(format!("{} needs an API key: paste one from {}", entry.service.label(), entry.service.keys_page().unwrap_or("its keys page"))));
                }
                let id = entry.id.clone();
                let message = format!("{} is saved and NPCs use it: {}", entry.name, entry.model);
                match providers.get_mut(&id) { Some(slot) => *slot = entry, None => providers.list.push(entry) }
                providers.active = Some(id.clone());
                Ok((Some(id), message))
            }
            ProviderRequest::Use { id: None } => {
                providers.active = None;
                Ok((None, "NPCs use no language model: they play and speak as the duel bot and their lines file.".into()))
            }
            ProviderRequest::Use { id: Some(id) } => {
                let entry = providers.get(id).ok_or_else(|| invalid(format!("no provider has the id {id}")))?;
                if let Some(missing) = entry.missing() { return Err(invalid(format!("{} needs {missing} first: edit it", entry.name))) }
                let message = format!("NPCs use {}: {}", entry.name, entry.model);
                providers.active = Some(id.clone());
                Ok((Some(id.clone()), message))
            }
            ProviderRequest::Duplicate { id } => {
                let original = providers.get(id).cloned().ok_or_else(|| invalid(format!("no provider has the id {id}")))?;
                let copy = Stored { id: providers.new_id(original.service), name: providers.new_name(&original.name), ..original };
                let (id, message) = (copy.id.clone(), format!("{} is a copy, its key too.", copy.name));
                providers.list.push(copy);
                Ok((Some(id), message))
            }
            ProviderRequest::Remove { id } => {
                let at = providers.list.iter().position(|p| &p.id == id).ok_or_else(|| invalid(format!("no provider has the id {id}")))?;
                let gone = providers.list.remove(at);
                let used = providers.active.as_deref() == Some(id.as_str());
                if used { providers.active = None }
                Ok((None, if used { format!("{} is removed: NPCs use no language model.", gone.name) } else { format!("{} is removed.", gone.name) }))
            }
            ProviderRequest::Clear => {
                if let Some(id) = providers.active.take() && let Some(at) = providers.list.iter().position(|p| p.id == id) {
                    let service = providers.list[at].service;
                    if id == service.slug() { providers.list[at] = Stored::starter(service) } else { providers.list.remove(at); }
                }
                Ok((None, "The language-model provider is removed: NPCs play and speak as the duel bot and their lines file.".into()))
            }
        }
    }

    /// Changes the providers: the change, its audit row and its retry receipt together.
    pub fn change_provider(&self, request: &ProviderRequest, id: &str, actor: Actor<'_>, origin: &str) -> Result<ProviderResult, MutationError> {
        validate_id(id)?;
        let accounts = self.accounts.locked();
        let identity = actor.resolve(&accounts, Role::Admin)?;
        let key = self.provider_key()?;
        // The receipt's fingerprint holds the token keyed, never the token: a retry with the same token matches.
        let keyed_token = |t: &Option<Secret>| t.as_ref().map(|t| Secret(hmac(&key, &t.0)));
        let keyed = match request {
            ProviderRequest::Set { url, model, token } => ProviderRequest::Set { url: url.clone(), model: model.clone(), token: keyed_token(token) },
            ProviderRequest::Save { id, name, service, url, model, token } => ProviderRequest::Save { id: id.clone(), name: name.clone(), service: *service, url: url.clone(), model: model.clone(), token: keyed_token(token) },
            other => other.clone(),
        };
        let hash = fingerprint(&keyed)?;
        let operation = match request {
            ProviderRequest::Set { .. } => "set-provider", ProviderRequest::Save { .. } => "save-provider", ProviderRequest::Use { .. } => "use-provider",
            ProviderRequest::Duplicate { .. } => "duplicate-provider", ProviderRequest::Remove { .. } => "remove-provider", ProviderRequest::Clear => "clear-provider",
        };
        if let Some(result) = self.replay(&identity.scope, id, operation, &hash)? { return Ok(result) }
        let before = self.stored_providers()?;
        let mut next = before.clone();
        let (changed, message) = self.apply_provider(&key, request, &mut next)?;
        next.sort();
        let result = ProviderResult { request_id: id.into(), message, provider: self.provider_view(&next)?, changed: changed.clone() };
        let target = match request { ProviderRequest::Duplicate { id } | ProviderRequest::Remove { id } => id.clone(), _ => changed.or(before.active.clone()).unwrap_or_default() };
        let row = AuditRow { at: now(), actor: identity.by, origin: origin.into(), op: operation.into(), target,
            before: Some(summary(&before)), after: Some(summary(&next)), detail: Some(json!({ "request_id": id })) };
        let receipt = Receipt { operation: operation.into(), input: hash, result: json!(result) };
        match &self.data_dir {
            Some(dir) => store::together(dir, || { self.keep_providers(&next)?; store::audit(dir, &row)?; store::put_receipt(dir, &identity.scope, id, &receipt) }).map_err(MutationError::persistence)?,
            None => { self.keep_providers(&next).map_err(MutationError::persistence)?; self.memory.locked().push(row); self.receipts.locked().insert((identity.scope, id.into()), receipt); }
        }
        Ok(result)
    }

    /// The endpoint a models or test request asks about. The saved provider is `id`'s, else the one used. The service
    /// is the one given, else the saved one's, else the URL's; its address the service's own, else the URL given, else
    /// the saved one's. The token is the one given, else the saved one's only for its own address (a typed address
    /// never gets a saved token). Also whether it is the saved provider exactly (its address and model).
    fn asked_endpoint(&self, id: Option<&str>, service: Option<Service>, url: Option<&str>, model_name: Option<&str>, token: Option<&Secret>) -> Result<(model::Endpoint, Option<String>), MutationError> {
        let providers = self.stored_providers()?;
        let saved = match id {
            Some(id) => Some(providers.get(id).ok_or_else(|| invalid(format!("no provider has the id {id}")))?),
            None => providers.active.as_deref().and_then(|a| providers.get(a)),
        };
        let typed = url.map(str::trim).filter(|u| !u.is_empty());
        let service = service.or(saved.map(|s| s.service)).unwrap_or_else(|| typed.map_or(Service::Compatible, Service::of_url));
        let url = match (service.address(), typed) {
            (Some(fixed), _) => fixed.to_string(),
            (None, Some(u)) => u.to_string(),
            (None, None) => saved.map(|s| s.url.clone()).filter(|u| !u.is_empty()).ok_or_else(|| invalid("give the provider's URL (none is saved)"))?,
        };
        let base = model::base_url(&url).map_err(invalid)?;
        let saved = saved.filter(|s| model::base_url(&s.url).ok().as_ref() == Some(&base));
        let token = match token {
            Some(t) if !t.0.trim().is_empty() => Some(Secret(t.0.trim().to_string())),
            _ => match saved.and_then(|s| s.token.as_ref()) {
                Some(sealed) => Some(Secret(model::open_token(&self.provider_key()?, sealed).ok_or_else(|| invalid("the saved token can't be read (the key file changed): enter it again"))?)),
                None => None,
            },
        };
        let name = model_name.map(str::trim).filter(|m| !m.is_empty()).map(str::to_string)
            .or_else(|| saved.map(|s| s.model.clone()).filter(|m| !m.is_empty())).unwrap_or_else(|| model::DEFAULT_MODEL.into());
        let exactly = saved.filter(|s| s.model == name).map(|s| s.id.clone());
        Ok((model::Endpoint { service, base, model: name, token, json_mode: JsonMode::JsonSchema }, exactly))
    }

    /// The models a provider lists, audited (its host).
    pub fn provider_models(&self, request: &ModelsRequest, actor: Actor<'_>, origin: &str) -> Result<ModelList, MutationError> {
        let by = actor.resolve(&self.accounts.locked(), Role::Admin)?.by;
        let (endpoint, _) = self.asked_endpoint(request.id.as_deref(), request.service, request.url.as_deref(), None, request.token.as_ref())?;
        let listed = model::models(endpoint.service, &endpoint.base, endpoint.token.as_ref(), MODELS_WAIT);
        self.note_detail(&by, origin, "provider-models", &host(&endpoint.base), json!({ "listed": listed.as_ref().ok().map(|l| l.as_ref().map(|l| l.ids.len())), "error": listed.as_ref().err().map(ToString::to_string) }));
        match listed {
            Ok(Some(listed)) if !listed.ids.is_empty() => {
                let message = format!("{} models", listed.ids.len());
                Ok(ModelList { models: listed.ids, listed: true, default_model: model::DEFAULT_MODEL.into(), message, free: listed.free })
            }
            Ok(_) => Ok(ModelList { models: vec![], listed: false, default_model: model::DEFAULT_MODEL.into(),
                message: format!("The provider lists no models: type the model's name ({} by default).", model::DEFAULT_MODEL), free: vec![] }),
            Err(e) => {
                let explained = e.explain();
                Err(invalid(match explained.detail { Some(d) => format!("{}\n{d}", explained.sentence), None => explained.sentence }))
            }
        }
    }

    /// Tests a provider, audited (its host and the outcome); testing a saved provider as saved records its JSON mode.
    pub fn test_provider(&self, request: &TestRequest, actor: Actor<'_>, origin: &str) -> Result<TestResult, MutationError> {
        let by = actor.resolve(&self.accounts.locked(), Role::Admin)?.by;
        let (endpoint, exactly) = self.asked_endpoint(request.id.as_deref(), request.service, request.url.as_deref(), request.model.as_deref(), request.token.as_ref())?;
        let report = model::test(&endpoint, TEST_WAIT);
        let mut recorded = false;
        if let (Some(id), Some(mode)) = (exactly, report.json_mode) {
            let mut providers = self.stored_providers()?;
            if let Some(s) = providers.get_mut(&id).filter(|s| s.model == endpoint.model) {
                if s.json_mode != Some(mode) {
                    s.json_mode = Some(mode);
                    self.keep_providers(&providers).map_err(MutationError::persistence)?;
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

    /// The command line's and Desktop's provider changes.
    pub(super) fn named_provider(&self, op: &Op, id: &str, actor: Actor<'_>, origin: &str) -> Result<Value, MutationError> {
        let request = match op {
            Op::SetProvider { url, model, token } => ProviderRequest::Set { url: url.clone(), model: model.clone(), token: token.clone() },
            Op::SaveProvider { id, name, service, url, model, token } => ProviderRequest::Save { id: id.clone(), name: name.clone(), service: *service, url: url.clone(), model: model.clone(), token: token.clone() },
            Op::UseProvider { id } => ProviderRequest::Use { id: id.clone() },
            Op::DuplicateProvider { id } => ProviderRequest::Duplicate { id: id.clone() },
            Op::RemoveProvider { id } => ProviderRequest::Remove { id: id.clone() },
            Op::ClearProvider => ProviderRequest::Clear,
            _ => unreachable!(),
        };
        self.change_provider(&request, id, actor, origin).map(|r| json!(r))
    }

    /// The command line's provider reads and calls (each audits itself when it calls out).
    pub(super) fn provider_feature(&self, op: &Op, actor: Actor<'_>, origin: &str) -> Option<Result<Value, String>> {
        let done = match op {
            Op::Provider => self.read_provider(actor).map(|v| {
                let mut out = json!(v);
                let lines: Vec<String> = v.providers.iter().map(|p| format!("{}{}\t{}\t{}\t{}\t{}", if v.active.as_deref() == Some(p.id.as_str()) { "* " } else { "  " }, p.id, p.service.label(), p.url,
                    if p.model.is_empty() { "-" } else { &p.model }, match &p.missing { Some(m) => format!("needs {m}"), None if p.token_saved => "key saved".into(), None => "ready".into() })).collect();
                out["message"] = json!(format!("{}\n{}", v.message, lines.join("\n")));
                out
            }),
            Op::ProviderModels { url, token, id, service } => self.provider_models(&ModelsRequest { url: url.clone(), token: token.clone(), id: id.clone(), service: *service }, actor, origin).map(|l| {
                let mut v = json!(l);
                if l.listed { v["message"] = json!(l.models.iter().map(|m| if l.free.contains(m) { format!("{m}\tfree") } else { m.clone() }).collect::<Vec<_>>().join("\n")) }
                v
            }),
            Op::TestProvider { url, model, token, id, service } => self.test_provider(&TestRequest { url: url.clone(), model: model.clone(), token: token.clone(), id: id.clone(), service: *service }, actor, origin).map(|t| {
                let mut v = json!(t);
                // `message` becomes the command line's text; the report's own sentence stays as `sentence` for launchers.
                v["sentence"] = json!(t.report.message);
                v["message"] = json!(match (&t.report.failed, &t.report.detail) {
                    (Some(_), Some(d)) => format!("Test failed: {}\n{d}", t.report.message),
                    (Some(_), None) => format!("Test failed: {}", t.report.message),
                    _ => t.report.message.clone(),
                });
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
        let typed = f.api.provider_models(&ModelsRequest { url: Some(other.base.clone()), ..ModelsRequest::default() }, host, "server");
        assert!(typed.unwrap_err().to_string().contains("refused the API key"), "another URL never gets the saved token");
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
        let none = f.api.provider_models(&ModelsRequest { url: Some(empty.base.clone()), ..ModelsRequest::default() }, host, "server").unwrap();
        assert_eq!((none.listed, none.default_model.as_str()), (false, model::DEFAULT_MODEL));
    }

    fn change(f: &Fixture, n: u32, request: ProviderRequest) -> Result<ProviderResult, MutationError> {
        f.api.change_provider(&request, &format!("provider-request-{n:04}"), Actor::Host { by: "host" }, "server")
    }

    fn save(id: Option<&str>, name: &str, service: Service, url: Option<&str>, model: &str, token: Option<&str>) -> ProviderRequest {
        ProviderRequest::Save { id: id.map(Into::into), name: name.into(), service, url: url.map(Into::into), model: model.into(), token: token.map(|t| Secret(t.into())) }
    }

    #[test]
    fn the_list_offers_each_service_and_none_is_used_until_one_is_saved_or_picked() {
        let f = Fixture::new("list");
        let host = Actor::Host { by: "host" };
        let view = f.api.read_provider(host).unwrap();
        assert!(!view.configured && view.active.is_none());
        assert_eq!(view.providers.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["OpenAI", "Anthropic", "Google Gemini", "OpenRouter", "OpenAI-compatible"]);
        assert_eq!(view.providers[3].missing.as_deref(), Some("an API key"));
        assert_eq!(view.services.len(), 5);
        // A service that needs a key is refused without one, in words that say where to get it.
        let e = change(&f, 1, save(Some("openrouter"), "OpenRouter", Service::OpenRouter, None, "openrouter/free", None)).unwrap_err();
        assert!(e.to_string().contains("needs an API key") && e.to_string().contains("openrouter.ai/settings/keys"), "{e}");
        assert!(change(&f, 2, ProviderRequest::Use { id: Some("openrouter".into()) }).unwrap_err().to_string().contains("needs an API key first"));
        // Saved with its key: used, at its own address whatever was typed.
        let done = change(&f, 3, save(Some("openrouter"), "OpenRouter", Service::OpenRouter, Some("http://elsewhere/v1"), "openrouter/free", Some("sk-or"))).unwrap();
        assert_eq!((done.provider.active.as_deref(), done.provider.url.as_str(), done.provider.model.as_str()), (Some("openrouter"), "https://openrouter.ai/api/v1", "openrouter/free"));
        assert_eq!(f.api.provider_endpoint().unwrap().service, Service::OpenRouter);
        // A copy keeps the key, gets a number, and isn't used until picked.
        let copy = change(&f, 4, ProviderRequest::Duplicate { id: "openrouter".into() }).unwrap();
        assert_eq!(copy.changed.as_deref(), Some("openrouter-2"));
        let entry = copy.provider.providers.iter().find(|p| p.id == "openrouter-2").unwrap();
        assert_eq!((entry.name.as_str(), entry.token_saved, copy.provider.active.as_deref()), ("OpenRouter 2", true, Some("openrouter")));
        assert!(change(&f, 5, save(Some("openrouter-2"), "openrouter", Service::OpenRouter, None, "m", None)).unwrap_err().to_string().contains("another provider is named"));
        let picked = change(&f, 6, ProviderRequest::Use { id: Some("openrouter-2".into()) }).unwrap();
        assert_eq!(picked.provider.active.as_deref(), Some("openrouter-2"));
        // None: NPCs use no model, and the list stays.
        let none = change(&f, 7, ProviderRequest::Use { id: None }).unwrap();
        assert!(!none.provider.configured && f.api.provider_endpoint().is_none() && none.provider.providers.len() == 6);
        // An OpenAI-compatible one at its typed address, needing no key; moved to another address it drops its key.
        let local = change(&f, 8, save(None, "Ollama", Service::Compatible, Some("http://localhost:11434/v1/"), "qwen3", Some("sk-local"))).unwrap();
        assert_eq!((local.changed.as_deref(), local.provider.url.as_str()), (Some("compatible-2"), "http://localhost:11434/v1"));
        let moved = change(&f, 9, save(Some("compatible-2"), "Ollama", Service::Compatible, Some("http://other:1234/v1"), "qwen3", None)).unwrap();
        assert!(!moved.provider.token_saved, "a key goes only where it was given");
        assert!(change(&f, 10, save(None, "Bare", Service::Compatible, None, "m", None)).unwrap_err().to_string().contains("address"));
        // Removing the one used: none is used.
        let gone = change(&f, 11, ProviderRequest::Remove { id: "compatible-2".into() }).unwrap();
        assert!(gone.provider.active.is_none() && gone.provider.providers.iter().all(|p| p.id != "compatible-2"));
        let ops: Vec<String> = f.api.audit(20).unwrap().into_iter().map(|r| r.op).collect();
        for op in ["save-provider", "use-provider", "duplicate-provider", "remove-provider"] { assert!(ops.contains(&op.to_string()), "{op} audited") }
        assert!(!format!("{:?}", f.api.audit(20).unwrap()).contains("sk-or"));
    }

    #[test]
    fn a_saved_token_is_asked_with_only_for_its_own_providers_address() {
        let f = Fixture::new("own-token");
        let fake = fake::start(Behaviour { token: Some("sk-1".into()), ..Behaviour::default() });
        let host = Actor::Host { by: "host" };
        change(&f, 1, save(None, "Mine", Service::Compatible, Some(&fake.base), "qwen3:8b", Some("sk-1"))).unwrap();
        change(&f, 2, ProviderRequest::Use { id: None }).unwrap();
        let by_id = f.api.provider_models(&ModelsRequest { id: Some("compatible-2".into()), ..ModelsRequest::default() }, host, "server").unwrap();
        assert!(by_id.listed, "the saved provider's own token, though none is used");
        let tested = f.api.test_provider(&TestRequest { id: Some("compatible-2".into()), ..TestRequest::default() }, host, "server").unwrap();
        assert!(tested.report.failed.is_none() && tested.recorded, "{tested:?}");
        let elsewhere = fake::start(Behaviour { token: Some("sk-1".into()), ..Behaviour::default() });
        let other = f.api.provider_models(&ModelsRequest { id: Some("compatible-2".into()), url: Some(elsewhere.base.clone()), ..ModelsRequest::default() }, host, "server");
        assert!(other.is_err(), "a typed address never gets the saved token");
        let failed = f.api.test_provider(&TestRequest { id: Some("compatible-2".into()), model: Some("m".into()), url: Some(elsewhere.base.clone()), ..TestRequest::default() }, host, "server").unwrap();
        assert_eq!(failed.report.failed.as_deref(), Some("token"));
        assert!(failed.report.message.contains("refused the API key"), "{:?}", failed.report);
    }
}
