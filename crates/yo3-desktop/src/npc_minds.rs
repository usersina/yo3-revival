//! NPC minds in Settings → Singleplayer (#126): your own server's language-model provider (#120) and the `npc-llm-*`
//! settings that use it. As with the other Singleplayer settings, the server owns every value: each read and change
//! goes to the running server's admin API, else to its stopped data folder (under its lock when it changes something),
//! so the launcher keeps no copy, and the provider's token never comes back to it once saved.
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use anyhow::Context;
use serde_json::Value;
use yo3_server::api::{self, Op, provider::{ModelList, ProviderView, TestResult}};
use yo3_server::model::Secret;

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

    /// Your own server's provider: its URL and model, whether a token is saved (never the token).
    pub fn provider(&self, settings: &Settings) -> anyhow::Result<ProviderView> {
        Ok(serde_json::from_value(self.own_provider(settings, &Op::Provider)?)?)
    }

    /// Saves the provider: its URL, its model and what its token becomes. The provider as saved.
    pub fn set_provider(&self, settings: &Settings, url: &str, model: &str, token: Token) -> anyhow::Result<ProviderView> {
        let token = match token { Token::Keep => None, Token::Replace(t) => Some(Secret(t)), Token::Remove => Some(Secret(String::new())) };
        let done = self.own_provider(settings, &Op::SetProvider { url: url.trim().into(), model: model.trim().into(), token })?;
        Ok(serde_json::from_value(done.get("provider").cloned().context("The server's answer has no provider.")?)?)
    }

    /// Removes the provider: NPCs play and speak as the duel bot and their lines file.
    pub fn clear_provider(&self, settings: &Settings) -> anyhow::Result<ProviderView> {
        let done = self.own_provider(settings, &Op::ClearProvider)?;
        Ok(serde_json::from_value(done.get("provider").cloned().context("The server's answer has no provider.")?)?)
    }

    /// The models the provider at `url` lists: with `token` when one is typed, else the saved token for the saved URL.
    pub fn provider_models(&self, settings: &Settings, url: &str, token: Option<String>) -> anyhow::Result<ModelList> {
        let op = Op::ProviderModels { url: Some(url.trim().into()), token: token.map(Secret) };
        Ok(serde_json::from_value(self.own_provider(settings, &op)?)?)
    }

    /// Tests the provider at `url` with `model` (each step named, the first that fails), the token as for the models.
    pub fn test_provider(&self, settings: &Settings, url: &str, model: &str, token: Option<String>) -> anyhow::Result<TestResult> {
        let op = Op::TestProvider { url: Some(url.trim().into()), model: Some(model.trim().into()), token: token.map(Secret) };
        Ok(serde_json::from_value(self.own_provider(settings, &op)?)?)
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
        let saved = backend.set_provider(&settings, "http://localhost:11434/v1/", "qwen3:8b", Token::Replace("sk-desktop".into())).unwrap();
        assert!(saved.configured && saved.token_saved && saved.url == "http://localhost:11434/v1");
        assert!(!serde_json::to_string(&saved).unwrap().contains("sk-desktop"), "the token never comes back");
        // A fresh launcher, as after a restart, reads what the server keeps.
        let again = Backend::new(root.clone()).unwrap().provider(&settings).unwrap();
        assert_eq!((again.model.as_str(), again.token_saved), ("qwen3:8b", true));
        assert!(backend.set_provider(&settings, "http://localhost:11434/v1", "other", Token::Keep).unwrap().token_saved, "Keep keeps it");
        assert!(!backend.set_provider(&settings, "http://localhost:11434/v1", "other", Token::Remove).unwrap().token_saved);
        assert!(backend.set_provider(&settings, "ftp://nowhere", "m", Token::Keep).is_err(), "the server's check refuses it");
        let minds = backend.set_minds(&settings, &[(PLAY, "guided".into()), (CHAT, "on".into()), (NPCS, "Dartz".into()), (SECONDS, "30".into())]).unwrap();
        assert_eq!((minds.play.as_str(), minds.chat, minds.npcs.as_str(), minds.seconds), ("guided", true, "Dartz", 30));
        assert!(backend.set_minds(&settings, &[(BLEND, "300".into())]).is_err());
        let data = backend.data_dir(&settings);
        yo3_server::store::initialize(&data).unwrap();
        let as_the_server_reads_it = yo3_server::settings::Live::open(Some(&data.join("settings.json")), Vec::new()).unwrap();
        assert_eq!(as_the_server_reads_it.now().npc_llm.play, yo3_server::settings::LlmPlay::Guided, "the server's start finds them");
        assert!(!backend.clear_provider(&settings).unwrap().configured);
        yo3_server::store::close(&data);
        let _ = std::fs::remove_dir_all(root);
    }
}
