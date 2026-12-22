//! The card switches (the four card groups and the anime effects), Destiny Draw (#71) and the house rules of Settings →
//! Singleplayer: your own server's live settings of those names. The value is always
//! the server's: read from the running server (its admin API), else from the saved settings in its data folder, and written
//! the same two ways, so there is no copy in the launcher that could drift. A running server applies it at the next duel and
//! its card profile then differs from the one an open game loaded, which is what makes Desktop offer RESTART THE GAME; a
//! stopped server applies it when it starts. Only your own server is touched: a joined server's settings are its host's.
use anyhow::Context;
use yo3_server::api::{self, Op};
use crate::{Backend, Settings};

/// The anime effects' setting: the game's cards as the anime played and drew them (#60).
pub const ANIME_EFFECTS: &str = "anime-effects";

/// The card switches' settings in Settings' order: the four groups (yo3_data::added::Group), then the anime effects.
pub const CARD_SWITCHES: [&str; 5] = ["legacy-boosters", "future-boosters", "legacy-episodes", "future-episodes", ANIME_EFFECTS];

/// The Destiny Draw switch's setting (#71), kept the same way.
pub const DESTINY_DRAW: &str = "destiny-draw";

/// The Revival rule choice's setting (docs/rules-privacy.md, "House rules"), kept the same way.
pub const REVIVAL_RULE: &str = "revival-rule";

/// The Face-up Defense summons switch's setting (docs/rules-privacy.md, "House rules"), kept the same way.
pub const DEFENSE_SUMMONS: &str = "face-up-defense-summons";

/// The Debug duels switch's setting (#104), on your own server (Settings → Singleplayer).
pub const DEBUG_DUELS: &str = "debug-duels";

impl Backend {
    /// Your own server's card switches (`CARD_SWITCHES`): asked of the running server, else read from its saved settings.
    pub fn card_switches(&self, settings: &Settings) -> anyhow::Result<yo3_data::added::Switches> {
        let mut out = yo3_data::added::Switches::NONE;
        for g in yo3_data::added::Group::ALL {
            out = out.with(g, self.flag(settings, g.name())?);
        }
        out.anime_effects = self.flag(settings, ANIME_EFFECTS)?;
        Ok(out)
    }

    /// Turns the card switch `name` (one of `CARD_SWITCHES`) on or off on your own server, and returns the value the server
    /// now has; the game sees it from the next PLAY.
    pub fn set_card_switch(&self, settings: &Settings, name: &str, on: bool) -> anyhow::Result<bool> {
        anyhow::ensure!(CARD_SWITCHES.contains(&name), "not a card switch: {name}");
        self.set_flag(settings, name, on)
    }

    /// Sets every card switch to `target` (a preset) on your own server, the ones that differ one by one, and returns the
    /// switches the server now has.
    pub fn set_card_switches(&self, settings: &Settings, target: yo3_data::added::Switches) -> anyhow::Result<yo3_data::added::Switches> {
        let now = self.card_switches(settings)?;
        for g in yo3_data::added::Group::ALL {
            if now.on(g) != target.on(g) { self.set_flag(settings, g.name(), target.on(g))?; }
        }
        if now.anime_effects != target.anime_effects { self.set_flag(settings, ANIME_EFFECTS, target.anime_effects)?; }
        self.card_switches(settings)
    }

    /// Whether your own server offers Destiny Draw (#71): read the same two ways.
    pub fn destiny_draw(&self, settings: &Settings) -> anyhow::Result<bool> { self.flag(settings, DESTINY_DRAW) }

    /// Turns Destiny Draw on or off (off is the default) on your own server; it applies at the next duel, no restart.
    pub fn set_destiny_draw(&self, settings: &Settings, on: bool) -> anyhow::Result<bool> { self.set_flag(settings, DESTINY_DRAW, on) }

    /// Whether your own server lets a Normal Summon be in face-up Defense Position (the anime's rule): read the same two ways.
    pub fn defense_summons(&self, settings: &Settings) -> anyhow::Result<bool> { self.flag(settings, DEFENSE_SUMMONS) }

    /// Turns the anime's face-up Defense summons on or off (off is the default) on your own server; it applies at the next
    /// duel, no restart.
    pub fn set_defense_summons(&self, settings: &Settings, on: bool) -> anyhow::Result<bool> { self.set_flag(settings, DEFENSE_SUMMONS, on) }

