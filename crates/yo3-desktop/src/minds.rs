//! Settings → Singleplayer → NPCs (#126): the language model NPCs may play and speak with on your own server, and the
//! settings that use it. One row says which model is set up and opens its dialog (address, API key, model, Test); the
//! rest show once one is. Every value is your own server's (`yo3_desktop::npc_minds`), read when Settings opens.
use iced::widget::{Space, checkbox, column, pick_list, row, scrollable, text, text_input, toggler};
use iced::{Alignment::Center, Element, Length::Fill, Task};
use yo3_desktop::npc_minds::{self, Minds, Token};
use yo3_server::api::provider::{ModelList, ProviderView, TestResult};
use yo3_skin::{BODY_BOLD, Kind, Rule, color, pill};
use crate::app::{Ctx, job};

/// How long typing must pause before the address is asked for its models.
const LIST_AFTER: std::time::Duration = std::time::Duration::from_millis(700);

const UNREAD: &str = "Can't be read right now.";

/// What NPCs send to the model, said where the model is chosen.
const SENT: &str = "NPCs send each duel and its chat to this model. One on this PC keeps them here.";

/// One choice of How NPCs play: the server's `npc-llm-play` value and what the list shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Play { pub value: &'static str, pub label: &'static str }
impl std::fmt::Display for Play { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(self.label) } }

pub const PLAY_CHOICES: [Play; 4] = [
    Play { value: "off", label: "Duel bot only" },
    Play { value: "guided", label: "Guided by the model" },
    Play { value: "free", label: "Model's own choice" },
    Play { value: "own", label: "Plays as the character" },
];

/// The models the address lists, as asked so far.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Listing {
    #[default]
    Nothing,
    /// Waiting for typing to pause, or for the answer.
    Looking,
    Listed(Vec<String>),
    /// No list there: why, in one plain sentence (the model is typed then).
    Unlisted(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Testing {
    #[default]
    Idle,
    Running,
    Done(Box<TestResult>),
    /// The test itself couldn't run (the address refused before any step): one sentence.
    Failed(String),
}

/// The Language model dialog's form.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Form {
    pub url: String,
    /// A new key, typed (never the saved one, which never comes back).
    pub key: String,
    /// A saved key is being replaced, or is to be removed at Save.
    pub replacing: bool,
    pub removing_key: bool,
    pub model: String,
    pub listing: Listing,
    /// The latest models request's number: an older answer is dropped.
    pub check: u64,
    pub testing: Testing,
    pub saving: bool,
    /// Remove waits for its confirmation.
    pub confirm_remove: bool,
}

/// The Limits dialog's fields, as typed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Limits { pub seconds: String, pub turn: String, pub calls: String, pub blend: String, pub saving: bool }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit { Seconds, Turn, Calls, Blend }

/// The Which NPCs dialog: every NPC, or the ones ticked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Picker {
    pub every: bool,
    /// Every NPC's name, the game's and ours, with whether it is ticked.
    pub names: Vec<(String, bool)>,
    pub saving: bool,
}

impl Picker {
    /// The picker for `npcs` (`all`, or names separated by commas): names it lists that no NPC has are kept, ticked.
    fn of(npcs: &str) -> Picker {
        let chosen: Vec<&str> = npcs.split(',').map(str::trim).filter(|n| !n.is_empty()).collect();
        let every = chosen.is_empty() || chosen.iter().any(|n| n.eq_ignore_ascii_case("all"));
        let mut names: Vec<(String, bool)> = yo3_server::npc::characters().iter()
            .map(|c| (c.name.clone(), !every && chosen.iter().any(|n| n.eq_ignore_ascii_case(&c.name)))).collect();
        let unknown: Vec<String> = chosen.iter().filter(|n| !every && !names.iter().any(|(m, _)| m.eq_ignore_ascii_case(n))).map(|n| (*n).to_string()).collect();
        names.extend(unknown.into_iter().map(|n| (n, true)));
        Picker { every, names, saving: false }
    }

    fn ticked(&self) -> Vec<&str> { self.names.iter().filter(|(_, on)| *on).map(|(n, _)| n.as_str()).collect() }

