//! NPC minds in Settings → Singleplayer (#126): your own server's language-model provider (#120) and the `npc-llm-*`
//! settings that use it. As with the other Singleplayer settings, the server owns every value: each read and change
//! goes to the running server's admin API, else to its stopped data folder (under its lock when it changes something),
//! so the launcher keeps no copy, and the provider's token never comes back to it once saved.
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use anyhow::Context;
use serde_json::Value;
use yo3_server::api::{self, Op, provider::{ModelList, ProviderView, TestResult}};
use yo3_server::model::{Secret, Service};

use crate::{Backend, Settings, banlists};

/// The settings' names in the server's registry.
pub const PLAY: &str = "npc-llm-play";
pub const CHAT: &str = "npc-llm-chat";
pub const NPCS: &str = "npc-llm-npcs";
pub const SECONDS: &str = "npc-llm-seconds";
pub const TURN_SECONDS: &str = "npc-llm-turn-seconds";
pub const CALLS: &str = "npc-llm-calls";
pub const BLEND: &str = "npc-llm-blend";

/// The `npc-llm-*` settings as your own server has them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Minds {
    /// `off`, `guided` or `free`.
    pub play: String,
    pub chat: bool,
    /// `all`, or names separated by commas.
    pub npcs: String,
    pub seconds: u32,
    pub turn_seconds: u32,
    pub calls: u32,
    pub blend: u32,
}

/// What a saved provider's token becomes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Token { Keep, Replace(String), Remove }

/// A provider as the Language model dialog saves it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    /// None: a new provider.
    pub id: Option<String>,
    pub name: String,
    pub service: Service,
    /// Only an OpenAI-compatible service's (the others have their own).
    pub url: String,
    pub model: String,
    pub token: Token,
}

/// What a provider change left: the list as saved, the provider it added or changed, and the server's sentence.
#[derive(Clone, Debug, PartialEq)]
pub struct Changed { pub view: ProviderView, pub id: Option<String>, pub message: String }

impl Backend {
    /// A provider operation on your own server: the running server's, else on its stopped data folder (whose provider
    /// and key file the operation reads even when it changes nothing).
    fn own_provider(&self, settings: &Settings, op: &Op) -> anyhow::Result<Value> {
        if let Some(live) = self.live(settings) { return api::call(&live, op).map_err(anyhow::Error::msg) }
        let data = self.data_dir(settings);
        let game = PathBuf::from(&settings.game_dir);
        let _lock = if op.changes() { Some(yo3_server::store::lock(&data)?) } else { None };
        yo3_server::store::initialize(&data)?;
        let directory = yo3_server::accounts::Directory::open(vec![], &data.join("accounts.json"))?;
        let live = yo3_server::settings::Live::open(Some(&data.join("settings.json")), banlists(&game))?;
        let offline = api::Api::new(Arc::new(Mutex::new(directory)), Arc::new(live), Some(data), game, "offline");
        offline.apply_request(op, "Desktop", "offline", None, &yo3_server::logins::new_token()).map_err(anyhow::Error::msg)
    }

    /// Your own server's providers: the list, the one NPCs use, never a token.
    pub fn provider(&self, settings: &Settings) -> anyhow::Result<ProviderView> {
        Ok(serde_json::from_value(self.own_provider(settings, &Op::Provider)?)?)
    }

    /// A provider change's answer: the list as saved, the provider it added or changed, and its sentence.
    fn changed(&self, settings: &Settings, op: &Op) -> anyhow::Result<Changed> {
        let done = self.own_provider(settings, op)?;
        Ok(Changed { view: serde_json::from_value(done.get("provider").cloned().context("The server's answer has no provider.")?)?,
            id: done["changed"].as_str().map(str::to_string), message: done["message"].as_str().unwrap_or_default().to_string() })
    }

    /// Saves a provider (a new one without an id) with what its token becomes, and NPCs use it.
    pub fn save_provider(&self, settings: &Settings, draft: &Draft) -> anyhow::Result<Changed> {
        let token = match &draft.token { Token::Keep => None, Token::Replace(t) => Some(Secret(t.trim().to_string())), Token::Remove => Some(Secret(String::new())) };
        let url = draft.service.address().is_none().then(|| draft.url.trim().to_string());
        self.changed(settings, &Op::SaveProvider { id: draft.id.clone(), name: draft.name.trim().into(), service: draft.service, url, model: draft.model.trim().into(), token })
    }

