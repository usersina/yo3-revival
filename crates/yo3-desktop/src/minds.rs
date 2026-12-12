//! Settings → Singleplayer → NPCs (#126, #130): the language models NPCs may play and speak with on your own server,
//! and the settings that use them. The Language model row is a list of the providers you added, None (the default)
//! first; **Add…** opens the dialog for a new one (OpenAI, Anthropic, Google Gemini, DeepSeek, OpenRouter or any
//! OpenAI-compatible service), whose Save adds it and uses it, and **Edit…** opens the one used, to change, test, copy or
//! remove it. Picking one uses it at once; one that lost something (its key unreadable) opens its dialog instead. What goes wrong is a toast that says what to do, the provider's own words behind Details.
//! Every value is your own server's (`yo3_desktop::npc_minds`), read when Settings opens.
use iced::widget::{Space, checkbox, column, combo_box, container, pick_list, row, scrollable, text, text_input, toggler};
use iced::{Alignment::Center, Element, Length::Fill, Task};
use yo3_desktop::npc_minds::{self, Changed, Draft, Minds, Token};
use yo3_server::api::provider::{ModelList, ProviderEntry, ProviderView, TestResult};
use yo3_server::model::Service;
use yo3_skin::{BODY_BOLD, Icon, Kind, Rule, color, pill};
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

/// One line of the Language model list: None, or a provider by its id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pick { pub id: Option<String>, pub label: String }
impl std::fmt::Display for Pick { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.label) } }

/// The list's None line.
fn none_pick() -> Pick { Pick { id: None, label: "None".into() } }

fn pick_of(p: &ProviderEntry) -> Pick {
    Pick { id: Some(p.id.clone()), label: match &p.missing { Some(missing) => format!("{} (needs {missing})", p.name), None => p.name.clone() } }
}

/// A service in the dialog's Service list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ServiceChoice(pub Service);
impl std::fmt::Display for ServiceChoice { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(self.0.label()) } }

/// The models the address lists, as asked so far.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Listing {
    #[default]
    Nothing,
    /// Waiting for typing to pause, or for the answer.
    Looking,
    /// The models, and those the service says are free.
    Listed(Vec<String>, Vec<String>),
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

/// The Language model dialog's form: one provider of the list, or a new one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Form {
    /// The provider edited (None: a new one, saved as a new entry).
    pub id: Option<String>,
    pub name: String,
    pub service: Service,
    /// An OpenAI-compatible service's address (the others have their own).
    pub url: String,
    /// A new key, typed (never the saved one, which never comes back).
    pub key: String,
    /// The provider as saved: its service and address, and whether a key is saved for them (a key goes only there).
    pub saved: Option<(Service, String, bool, bool)>,
    /// The request Test sends, shown as a curl command (Advanced), and Copy just put it on the clipboard.
    pub show_request: bool,
    pub copied: bool,
    pub model: String,
    pub listing: Listing,
    /// Only the free models in the model list (OpenRouter's).
    pub free_only: bool,
    /// The latest models request's number: an older answer is dropped.
    pub check: u64,
    pub testing: Testing,
    pub saving: bool,
    /// Remove waits for its confirmation.
    pub confirm_remove: bool,
}

impl Form {
    /// The form for `entry` (None: a new provider of `service`, named so no other provider has its name).
    fn of(entry: Option<&ProviderEntry>, service: Service, view: &ProviderView) -> Form {
        match entry {
            Some(p) => Form { id: Some(p.id.clone()), name: p.name.clone(), service: p.service, url: if p.service.address().is_none() { p.url.clone() } else { String::new() },
                saved: Some((p.service, p.url.clone(), p.token_saved, p.token_unreadable)), model: p.model.clone(), ..Form::default() },
            None => Form { name: unique_name(view, service.label(), None), service, ..Form::default() },
        }
    }

    /// The address it calls: the service's own, else the one typed.
    pub fn address(&self) -> String { self.service.address().map_or_else(|| self.url.trim().to_string(), str::to_string) }

    /// A key is saved for this service and address (a saved key goes only to its own address).
    fn saved_key(&self) -> bool {
        self.saved.as_ref().is_some_and(|(service, url, saved, unreadable)| (*saved || *unreadable) && *service == self.service && url.trim_end_matches('/') == self.address().trim_end_matches('/'))
    }

    fn unreadable_key(&self) -> bool { self.saved_key() && self.saved.as_ref().is_some_and(|s| s.3) }

    /// The key to send with a models request or a test: the one typed, else none (the server then uses the saved key,
    /// but only at its own address).
    fn typed_key(&self) -> Option<String> { Some(self.key.trim().to_string()).filter(|k| !k.is_empty()) }

    /// A key will be there at Save: typed, or saved and kept.
    fn has_key(&self) -> bool { self.typed_key().is_some() || (self.saved_key() && !self.unreadable_key()) }

    /// The model to use: the one typed or picked, else the default the field shows.
    fn model_or(&self, default: &str) -> String { Some(self.model.trim().to_string()).filter(|m| !m.is_empty()).unwrap_or_else(|| default.to_string()) }

    /// What Save still needs, in a few words (none: ready).
    fn missing(&self) -> Option<&'static str> {
        if self.name.trim().is_empty() { return Some("Name it.") }
        if !address_ok(&self.address()) { return Some("Type its address: it starts with http:// or https://.") }
        if self.service.needs_key() && !self.has_key() { return Some("Paste its API key.") }
        None
    }

    /// The draft Save sends.
    fn draft(&self, default_model: &str) -> Draft {
        // A key typed replaces the saved one; the field left empty keeps it.
        let token = match self.typed_key() { Some(key) => Token::Replace(key), None => Token::Keep };
        Draft { id: self.id.clone(), name: self.name.clone(), service: self.service, url: self.url.clone(), model: self.model_or(default_model), token }
    }
}