    /// Your own server's revival rule (`official`, `ignoring-means-all` or `graveyard-is-graveyard`): read the same two ways.
    pub fn revival_rule(&self, settings: &Settings) -> anyhow::Result<String> { self.value(settings, REVIVAL_RULE) }

    /// Sets your own server's revival rule (the default, `graveyard-is-graveyard`, resets it); it applies at the next duel,
    /// no restart.
    pub fn set_revival_rule(&self, settings: &Settings, rule: &str) -> anyhow::Result<String> {
        let default = rule == yo3_server::engine::Revival::default().name();
        if let Some(live) = self.live(settings) {
            let op = if default { Op::Reset { name: REVIVAL_RULE.into() } } else { Op::Set { name: REVIVAL_RULE.into(), value: rule.into() } };
            api::call(&live, &op).map_err(anyhow::Error::msg)?;
        } else {
            let saved = self.saved_settings(settings)?;
            let done = if default { saved.reset(REVIVAL_RULE) } else { saved.set(REVIVAL_RULE, rule) };
            done.map_err(anyhow::Error::msg)?;
        }
        self.revival_rule(settings)
    }

    /// A setting's text value on your own server: asked of the running server, else read from its saved settings.
    fn value(&self, settings: &Settings, name: &str) -> anyhow::Result<String> {
        if let Some(live) = self.live(settings) {
            let answer = api::call(&live, &Op::Settings).map_err(anyhow::Error::msg)?;
            let row = answer["settings"].as_array().and_then(|rows| rows.iter().find(|r| r["name"] == name)).context("The server doesn't know this setting.")?;
            return Ok(row["value"].as_str().unwrap_or_default().to_string());
        }
        Ok(self.saved_settings(settings)?.now().value(name).as_str().unwrap_or_default().to_string())
    }

    /// Whether debug duels (#104) are on, on your own server.
    pub fn debug_duels(&self, settings: &Settings) -> anyhow::Result<bool> { self.flag(settings, DEBUG_DUELS) }

    /// Turns debug duels on or off (off is the default) there; it applies at the next duel, no restart.
    pub fn set_debug_duels(&self, settings: &Settings, on: bool) -> anyhow::Result<bool> { self.set_flag(settings, DEBUG_DUELS, on) }

    /// An on/off setting of your own server: asked of the running server, else read from its saved settings.
    fn flag(&self, settings: &Settings, name: &str) -> anyhow::Result<bool> {
        self.flag_at(self.live(settings), &self.data_dir(settings), settings, name)
    }

    fn flag_at(&self, live: Option<yo3_server::admin::Live>, data: &std::path::Path, settings: &Settings, name: &str) -> anyhow::Result<bool> {
        if let Some(live) = live {
            let answer = api::call(&live, &Op::Settings).map_err(anyhow::Error::msg)?;
            let row = answer["settings"].as_array().and_then(|rows| rows.iter().find(|r| r["name"] == name)).context("The server doesn't know this setting.")?;
            return Ok(row["value"] == "on");
        }
        Ok(*self.saved_at(data, settings)?.now().value(name) == "on")
    }

    fn set_flag(&self, settings: &Settings, name: &str, on: bool) -> anyhow::Result<bool> {
        self.set_flag_at(self.live(settings), &self.data_dir(settings), settings, name, on)
    }

    fn set_flag_at(&self, live: Option<yo3_server::admin::Live>, data: &std::path::Path, settings: &Settings, name: &str, on: bool) -> anyhow::Result<bool> {
        if let Some(live) = live.clone() {
            // The default resets (so a later default applies), the other value is set.
            let op = if is_default(name, on) { Op::Reset { name: name.into() } } else { Op::Set { name: name.into(), value: if on { "on" } else { "off" }.into() } };
            api::call(&live, &op).map_err(anyhow::Error::msg)?;
        } else {
            let saved = self.saved_at(data, settings)?;
            let done = if is_default(name, on) { saved.reset(name) } else { saved.set(name, if on { "on" } else { "off" }) };
            done.map_err(anyhow::Error::msg)?;
        }
        self.flag_at(live, data, settings, name)
    }

    fn saved_settings(&self, settings: &Settings) -> anyhow::Result<yo3_server::settings::Live> {
        self.saved_at(&self.data_dir(settings), settings)
    }