    /// The value to save: `all`, or the ticked names (none: nothing to save).
    fn value(&self) -> Option<String> {
        if self.every { return Some("all".into()) }
        let ticked = self.ticked();
        (!ticked.is_empty()).then(|| ticked.join(", "))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Dialog { Model(Box<Form>), Limits(Limits), Npcs(Picker) }

#[derive(Clone, Debug)]
pub enum Message {
    ProviderRead(Result<ProviderView, String>),
    MindsRead(Result<Minds, String>),
    /// The Language model dialog.
    Open,
    Close,
    Url(String),
    Key(String),
    Model(String),
    ReplaceKey(bool),
    RemoveKey(bool),
    List(u64),
    Listed(u64, Result<ModelList, String>),
    Test,
    Tested(Result<TestResult, String>),
    Save,
    Saved(Result<ProviderView, String>),
    Remove(bool),
    Removed(Result<ProviderView, String>),
    Play(Play),
    Chat(bool),
    /// The Which NPCs dialog, its Every NPC box, one NPC's box (by its place in the list), and Save.
    OpenNpcs,
    EveryNpc(bool),
    Npc(usize, bool),
    SaveNpcs,
    OpenLimits,
    Limit(Limit, String),
    SaveLimits,
    MindsSet(Result<Minds, String>),
}

/// What Settings shows as a toast after a message: a good sentence, or an error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome { Good(String), Fail(String) }

#[derive(Default)]
pub struct State {
    /// Your own server's provider (`None` until read, or when it can't be).
    pub provider: Option<ProviderView>,
    pub minds: Option<Minds>,
    pub dialog: Option<Dialog>,
    /// A setting is being changed.
    pub busy: bool,
}

/// Which NPCs, in a line: every NPC, or the first names and how many more.
fn chosen_line(npcs: &str) -> String {
    let names: Vec<&str> = npcs.split(',').map(str::trim).filter(|n| !n.is_empty()).collect();
    match names.as_slice() {
        [] => "Every NPC.".into(),
        [one] if one.eq_ignore_ascii_case("all") => "Every NPC.".into(),
        [one] => format!("{one} only."),
        [a, b] => format!("{a} and {b}."),
        [a, b, rest @ ..] => format!("{a}, {b} and {} more.", rest.len()),
    }
}

/// The address is one the server would take: http or https, something after it.
fn address_ok(url: &str) -> bool {
    let url = url.trim();
    ["http://", "https://"].iter().any(|s| url.len() > s.len() && url[..s.len()].eq_ignore_ascii_case(s))
}

/// The address's host (and port) for the row: `localhost:11434`.
fn host_of(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    rest.split('/').next().unwrap_or(rest)
}

/// A limit's range and the setting it is.
fn range(limit: Limit) -> (u32, u32, &'static str) {
    match limit { Limit::Seconds => (1, 300, npc_minds::SECONDS), Limit::Turn => (1, 3600, npc_minds::TURN_SECONDS), Limit::Calls => (1, 100_000, npc_minds::CALLS), Limit::Blend => (0, 100, npc_minds::BLEND) }
}

impl Limits {
    fn of(m: &Minds) -> Limits { Limits { seconds: m.seconds.to_string(), turn: m.turn_seconds.to_string(), calls: m.calls.to_string(), blend: m.blend.to_string(), saving: false } }
    fn field(&self, limit: Limit) -> &str { match limit { Limit::Seconds => &self.seconds, Limit::Turn => &self.turn, Limit::Calls => &self.calls, Limit::Blend => &self.blend } }
    fn ok(&self, limit: Limit) -> bool { let (min, max, _) = range(limit); self.field(limit).trim().parse::<u32>().is_ok_and(|n| (min..=max).contains(&n)) }
    fn all_ok(&self) -> bool { [Limit::Seconds, Limit::Turn, Limit::Calls, Limit::Blend].into_iter().all(|l| self.ok(l)) }
}

impl Form {
    /// The key to send with a models request or a test: the one typed, else none (the server then uses the saved key,
    /// but only for the saved address).
    fn typed_key(&self) -> Option<String> { Some(self.key.trim().to_string()).filter(|k| !k.is_empty() && !self.removing_key) }

    /// The model to use: the one typed or picked, else the default the field shows.
    fn model_or(&self, default: &str) -> String { Some(self.model.trim().to_string()).filter(|m| !m.is_empty()).unwrap_or_else(|| default.to_string()) }
}

impl State {
    /// Reads your own server's provider and settings.
    pub fn start(&self, ctx: &Ctx) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        let (b, settings) = (backend.clone(), ctx.settings.clone());
        let s = settings.clone();
        Task::batch([job(move || b.provider(&s), Message::ProviderRead), job(move || backend.minds(&settings), Message::MindsRead)])
    }

    fn configured(&self) -> bool { self.provider.as_ref().is_some_and(|p| p.configured) }

    fn form(&mut self) -> Option<&mut Form> { match &mut self.dialog { Some(Dialog::Model(f)) => Some(f), _ => None } }

    /// Asks the address for its models once typing pauses (the check's number keeps only the latest answer).
    fn list_later(&mut self) -> Task<Message> {
        let Some(form) = self.form() else { return Task::none() };
        form.check += 1;
        form.testing = Testing::Idle;
        if !address_ok(&form.url) { form.listing = Listing::Nothing; return Task::none() }
        form.listing = Listing::Looking;
        let check = form.check;
        Task::perform(async { tokio::time::sleep(LIST_AFTER).await }, move |()| Message::List(check))
    }

    pub fn update(&mut self, message: Message, ctx: &Ctx) -> (Task<Message>, Option<Outcome>) {
        let backend = ctx.backend.clone();
        let settings = ctx.settings.clone();
        let mut outcome = None;
        let task = match message {
            Message::ProviderRead(read) => { self.provider = read.ok(); Task::none() }
            Message::MindsRead(read) => { self.minds = read.ok(); Task::none() }
            Message::Open => {
                let p = self.provider.clone().unwrap_or_default();
                let model = if p.configured { p.model.clone() } else { String::new() };
                self.dialog = Some(Dialog::Model(Box::new(Form { url: p.url.clone(), model, ..Form::default() })));
                // A saved address lists its models straight away, with its saved key.
                if p.configured { return (self.list_later(), None) }
                Task::none()
            }
            Message::Close => { self.dialog = None; Task::none() }
            Message::Url(url) => {
                if let Some(form) = self.form() { form.url = url }
                return (self.list_later(), None);
            }
            Message::Key(key) => {
                if let Some(form) = self.form() { form.key = key }
                return (self.list_later(), None);
            }
            Message::Model(model) => { if let Some(form) = self.form() { form.model = model; form.testing = Testing::Idle } Task::none() }
            Message::ReplaceKey(on) => {
                if let Some(form) = self.form() { form.replacing = on; form.removing_key = false; form.key.clear() }
                return (self.list_later(), None);
            }
            Message::RemoveKey(on) => {
                if let Some(form) = self.form() { form.removing_key = on; form.replacing = false; form.key.clear(); form.testing = Testing::Idle }
                Task::none()
            }
            Message::List(check) => {
                let Some(backend) = backend else { return (Task::none(), None) };
                let Some(form) = self.form() else { return (Task::none(), None) };
                if check != form.check { return (Task::none(), None) }
                let (url, key) = (form.url.clone(), form.typed_key());
                job(move || backend.provider_models(&settings, &url, key), move |r| Message::Listed(check, r))
            }
            Message::Listed(check, result) => {
                if let Some(form) = self.form() && check == form.check {
                    form.listing = match result {
                        Ok(list) if list.listed => {
                            if form.model.trim().is_empty() { form.model = list.models[0].clone() }
                            Listing::Listed(list.models)
                        }
                        Ok(_) => Listing::Unlisted("It lists no models: type the model's name.".into()),
                        Err(error) => {
                            if let Some(b) = &backend { b.diagnostics.warn(&format!("No model list from {}: {error}", host_of(&form.url))) }
                            Listing::Unlisted(if error.contains("key refused") { "It refused the key: check the API key.".into() } else { "No answer from there yet: check the address.".into() })
                        }
                    };
                }
                Task::none()
            }
            Message::Test => {
                let Some(backend) = backend else { return (Task::none(), None) };
                let default = self.provider.as_ref().map(|p| p.default_model.clone()).unwrap_or_default();
                let Some(form) = self.form() else { return (Task::none(), None) };
                form.testing = Testing::Running;
                let (url, model, key) = (form.url.clone(), form.model_or(&default), form.typed_key());
                job(move || backend.test_provider(&settings, &url, &model, key), Message::Tested)
            }
            Message::Tested(result) => {
                if let Some(form) = self.form() && form.testing == Testing::Running {
                    form.testing = match result {
                        Ok(done) => {
                            if let (Some(b), Some(_)) = (&backend, &done.report.failed) { b.diagnostics.warn(&format!("Language model test: {}", done.report.message)) }
                            Testing::Done(Box::new(done))
                        }
                        Err(error) => {
                            if let Some(b) = &backend { b.diagnostics.warn(&format!("Language model test: {error}")) }
                            Testing::Failed("That address can't be tested: check it.".into())
                        }
                    };
                }
                Task::none()
            }
            Message::Save => {
                let Some(backend) = backend else { return (Task::none(), None) };
                let default = self.provider.as_ref().map(|p| p.default_model.clone()).unwrap_or_default();
                let Some(form) = self.form() else { return (Task::none(), None) };
                form.saving = true;
                let token = match (form.removing_key, form.typed_key()) {
                    (true, _) => Token::Remove,
                    (false, Some(key)) => Token::Replace(key),
                    (false, None) => Token::Keep,
                };
                let (url, model) = (form.url.clone(), form.model_or(&default));
                job(move || backend.set_provider(&settings, &url, &model, token), Message::Saved)
            }
            Message::Saved(result) => {
                match result {
                    Ok(provider) => {
                        outcome = Some(Outcome::Good(format!("{} is set up. NPCs use it as the settings below say.", provider.model)));
                        self.provider = Some(provider);
                        self.dialog = None;
                    }
                    Err(error) => {
                        if let Some(form) = self.form() { form.saving = false }
                        outcome = Some(Outcome::Fail(error));
                    }
                }
                Task::none()
            }
            Message::Remove(false) => { if let Some(form) = self.form() { form.confirm_remove = !form.confirm_remove } Task::none() }
            Message::Remove(true) => {
                let Some(backend) = backend else { return (Task::none(), None) };
                if let Some(form) = self.form() { form.saving = true }
                job(move || backend.clear_provider(&settings), Message::Removed)
            }
            Message::Removed(result) => {
                match result {
                    Ok(provider) => {
                        self.provider = Some(provider);
                        self.dialog = None;
                        outcome = Some(Outcome::Good("The language model is removed: NPCs play and speak as before.".into()));
                    }
                    Err(error) => { if let Some(form) = self.form() { form.saving = false } outcome = Some(Outcome::Fail(error)) }
                }
                Task::none()
            }
            Message::Play(choice) => self.set(ctx, vec![(npc_minds::PLAY, choice.value.into())]),
            Message::Chat(on) => self.set(ctx, vec![(npc_minds::CHAT, if on { "on" } else { "off" }.into())]),
            Message::OpenNpcs => {
                if let Some(m) = &self.minds { self.dialog = Some(Dialog::Npcs(Picker::of(&m.npcs))) }
                Task::none()
            }
            Message::EveryNpc(on) => { if let Some(Dialog::Npcs(p)) = &mut self.dialog { p.every = on } Task::none() }
            Message::Npc(i, on) => {
                if let Some(Dialog::Npcs(p)) = &mut self.dialog && i < p.names.len() {
                    // Under Every NPC every box shows ticked: unticking one leaves every NPC but that one.
                    if p.every { p.every = false; for entry in &mut p.names { entry.1 = true } }
                    p.names[i].1 = on;
                }
                Task::none()
            }
            Message::SaveNpcs => {
                let Some(Dialog::Npcs(p)) = &mut self.dialog else { return (Task::none(), None) };
                let Some(value) = p.value() else { return (Task::none(), None) };
                p.saving = true;
                self.set(ctx, vec![(npc_minds::NPCS, value)])
            }
            Message::OpenLimits => {
                if let Some(m) = &self.minds { self.dialog = Some(Dialog::Limits(Limits::of(m))) }
                Task::none()
            }
            Message::Limit(which, value) => {
                if let Some(Dialog::Limits(l)) = &mut self.dialog {
                    let value: String = value.chars().filter(char::is_ascii_digit).take(6).collect();
                    match which { Limit::Seconds => l.seconds = value, Limit::Turn => l.turn = value, Limit::Calls => l.calls = value, Limit::Blend => l.blend = value }
                }
                Task::none()
            }
            Message::SaveLimits => {
                let Some(Dialog::Limits(l)) = &mut self.dialog else { return (Task::none(), None) };
                if !l.all_ok() { return (Task::none(), None) }
                // Only the values that changed, each one audited.
                let before = self.minds.as_ref().map(Limits::of).unwrap_or_default();
                let changes: Vec<_> = [Limit::Seconds, Limit::Turn, Limit::Calls, Limit::Blend].into_iter()
                    .filter(|&which| l.field(which).trim().parse::<u32>().ok() != before.field(which).parse::<u32>().ok())
                    .map(|which| (range(which).2, l.field(which).trim().to_string())).collect();
                if changes.is_empty() { self.dialog = None; return (Task::none(), None) }
                l.saving = true;
                self.set(ctx, changes)
            }
            Message::MindsSet(result) => {
                self.busy = false;
                match result {
                    Ok(minds) => {
                        if matches!(self.dialog, Some(Dialog::Limits(_) | Dialog::Npcs(_))) { self.dialog = None }
                        outcome = Some(Outcome::Good("Saved: from your next duel.".into()));
                        self.minds = Some(minds);
                    }
                    Err(error) => {
                        match &mut self.dialog { Some(Dialog::Limits(l)) => l.saving = false, Some(Dialog::Npcs(p)) => p.saving = false, _ => {} }
                        outcome = Some(Outcome::Fail(error));
                    }
                }
                Task::none()
            }
        };
        (task, outcome)
    }

    fn set(&mut self, ctx: &Ctx, changes: Vec<(&'static str, String)>) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        let settings = ctx.settings.clone();
        self.busy = true;
        job(move || backend.set_minds(&settings, &changes), Message::MindsSet)
    }

    /// The NPCs group of Settings → Singleplayer.
    pub fn group(&self) -> Element<'_, Message> {
        let idle = !self.busy;
        let (line, button) = match &self.provider {
            None => (UNREAD.to_string(), None),
            Some(p) if !p.configured => ("None: NPCs play and speak as before.".to_string(), Some("Set up…")),
            Some(p) if p.token_unreadable => (format!("{} needs its API key again.", p.model), Some("Change…")),
            Some(p) => (format!("{} at {}", p.model, host_of(&p.url)), Some("Change…")),
        };
        let mut rows = vec![yo3_skin::setting_tip("Language model", "An AI model NPCs can play and talk with: one running on this PC (Ollama, LM Studio) \
            or an online service that works like OpenAI's. Your own server asks it; the duel bot and the NPCs' usual lines take over whenever it is slow or fails.",
            line, button.map(|label| pill(label, idle.then_some(Message::Open), Kind::Secondary, 120, 32)), None)];
        if self.configured() && let Some(m) = &self.minds {
            let selected = PLAY_CHOICES.iter().find(|c| c.value == m.play).copied();
            let play: Element<'_, Message> = if idle {
                pick_list(&PLAY_CHOICES[..], selected, Message::Play).style(yo3_skin::choice).menu_style(yo3_skin::choice_menu).width(230).padding([6, 10]).into()
            } else { text(selected.map_or("", |c| c.label)).size(15).color(color::INK).into() };
            rows.push(yo3_skin::setting_tip("How NPCs play", "Guided by the model, it picks among the moves the duel bot rates best; with the model's own choice, \
                among every legal move; playing as the character, it decides from the cards' texts, its deck and the duel so far, with \
                no word from the bot. The duel bot plays a move whenever the model is slow or fails. From your next duel.", "Who picks the NPCs' moves.", Some(play), None));
            let chat = toggler(m.chat).on_toggle_maybe(idle.then_some(Message::Chat)).style(yo3_skin::switch).size(22);
            rows.push(yo3_skin::setting_tip("NPCs talk with it", "NPCs speak in the duel's chat in their own words and in character, and their usual \
                lines when the model is slow or fails. From your next duel; the duel's chat tells you when a model is speaking and where it is.", "In their own words, in character.", Some(chat.into()), None));
            rows.push(yo3_skin::setting_tip("Which NPCs", "The NPCs the model plays and talks for; the others stay as they are. From your next duel.",
                chosen_line(&m.npcs), Some(pill("Choose…", idle.then_some(Message::OpenNpcs), Kind::Secondary, 120, 32)), None));
            rows.push(yo3_skin::setting_tip("Limits", "How long the model may think about one move and one turn, how many answers one duel may ask for, \
                and how much its choice counts against the duel bot's. Past them the duel bot and the usual lines answer.",
                format!("{} s a move, {} s a turn, {} answers a duel.", m.seconds, m.turn_seconds, m.calls),
                Some(pill("Change…", idle.then_some(Message::OpenLimits), Kind::Secondary, 120, 32)), None));
        }
        yo3_skin::setting_group("NPCs", rows)
    }