    /// NPCs use this provider (none: no language model).
    pub fn use_provider(&self, settings: &Settings, id: Option<String>) -> anyhow::Result<Changed> {
        self.changed(settings, &Op::UseProvider { id })
    }

    /// A copy of a provider, its key too.
    pub fn duplicate_provider(&self, settings: &Settings, id: &str) -> anyhow::Result<Changed> {
        self.changed(settings, &Op::DuplicateProvider { id: id.into() })
    }

    /// Removes a provider from the list.
    pub fn remove_provider(&self, settings: &Settings, id: &str) -> anyhow::Result<Changed> {
        self.changed(settings, &Op::RemoveProvider { id: id.into() })
    }

    /// The models a provider lists: the saved provider `id`'s with its saved token (only at its own address), or at the
    /// address and with the token typed.
    pub fn provider_models(&self, settings: &Settings, id: Option<String>, service: Service, url: &str, token: Option<String>) -> anyhow::Result<ModelList> {
        let op = Op::ProviderModels { url: Some(url.trim().into()).filter(|u: &String| !u.is_empty()), token: token.map(Secret), id, service: Some(service) };
        Ok(serde_json::from_value(self.own_provider(settings, &op)?)?)
    }

    /// Tests a provider with `model` (each step named, the first that fails), the token as for the models.
    pub fn test_provider(&self, settings: &Settings, id: Option<String>, service: Service, url: &str, model: &str, token: Option<String>) -> anyhow::Result<TestResult> {
        let op = Op::TestProvider { url: Some(url.trim().into()).filter(|u: &String| !u.is_empty()), model: Some(model.trim().into()), token: token.map(Secret), id, service: Some(service) };
        let mut answer = self.own_provider(settings, &op)?;
        // The report's own sentence, not the command line's text (which repeats the detail under "Test failed:").
        if let Some(sentence) = answer.get("sentence").cloned() { answer["message"] = sentence }
        Ok(serde_json::from_value(answer)?)
    }

    /// The saved provider `id`'s key, read from your own server's data on this PC: only for the host's own copy of a
    /// request (Copy), never shown.
    pub fn saved_key(&self, settings: &Settings, id: &str) -> Option<String> {
        yo3_server::model::saved_token(&self.data_dir(settings), id).map(|t| t.0)
    }

    /// The `npc-llm-*` settings of your own server.
    pub fn minds(&self, settings: &Settings) -> anyhow::Result<Minds> {
        let answer = self.own_server(settings, &Op::Settings)?;
        let rows = answer["settings"].as_array().context("The server listed no settings.")?;
        let value = |name: &str| -> anyhow::Result<Value> {
            rows.iter().find(|r| r["name"] == name).map(|r| r["value"].clone()).with_context(|| format!("The server doesn't know {name}."))
        };
        let text = |name: &str| -> anyhow::Result<String> { Ok(match value(name)? { Value::String(s) => s, other => other.to_string() }) };
        let number = |name: &str| -> anyhow::Result<u32> { text(name)?.parse().with_context(|| format!("{name} isn't a number.")) };
        Ok(Minds { play: text(PLAY)?, chat: text(CHAT)? == "on", npcs: text(NPCS)?, seconds: number(SECONDS)?, turn_seconds: number(TURN_SECONDS)?,
            calls: number(CALLS)?, blend: number(BLEND)? })
    }