/// `base`, or with the first free number, so no provider but `except` has the name.
fn unique_name(view: &ProviderView, base: &str, except: Option<&str>) -> String {
    let taken = |n: &str| view.providers.iter().any(|p| Some(p.id.as_str()) != except && p.name.eq_ignore_ascii_case(n));
    if !taken(base) { return base.into() }
    (2..).map(|n| format!("{base} {n}")).find(|n| !taken(n)).expect("a free name")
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
    /// A line of the Language model list: None uses no model, a provider set up is used, one that isn't opens.
    Pick(Pick),
    /// The dialog of the provider NPCs use, or of a new one (**+**).
    Edit,
    Add,
    Close,
    Name(String),
    Service(ServiceChoice),
    Url(String),
    Key(String),
    Model(String),
    FreeOnly(bool),
    /// Advanced: the request as a curl command; Copy puts it on the clipboard with the key, read first.
    ShowRequest(bool),
    CopyRequest,
    CopyReady(Result<String, String>),
    /// Opens the service's keys page.
    KeysPage(&'static str),
    PageOpened(Result<(), String>),
    List(u64),
    Listed(u64, Result<ModelList, String>),
    Test,
    Tested(Result<TestResult, String>),
    Save,
    Saved(Result<Changed, String>),
    Duplicate,
    Duplicated(Result<Changed, String>),
    Remove(bool),
    Removed(Result<Changed, String>),
    Used(Result<Changed, String>),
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

/// What Settings shows as a toast after a message: a good sentence, a slip to put right (the server's words), or a
/// provider's problem: what to do, and the provider's own words behind Details.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome { Good(String), Fail(String), Problem { sentence: String, detail: Option<String> }, Copy(String) }

#[derive(Default)]
pub struct State {
    /// Your own server's providers (`None` until read, or when they can't be).
    pub provider: Option<ProviderView>,
    pub minds: Option<Minds>,
    pub dialog: Option<Dialog>,
    /// The dialog's model list, searchable as typed.
    models: combo_box::State<String>,
    /// A setting is being changed.
    pub busy: bool,
}

/// An error from the server as a toast: its first line (what is wrong and what to do), the rest behind Details.
fn problem(error: &str) -> Outcome {
    match error.split_once('\n') {
        Some((sentence, detail)) => Outcome::Problem { sentence: sentence.trim().into(), detail: Some(detail.trim().into()).filter(|d: &String| !d.is_empty()) },
        None => Outcome::Fail(error.trim().into()),
    }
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

impl State {
    /// Reads your own server's providers and settings.
    pub fn start(&self, ctx: &Ctx) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        let (b, settings) = (backend.clone(), ctx.settings.clone());
        let s = settings.clone();
        Task::batch([job(move || b.provider(&s), Message::ProviderRead), job(move || backend.minds(&settings), Message::MindsRead)])
    }

    fn configured(&self) -> bool { self.provider.as_ref().is_some_and(|p| p.configured) }

    /// The provider NPCs use.
    fn used(&self) -> Option<&ProviderEntry> {
        let view = self.provider.as_ref()?;
        view.providers.iter().find(|p| view.active.as_deref() == Some(p.id.as_str()))
    }

    fn form(&mut self) -> Option<&mut Form> { match &mut self.dialog { Some(Dialog::Model(f)) => Some(f), _ => None } }

    /// Opens the dialog on `form`, asking for its models straight away when it can.
    fn open(&mut self, form: Form) -> Task<Message> {
        self.dialog = Some(Dialog::Model(Box::new(form)));
        self.models = combo_box::State::new(Vec::new());
        self.list_later()
    }

    /// Asks the address for its models once typing pauses (the check's number keeps only the latest answer). A service
    /// whose list needs the key waits for one.
    fn list_later(&mut self) -> Task<Message> {
        let Some(form) = self.form() else { return Task::none() };
        form.check += 1;
        form.testing = Testing::Idle;
        if !address_ok(&form.address()) { form.listing = Listing::Nothing; return Task::none() }
        if !form.service.lists_without_key() && !form.has_key() { form.listing = Listing::Nothing; return Task::none() }
        form.listing = Listing::Looking;
        let check = form.check;
        Task::perform(async { tokio::time::sleep(LIST_AFTER).await }, move |()| Message::List(check))
    }

    /// The model list's choices: every model, or the free ones only.
    fn refresh_models(&mut self) {
        let Some(Dialog::Model(form)) = &self.dialog else { return };
        let options = match &form.listing {
            Listing::Listed(all, free) if form.free_only && !free.is_empty() => free.clone(),
            Listing::Listed(all, _) => all.clone(),
            _ => Vec::new(),
        };
        self.models = combo_box::State::new(options);
    }

    /// A provider change's answer: the new list, and the toast (the server's sentence, or what went wrong).
    fn changed(&mut self, result: Result<Changed, String>, close: bool) -> Option<Outcome> {
        self.busy = false;
        match result {
            Ok(done) => {
                self.provider = Some(done.view);
                if close { self.dialog = None }
                Some(Outcome::Good(done.message))
            }
            Err(error) => {
                if let Some(form) = self.form() { form.saving = false }
                Some(problem(&error))
            }
        }
    }

    pub fn update(&mut self, message: Message, ctx: &Ctx) -> (Task<Message>, Option<Outcome>) {
        let backend = ctx.backend.clone();
        let settings = ctx.settings.clone();
        let mut outcome = None;
        let task = match message {
            Message::ProviderRead(read) => { self.provider = read.ok(); Task::none() }
            Message::MindsRead(read) => { self.minds = read.ok(); Task::none() }
            Message::Pick(pick) => {
                let view = self.provider.clone().unwrap_or_default();
                // Something missing (its key unreadable): its dialog, whose Save uses it.
                if let Some(p) = pick.id.as_deref().and_then(|id| view.providers.iter().find(|p| p.id == id)).filter(|p| p.missing.is_some()) {
                    return (self.open(Form::of(Some(p), p.service, &view)), None);
                }
                if pick.id == view.active { return (Task::none(), None) }
                let Some(backend) = backend else { return (Task::none(), None) };
                self.busy = true;
                let id = pick.id;
                job(move || backend.use_provider(&settings, id), Message::Used)
            }
            Message::Used(result) => { outcome = self.changed(result, false); Task::none() }
            Message::Edit => {
                let view = self.provider.clone().unwrap_or_default();
                let Some(p) = self.used().cloned() else { return (Task::none(), None) };
                return (self.open(Form::of(Some(&p), p.service, &view)), None);
            }
            Message::Add => {
                let view = self.provider.clone().unwrap_or_default();
                return (self.open(Form::of(None, Service::ALL[0], &view)), None);
            }
            Message::Close => { self.dialog = None; Task::none() }
            Message::Name(name) => { if let Some(form) = self.form() { form.name = name } Task::none() }
            Message::Service(ServiceChoice(service)) => {
                let view = self.provider.clone().unwrap_or_default();
                let Some(form) = self.form() else { return (Task::none(), None) };
                if form.service == service { return (Task::none(), None) }
                // A name that was the old service's follows the new one.
                if form.name.trim().is_empty() || form.name.trim().trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ').eq_ignore_ascii_case(form.service.label()) {
                    form.name = unique_name(&view, service.label(), form.id.as_deref());
                }
                form.service = service;
                form.key.clear();
                form.model.clear();
                (form.free_only, form.copied) = (false, false);
                return (self.list_later(), None);
            }
            Message::Url(url) => {
                if let Some(form) = self.form() { form.url = url }
                return (self.list_later(), None);
            }
            Message::Key(key) => {
                if let Some(form) = self.form() { form.key = key; form.copied = false }
                return (self.list_later(), None);
            }
            Message::Model(model) => { if let Some(form) = self.form() { form.model = model; form.testing = Testing::Idle; form.copied = false } Task::none() }
            Message::FreeOnly(on) => { if let Some(form) = self.form() { form.free_only = on } self.refresh_models(); Task::none() }
            Message::ShowRequest(on) => { if let Some(form) = self.form() { form.show_request = on; form.copied = false } Task::none() }
            Message::CopyRequest => {
                let default = self.provider.as_ref().map(|p| p.default_model.clone()).unwrap_or_default();
                let Some(form) = self.form() else { return (Task::none(), None) };
                let (id, saved, service, address, model, typed) = (form.id.clone(), form.saved_key(), form.service, form.address(), form.model_or(&default), form.typed_key());
                job(move || {
                    let base = yo3_server::model::base_url(&address).map_err(anyhow::Error::msg)?;
                    // The key typed, else the saved one (only for its own address, as Test sends it).
                    let key = typed.or_else(|| saved.then(|| id.and_then(|id| backend.as_ref()?.saved_key(&settings, &id))).flatten());
                    Ok(yo3_server::model::curl(service, &base, &model, key.as_deref()))
                }, Message::CopyReady)
            }
            Message::CopyReady(result) => {
                match result {
                    Ok(command) => { if let Some(form) = self.form() { form.copied = true } outcome = Some(Outcome::Copy(command)) }
                    Err(error) => outcome = Some(Outcome::Problem { sentence: "The request couldn't be copied.".into(), detail: Some(error) }),
                }
                Task::none()
            }
            Message::KeysPage(url) => job(move || crate::external::open(url), Message::PageOpened),
            Message::PageOpened(result) => { if let Err(error) = result { outcome = Some(Outcome::Problem { sentence: "The page didn't open in your browser.".into(), detail: Some(error) }) } Task::none() }
            Message::List(check) => {
                let Some(backend) = backend else { return (Task::none(), None) };
                let Some(form) = self.form() else { return (Task::none(), None) };
                if check != form.check { return (Task::none(), None) }
                let (id, service, url, key) = (form.id.clone(), form.service, form.url.clone(), form.typed_key());
                job(move || backend.provider_models(&settings, id, service, &url, key), move |r| Message::Listed(check, r))
            }
            Message::Listed(check, result) => {
                if let Some(form) = self.form() && check == form.check {
                    form.listing = match result {
                        Ok(list) if list.listed => {
                            // A model the list doesn't have stays (typed, or the saved one); none yet: the first free one, else the first.
                            if form.model.trim().is_empty() { form.model = list.free.first().unwrap_or(&list.models[0]).clone() }
                            Listing::Listed(list.models, list.free)
                        }
                        Ok(_) => Listing::Unlisted("It lists no models: type the model's name.".into()),
                        Err(error) => {
                            if let Some(b) = &backend { b.diagnostics.warn(&format!("No model list from {}: {}", host_of(&form.address()), error.replace('\n', ": "))) }
                            Listing::Unlisted(error.lines().next().unwrap_or("No answer from there.").to_string())
                        }
                    };
                }
                self.refresh_models();
                Task::none()
            }
            Message::Test => {
                let Some(backend) = backend else { return (Task::none(), None) };
                let default = self.provider.as_ref().map(|p| p.default_model.clone()).unwrap_or_default();
                let Some(form) = self.form() else { return (Task::none(), None) };
                form.testing = Testing::Running;
                let (id, service, url, model, key) = (form.id.clone(), form.service, form.url.clone(), form.model_or(&default), form.typed_key());
                job(move || backend.test_provider(&settings, id, service, &url, &model, key), Message::Tested)
            }
            Message::Tested(result) => {
                if let Some(form) = self.form() && form.testing == Testing::Running {
                    form.testing = match result {
                        Ok(done) => {
                            // The result shows in the dialog, under Test: a toast would cover its buttons and say it twice.
                            if done.report.failed.is_some() && let Some(b) = &backend {
                                b.diagnostics.warn(&format!("Language model test: {} {}", done.report.message, done.report.detail.clone().unwrap_or_default()))
                            }
                            Testing::Done(Box::new(done))
                        }
                        Err(error) => {
                            if let Some(b) = &backend { b.diagnostics.warn(&format!("Language model test: {error}")) }
                            Testing::Failed(error)
                        }
                    };
                }
                Task::none()
            }
            Message::Save => {
                let Some(backend) = backend else { return (Task::none(), None) };
                let default = self.provider.as_ref().map(|p| p.default_model.clone()).unwrap_or_default();
                let Some(form) = self.form() else { return (Task::none(), None) };
                if let Some(missing) = form.missing() { return (Task::none(), Some(Outcome::Fail(missing.into()))) }
                form.saving = true;
                let draft = form.draft(&default);
                job(move || backend.save_provider(&settings, &draft), Message::Saved)
            }
            Message::Saved(result) => { outcome = self.changed(result, true); Task::none() }
            Message::Duplicate => {
                let Some(backend) = backend else { return (Task::none(), None) };
                let Some(id) = self.form().and_then(|f| f.id.clone()) else { return (Task::none(), None) };
                if let Some(form) = self.form() { form.saving = true }
                job(move || backend.duplicate_provider(&settings, &id), Message::Duplicated)
            }
            Message::Duplicated(result) => {
                let copy = result.as_ref().ok().and_then(|c| c.id.clone());
                outcome = self.changed(result, false);
                // The copy's dialog, to change its model or name.
                let view = self.provider.clone().unwrap_or_default();
                if let Some(p) = copy.and_then(|id| view.providers.iter().find(|p| p.id == id).cloned()) {
                    return (self.open(Form::of(Some(&p), p.service, &view)), outcome);
                }
                Task::none()
            }
            Message::Remove(false) => { if let Some(form) = self.form() { form.confirm_remove = !form.confirm_remove } Task::none() }
            Message::Remove(true) => {
                let Some(backend) = backend else { return (Task::none(), None) };
                let Some(id) = self.form().and_then(|f| f.id.clone()) else { return (Task::none(), None) };
                if let Some(form) = self.form() { form.saving = true }
                job(move || backend.remove_provider(&settings, &id), Message::Removed)
            }
            Message::Removed(result) => { outcome = self.changed(result, true); Task::none() }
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
        let mut below: Option<Element<'_, Message>> = None;
        let (line, control): (String, Option<Element<'_, Message>>) = match &self.provider {
            None => (UNREAD.to_string(), None),
            Some(view) => {
                let used = self.used();
                let line = match used {
                    None => "None: NPCs play and speak as before.".to_string(),
                    Some(p) if p.token_unreadable => format!("{} needs its API key again: Edit it.", p.name),
                    Some(p) => format!("{}: {}", p.service.label(), p.model),
                };
                // The last calls of the one used failed (since this server started): what to do, its words on hover.
                if let Some(p) = used && p.failing > 0 && let Some(problem) = &p.problem {
                    let said = format!("Its last {} failed. {}", if p.failing == 1 { "answer".to_string() } else { format!("{} answers", p.failing) }, problem.sentence);
                    let rule = yo3_skin::rule(Rule::Broken, said);
                    below = Some(match &problem.detail { Some(d) => yo3_skin::hint(rule, d.as_str()), None => rule });
                }
                let mut picks = vec![none_pick()];
                picks.extend(view.providers.iter().map(pick_of));
                let selected = picks.iter().find(|p| p.id == view.active).cloned();
                let list: Element<'_, Message> = if idle {
                    pick_list(picks, selected, Message::Pick).style(yo3_skin::choice).menu_style(yo3_skin::choice_menu).width(230).padding([6, 10]).into()
                } else { text(selected.map(|p| p.label).unwrap_or_default()).size(15).color(color::INK).width(200).into() };
                let edit = pill("Edit…", (idle && used.is_some()).then_some(Message::Edit), Kind::Secondary, 90, 32);
                let add = pill("Add…", idle.then_some(Message::Add), Kind::Secondary, 90, 32);
                (line, Some(row![list, edit, add].spacing(8).align_y(Center).into()))
            }
        };
        let mut rows = vec![yo3_skin::setting_tip("Language model", "An AI model NPCs can play and talk with. Add… adds a provider: OpenAI, Anthropic, Google \
            Gemini, DeepSeek, OpenRouter, or any other service that works like OpenAI's, one on this PC too (Ollama, LM Studio); add as many as you like, and pick \
            the one to use in the list. None, the default, keeps NPCs as they are. Your own server asks the one picked; the duel bot and the NPCs' usual lines take \
            over whenever it is slow or fails.",
            line, control, below)];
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
        let default_model = self.provider.as_ref().map(|p| p.default_model.clone()).unwrap_or_default();
        let busy = form.saving;
        fn labelled<'a>(label: &'static str, input: Element<'a, Message>) -> Element<'a, Message> {
            row![text(label).size(14).font(BODY_BOLD).color(color::INK).width(110), input].spacing(8).align_y(Center).into()
        }
        let indent = || Space::new().width(118);
        let mut body = column![text(SENT).size(14).color(color::INK_SOFT)].spacing(10);
        let name = text_input("A name for the list", &form.name).on_input(Message::Name).on_submit(Message::Save).style(yo3_skin::field).padding(7).size(15);
        // A saved provider's own actions sit by its name, as icons: the footer is for Cancel and Save.
        let mut name_line = row![name].spacing(4).align_y(Center);
        if form.id.is_some() {
            name_line = name_line.push(yo3_skin::icon_button(Icon::Copy, (!busy).then_some(Message::Duplicate), "Duplicate: a copy with its key, to try another model", false))
                .push(yo3_skin::icon_button(Icon::Trash, (!busy).then_some(Message::Remove(false)), "Remove it from the list", false));
        }
        body = body.push(labelled("Name", name_line.into()));
        let services: Vec<ServiceChoice> = Service::ALL.into_iter().map(ServiceChoice).collect();
        let service = pick_list(services, Some(ServiceChoice(form.service)), Message::Service).style(yo3_skin::choice).menu_style(yo3_skin::choice_menu).width(Fill).padding([7, 10]);
        body = body.push(labelled("Service", service.into()));
        // The address: the service's own, shown; an OpenAI-compatible one's, typed.
        let address: Element<'_, Message> = match form.service.address() {
            Some(fixed) => text(fixed).size(14).color(color::INK_SOFT).into(),
            None => text_input("http://localhost:11434/v1", &form.url).on_input(Message::Url).on_submit(Message::Save).style(yo3_skin::field).padding(7).size(15).into(),
        };
        body = body.push(labelled("Address", address));
        let typed = !form.url.trim().is_empty();
        let address_line: Option<Element<'_, Message>> = if form.service.address().is_none() && typed && !address_ok(&form.url) {
            Some(yo3_skin::rule(Rule::Broken, "It starts with http:// or https://."))
        } else {
            match &form.listing {
                Listing::Nothing if !form.service.lists_without_key() && !form.has_key() => Some(yo3_skin::rule(Rule::Pending, "Paste the API key to see its models.")),
                Listing::Nothing => None,
                Listing::Looking => Some(yo3_skin::rule(Rule::Pending, "Asking for its models…")),
                Listing::Listed(models, free) => {
                    let count = if models.len() == 1 { "1 model".to_string() } else { format!("{} models", models.len()) };
                    let said = if free.is_empty() { count } else { format!("{count}, {} free", free.len()) };
                    let mut line = row![yo3_skin::rule(Rule::Met, said)].spacing(14).align_y(Center);
                    if !free.is_empty() {
                        line = line.push(checkbox(form.free_only).label("Free ones only").on_toggle(Message::FreeOnly).style(yo3_skin::tick).size(15).text_size(13));
                    }
                    Some(line.into())
                }
                Listing::Unlisted(why) => Some(yo3_skin::rule(Rule::Broken, why.as_str())),
            }
        };
        if let Some(line) = address_line { body = body.push(row![indent(), line]) }
        // One key field whatever is saved: a saved key never comes back, so the field says it's there and that a key
        // typed replaces it.
        let hint = if form.unreadable_key() { "The saved key can't be read: paste it again" }
            else if form.saved_key() { "Saved. Type a new key to replace it" }
            else if form.service.needs_key() { "Paste the key" } else { "Only if the service needs one" };
        let field = text_input(hint, &form.key).on_input(Message::Key).on_submit(Message::Save).secure(true).style(yo3_skin::field).padding(7).size(15);
        let mut key = row![field].spacing(10).align_y(Center);
        if let Some(page) = form.service.keys_page() { key = key.push(yo3_skin::web_link("Get a key", Message::KeysPage(page), false)) }
        body = body.push(labelled("API key", key.into()));
        let model: Element<'_, Message> = match &form.listing {
            Listing::Listed(..) => {
                let selected = Some(form.model.clone()).filter(|m| !m.is_empty());
                combo_box(&self.models, "Search its models, or type one", selected.as_ref(), Message::Model).on_input(Message::Model)
                    .input_style(yo3_skin::field).menu_style(yo3_skin::choice_menu).padding(7).size(15).width(Fill).menu_height(220).into()
            }
            _ => text_input(if form.service.address().is_some() { "The model's name" } else { &default_model }, &form.model).on_input(Message::Model).on_submit(Message::Save)
                .style(yo3_skin::field).padding(7).size(15).into(),
        };
        body = body.push(labelled("Model", model));
        let ready = form.missing().is_none() && !form.model_or(&default_model).is_empty();
        // Test on the fields' left edge, what it needs or does beside it; Advanced at the right of the same line.
        let test_button = pill("Test", (ready && !busy && form.testing != Testing::Running).then_some(Message::Test), Kind::Secondary, 100, 32);
        let beside: Element<'_, Message> = match &form.testing {
            Testing::Idle => text(form.missing().unwrap_or("Checks it before you save.")).size(13).color(color::INK_SOFT).into(),
            // A model on this PC loads first: that wait is worth a word, an online one's isn't.
            Testing::Running => yo3_skin::rule(Rule::Pending, if form.service == Service::Compatible { "Testing… a local model loads first" } else { "Testing…" }),
            Testing::Done(done) if done.report.failed.is_none() => yo3_skin::rule(Rule::Met, "It works"),
            Testing::Done(_) | Testing::Failed(_) => yo3_skin::rule(Rule::Broken, "It doesn't work yet"),
        };
        let advanced = checkbox(form.show_request).label("Show the request").on_toggle(Message::ShowRequest).style(yo3_skin::tick).size(15).text_size(13);
        body = body.push(row![indent(), test_button, container(beside).width(Fill), container(advanced).width(iced::Length::Shrink)].spacing(12).align_y(Center));
        // The result: each step on one line, then (when one failed) what to do and the service's own words.
        let result: Option<Element<'_, Message>> = match &form.testing {
            Testing::Done(done) => {
                let r = &done.report;
                let step = |ok: bool, failed: bool| if ok { Rule::Met } else if failed { Rule::Broken } else { Rule::Pending };
                let failed = r.failed.as_deref();
                let answered = match r.ms { Some(ms) if r.model_answered => format!("The model answers ({:.1} s)", ms.max(100) as f64 / 1000.0), _ => "The model answers".into() };
                let steps = row![
                    yo3_skin::rule(step(r.reachable, failed == Some("unreachable")), "It's reachable"),
                    yo3_skin::rule(step(r.token_accepted, failed == Some("token")), "It takes the key"),
                    yo3_skin::rule(step(r.model_answered, failed == Some("model")), answered),
                ].spacing(18);
                let mut card = column![steps].spacing(6);
                if failed.is_some() { card = card.push(said(&r.message, r.detail.as_deref())) }
                Some(card.into())
            }
            Testing::Failed(error) => {
                let (sentence, detail) = error.split_once('\n').map_or((error.as_str(), None), |(s, d)| (s, Some(d)));
                Some(said(sentence, detail))
            }
            _ => None,
        };
        if let Some(result) = result { body = body.push(row![indent(), yo3_skin::card(container(result).padding([10, 12]))]) }
        if form.show_request {
            let shown = match yo3_server::model::base_url(&form.address()) {
                Ok(base) => yo3_server::model::curl(form.service, &base, &form.model_or(&default_model), form.has_key().then_some("••••••••")),
                Err(_) => "Type its address first.".into(),
            };
            let copy = yo3_skin::link(if form.copied { "Copied, with the key" } else { "Copy, with the key" }, Message::CopyRequest, false);
            let card = column![
                row![text("What Test sends").size(13).font(BODY_BOLD).color(color::INK), Space::new().width(Fill), copy].align_y(Center),
                scrollable(text(shown).size(12).font(iced::Font::MONOSPACE).color(color::INK)).height(120)
                    .direction(scrollable::Direction::Both { vertical: scrollable::Scrollbar::new().width(4).scroller_width(4), horizontal: scrollable::Scrollbar::new().width(4).scroller_width(4) }),
            ].spacing(6);
            body = body.push(row![indent(), yo3_skin::card(container(card).padding([10, 12]))]);
        }
        let close = Message::Close;
        let footer: Element<'_, Message> = if form.confirm_remove {
            row![text(format!("Remove {} and its key?", form.name.trim())).size(15).font(BODY_BOLD).color(color::INK), Space::new().width(Fill),
                pill("Cancel", Some(Message::Remove(false)), Kind::Secondary, 110, 38),
                pill("Remove", (!busy).then_some(Message::Remove(true)), Kind::Danger, 120, 38)].spacing(10).align_y(Center).into()
        } else {
            row![Space::new().width(Fill)].spacing(10).align_y(Center).push(pill("Cancel", Some(close.clone()), Kind::Secondary, 110, 38))
                .push(yo3_skin::hint(pill("Save", (ready && !busy).then_some(Message::Save), Kind::Primary, 110, 38), "Saves it, and NPCs use it")).into()
        };
        // The fields scroll when the result and the request are both open; the buttons stay at the bottom.
        let fields = scrollable(body.padding(iced::Padding { right: 12.0, ..iced::Padding::ZERO })).height(Fill)
            .direction(scrollable::Direction::Vertical(scrollable::Scrollbar::new().width(4).scroller_width(4)));
        let body = column![fields, footer].spacing(10);
        let title = if form.id.is_some() { "Language model" } else { "Add a language model" };
        yo3_skin::dialog(title, None, close, 600.0, 560.0, body)
    }
}