    /// The open dialog, if any.
    pub fn dialog(&self) -> Option<Element<'_, Message>> {
        match self.dialog.as_ref()? {
            Dialog::Model(form) => Some(self.model_dialog(form)),
            Dialog::Limits(limits) => Some(limits_dialog(limits)),
            Dialog::Npcs(picker) => Some(npcs_dialog(picker)),
        }
    }

    fn model_dialog<'a>(&'a self, form: &'a Form) -> Element<'a, Message> {
        let provider = self.provider.clone().unwrap_or_default();
        let saved_key = provider.token_saved || provider.token_unreadable;
        let busy = form.saving;
        fn labelled<'a>(label: &'static str, input: Element<'a, Message>) -> Element<'a, Message> {
            row![text(label).size(14).font(BODY_BOLD).color(color::INK).width(110), input].spacing(8).align_y(Center).into()
        }
        let mut body = column![text(SENT).size(14).color(color::INK_SOFT)].spacing(10);
        let url = text_input("http://localhost:11434/v1", &form.url).on_input(Message::Url).on_submit(Message::Save).style(yo3_skin::field).padding(7).size(15);
        body = body.push(labelled("Address", url.into()));
        let typed = !form.url.trim().is_empty();
        let address_line: Option<Element<'_, Message>> = if typed && !address_ok(&form.url) {
            Some(yo3_skin::rule(Rule::Broken, "It starts with http:// or https://."))
        } else {
            match &form.listing {
                Listing::Nothing => None,
                Listing::Looking => Some(yo3_skin::rule(Rule::Pending, "Asking for its models…")),
                Listing::Listed(models) => Some(yo3_skin::rule(Rule::Met, if models.len() == 1 { "1 model".to_string() } else { format!("{} models", models.len()) })),
                Listing::Unlisted(why) => Some(yo3_skin::rule(Rule::Broken, why.as_str())),
            }
        };
        if let Some(line) = address_line { body = body.push(row![Space::new().width(118), line]) }
        let key: Element<'_, Message> = if saved_key && !form.replacing && !form.removing_key {
            let said = if provider.token_unreadable { "Saved, but it can't be read: replace it." } else { "Saved" };
            row![text(said).size(15).color(color::INK), Space::new().width(Fill), yo3_skin::link("Replace", Message::ReplaceKey(true), false),
                yo3_skin::danger_link("Remove", Message::RemoveKey(true))].spacing(14).align_y(Center).into()
        } else if form.removing_key {
            row![text("Removed at Save").size(15).color(color::INK), Space::new().width(Fill), yo3_skin::link("Keep it", Message::RemoveKey(false), false)].spacing(14).align_y(Center).into()
        } else {
            let field = text_input("Only if the service needs one", &form.key).on_input(Message::Key).on_submit(Message::Save).secure(true).style(yo3_skin::field).padding(7).size(15);
            if form.replacing { row![field, yo3_skin::link("Keep the saved one", Message::ReplaceKey(false), false)].spacing(10).align_y(Center).into() } else { field.into() }
        };
        body = body.push(labelled("API key", key));
        let model: Element<'_, Message> = match &form.listing {
            Listing::Listed(models) => {
                let mut options = models.clone();
                if !form.model.trim().is_empty() && !options.contains(&form.model) { options.insert(0, form.model.clone()) }
                let selected = Some(form.model.clone()).filter(|m| !m.is_empty());
                pick_list(options, selected, Message::Model).style(yo3_skin::choice).menu_style(yo3_skin::choice_menu).width(Fill).padding([7, 10]).into()
            }
            _ => text_input(&provider.default_model, &form.model).on_input(Message::Model).on_submit(Message::Save).style(yo3_skin::field).padding(7).size(15).into(),
        };
        body = body.push(labelled("Model", model));
        let ready = address_ok(&form.url) && !form.model_or(&provider.default_model).is_empty();
        let test_button = pill("Test", (ready && !busy && form.testing != Testing::Running).then_some(Message::Test), Kind::Secondary, 100, 32);
        let result: Element<'_, Message> = match &form.testing {
            Testing::Idle => text("Checks it answers before you save.").size(13).color(color::INK_SOFT).into(),
            Testing::Running => yo3_skin::rule(Rule::Pending, "Testing… a model on this PC may take a while to load."),
            Testing::Failed(why) => yo3_skin::rule(Rule::Broken, why.as_str()),
            Testing::Done(done) => {
                let r = &done.report;
                let step = |ok: bool, failed: bool| if ok { Rule::Met } else if failed { Rule::Broken } else { Rule::Pending };
                let failed = r.failed.as_deref();
                let answered = match r.ms { Some(ms) if r.model_answered => format!("The model answers ({:.1} s)", ms.max(100) as f64 / 1000.0), _ => "The model answers".into() };
                let mut steps = column![
                    yo3_skin::rule(step(r.reachable, failed == Some("unreachable")), "It's reachable"),
                    yo3_skin::rule(step(r.token_accepted, failed == Some("token")), "It takes the key"),
                    yo3_skin::rule(step(r.model_answered, failed == Some("model")), answered),
                ].spacing(4);
                if let Some(step) = failed { steps = steps.push(text(failed_step(step)).size(13).color(color::INK_SOFT)) }
                steps.into()
            }
        };
        body = body.push(row![Space::new().width(118), test_button, result].spacing(12).align_y(Center));
        body = body.push(Space::new().height(Fill));
        let close = Message::Close;
        let footer: Element<'_, Message> = if form.confirm_remove {
            row![text("Remove it and its key?").size(15).font(BODY_BOLD).color(color::INK), Space::new().width(Fill),
                pill("Cancel", Some(Message::Remove(false)), Kind::Secondary, 110, 38),
                pill("Remove", (!busy).then_some(Message::Remove(true)), Kind::Danger, 120, 38)].spacing(10).align_y(Center).into()
        } else {
            let mut f = row![].spacing(10).align_y(Center);
            if provider.configured { f = f.push(pill("Remove…", (!busy).then_some(Message::Remove(false)), Kind::Danger, 120, 38)) }
            f.push(Space::new().width(Fill)).push(pill("Cancel", Some(close.clone()), Kind::Secondary, 110, 38))
                .push(pill("Save", (ready && !busy).then_some(Message::Save), Kind::Primary, 110, 38)).into()
        };
        body = body.push(footer);
        yo3_skin::dialog("Language model", None, close, 560.0, 470.0, body)
    }
}