    fn saved_at(&self, data: &std::path::Path, settings: &Settings) -> anyhow::Result<yo3_server::settings::Live> {
        let data = data.to_path_buf();
        // The server keeps its settings in server.db and ignores a settings.json file, so the database has to exist
        // before the first write: a switch set before the server's first start would otherwise be lost.
        yo3_server::store::initialize(&data)?;
        Ok(yo3_server::settings::Live::open(Some(&data.join("settings.json")), crate::banlists(std::path::Path::new(&settings.game_dir)))?)
    }
}

/// Whether `on` is the on/off setting `name`'s default.
fn is_default(name: &str, on: bool) -> bool {
    yo3_server::settings::find(name).is_some_and(|s| (s.default)() == if on { "on" } else { "off" })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::sync::{Arc, Mutex};
    use yo3_server::admin;

    /// A server that answers `settings`, `set` and `reset` for `anime-effects`, keeping its value; the requests it got.
    fn mock(listener: std::net::TcpListener, value: Arc<Mutex<String>>, seen: Arc<Mutex<Vec<String>>>) {
        std::thread::spawn(move || for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            stream.set_read_timeout(Some(std::time::Duration::from_secs(2))).unwrap();
            let (mut header, mut byte) = (Vec::new(), [0]);
            while !header.ends_with(b"\r\n\r\n") { if stream.read_exact(&mut byte).is_err() { break } header.push(byte[0]) }
            let header = String::from_utf8_lossy(&header).into_owned();
            let Some(length) = header.lines().find_map(|l| l.strip_prefix("Content-Length: ")).and_then(|n| n.parse::<usize>().ok()) else { continue };
            let mut body = vec![0; length];
            if stream.read_exact(&mut body).is_err() { continue }
            let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
            seen.lock().unwrap().push(body.to_string());
            let result = match body["op"].as_str().unwrap() {
                "settings" => serde_json::json!({ "settings": [{ "name": ANIME_EFFECTS, "value": *value.lock().unwrap() }] }),
                "set" => { *value.lock().unwrap() = body["value"].as_str().unwrap().to_string(); serde_json::json!({ "message": "ok" }) }
                _ => { *value.lock().unwrap() = "off".into(); serde_json::json!({ "message": "ok" }) }
            };
            let reply = serde_json::json!({ "ok": true, "result": result }).to_string();
            let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", reply.len(), reply);
        });
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("yo3-anime-switch-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn a_stopped_server_keeps_the_switch_in_its_data_and_off_is_the_default() {
        let root = scratch("stopped");
        let backend = Backend::new(root.clone()).unwrap();
        let settings = Settings::default();
        assert!(!backend.flag(&settings, ANIME_EFFECTS).unwrap(), "off until a player turns it on");
        assert!(backend.set_card_switch(&settings, ANIME_EFFECTS, true).unwrap());
        // A fresh read, as the server's start would do, sees what was saved: the server keeps its settings in server.db
        // and ignores a settings.json file (live on Windows 11: the switch set before the first start was lost).
        let data = backend.data_dir(&settings);
        let file = data.join("settings.json");
        assert!(!file.exists(), "a plain settings.json is a file the server doesn't read");
        yo3_server::store::initialize(&data).unwrap();
        let as_the_server_reads_it = yo3_server::settings::Live::open(Some(&file), Vec::new()).unwrap();
        assert!(as_the_server_reads_it.now().cards.anime_effects, "the server's start finds the switch on");
        assert!(Backend::new(root.clone()).unwrap().flag(&settings, ANIME_EFFECTS).unwrap());
        assert!(!backend.set_card_switch(&settings, ANIME_EFFECTS, false).unwrap());
        assert!(!yo3_server::settings::Live::open(Some(&file), Vec::new()).unwrap().now().cards.anime_effects, "off is the default again");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_new_server_is_the_2011_game_and_the_switches_read_together() {
        let root = scratch("groups");
        let backend = Backend::new(root.clone()).unwrap();
        let settings = Settings::default();
        assert_eq!(backend.card_switches(&settings).unwrap(), yo3_data::added::Switches::NONE, "a new server: the 2011 game");
        assert!(backend.set_card_switch(&settings, "legacy-boosters", true).unwrap());
        assert!(backend.set_card_switch(&settings, "legacy-episodes", true).unwrap());
        assert!(!backend.set_card_switch(&settings, "legacy-episodes", false).unwrap(), "back to off: the default");
        let now = backend.card_switches(&settings).unwrap();
        assert!(now.legacy_boosters && !now.future_boosters && !now.legacy_episodes && !now.future_episodes && !now.anime_effects, "{now:?}");
        assert!(backend.set_card_switch(&settings, "anime-cards", true).is_err(), "only the card switches");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn debug_duels_are_your_own_servers_switch() {
        let root = scratch("debug");
        let backend = Backend::new(root.clone()).unwrap();
        let settings = Settings::default();
        assert!(!backend.debug_duels(&settings).unwrap(), "off until turned on");
        assert!(backend.set_debug_duels(&settings, true).unwrap());
        assert!(backend.debug_duels(&settings).unwrap());
        assert!(!backend.set_debug_duels(&settings, false).unwrap());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn destiny_draw_is_kept_the_same_way_beside_anime_cards() {
        let root = scratch("destiny");
        let backend = Backend::new(root.clone()).unwrap();
        let settings = Settings::default();
        assert!(!backend.destiny_draw(&settings).unwrap(), "off until a player turns it on");
        assert!(backend.set_destiny_draw(&settings, true).unwrap());
        assert!(!backend.flag(&settings, ANIME_EFFECTS).unwrap(), "the other switch is untouched");
        let data = backend.data_dir(&settings);
        assert!(yo3_server::settings::Live::open(Some(&data.join("settings.json")), Vec::new()).unwrap().now().destiny_draw, "the server's start finds it on");
        assert!(!backend.set_destiny_draw(&settings, false).unwrap());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn the_revival_rule_is_kept_the_same_way_and_the_default_resets_it() {
        let root = scratch("revival");
        let backend = Backend::new(root.clone()).unwrap();
        let settings = Settings::default();
        assert_eq!(backend.revival_rule(&settings).unwrap(), "graveyard-is-graveyard", "any revival from the Graveyard until a player picks another");
        assert_eq!(backend.set_revival_rule(&settings, "official").unwrap(), "official");
        let data = backend.data_dir(&settings);
        let saved = || yo3_server::settings::Live::open(Some(&data.join("settings.json")), Vec::new()).unwrap().now().revival_rule;
        assert_eq!(saved(), yo3_server::engine::Revival::Official, "the server's start finds it");
        assert!(backend.set_revival_rule(&settings, "sometimes").is_err(), "the server refuses a level it doesn't have");
        assert_eq!(backend.set_revival_rule(&settings, "graveyard-is-graveyard").unwrap(), "graveyard-is-graveyard");
        assert_eq!(saved(), yo3_server::engine::Revival::GraveyardIsGraveyard);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_running_server_is_asked_and_told_and_the_saved_file_is_not_the_answer() {
        let root = scratch("running");
        let backend = Backend::new(root.clone()).unwrap();
        let settings = Settings::default();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        admin::write_live(&backend.data_dir(&settings), listener.local_addr().unwrap().port()).unwrap();
        let (value, seen) = (Arc::new(Mutex::new("off".to_string())), Arc::new(Mutex::new(Vec::new())));
        mock(listener, value.clone(), seen.clone());
        // The server says on while the saved file says nothing: the server's value is the one shown.
        *value.lock().unwrap() = "on".into();
        assert!(backend.flag(&settings, ANIME_EFFECTS).unwrap());
        assert!(!backend.set_card_switch(&settings, ANIME_EFFECTS, false).unwrap());
        assert_eq!(*value.lock().unwrap(), "off");
        assert!(backend.set_card_switch(&settings, ANIME_EFFECTS, true).unwrap());
        assert_eq!(*value.lock().unwrap(), "on");
        let ops: Vec<String> = seen.lock().unwrap().iter().map(|b| serde_json::from_str::<serde_json::Value>(b).unwrap()["op"].as_str().unwrap().to_string()).collect();
        assert_eq!(ops, ["settings", "reset", "settings", "set", "settings"]);
        assert!(!backend.data_dir(&settings).join("settings.json").exists(), "a running server's setting isn't written behind its back");
        let _ = std::fs::remove_dir_all(root);
    }
}