/// What went wrong and what to do, then the service's own words, quoted and softer.
fn said<'a>(sentence: &str, detail: Option<&str>) -> Element<'a, Message> {
    let mut lines = column![text(sentence.to_string()).size(14).color(color::INK)].spacing(4);
    if let Some(detail) = detail.filter(|d| !d.trim().is_empty()) { lines = lines.push(text(format!("“{}”", detail.trim())).size(12).color(color::INK_SOFT)) }
    lines.into()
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

    fn entry(id: &str, service: Service, model: &str, key: bool) -> ProviderEntry {
        let url = service.address().unwrap_or("http://localhost:11434/v1").to_string();
        let missing = if service.needs_key() && !key { Some("an API key".into()) } else if model.is_empty() { Some("a model".into()) } else { None };
        ProviderEntry { id: id.into(), name: if id.contains('-') { format!("{} 2", service.label()) } else { service.label().into() }, service, url, model: model.into(), token_saved: key, missing, ..ProviderEntry::default() }
    }

    /// The providers the host added: Google Gemini, whose key can't be read any more, and OpenRouter with a key, used when
    /// `used`.
    fn view(used: bool) -> ProviderView {
        let providers = vec![entry("gemini", Service::Gemini, "gemini-3.5-flash", false), entry("openrouter", Service::OpenRouter, "openrouter/free", true)];
        let p = &providers[1];
        ProviderView { configured: used, active: used.then(|| "openrouter".into()), url: if used { p.url.clone() } else { String::new() }, model: if used { p.model.clone() } else { String::new() },
            token_saved: used, default_model: "qwen3".into(), providers, ..ProviderView::default() }
    }

    fn changed(view: ProviderView, id: Option<&str>) -> Result<Changed, String> { Ok(Changed { view, id: id.map(Into::into), message: "Done.".into() }) }

    fn listed(models: &[&str], free: &[&str]) -> Result<ModelList, String> {
        Ok(ModelList { models: models.iter().map(|m| m.to_string()).collect(), listed: true, default_model: "qwen3".into(), message: String::new(), free: free.iter().map(|m| m.to_string()).collect() })
    }

    fn minds() -> Minds { Minds { play: "off".into(), chat: false, npcs: "all".into(), seconds: 20, turn_seconds: 90, calls: 200, blend: 100 } }

    fn form(state: &State) -> &Form { match &state.dialog { Some(Dialog::Model(f)) => f, other => panic!("{other:?}") } }

    #[test]
    fn the_address_is_checked_as_typed_and_asked_for_its_models_once_typing_pauses() {
        let ctx = ctx();
        let mut state = State { provider: Some(view(false)), ..State::default() };
        let _ = state.update(Message::Add, &ctx);
        assert_eq!((form(&state).id.as_ref(), form(&state).service, form(&state).name.as_str()), (None, Service::OpenAi, "OpenAI"), "a new one, the first service");
        let _ = state.update(Message::Service(ServiceChoice(Service::Compatible)), &ctx);
        assert_eq!(form(&state).name, "OpenAI-compatible", "its name follows the service");
        let _ = state.update(Message::Url("ftp://x".into()), &ctx);
        assert_eq!(form(&state).listing, Listing::Nothing, "not an address the server takes: nothing asked");
        let _ = state.update(Message::Url("http://localhost:11434/v1".into()), &ctx);
        let check = form(&state).check;
        assert_eq!(form(&state).listing, Listing::Looking);
        let _ = state.update(Message::Url("http://localhost:1234/v1".into()), &ctx);
        let _ = state.update(Message::Listed(check, listed(&["old"], &[])), &ctx);
        assert_eq!(form(&state).listing, Listing::Looking, "an older answer is dropped");
        let check = form(&state).check;
        let _ = state.update(Message::Listed(check, listed(&["a", "b"], &[])), &ctx);
        assert_eq!((form(&state).listing.clone(), form(&state).model.as_str()), (Listing::Listed(vec!["a".into(), "b".into()], vec![]), "a"), "the first model is picked");
        let _ = state.update(Message::Url("http://localhost:8080/v1".into()), &ctx);
        let check = form(&state).check;
        let _ = state.update(Message::Listed(check, Err("Nothing answers at that address: check it, and that the model's program is running.\nconnection refused".into())), &ctx);
        assert_eq!(form(&state).listing, Listing::Unlisted("Nothing answers at that address: check it, and that the model's program is running.".into()), "its first line, the words in the log");
    }

    #[test]
    fn a_named_service_asks_for_its_key_first_and_openrouters_free_models_are_offered_first() {
        let ctx = ctx();
        let mut state = State { provider: Some(view(true)), ..State::default() };
        let _ = state.update(Message::Add, &ctx);
        let _ = state.update(Message::Service(ServiceChoice(Service::DeepSeek)), &ctx);
        assert_eq!((form(&state).name.as_str(), form(&state).address().as_str()), ("DeepSeek", "https://api.deepseek.com"), "its name and address follow the service");
        assert_eq!((form(&state).listing.clone(), form(&state).missing()), (Listing::Nothing, Some("Paste its API key.")), "its list waits for the key");
        let _ = state.update(Message::Key("sk-typed".into()), &ctx);
        assert_eq!(form(&state).listing, Listing::Looking);
        let _ = state.update(Message::Service(ServiceChoice(Service::OpenRouter)), &ctx);
        assert!(form(&state).key.is_empty(), "a key typed for one service isn't sent to another");
        assert_eq!((form(&state).name.as_str(), form(&state).listing.clone()), ("OpenRouter 2", Listing::Looking), "OpenRouter lists its models without a key");
        let check = form(&state).check;
        let _ = state.update(Message::Listed(check, listed(&["anthropic/claude-x", "openrouter/free", "z/free-one"], &["openrouter/free", "z/free-one"])), &ctx);
        assert_eq!(form(&state).model, "openrouter/free", "a free model first");
        assert_eq!(state.models.options().len(), 3);
        let _ = state.update(Message::FreeOnly(true), &ctx);
        assert_eq!(state.models.options(), ["openrouter/free", "z/free-one"]);
    }

    #[test]
    fn the_list_holds_only_added_providers_and_one_missing_something_opens_its_dialog() {
        let ctx = ctx();
        let mut state = State { provider: Some(view(false)), minds: Some(minds()), ..State::default() };
        let gemini = &view(false).providers[0];
        let _ = state.update(Message::Pick(pick_of(gemini)), &ctx);
        assert_eq!((form(&state).id.as_deref(), form(&state).service), (Some("gemini"), Service::Gemini), "its key is missing: its dialog");
        assert_eq!(pick_of(gemini).label, "Google Gemini (needs an API key)");
        assert_eq!(pick_of(&view(false).providers[1]).label, "OpenRouter");
        let _ = state.update(Message::Close, &ctx);
        let (_, outcome) = state.update(Message::Used(changed(view(true), Some("openrouter"))), &ctx);
        assert!(state.configured() && state.dialog.is_none() && outcome == Some(Outcome::Good("Done.".into())));
        let (_, outcome) = state.update(Message::Used(Err("Google Gemini needs an API key first: edit it".into())), &ctx);
        assert_eq!(outcome, Some(Outcome::Fail("Google Gemini needs an API key first: edit it".into())));
    }

    #[test]
    fn a_saved_key_is_never_shown_and_goes_only_to_its_own_address() {
        let ctx = ctx();
        let mut state = State { provider: Some(view(true)), minds: Some(minds()), ..State::default() };
        let _ = state.update(Message::Edit, &ctx);
        assert_eq!((form(&state).id.as_deref(), form(&state).model.as_str(), form(&state).key.as_str()), (Some("openrouter"), "openrouter/free", ""));
        assert!(form(&state).saved_key() && form(&state).typed_key().is_none() && form(&state).missing().is_none(), "the saved key stays on the server");
        let _ = state.update(Message::Service(ServiceChoice(Service::Compatible)), &ctx);
        assert!(!form(&state).saved_key(), "another address: the saved key isn't offered");
        let _ = state.update(Message::Service(ServiceChoice(Service::OpenRouter)), &ctx);
        assert!(form(&state).saved_key());
        assert_eq!(form(&state).draft("qwen3").token, Token::Keep, "the field left empty keeps the saved key");
        let _ = state.update(Message::Key("sk-new".into()), &ctx);
        assert_eq!(form(&state).draft("qwen3").token, Token::Replace("sk-new".into()), "a key typed replaces it");
        let _ = state.update(Message::Key(String::new()), &ctx);
        assert_eq!(form(&state).draft("qwen3").token, Token::Keep);
        let _ = state.update(Message::ShowRequest(true), &ctx);
        let (_, outcome) = state.update(Message::CopyReady(Ok("curl 'https://openrouter.ai/api/v1/chat/completions'".into())), &ctx);
        assert!(matches!(outcome, Some(Outcome::Copy(_))) && form(&state).copied, "to the window's clipboard");
        let _ = state.update(Message::Key("sk-2".into()), &ctx);
        assert!(!form(&state).copied, "a change: the copy is old");
        let _ = state.update(Message::Remove(false), &ctx);
        assert!(form(&state).confirm_remove, "Remove asks first");
        let _ = state.update(Message::Removed(changed(view(false), None)), &ctx);
        assert!(state.dialog.is_none() && !state.configured());
    }

    #[test]
    fn a_failed_test_stays_in_the_dialog_and_other_problems_are_toasts_with_the_providers_words_behind_details() {
        let ctx = ctx();
        let mut state = State { provider: Some(view(true)), ..State::default() };
        let _ = state.update(Message::Edit, &ctx);
        let _ = state.update(Message::Test, &ctx);
        if let Some(f) = state.form() { f.testing = Testing::Running }
        let busy = yo3_server::model::ModelError::RateLimited("google/gemma-4-31b-it:free is temporarily rate-limited upstream.".into()).explain();
        let report = yo3_server::model::TestReport { reachable: true, token_accepted: true, failed: Some("model".into()), message: busy.sentence.clone(), detail: busy.detail.clone(), ..Default::default() };
        let (_, outcome) = state.update(Message::Tested(Ok(TestResult { report, recorded: false })), &ctx);
        assert!(outcome.is_none(), "under Test, not a toast over the dialog's buttons");
        let Testing::Done(done) = &form(&state).testing else { panic!("the result stays") };
        assert!(done.report.message.contains("wait a minute") && done.report.detail.as_deref().unwrap().contains("rate-limited upstream"));
        assert_eq!(problem("Bad.\nHTTP 400: words"), Outcome::Problem { sentence: "Bad.".into(), detail: Some("HTTP 400: words".into()) });
        let (_, outcome) = state.update(Message::Saved(Err("another provider is named OpenRouter: pick another name".into())), &ctx);
        assert!(matches!(outcome, Some(Outcome::Fail(_))) && !form(&state).saving, "the dialog stays to put it right");
        // Every sentence a provider's failure becomes is the host's words, not ours.
        use yo3_server::model::ModelError as E;
        for e in [E::Unreachable("x".into()), E::KeyRefused, E::NoSuchModel("x".into()), E::Timeout, E::RateLimited("x".into()), E::NoCredit("x".into()), E::Status(400, "x".into()),
            E::Status(404, "x".into()), E::Status(502, "x".into()), E::Garbage("x".into()), E::CutOff, E::WrongShape("x".into())] {
            assert!(yo3_desktop::words::technical(&e.explain().sentence).is_none(), "{e:?}: {}", e.explain().sentence);
        }
    }

    #[test]
    fn the_settings_show_only_once_a_model_is_used_and_limits_check_their_ranges() {
        let ctx = ctx();
        let mut state = State { provider: Some(view(false)), minds: Some(minds()), ..State::default() };
        assert!(!state.configured());
        let _ = state.update(Message::Saved(changed(view(true), Some("openrouter"))), &ctx);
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
    }

    #[test]
    fn which_npcs_is_ticked_in_a_list_of_every_npc_and_saved_as_their_names() {
        let ctx = ctx();
        let mut state = State { provider: Some(view(true)), minds: Some(minds()), ..State::default() };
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