    /// Sets the `npc-llm-*` settings in `changes` (name, value) on your own server, then reads them back. The server checks
    /// each value; the first it refuses stops the rest.
    pub fn set_minds(&self, settings: &Settings, changes: &[(&str, String)]) -> anyhow::Result<Minds> {
        for (name, value) in changes {
            self.own_server(settings, &Op::Set { name: (*name).into(), value: value.clone() })?;
        }
        self.minds(settings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("yo3-npc-minds-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn a_stopped_server_keeps_the_provider_and_the_settings_in_its_data() {
        let root = scratch("stopped");
        let backend = Backend::new(root.clone()).unwrap();
        let settings = Settings::default();
        assert!(!backend.provider(&settings).unwrap().configured, "none until a host sets one");
        let minds = backend.minds(&settings).unwrap();
        assert_eq!((minds.play.as_str(), minds.chat, minds.npcs.as_str(), minds.blend), ("off", false, "all", 100), "all off by default");
        let draft = |id: Option<&str>, url: &str, model: &str, token: Token| Draft { id: id.map(Into::into), name: "Ollama".into(), service: Service::Compatible, url: url.into(), model: model.into(), token };
        let saved = backend.save_provider(&settings, &draft(None, "http://localhost:11434/v1/", "qwen3:8b", Token::Replace("sk-desktop".into()))).unwrap();
        let id = saved.id.clone().unwrap();
        assert!(saved.view.configured && saved.view.token_saved && saved.view.url == "http://localhost:11434/v1" && saved.view.active.as_deref() == Some(id.as_str()));
        assert!(!format!("{saved:?}").contains("sk-desktop"), "the token never comes back");
        assert_eq!(backend.saved_key(&settings, &id).as_deref(), Some("sk-desktop"), "Copy reads it on this PC");
        // A fresh launcher, as after a restart, reads what the server keeps.
        let again = Backend::new(root.clone()).unwrap().provider(&settings).unwrap();
        assert_eq!((again.model.as_str(), again.token_saved), ("qwen3:8b", true));
        assert!(backend.save_provider(&settings, &draft(Some(&id), "http://localhost:11434/v1", "other", Token::Keep)).unwrap().view.token_saved, "Keep keeps it");
        assert!(!backend.save_provider(&settings, &draft(Some(&id), "http://localhost:11434/v1", "other", Token::Remove)).unwrap().view.token_saved);
        assert!(backend.save_provider(&settings, &draft(None, "ftp://nowhere", "m", Token::Keep)).is_err(), "the server's check refuses it");
        let copy = backend.duplicate_provider(&settings, &id).unwrap();
        assert_eq!(copy.view.providers.iter().find(|p| Some(&p.id) == copy.id.as_ref()).unwrap().name, "Ollama 2");
        assert!(!backend.use_provider(&settings, None).unwrap().view.configured);
        assert!(backend.use_provider(&settings, copy.id.clone()).unwrap().view.configured);
        assert!(backend.remove_provider(&settings, copy.id.as_deref().unwrap()).unwrap().view.active.is_none());
        let minds = backend.set_minds(&settings, &[(PLAY, "guided".into()), (CHAT, "on".into()), (NPCS, "Dartz".into()), (SECONDS, "30".into())]).unwrap();
        assert_eq!((minds.play.as_str(), minds.chat, minds.npcs.as_str(), minds.seconds), ("guided", true, "Dartz", 30));
        assert!(backend.set_minds(&settings, &[(BLEND, "300".into())]).is_err());
        let data = backend.data_dir(&settings);
        // Listing and testing only read: a change that holds the folder (a Save, or the list still loading) doesn't
        // turn them away. Port 9 refuses at once, so both say what went wrong there.
        let held = yo3_server::store::lock(&data).unwrap();
        let refused = backend.provider_models(&settings, None, Service::Compatible, "http://127.0.0.1:9/v1", None).unwrap_err().to_string();
        assert!(refused.starts_with("Nothing answers at that address"), "the address's answer, not the folder's lock: {refused}");
        let tested = backend.test_provider(&settings, None, Service::Compatible, "http://127.0.0.1:9/v1", "m", None).unwrap().report;
        assert!(tested.failed.is_some() && tested.message.starts_with("Nothing answers") && !tested.message.contains('\n'), "the sentence alone: {}", tested.message);
        drop(held);
        yo3_server::store::initialize(&data).unwrap();
        let as_the_server_reads_it = yo3_server::settings::Live::open(Some(&data.join("settings.json")), Vec::new()).unwrap();
        assert_eq!(as_the_server_reads_it.now().npc_llm.play, yo3_server::settings::LlmPlay::Guided, "the server's start finds them");
        yo3_server::store::close(&data);
        let _ = std::fs::remove_dir_all(root);
    }
}