/// What a test's failed step means, in one plain sentence.
fn failed_step(step: &str) -> &'static str {
    match step {
        "unreachable" => "Nothing answers at that address: is the model's program running?",
        "token" => "It refused the key: check the API key.",
        _ => "The model didn't answer: check its name, or pick another.",
    }
}

fn npcs_dialog(picker: &Picker) -> Element<'_, Message> {
    let every = checkbox(picker.every).label("Every NPC, those an update adds too").on_toggle(Message::EveryNpc).style(yo3_skin::tick).size(16).text_size(15);
    let mut grid = column![].spacing(6);
    for (r, chunk) in picker.names.chunks(3).enumerate() {
        let mut line = row![].spacing(10);
        for (c, (name, on)) in chunk.iter().enumerate() {
            let i = r * 3 + c;
            line = line.push(checkbox(*on || picker.every).label(name.as_str()).on_toggle(move |v| Message::Npc(i, v)).style(yo3_skin::tick).size(15).text_size(14).width(Fill));
        }
        for _ in chunk.len()..3 { line = line.push(Space::new().width(Fill)) }
        grid = grid.push(line);
    }
    let ticked = picker.ticked().len();
    let state = if picker.every { yo3_skin::rule(Rule::Met, "Every NPC") }
        else if ticked == 0 { yo3_skin::rule(Rule::Broken, "Tick at least one NPC, or every NPC.") }
        else { yo3_skin::rule(Rule::Met, if ticked == 1 { "1 NPC".to_string() } else { format!("{ticked} NPCs") }) };
    let save = pill("Save", (picker.value().is_some() && !picker.saving).then_some(Message::SaveNpcs), Kind::Primary, 110, 38);
    let body = column![
        every,
        scrollable(grid.padding([0, 12])).height(Fill),
        row![state, Space::new().width(Fill), pill("Cancel", Some(Message::Close), Kind::Secondary, 110, 38), save].spacing(10).align_y(Center),
    ].spacing(12);
    yo3_skin::dialog("Which NPCs", None, Message::Close, 640.0, 470.0, body)
}

fn limits_dialog(limits: &Limits) -> Element<'_, Message> {
    let field = |label: &'static str, which: Limit, unit: &'static str, tip: Option<&'static str>| -> Element<'_, Message> {
        let (min, max, _) = range(which);
        let input = text_input("", limits.field(which)).on_input(move |v| Message::Limit(which, v)).on_submit(Message::SaveLimits).style(yo3_skin::field).padding(7).size(15).width(110);
        let line = yo3_skin::rule(if limits.ok(which) { Rule::Met } else { Rule::Broken }, format!("{min} to {max} {unit}"));
        let mut name = row![text(label).size(14).font(BODY_BOLD).color(color::INK)].spacing(6).align_y(Center);
        if let Some(tip) = tip { name = name.push(yo3_skin::help_tip(tip)) }
        row![iced::widget::container(name).width(190), input, line].spacing(10).align_y(Center).into()
    };
    let save = pill("Save", (limits.all_ok() && !limits.saving).then_some(Message::SaveLimits), Kind::Primary, 110, 38);
    let body = column![
        text("Past these, the duel bot and the NPCs' usual lines answer instead.").size(14).color(color::INK_SOFT),
        field("One move", Limit::Seconds, "seconds", None),
        field("One turn", Limit::Turn, "seconds", None),
        field("Answers in a duel", Limit::Calls, "", None),
        field("The model's weight", Limit::Blend, "", Some("How much the model's choice counts against the duel bot's: 100 plays the model's pick, 0 the bot's; between, how sure the model is decides.")),
        Space::new().height(Fill),
        row![Space::new().width(Fill), pill("Cancel", Some(Message::Close), Kind::Secondary, 110, 38), save].spacing(10),
    ].spacing(10);
    yo3_skin::dialog("Limits", None, Message::Close, 560.0, 340.0, body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Ctx { Ctx { root: std::env::temp_dir(), backend: None, store: None, settings: Default::default() } }

    fn view(configured: bool, saved_key: bool) -> ProviderView {
        ProviderView { configured, url: if configured { "http://localhost:11434/v1".into() } else { String::new() }, model: if configured { "qwen3:8b".into() } else { String::new() },
            token_saved: saved_key, default_model: "qwen3".into(), ..ProviderView::default() }
    }

    fn minds() -> Minds { Minds { play: "off".into(), chat: false, npcs: "all".into(), seconds: 20, turn_seconds: 90, calls: 200, blend: 100 } }

    fn form(state: &State) -> &Form { match &state.dialog { Some(Dialog::Model(f)) => f, other => panic!("{other:?}") } }

    #[test]
    fn the_address_is_checked_as_typed_and_asked_for_its_models_once_typing_pauses() {
        let ctx = ctx();
        let mut state = State { provider: Some(view(false, false)), ..State::default() };
        let _ = state.update(Message::Open, &ctx);
        let _ = state.update(Message::Url("ftp://x".into()), &ctx);
        assert_eq!(form(&state).listing, Listing::Nothing, "not an address the server takes: nothing asked");
        let _ = state.update(Message::Url("http://localhost:11434/v1".into()), &ctx);
        let check = form(&state).check;
        assert_eq!(form(&state).listing, Listing::Looking);
        let _ = state.update(Message::Url("http://localhost:1234/v1".into()), &ctx);
        let _ = state.update(Message::Listed(check, Ok(ModelList { models: vec!["old".into()], listed: true, default_model: "qwen3".into(), message: String::new() })), &ctx);
        assert_eq!(form(&state).listing, Listing::Looking, "an older answer is dropped");
        let check = form(&state).check;
        let _ = state.update(Message::Listed(check, Ok(ModelList { models: vec!["a".into(), "b".into()], listed: true, default_model: "qwen3".into(), message: String::new() })), &ctx);
        assert_eq!((form(&state).listing.clone(), form(&state).model.as_str()), (Listing::Listed(vec!["a".into(), "b".into()]), "a"), "the first model is picked");
    }

    #[test]
    fn an_address_without_a_list_offers_the_default_model_to_change() {
        let ctx = ctx();
        let mut state = State { provider: Some(view(false, false)), ..State::default() };
        let _ = state.update(Message::Open, &ctx);
        let _ = state.update(Message::Url("http://localhost:8080/v1".into()), &ctx);
        let check = form(&state).check;
        let _ = state.update(Message::Listed(check, Ok(ModelList { models: vec![], listed: false, default_model: "qwen3".into(), message: String::new() })), &ctx);
        assert!(matches!(form(&state).listing, Listing::Unlisted(_)));
        assert_eq!((form(&state).model.as_str(), form(&state).model_or("qwen3").as_str()), ("", "qwen3"), "the default is shown, not typed in");
        let _ = state.update(Message::Url("http://localhost:8080/v2".into()), &ctx);
        let check = form(&state).check;
        let _ = state.update(Message::Listed(check, Err("unreachable: connection refused (os error 111)".into())), &ctx);
        let Listing::Unlisted(why) = &form(&state).listing else { panic!() };
        assert!(yo3_desktop::words::technical(why).is_none(), "{why}");
        for step in ["unreachable", "token", "model"] { assert!(yo3_desktop::words::technical(failed_step(step)).is_none()) }
    }

    #[test]
    fn a_saved_key_is_never_shown_and_is_replaced_or_removed_on_purpose() {
        let ctx = ctx();
        let mut state = State { provider: Some(view(true, true)), minds: Some(minds()), ..State::default() };
        let _ = state.update(Message::Open, &ctx);
        assert_eq!((form(&state).url.as_str(), form(&state).model.as_str(), form(&state).key.as_str()), ("http://localhost:11434/v1", "qwen3:8b", ""));
        assert_eq!(form(&state).typed_key(), None, "the saved key stays on the server");
        let _ = state.update(Message::ReplaceKey(true), &ctx);
        let _ = state.update(Message::Key("sk-new".into()), &ctx);
        assert_eq!(form(&state).typed_key().as_deref(), Some("sk-new"));
        let _ = state.update(Message::RemoveKey(true), &ctx);
        assert!(form(&state).key.is_empty() && form(&state).typed_key().is_none());
        let _ = state.update(Message::Remove(false), &ctx);
        assert!(form(&state).confirm_remove, "Remove asks first");
        let _ = state.update(Message::Removed(Ok(view(false, false))), &ctx);
        assert!(state.dialog.is_none() && !state.configured());
    }

    #[test]
    fn the_settings_show_only_once_a_model_is_set_up_and_limits_check_their_ranges() {
        let ctx = ctx();
        let mut state = State { provider: Some(view(false, false)), minds: Some(minds()), ..State::default() };
        assert!(!state.configured());
        let _ = state.update(Message::Saved(Ok(view(true, false))), &ctx);
        assert!(state.configured());
        let _ = state.update(Message::OpenLimits, &ctx);
        let _ = state.update(Message::SaveLimits, &ctx);
        assert!(state.dialog.is_none(), "nothing changed: nothing to save");
        let _ = state.update(Message::OpenLimits, &ctx);
        let _ = state.update(Message::Limit(Limit::Blend, "1x01".into()), &ctx);
        let Some(Dialog::Limits(l)) = &state.dialog else { panic!() };
        assert_eq!(l.blend, "101", "digits only");
        assert!(!l.all_ok(), "past 100");
        let _ = state.update(Message::Limit(Limit::Blend, "70".into()), &ctx);
        let Some(Dialog::Limits(l)) = &state.dialog else { panic!() };
        assert!(l.all_ok());
        let (_, outcome) = state.update(Message::MindsSet(Ok(Minds { blend: 70, ..minds() })), &ctx);
        assert!(state.dialog.is_none() && matches!(outcome, Some(Outcome::Good(_))));
        let (_, outcome) = state.update(Message::Saved(Err("The provider's URL must start with http:// or https://".into())), &ctx);
        assert!(matches!(outcome, Some(Outcome::Fail(_))));
    }

    #[test]
    fn which_npcs_is_ticked_in_a_list_of_every_npc_and_saved_as_their_names() {
        let ctx = ctx();
        let mut state = State { provider: Some(view(true, false)), minds: Some(minds()), ..State::default() };
        let _ = state.update(Message::OpenNpcs, &ctx);
        let Some(Dialog::Npcs(p)) = &state.dialog else { panic!() };
        assert!(p.every && p.names.iter().any(|(n, _)| n == "Dartz") && p.names.len() == yo3_server::npc::characters().len());
        let dartz = p.names.iter().position(|(n, _)| n == "Dartz").unwrap();
        let kaiba = p.names.iter().position(|(n, _)| n == "Seto Kaiba").unwrap();
        let _ = state.update(Message::EveryNpc(false), &ctx);
        let _ = state.update(Message::Npc(dartz, true), &ctx);
        let _ = state.update(Message::Npc(kaiba, true), &ctx);
        let Some(Dialog::Npcs(p)) = &state.dialog else { panic!() };
        assert!(!p.every, "ticking one NPC leaves Every NPC");
        assert_eq!(p.value().as_deref(), Some("Seto Kaiba, Dartz"));
        let _ = state.update(Message::Npc(dartz, false), &ctx);
        let _ = state.update(Message::Npc(kaiba, false), &ctx);
        let Some(Dialog::Npcs(p)) = &state.dialog else { panic!() };
        assert_eq!(p.value(), None, "nothing to save with no NPC ticked");
        let _ = state.update(Message::EveryNpc(true), &ctx);
        let _ = state.update(Message::Npc(dartz, false), &ctx);
        let Some(Dialog::Npcs(p)) = &state.dialog else { panic!() };
        assert!(!p.every && p.ticked().len() == p.names.len() - 1 && !p.ticked().contains(&"Dartz"), "every NPC but Dartz");
        // A saved list ticks its NPCs whatever their case, and keeps a name no NPC has.
        let p = Picker::of("dartz, Someone New");
        assert!(!p.every && p.ticked() == ["Dartz", "Someone New"]);
        assert_eq!(chosen_line("all"), "Every NPC.");
        assert_eq!(chosen_line("Dartz, Seto Kaiba, Yami Yugi, Mai Valentine"), "Dartz, Seto Kaiba and 2 more.");
        let (_, outcome) = state.update(Message::MindsSet(Ok(Minds { npcs: "Dartz".into(), ..minds() })), &ctx);
        assert!(state.dialog.is_none() && matches!(outcome, Some(Outcome::Good(_))));
    }

    #[test]
    fn every_play_choice_is_one_the_server_takes() {
        let live = yo3_server::settings::Live::open(None, vec![]).unwrap();
        for choice in PLAY_CHOICES { live.set(npc_minds::PLAY, choice.value).unwrap(); }
        assert_eq!(host_of("https://openrouter.ai/api/v1"), "openrouter.ai");
        assert!(address_ok("HTTPS://x") && !address_ok("http://") && !address_ok("localhost:11434"));
    }
}
