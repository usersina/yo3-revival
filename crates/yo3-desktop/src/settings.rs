//! Settings (#31): Game, Accounts, Singleplayer, Advanced and About. Each change is saved at once and read again at
//! the next Play or server start, so nothing needs a restart. Results show as one plain sentence; the technical text
//! is behind Details.
use iced::widget::{Space, column, container, pick_list, row, scrollable, text, text_input, toggler};
use iced::{Alignment::Center, Element, Length::Fill, Task};
use yo3_desktop::options::{self, Change};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use yo3_desktop::{Settings, direct, pictures, updates};
use yo3_skin::{BODY_BOLD, Bar, DISPLAY, Icon, Kind, color, pill};
use crate::app::{Ctx, job};
use crate::{error_presentation, home, minds, multi};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Section { #[default] Game, Accounts, Singleplayer, Advanced, About }

impl Section {
    pub const ALL: [Section; 5] = [Section::Game, Section::Accounts, Section::Singleplayer, Section::Advanced, Section::About];
    pub fn title(self) -> &'static str {
        match self { Section::Game => "Game", Section::Accounts => "Accounts", Section::Singleplayer => "Singleplayer", Section::Advanced => "Advanced", Section::About => "About" }
    }
}

/// A field typed before it is saved (Linux's Wine prefix and Wine program).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field { Prefix, Wine }

/// A screen size the player can choose: the value saved, the name shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Size { pub value: String, pub name: String }
impl std::fmt::Display for Size { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.name) } }

/// The screen sizes offered: the game's own, the screen's, then larger 4:3 windows; a size saved elsewhere is kept.
pub fn sizes(current: &str) -> Vec<Size> {
    let mut list = vec![Size { value: "off".into(), name: "Original (1024 × 768)".into() }, Size { value: "auto".into(), name: "Fit my screen".into() }];
    for (w, h) in [(1280, 960), (1440, 1080), (1600, 1200), (1920, 1440)] { list.push(Size { value: format!("{w}x{h}"), name: format!("{w} × {h}") }) }
    let current = if current.is_empty() { "off" } else { current };
    if !list.iter().any(|s| s.value == current) && let Some((w, h)) = current.split_once('x') {
        list.push(Size { value: current.into(), name: format!("{w} × {h}") });
    }
    list
}

/// What the Settings line says about opening the game without the launcher, from the saved choice and what the game folder holds.
pub fn direct_of(wanted: bool, state: direct::State) -> Direct {
    match state {
        _ if !wanted => Direct::Off,
        direct::State::Enabled => Direct::On,
        direct::State::Conflict(why) => Direct::Conflict(why),
        direct::State::NeedsRepair(_) => Direct::Repair,
        direct::State::Disabled => Direct::NextPlay,
    }
}

/// What opening the game without the launcher is like now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Direct {
    Unknown, Off, On, NextPlay,
    /// YO3 Revival's own loader is in the game folder but needs its files put right (#65).
    Repair,
    Conflict(String),
}

/// The section's scrollable, for [`Message::ShowPictures`].
const SCROLL: &str = "settings-section";
/// A small soft icon before a line's words (the lists under a row).
fn svg_icon<'a>(which: Icon) -> Element<'a, Message> { yo3_skin::icon(which, 15.0, color::INK_SOFT) }

/// A row's line when its value (your own server's) can't be read.
const UNREAD: &str = "Can't be read right now.";

/// The card switches of Settings → Singleplayer, in order: their setting (`anime_cards::CARD_SWITCHES`), title and what
/// they hold. The four groups are the added cards (docs/added-cards.md); the anime effects are the game's own cards.
const CARD_SWITCHES: [(&str, &str, &str); 5] = [
    ("legacy-boosters", "Legacy Boosters", "Printed cards the game never had, up to 5D's: in packs, decks and NPCs."),
    ("future-boosters", "Future Boosters", "Printed cards of the later series, from ZEXAL on."),
    ("legacy-episodes", "Legacy Episodes", "Cards only seen in the anime up to 5D's, the manga and Boss Duels."),
    ("future-episodes", "Future Episodes", "Cards only seen in the anime from ZEXAL on."),
    ("anime-effects", "Anime Effects", "The game's own cards play and look as they did in the anime."),
];

/// The card pool's presets: their pill's words and the switches they set.
const PRESETS: [(&str, yo3_data::added::Switches); 4] = [
    ("2011 game", yo3_data::added::Switches::NONE),
    ("Printed cards", yo3_data::added::Switches::PRINTED),
    ("Game's era", yo3_data::added::Switches { legacy_boosters: true, future_boosters: false, legacy_episodes: true, future_episodes: false, anime_effects: true }),
    ("Everything", yo3_data::added::Switches::ALL),
];

/// The preset `cards` are, if any.
fn preset_of(cards: yo3_data::added::Switches) -> Option<&'static str> {
    PRESETS.iter().find(|(_, s)| *s == cards).map(|(n, _)| *n)
}

/// The Presets row's line: the preset in place, or Custom when the switches match none (`remembered`: a Custom mix to
/// put back exists).
fn preset_line(cards: Option<yo3_data::added::Switches>, remembered: bool) -> String {
    match cards.map(preset_of) {
        None => UNREAD.into(),
        Some(Some(name)) if remembered => format!("{name} is in place. Custom puts your own mix back."),
        Some(Some(name)) => format!("{name} is in place. Change any group below to make your own mix."),
        Some(None) => "Custom: your own mix of the groups below.".into(),
    }
}

/// Whether the card switch `name` is on in `cards`.
fn switch_on(cards: yo3_data::added::Switches, name: &str) -> bool {
    match yo3_data::added::Group::ALL.into_iter().find(|g| g.name() == name) {
        Some(g) => cards.on(g),
        None => cards.anime_effects,
    }
}

/// `cards` with the card switch `name` set to `on`.
fn with_switch(mut cards: yo3_data::added::Switches, name: &str, on: bool) -> yo3_data::added::Switches {
    match yo3_data::added::Group::ALL.into_iter().find(|g| g.name() == name) {
        Some(g) => cards.with(g, on),
        None => { cards.anime_effects = on; cards }
    }
}

/// What Settings says after the card switch `name` turned `on` or off, with the game open (`playing`) or not.
fn switch_said(name: &str, on: bool, playing: bool) -> String {
    let title = CARD_SWITCHES.iter().find(|(n, _, _)| *n == name).map_or(name, |(_, t, _)| t);
    let effects = name == yo3_desktop::anime_cards::ANIME_EFFECTS;
    match (on, playing) {
        (true, true) => format!("{title} are on. The open game needs a restart to show them: use RESTART THE GAME."),
        (true, false) => format!("{title} are on from the next game start."),
        (false, true) => format!("{title} are off. The open game needs a restart to leave them out: use RESTART THE GAME."),
        (false, false) if effects => format!("{title} are off from the next game start."),
        (false, false) => format!("{title} are off from the next game start: their cards stay in your trunk, but a deck with one can't duel."),
    }
}
/// What a player's own banlists are for (Settings → Singleplayer and Multiplayer's Decks dialog).
pub(crate) const BANLISTS_TIP: &str = "Import an EDOPro banlist (lflist.conf). Pick it in the game's Edit Deck → Change Regulations \
    after its next start: it is then used for your duels against the computer and your rooms.";

#[derive(Clone, Debug)]
pub enum Message {
    Section(Section),
    /// Game, scrolled to Card pictures (its last group): the footer's download link and the anime switch's link.
    ShowPictures,
    Change(Change),
    Changed(Change, Result<Box<Settings>, String>),
    /// Handled by the window: the setup wizard, to change the game folder.
    ChangeGame,
    Verify,
    Verified(Result<(), String>),
    DirectChecked(Direct),
    Direct(bool),
    DirectDone(bool, Result<(), String>),
    FixPermission,
    /// Fix permission's result (the window also tells the main screen).
    Shortcut,
    ShortcutDone(Result<(), String>),
    /// Handled by the window: Settings → Accounts' messages go to the Multiplayer tab.
    Account(multi::Message),
    /// Settings → Singleplayer → NPCs (#126).
    Minds(minds::Message),
    BackUp,
    BackedUp(Result<(), String>),
    /// Handled by the window: the backups dialog.
    Restore,
    /// Handled by the window: the Update window of the version a check found.
    ShowUpdate,
    /// The Download updates automatically switch.
    AutoUpdates(bool),
    ResetData(bool),
    DataReset(Result<(), String>),
    OpenData,
    Draft(Field, String),
    Browse(Field),
    Picked(Field, Option<String>),
    Save(Field),
    ExportLogs,
    LogsExported(Result<bool, String>),
    OpenLogs,
    ResetGame(Option<bool>),
    GameReset(Result<(), String>),
    CheckUpdates,
    UpdatesChecked(Result<updates::Decision, String>),
    Licences,
    /// Put a file moved aside from the game folder back (#68).
    PutBack(String),
    PutBackDone(Result<Vec<String>, String>),
    /// The card pictures (anime cards', #60, and added cards', #75): how many the folder has, Get pictures, its progress and
    /// end, Cancel, Add from a file, Save to a file, and the switch that gets them by themselves.
    PicturesCounted((usize, usize)),
    AutoPictures(bool),
    GetPictures,
    Pictures(pictures::Event),
    CancelPictures,
    AddPictures,
    PicturesAdded(Result<Option<yo3_launcher::art::pack::Imported>, String>),
    SavePictures,
    PicturesSaved(Result<Option<yo3_launcher::art::pack::Exported>, String>),
    /// The card switches (`CARD_SWITCHES`): the server's values, the player's click on one (its setting), and the server's
    /// answer.
    CardsRead(Result<yo3_data::added::Switches, String>),
    CardSwitch(&'static str, bool),
    CardSet(&'static str, bool, Result<bool, String>),
    /// A card pool preset (`PRESETS`): the player's click, and the switches the server then has.
    CardPreset(yo3_data::added::Switches),
    CardsSet(yo3_data::added::Switches, Result<yo3_data::added::Switches, String>),
    /// The Destiny Draw switch (#71): the server's value, the player's click, and the server's answer.
    DestinyRead(Result<bool, String>),
    DestinyDraw(bool),
    DestinySet(bool, Result<bool, String>),
    /// The Face-up Defense summons switch (a house rule): the server's value, the player's click, and the server's answer.
    DefenseRead(Result<bool, String>),
    DefenseSummons(bool),
    DefenseSet(bool, Result<bool, String>),
    /// The Debug duels switch (#104): the server's value, the player's click, and the server's answer.
    DebugRead(Result<bool, String>),
    DebugDuels(bool),
    DebugSet(bool, Result<bool, String>),
    /// The Revival rule choice: the server's value, the player's pick, and the server's answer.
    RevivalRead(Result<String, String>),
    Revival(Revival),
    RevivalSet(Result<String, String>),
    /// Close the pictures dialog (during a download: stops it too).
    PicturesDialogClose,
    /// Unlock all cards: asked first (`confirm_unlock`), then done on your own server.
    UnlockAsk(bool),
    UnlockCards,
    Unlocked(Result<String, String>),
    /// Unlock all cards' numbers, read from your own server.
    CollectionRead(Result<yo3_desktop::Collection, String>),
    /// EDOPro decks: your player's decks on your own server, Import… (a .ydk file), the deck to export and Export….
    DecksRead(Result<Vec<String>, String>),
    ImportDeck,
    DeckImported(Result<Option<yo3_desktop::notifications::Told>, String>),
    ExportDeck(String),
    DeckExported(Result<Option<String>, String>),
    /// The pencil on a deck: Some makes its line a field, None takes it back; the name typed; the check (or Enter).
    RenameDeck(Option<String>),
    RenameDraft(String),
    KeepDeckName,
    DeckRenamed(Result<String, String>),
    /// The bin on a deck: Some asks in a dialog, None takes the question back.
    DeleteDeckAsk(Option<String>),
    DeleteDeck(String),
    DeckDeleted(Result<String, String>),
    /// Banlists (#77): your own on your own server, Import… (an EDOPro lflist.conf), the one to export or delete.
    BanlistsRead(Result<Vec<String>, String>),
    ImportBanlist,
    BanlistImported(Result<Option<String>, String>),
    ExportBanlist(String),
    /// The decks' and banlists' lines under their rows, shown or folded.
    ShowDecks(bool),
    ShowBanlists(bool),
    BanlistExported(Result<Option<String>, String>),
    /// The bin on one of your banlists: Some asks under its line, None takes the question back.
    DeleteBanlistAsk(Option<String>),
    DeleteBanlist(String),
    BanlistDeleted(Result<String, String>),
    /// Handled by the window: open a web page or a folder.
    Open(String),
    ToggleDetails,
    Dismiss,
    /// Handled by the window.
    Copy(String),
    /// Handled by the window: Report a problem with this error.
    Report(String),
    /// Handled by the window: back to the main screen.
    Close,
}

/// The dialog the Anime cards switch opens when pictures are missing: the offer, then (once Get pictures is pressed) the
/// download on the shared bar, then its result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dialog { Offer }

/// A pictures download in progress: cards done, all cards, the way to cancel it.
pub type Run = (u32, u32, Arc<AtomicBool>);

/// How many cards still have no picture, when there are any (the switch offers the download only then).
/// How many cards still lack a picture, as a sentence.
fn missing_words(have: usize, total: usize) -> String {
    match total.saturating_sub(have) {
        0 => "Every card has a picture.".to_owned(),
        missing if missing >= total => format!("None of the {total} cards has a picture yet."),
        1 => format!("1 of the {total} cards has no picture yet."),
        missing => format!("{missing} of the {total} cards have no picture yet."),
    }
}

/// Starts getting the missing card pictures (`pictures::start`): the run to keep (its bar's numbers and the way to cancel)
/// and the task that brings its progress and end as `Message::Pictures`, whether Settings is open or not.
pub fn begin_download(ctx: &Ctx) -> (Run, Task<Message>) {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let dir = yo3_launcher::art::folder_in(&ctx.root);
    let run = (0, pictures::count(&dir).1 as u32, cancel.clone());
    pictures::start(dir, pictures::SERVER.into(), cancel, tx);
    let task = Task::run(iced::futures::stream::unfold(Some(rx), |rx| async move {
        let mut rx = rx?;
        let event = rx.recv().await?;
        let next = (!matches!(event, pictures::Event::Done(_))).then_some(rx);
        Some((event, next))
    }), Message::Pictures);
    (run, task)
}

pub fn offer(pictures: Option<(usize, usize)>) -> Option<usize> {
    pictures.map(|(have, total)| total.saturating_sub(have)).filter(|&missing| missing > 0)
}

/// One plain sentence, good or not, with the technical text behind Details.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note { pub good: bool, pub sentence: String, pub details: Option<String>, pub open: bool,
    /// A slip of the player's (a wrong password, the game still open): nothing to report.
    pub plain: bool }

pub struct State {
    pub section: Section,
    note: Option<Note>,
    /// The note just dismissed, sliding out, and since when.
    leaving: Option<(Note, std::time::Instant)>,
    busy: Option<&'static str>,
    direct: Direct,
    prefix: String,
    wine: String,
    confirm_reset: bool,
    confirm_game_reset: bool,
    /// Unlock all cards is waiting for its confirmation.
    confirm_unlock: bool,
    /// Your player's cards out of every card, and what an unlock would give (`None` until read, or when it can't be).
    collection: Option<yo3_desktop::Collection>,
    /// Your player's decks on your own server, and the one Export… writes.
    decks: Vec<String>,
    banlists: Vec<String>,
    /// The banlist whose Delete waits for a yes under its line.
    confirm_banlist: Option<String>,
    /// The deck whose line is a field for its new name.
    renaming: Option<crate::deck_lines::Renaming>,
    /// The deck whose Delete waits for a yes in a dialog.
    confirm_deck: Option<String>,
    show_decks: bool,
    show_banlists: bool,
    licences: bool,
    update: Option<String>,
    /// The desktop shortcut is already there: its row offers to make it again (after an update moved the launcher).
    shortcut: bool,
    /// The other programs' files YO3 Revival moved aside in the game folder (#68), by their original names.
    moved: Vec<String>,
    /// Card pictures the folder has, of the cards that have one to get (`None` until counted).
    pictures: Option<(usize, usize)>,
    /// A download in progress: cards done, all cards, the way to cancel it.
    getting: Option<Run>,
    /// What the last download left that the bar must keep saying: its words, when it stopped on a problem.
    art_problem: Option<String>,
    /// Adding or saving a zip: the wait is shown on the pictures' own bar.
    art_busy: Option<&'static str>,
    /// Your own server's card switches, as the server says (`None` until read, or when they can't be).
    cards: Option<yo3_data::added::Switches>,
    /// Your own server's destiny-draw value, as the server says (`None` until read, or when it can't be).
    destiny: Option<bool>,
    /// Your own server's face-up-defense-summons value, the same way.
    defense: Option<bool>,
    /// Your own server's debug-duels value, the same way (#104).
    debug: Option<bool>,
    /// Your own server's revival-rule value, as the server says (`None` until read, or when it can't be).
    revival: Option<String>,
    /// The pictures dialog, opened by turning Anime cards on while pictures are missing.
    dialog: Option<Dialog>,
    /// The switch went on before the pictures were counted: offer them when the count is in.
    offer_when_counted: bool,
    /// The NPCs group: your own server's language model and the settings that use it (#126).
    minds: minds::State,
}

/// One choice of the Revival list: the server's `revival-rule` value and what the list shows (docs/rules-privacy.md,
/// "House rules").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Revival { pub value: &'static str, pub label: &'static str }
impl std::fmt::Display for Revival { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(self.label) } }

/// The three levels, as the server names them.
pub const REVIVAL_CHOICES: [Revival; 3] = [
    Revival { value: "official", label: "Official rules" },
    Revival { value: "ignoring-means-all", label: "Ignoring conditions: all" },
    Revival { value: "graveyard-is-graveyard", label: "Anime: any revival" },
];

pub const LICENCES: &str = "YO3 Revival is free software under the MIT licence. Its rules engine is built on EDOPro's core and ProjectIgnis' \
card scripts, under the GNU Affero General Public License 3.0; its window uses iced (MIT) and the Barlow fonts (SIL Open Font License). \
Yu-Gi-Oh! ONLINE 3 is Konami's game: YO3 Revival is a fan project, not made or endorsed by Konami, and ships none of its files. \
The full licences come with YO3 Revival, in its notices folder.";

impl State {
    pub fn new(ctx: &Ctx, section: Section) -> Self {
        Self { section, note: None, leaving: None, busy: None, direct: Direct::Unknown, prefix: ctx.settings.wine_prefix.clone(), wine: ctx.settings.wine_binary.clone(),
            confirm_reset: false, confirm_game_reset: false, confirm_unlock: false, collection: None, decks: vec![], banlists: vec![], confirm_banlist: None, renaming: None, confirm_deck: None, show_decks: false, show_banlists: false, licences: false, update: None, shortcut: yo3_desktop::shortcut::exists(),
            moved: yo3_desktop::foreign::moved_aside(std::path::Path::new(&ctx.settings.game_dir)), pictures: None, getting: None, art_problem: None, art_busy: None, cards: None, destiny: None, defense: None, debug: None, revival: None, dialog: None, offer_when_counted: false, minds: minds::State::default() }
    }

    /// The pictures download in progress, taken out as Settings closes: the window keeps it (and its messages) until
    /// Settings opens again, so leaving Settings never stops it.
    pub fn take_pictures(&mut self) -> Option<Run> { self.getting.take() }

    /// A download that went on while Settings was closed, back under the switch.
    pub fn resume_pictures(&mut self, run: Option<Run>) { if run.is_some() { self.getting = run } }

    /// Whether Settings' own dialog is open: Escape closes it before it leaves Settings.
    /// A dialog of Settings' own is open: the card pictures' offer, or a question before something that can't be undone.
    /// A deck's line being renamed counts too: Escape takes the rename back first.
    pub fn has_dialog(&self) -> bool { self.dialog.is_some() || self.confirming() || self.minds.dialog.is_some() || self.renaming.is_some() }
    fn confirming(&self) -> bool { self.confirm_reset || self.confirm_unlock || self.confirm_game_reset || self.confirm_banlist.is_some() || self.confirm_deck.is_some() }

    /// The first tasks: what direct start is like now, and how many anime pictures there are.
    pub fn start(&self, ctx: &Ctx) -> Task<Message> { Task::batch([self.check_direct(ctx), self.count_pictures(ctx), self.read_cards(ctx), self.read_destiny(ctx), self.read_defense(ctx), self.read_debug(ctx), self.read_revival(ctx), self.read_collection(ctx), self.read_decks(ctx), self.read_banlists(ctx), self.minds.start(ctx).map(Message::Minds)]) }

    /// Unlock all cards' count (your cards out of all) and its button: Unlock… until every card was unlocked once, then
    /// All cards unlocked (greyed out) until an update adds cards, which Unlock N new gives.
    fn unlock_control(&self) -> Element<'_, Message> {
        let ask = (self.busy.is_none() && !self.confirm_unlock).then_some(Message::UnlockAsk(true));
        let button = match self.collection {
            Some(c) if c.unlocked && c.new == 0 => pill("All cards unlocked", None, Kind::Secondary, 190, 32),
            Some(c) if c.unlocked => pill(format!("Unlock {} new", grouped(c.new)), ask, Kind::Secondary, 190, 32),
            _ => pill("Unlock…", ask, Kind::Secondary, 120, 32),
        };
        match self.collection {
            Some(c) => row![text(format!("{} / {}", grouped(c.owned), grouped(c.total))).size(15).font(BODY_BOLD).color(color::INK), button]
                .spacing(12).align_y(Center).into(),
            None => button,
        }
    }

    fn read_collection(&self, ctx: &Ctx) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        let settings = ctx.settings.clone();
        Task::perform(async move { tokio::task::spawn_blocking(move || backend.collection(&settings).map_err(|e| format!("{e:#}"))).await.unwrap_or_else(|e| Err(e.to_string())) }, Message::CollectionRead)
    }

    fn read_decks(&self, ctx: &Ctx) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        let settings = ctx.settings.clone();
        Task::perform(async move { tokio::task::spawn_blocking(move || backend.decks(&settings).map_err(|e| format!("{e:#}"))).await.unwrap_or_else(|e| Err(e.to_string())) }, Message::DecksRead)
    }

    fn read_banlists(&self, ctx: &Ctx) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        let settings = ctx.settings.clone();
        Task::perform(async move { tokio::task::spawn_blocking(move || backend.banlists(&settings).map_err(|e| format!("{e:#}"))).await.unwrap_or_else(|e| Err(e.to_string())) }, Message::BanlistsRead)
    }

    /// Banlists: Import… an EDOPro lflist.conf as one of yours, or pick one of yours and Export… or Delete it.
    /// A row's list toggle and its Import…: "3 decks ⌄" shows the lines under the row (`lines`).
    fn list_control<'a>(&self, count: usize, one: &str, many: &str, open: bool, toggle: fn(bool) -> Message, import: Message) -> Element<'a, Message> {
        let mut controls = row![].spacing(8).align_y(Center);
        if count > 0 {
            controls = controls.push(yo3_skin::disclosure(format!("{count} {}", if count == 1 { one } else { many }), open, toggle(!open)));
        }
        controls.push(pill("Import…", self.busy.is_none().then_some(import), Kind::Secondary, 120, 32)).into()
    }

    /// The lines of a shown list: each name, then its actions as icons (`actions` gives them for a name).
    fn lines<'a>(names: &'a [String], icon: Icon, actions: impl Fn(&'a String) -> Vec<Element<'a, Message>>) -> Element<'a, Message> {
        let mut lines = column![].spacing(2).padding(iced::Padding { left: 4.0, ..iced::Padding::ZERO });
        for name in names {
            let mut line = row![svg_icon(icon), text(name.as_str()).size(14).color(color::INK).width(Fill)].spacing(8).align_y(Center);
            for action in actions(name) { line = line.push(action) }
            lines = lines.push(line);
        }
        lines.into()
    }

    /// Your banlists, when shown: Export (the download) and Delete (the bin, which asks first in a dialog).
    fn banlist_lines(&self) -> Option<Element<'_, Message>> {
        if self.banlists.is_empty() || !self.show_banlists { return None }
        let idle = self.busy.is_none();
        Some(Self::lines(&self.banlists, Icon::Book, |name| vec![
            yo3_skin::icon_button(Icon::Save, idle.then(|| Message::ExportBanlist(name.clone())), "Save it for EDOPro", false),
            yo3_skin::icon_button(Icon::Trash, idle.then(|| Message::DeleteBanlistAsk(Some(name.clone()))), "Delete it", false),
        ]))
    }

    /// Your decks, when shown: Rename, Save it for EDOPro and Delete (`deck_lines`); Rename and Delete wait for the game
    /// to close, or it would save the old deck back.
    fn deck_lines(&self, playing: bool) -> Option<Element<'_, Message>> {
        if self.decks.is_empty() || !self.show_decks { return None }
        let on = crate::deck_lines::Actions { rename: Message::RenameDeck, draft: Message::RenameDraft, keep: Message::KeepDeckName,
            export: Message::ExportDeck, delete: |deck| Message::DeleteDeckAsk(Some(deck)) };
        Some(container(crate::deck_lines::lines(&self.decks, self.renaming.as_ref(), self.busy.is_none(), !playing, on))
            .padding(iced::Padding { left: 4.0, ..iced::Padding::ZERO }).into())
    }

    /// The question before something that can't be undone, as a dialog over Settings: what happens, Cancel and the act.
    fn confirm_dialog(&self) -> Option<Element<'_, Message>> {
        let idle = self.busy.is_none();
        let ask = |title: &str, body: String, actions: Vec<Element<'static, Message>>, width: f32| -> Element<'static, Message> {
            let mut buttons = row![Space::new().width(Fill), pill("Cancel", Some(Message::PicturesDialogClose), Kind::Secondary, 110, 38)].spacing(10);
            for action in actions { buttons = buttons.push(action) }
            yo3_skin::dialog(title, None, Message::PicturesDialogClose, width, 210.0, column![text(body).size(15).color(color::INK), Space::new().height(Fill), buttons])
        };
        if let Some(deck) = &self.confirm_deck {
            let (title, body) = crate::deck_lines::delete_question(deck);
            return Some(ask(title, body, vec![pill("Delete", idle.then(|| Message::DeleteDeck(deck.clone())), Kind::Danger, 120, 38)], 470.0));
        }
        if let Some(name) = &self.confirm_banlist {
            return Some(ask("Delete this banlist?", format!("\"{name}\" is deleted. Players who picked it are back on the server's banlist."),
                vec![pill("Delete", idle.then(|| Message::DeleteBanlist(name.clone())), Kind::Danger, 120, 38)], 470.0));
        }
        if self.confirm_reset {
            return Some(ask("Reset your singleplayer data?", "Your collection, decks and duel record start again, and the accounts friends made on your server go too. The old data is kept beside it.".into(),
                vec![pill("Reset", idle.then_some(Message::ResetData(true)), Kind::Danger, 120, 38)], 470.0));
        }
        if self.confirm_unlock {
            let body = match self.collection {
                Some(c) if c.unlocked => format!("Every player of your server gets three of each of the {} new cards. Backups keep your collection as it was.", grouped(c.new)),
                _ => "Every player of your server gets three of every card, in every artwork. This happens once. Backups keep your collection as it was.".to_owned(),
            };
            return Some(ask("Unlock all cards?", body, vec![pill("Unlock", idle.then_some(Message::UnlockCards), Kind::Primary, 120, 38)], 470.0));
        }
        if self.confirm_game_reset {
            return Some(ask("Reset local game data?", "Which data? The old data is kept in a backup folder either way.".into(), vec![
                pill("Display and login", idle.then_some(Message::ResetGame(Some(false))), Kind::Danger, 190, 38),
                pill("All of it", idle.then_some(Message::ResetGame(Some(true))), Kind::Danger, 120, 38)], 560.0));
        }
        None
    }

    fn read_revival(&self, ctx: &Ctx) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        let settings = ctx.settings.clone();
        Task::perform(async move { tokio::task::spawn_blocking(move || backend.revival_rule(&settings).map_err(|e| format!("{e:#}"))).await.unwrap_or_else(|e| Err(e.to_string())) }, Message::RevivalRead)
    }

    fn read_defense(&self, ctx: &Ctx) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        let settings = ctx.settings.clone();
        Task::perform(async move { tokio::task::spawn_blocking(move || backend.defense_summons(&settings).map_err(|e| format!("{e:#}"))).await.unwrap_or_else(|e| Err(e.to_string())) }, Message::DefenseRead)
    }

    fn read_destiny(&self, ctx: &Ctx) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        let settings = ctx.settings.clone();
        Task::perform(async move { tokio::task::spawn_blocking(move || backend.destiny_draw(&settings).map_err(|e| format!("{e:#}"))).await.unwrap_or_else(|e| Err(e.to_string())) }, Message::DestinyRead)
    }

    fn read_debug(&self, ctx: &Ctx) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        let settings = ctx.settings.clone();
        Task::perform(async move { tokio::task::spawn_blocking(move || backend.debug_duels(&settings).map_err(|e| format!("{e:#}"))).await.unwrap_or_else(|e| Err(e.to_string())) }, Message::DebugRead)
    }

    fn read_cards(&self, ctx: &Ctx) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        let settings = ctx.settings.clone();
        Task::perform(async move { tokio::task::spawn_blocking(move || backend.card_switches(&settings).map_err(|e| format!("{e:#}"))).await.unwrap_or_else(|e| Err(e.to_string())) }, Message::CardsRead)
    }

    /// The switches now, when they match no preset, become the Custom mix (saved with the launcher's settings).
    fn remember_mix(&self, ctx: &Ctx) -> Task<Message> {
        match self.cards {
            Some(now) if preset_of(now).is_none() && ctx.settings.custom_cards != Some(now) => Task::done(Message::Change(Change::CustomCards(now))),
            _ => Task::none(),
        }
    }

    /// After an anime switch turned on: its pictures. A download already running gets them; with Download automatically
    /// on, it starts without asking; else a dialog offers them while some are missing (once counted).
    fn offer_pictures(&mut self, ctx: &mut Ctx, playing: bool) -> Task<Message> {
        if self.getting.is_some() { return Task::none() }
        if ctx.settings.card_pictures && offer(self.pictures).is_some() {
            return self.update(Message::GetPictures, ctx, playing);
        }
        match (offer(self.pictures), self.pictures) {
            (Some(_), _) => self.dialog = Some(Dialog::Offer),
            (None, None) => self.offer_when_counted = true,
            (None, Some(_)) => {}
        }
        Task::none()
    }

    /// Some anime cards are in play on your own server (an Episodes group, or the anime effects): their pictures matter.
    fn anime_shown(&self) -> bool { self.cards.is_some_and(|c| c.anime_decks()) }

    /// Opening the Game section (Card pictures) counts the pictures again, unless a download or zip job is changing them
    /// right now.
    fn recounts_on(&self, section: Section) -> bool { section == Section::Game && section != self.section && self.getting.is_none() && self.busy.is_none() }

    fn count_pictures(&self, ctx: &Ctx) -> Task<Message> {
        let dir = yo3_launcher::art::folder_in(&ctx.root);
        Task::perform(async move { tokio::task::spawn_blocking(move || pictures::count(&dir)).await.unwrap_or((0, 0)) }, Message::PicturesCounted)
    }

    fn check_direct(&self, ctx: &Ctx) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        let settings = ctx.settings.clone();
        Task::perform(async move {
            tokio::task::spawn_blocking(move || direct_of(settings.direct_start, backend.direct_state(&settings))).await.unwrap_or(Direct::Unknown)
        }, Message::DirectChecked)
    }

    /// A sentence already plain (a server's answer), as a red toast with nothing to report.
    pub fn told(&mut self, sentence: impl Into<String>) { self.note = Some(Note { good: false, sentence: sentence.into(), details: None, open: false, plain: true }) }

    pub fn good(&mut self, sentence: impl Into<String>) { self.note = Some(Note { good: true, sentence: sentence.into(), details: None, open: false, plain: false }) }

    /// An error as one sentence, the technical text (paths masked) behind Details.
    pub fn fail(&mut self, ctx: &Ctx, error: &str) {
        if let Some(backend) = &ctx.backend { backend.diagnostics.error(error) }
        let shown = error_presentation::present(error, error_presentation::Hint::General, &crate::app::masks(ctx));
        self.note = Some(Note { good: false, sentence: shown.summary, details: Some(shown.diagnosis.unwrap_or_default()).filter(|d| !d.is_empty()), open: false, plain: false });
    }

    fn result(&mut self, ctx: &Ctx, result: Result<(), String>, done: &str) {
        self.busy = None;
        match result { Ok(()) => self.good(done), Err(error) => self.fail(ctx, &error) }
    }

    pub fn update(&mut self, message: Message, ctx: &mut Ctx, playing: bool) -> Task<Message> {
        match message {
            Message::Section(section) => {
                let recount = self.recounts_on(section);
                self.section = section; self.note = None; self.confirm_reset = false; self.confirm_game_reset = false; self.renaming = None;
                // Pictures added or removed by hand while Settings was open show when Game is opened again.
                if recount { return self.count_pictures(ctx) }
            }
            Message::ShowPictures => {
                let shown = self.update(Message::Section(Section::Game), ctx, playing);
                return Task::batch([shown, iced::widget::operation::snap_to_end(SCROLL)]);
            }
            Message::Change(change) => {
                let Some(store) = ctx.store.clone() else { return Task::none() };
                let asked = change.clone();
                return Task::perform(async move { store.run(move |db| db.change(&asked)).await.map(Box::new).map_err(|e| format!("{e:#}")) },
                    move |result| Message::Changed(change.clone(), result));
            }
            // Remembering the Custom mix is quiet: the switch's own note stays.
            Message::Changed(Change::CustomCards(_), Ok(settings)) => ctx.settings = *settings,
            Message::Changed(change, Ok(settings)) => {
                ctx.settings = *settings;
                self.note = None;
                match change {
                    Change::WinePrefix(_) => self.good("Saved. The next PLAY uses this Wine prefix."),
                    Change::WineBinary(_) => self.good("Saved. The next PLAY uses this Wine program."),
                    Change::DirectStart(_) => return self.check_direct(ctx),
                    Change::ProblemReports(_) => if let Some(backend) = &ctx.backend { backend.sync_problem_reports(&ctx.settings) },
                    // Turned on with pictures missing: they start now, as they would at the next start.
                    Change::CardPictures(true) if offer(self.pictures).is_some() && self.getting.is_none() => return self.update(Message::GetPictures, ctx, playing),
                    Change::CardPictures(_) => {}
                    _ => {}
                }
            }
            Message::Changed(_, Err(error)) => {
                // A refused value is the player's to fix: its sentence is already plain.
                self.note = Some(Note { good: false, sentence: error_presentation::plain(error.lines().next().unwrap_or_default()), details: None, open: false, plain: false });
            }
            Message::Verify => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                if playing { self.note = Some(Note { good: false, sentence: "Close the game first.".into(), details: None, open: false, plain: false }); return Task::none() }
                let settings = ctx.settings.clone();
                self.busy = Some("Checking your game and YO3 Revival's files…");
                self.note = None;
                return job(move || backend.verify_setup(&settings), Message::Verified);
            }
            Message::Verified(result) => self.result(ctx, result, "Your game and YO3 Revival's files are fine."),
            Message::DirectChecked(direct) => self.direct = direct,
            Message::Direct(on) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                if playing { self.note = Some(Note { good: false, sentence: "Close the game first.".into(), details: None, open: false, plain: false }); return Task::none() }
                let settings = ctx.settings.clone();
                self.busy = Some(if on { "Setting it up (Windows may ask for permission)…" } else { "Taking it out of the game folder…" });
                // On: set up now, with Windows' permission prompt when the game folder is protected. Off: taken out now.
                return job(move || if on { backend.turn_on_direct(&settings) } else { backend.disable_direct(&settings) }, move |result| Message::DirectDone(on, result));
            }
            Message::DirectDone(on, result) => {
                self.busy = None;
                match result {
                    Ok(()) => {
                        let task = self.update(Message::Change(Change::DirectStart(on)), ctx, playing);
                        if on { self.direct = Direct::On }
                        return task;
                    }
                    // Windows' prompt was refused: the tick stays as it was, nothing to report.
                    Err(error) if direct::was_refused(&error) => self.good("Not changed: Windows' permission wasn't given."),
                    Err(error) => self.fail(ctx, &error),
                }
            }
            Message::FixPermission => return self.update(Message::Direct(true), ctx, playing),
            Message::Shortcut => {
                self.busy = Some("Adding the shortcut…");
                return job(|| yo3_desktop::shortcut::create(&std::env::current_exe()?).map(|_| ()), Message::ShortcutDone);
            }
            Message::ShortcutDone(result) => {
                if result.is_ok() { self.shortcut = true }
                self.result(ctx, result, "The shortcut is on your desktop.")
            }
            Message::BackUp => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.busy = Some("Backing up…");
                return job(move || backend.back_up_now(&settings), Message::BackedUp);
            }
            Message::BackedUp(result) => self.result(ctx, result, "Backed up. Restore lists it with the others."),
            Message::UnlockAsk(ask) => self.confirm_unlock = ask,
            Message::UnlockCards => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.confirm_unlock = false;
                self.busy = Some("Unlocking every card…");
                return job(move || backend.unlock_cards(&settings), Message::Unlocked);
            }
            Message::Unlocked(Ok(sentence)) => {
                self.busy = None;
                let more = sentence.ends_with("added.");
                self.good(match (more, playing) {
                    (true, true) => format!("{sentence} In the open game, go back to the map to see them."),
                    (true, false) => format!("{sentence} They're in your collection from the next PLAY."),
                    (false, _) => sentence,
                });
                return self.read_collection(ctx);
            }
            Message::DecksRead(Ok(decks)) => {
                if self.renaming.as_ref().is_some_and(|r| !decks.contains(&r.old)) { self.renaming = None }
                if self.confirm_deck.as_ref().is_some_and(|d| !decks.contains(d)) { self.confirm_deck = None }
                self.decks = decks;
            }
            Message::DecksRead(Err(_)) => self.decks.clear(),
            Message::ImportDeck => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.busy = Some("Importing the deck…");
                return Task::perform(async move {
                    let Some(file) = rfd::AsyncFileDialog::new().set_title("Import an EDOPro deck").add_filter("EDOPro deck", &["ydk"]).pick_file().await else { return Ok(None) };
                    let path = file.path().to_path_buf();
                    tokio::task::spawn_blocking(move || backend.import_deck(&settings, &path).map_err(|e| format!("{e:#}"))).await.map_err(|e| e.to_string())?.map(Some)
                }, Message::DeckImported);
            }
            Message::DeckImported(result) => {
                self.busy = None;
                match result { Ok(Some(told)) => { self.good(told.sentence); if let Some(note) = &mut self.note { note.details = told.details } return self.read_decks(ctx) } Ok(None) => {} Err(error) => self.fail(ctx, &format!("Couldn't import the deck.\n{error}")) } // → Details
            }
            Message::BanlistsRead(Ok(lists)) => {
                if self.confirm_banlist.as_ref().is_some_and(|p| !lists.contains(p)) { self.confirm_banlist = None }
                self.banlists = lists;
            }
            Message::BanlistsRead(Err(_)) => self.banlists.clear(),
            Message::ImportBanlist => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.busy = Some("Importing the banlist…");
                return Task::perform(async move {
                    let Some(file) = rfd::AsyncFileDialog::new().set_title("Import an EDOPro banlist").add_filter("EDOPro banlist", &["conf"]).pick_file().await else { return Ok(None) };
                    let path = file.path().to_path_buf();
                    tokio::task::spawn_blocking(move || backend.import_banlist(&settings, &path).map_err(|e| format!("{e:#}"))).await.map_err(|e| e.to_string())?.map(Some)
                }, Message::BanlistImported);
            }
            Message::BanlistImported(result) => {
                self.busy = None;
                match result { Ok(Some(sentence)) => { self.good(sentence); return self.read_banlists(ctx) } Ok(None) => {} Err(error) => self.fail(ctx, &format!("Couldn't import the banlist.\n{error}")) } // → Details
            }
            Message::ExportBanlist(name) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.busy = Some("Exporting the banlist…");
                return Task::perform(async move {
                    let Some(file) = rfd::AsyncFileDialog::new().set_title("Save the banlist for EDOPro").set_file_name("lflist.conf").save_file().await else { return Ok(None) };
                    let path = file.path().to_path_buf();
                    tokio::task::spawn_blocking(move || backend.export_banlist(&settings, &name, &path).map_err(|e| format!("{e:#}"))).await.map_err(|e| e.to_string())?.map(Some)
                }, Message::BanlistExported);
            }
            Message::BanlistExported(result) => {
                self.busy = None;
                match result { Ok(Some(sentence)) => self.good(sentence), Ok(None) => {} Err(error) => self.fail(ctx, &format!("Couldn't export the banlist.\n{error}")) } // → Details
            }
            Message::DeleteBanlistAsk(name) => self.confirm_banlist = name,
            Message::DeleteBanlist(name) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                self.confirm_banlist = None;
                let settings = ctx.settings.clone();
                self.busy = Some("Deleting the banlist…");
                return Task::perform(async move {
                    tokio::task::spawn_blocking(move || backend.delete_banlist(&settings, &name).map_err(|e| format!("{e:#}"))).await.unwrap_or_else(|e| Err(e.to_string()))
                }, Message::BanlistDeleted);
            }
            Message::BanlistDeleted(result) => {
                self.busy = None;
                match result { Ok(sentence) => { self.good(sentence); return self.read_banlists(ctx) } Err(error) => self.fail(ctx, &format!("Couldn't delete the banlist.\n{error}")) } // → Details
            }
            Message::ShowDecks(open) => self.show_decks = open,
            Message::ShowBanlists(open) => self.show_banlists = open,
            Message::ExportDeck(deck) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.busy = Some("Exporting the deck…");
                return Task::perform(async move {
                    let name = format!("{}.ydk", deck.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_"));
                    let Some(file) = rfd::AsyncFileDialog::new().set_title("Export as an EDOPro deck").set_file_name(&name).add_filter("EDOPro deck", &["ydk"]).save_file().await else { return Ok(None) };
                    let path = file.path().to_path_buf();
                    tokio::task::spawn_blocking(move || backend.export_deck(&settings, &deck, &path).map_err(|e| format!("{e:#}"))).await.map_err(|e| e.to_string())?.map(Some)
                }, Message::DeckExported);
            }
            Message::RenameDeck(deck) => {
                self.renaming = deck.as_deref().map(crate::deck_lines::Renaming::new);
                if self.renaming.is_some() {
                    let field = crate::deck_lines::field_id();
                    return Task::batch([iced::widget::operation::focus(field.clone()), iced::widget::operation::select_all(field)]);
                }
            }
            Message::RenameDraft(draft) => if let Some(r) = &mut self.renaming { r.draft = draft },
            Message::KeepDeckName => {
                let Some(r) = self.renaming.clone().filter(|r| r.ready(&self.decks) && self.busy.is_none() && !playing) else { return Task::none() };
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.busy = Some("Renaming the deck…");
                return Task::perform(async move {
                    tokio::task::spawn_blocking(move || backend.rename_deck(&settings, &r.old, r.draft.trim()).map_err(|e| format!("{e:#}"))).await.unwrap_or_else(|e| Err(e.to_string()))
                }, Message::DeckRenamed);
            }
            Message::DeckRenamed(result) => {
                self.busy = None;
                match result {
                    Ok(sentence) => { self.renaming = None; self.good(format!("{sentence} The game shows it from your next PLAY.")); return self.read_decks(ctx) }
                    // The field stays as typed, to try another name.
                    Err(error) => self.fail(ctx, &format!("Couldn't rename the deck.\n{error}")), // → Details
                }
            }
            Message::DeleteDeckAsk(deck) => self.confirm_deck = deck,
            Message::DeleteDeck(deck) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                self.confirm_deck = None;
                if playing { return Task::none() }
                let settings = ctx.settings.clone();
                self.busy = Some("Deleting the deck…");
                return Task::perform(async move {
                    tokio::task::spawn_blocking(move || backend.delete_deck(&settings, &deck).map_err(|e| format!("{e:#}"))).await.unwrap_or_else(|e| Err(e.to_string()))
                }, Message::DeckDeleted);
            }
            Message::DeckDeleted(result) => {
                self.busy = None;
                match result { Ok(sentence) => { self.good(sentence); return self.read_decks(ctx) } Err(error) => self.fail(ctx, &format!("Couldn't delete the deck.\n{error}")) } // → Details
            }
            Message::DeckExported(result) => {
                self.busy = None;
                match result { Ok(Some(sentence)) => self.good(sentence), Ok(None) => {} Err(error) => self.fail(ctx, &format!("Couldn't export the deck.\n{error}")) } // → Details
            }
            Message::CollectionRead(Ok(seen)) => self.collection = Some(seen),
            Message::CollectionRead(Err(_)) => self.collection = None,
            Message::Unlocked(Err(error)) => { self.busy = None; self.fail(ctx, &format!("Couldn't unlock the cards.\n{error}")) } // → Details
            Message::ResetData(false) => self.confirm_reset = true,
            Message::ResetData(true) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                if playing { self.note = Some(Note { good: false, sentence: "Close the game first.".into(), details: None, open: false, plain: false }); return Task::none() }
                let settings = ctx.settings.clone();
                self.confirm_reset = false;
                self.busy = Some("Resetting…");
                return job(move || {
                    backend.stop_server_if_running(&settings)?;
                    backend.reset_singleplayer(&settings).map(|_| ())
                }, Message::DataReset);
            }
            Message::DataReset(result) => self.result(ctx, result, "Your singleplayer data is reset. The old data is kept beside the new, renamed."),
            Message::OpenData => if let Some(backend) = &ctx.backend {
                let dir = backend.data_dir(&ctx.settings);
                let _ = std::fs::create_dir_all(&dir);
                return Task::done(Message::Open(dir.to_string_lossy().into_owned()));
            },
            Message::Draft(field, value) => match field { Field::Prefix => self.prefix = value, Field::Wine => self.wine = value },
            Message::Browse(field) => {
                return Task::perform(async move {
                    let dialog = rfd::AsyncFileDialog::new();
                    let picked = match field { Field::Prefix => dialog.set_title("Choose the Wine prefix").pick_folder().await, Field::Wine => dialog.set_title("Choose the Wine program").pick_file().await };
                    picked.map(|f| f.path().to_string_lossy().into_owned())
                }, move |path| Message::Picked(field, path));
            }
            Message::Picked(field, Some(path)) => { let _ = self.update(Message::Draft(field, path), ctx, playing); return Task::done(Message::Save(field)) }
            Message::Picked(_, None) => {}
            Message::Save(field) => return Task::done(Message::Change(match field { Field::Prefix => Change::WinePrefix(self.prefix.clone()), Field::Wine => Change::WineBinary(self.wine.clone()) })),
            Message::ExportLogs => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let name = format!("yo3-revival-logs-{}.zip", chrono::Local::now().format("%Y%m%d-%H%M%S"));
                return Task::perform(async move {
                    let Some(file) = rfd::AsyncFileDialog::new().set_title("Save the logs").set_file_name(&name).add_filter("ZIP", &["zip"]).save_file().await else { return Ok(false) };
                    let path = file.path().to_path_buf();
                    tokio::task::spawn_blocking(move || backend.report(true)?.export_with_privacy(&path, true)).await.map_err(|e| e.to_string())?.map_err(|e| format!("{e:#}"))?;
                    Ok(true)
                }, Message::LogsExported);
            }
            Message::LogsExported(Ok(true)) => self.good("The logs are saved, with personal details removed."),
            Message::LogsExported(Ok(false)) => {}
            Message::LogsExported(Err(error)) => self.fail(ctx, &error),
            Message::OpenLogs => return Task::done(Message::Open(ctx.root.join("logs").to_string_lossy().into_owned())),
            Message::ResetGame(None) => self.confirm_game_reset = true,
            Message::ResetGame(Some(full)) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.confirm_game_reset = false;
                self.busy = Some("Resetting the game's local data…");
                return job(move || { let preview = backend.preview_game_data(&settings)?; backend.reset_game_data(&settings, &preview, full).map(|_| ()) }, Message::GameReset);
            }
            Message::GameReset(result) => self.result(ctx, result, "Done. The old data is kept in a backup folder beside it."),
            Message::CheckUpdates => {
                self.busy = Some("Checking for updates…");
                return Task::perform(async { updates::check().await.map_err(|e| format!("{e:#}")) }, Message::UpdatesChecked);
            }
            Message::UpdatesChecked(result) => {
                self.busy = None;
                match result {
                    Ok(updates::Decision::Available(release)) => { self.update = Some(release.url.clone()); self.good(format!("Version {} is available: See the update.", release.tag.trim_start_matches('v'))) }
                    Ok(updates::Decision::Current { .. }) => self.good("You have the latest version."),
                    Ok(updates::Decision::Development { latest } | updates::Decision::Manual { latest }) => self.good(format!("The latest release is {}.", latest.trim_start_matches('v'))),
                    Ok(updates::Decision::NoReleases) => self.good("There is no release yet."),
                    Err(error) => self.fail(ctx, &format!("Couldn't check for updates.\n{error}")), // → Details
                }
            }
            Message::PicturesCounted(counts) => {
                self.pictures = Some(counts);
                if std::mem::take(&mut self.offer_when_counted) && offer(self.pictures).is_some() && self.anime_shown() { self.dialog = Some(Dialog::Offer) }
            }
            Message::CardsRead(Ok(now)) => { self.cards = Some(now); return self.remember_mix(ctx) }
            Message::CardsRead(Err(_)) => self.cards = None,
            Message::CardSwitch(name, on) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.busy = Some(if on { "Turning cards on…" } else { "Turning cards off…" });
                return job(move || backend.set_card_switch(&settings, name, on), move |result| Message::CardSet(name, on, result));
            }
            Message::CardSet(name, on, Ok(now)) => {
                self.busy = None;
                let anime_before = self.anime_shown();
                self.cards = Some(with_switch(self.cards.unwrap_or(yo3_data::added::Switches::DEFAULT), name, now));
                if now != on { self.fail(ctx, "The server didn't take the change."); return Task::none() }
                self.good(switch_said(name, on, playing));
                let remember = self.remember_mix(ctx);
                // Anime cards just came into play: their pictures (not again for a second anime switch).
                if !anime_before && self.anime_shown() { return Task::batch([remember, self.offer_pictures(ctx, playing)]) }
                return remember;
            }
            Message::CardSet(_, _, Err(error)) => { self.busy = None; self.fail(ctx, &error) }
            Message::CardPreset(target) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.busy = Some("Changing the card pool…");
                return job(move || backend.set_card_switches(&settings, target), move |result| Message::CardsSet(target, result));
            }
            Message::CardsSet(target, Ok(now)) => {
                self.busy = None;
                let anime_before = self.anime_shown();
                self.cards = Some(now);
                if now != target { self.fail(ctx, "The server didn't take the change."); return Task::none() }
                let name = preset_of(target).unwrap_or("Your Custom mix");
                self.good(if playing { format!("{name} is set. The open game needs a restart to show it: use RESTART THE GAME.") }
                    else { format!("{name} is set from the next game start.") });
                if !anime_before && self.anime_shown() { return self.offer_pictures(ctx, playing) }
            }
            Message::CardsSet(_, Err(error)) => { self.busy = None; self.fail(ctx, &error) }
            Message::DestinyRead(Ok(on)) => self.destiny = Some(on),
            Message::DestinyRead(Err(_)) => self.destiny = None,
            Message::DestinyDraw(on) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.busy = Some(if on { "Turning Destiny Draw on…" } else { "Turning Destiny Draw off…" });
                return job(move || backend.set_destiny_draw(&settings, on), move |result| Message::DestinySet(on, result));
            }
            Message::DestinySet(on, Ok(now)) => {
                self.busy = None;
                self.destiny = Some(now);
                if now != on { self.fail(ctx, "The server didn't take the change."); return Task::none() }
                self.good(if on { "Destiny Draw is on from your next duel. Tag cards Destiny in Edit Deck to draw them." } else { "Destiny Draw is off from your next duel." });
            }
            Message::DestinySet(_, Err(error)) => { self.busy = None; self.fail(ctx, &error) }
            Message::DefenseRead(Ok(on)) => self.defense = Some(on),
            Message::DefenseRead(Err(_)) => self.defense = None,
            Message::DefenseSummons(on) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.busy = Some(if on { "Turning Face-up Defense summons on…" } else { "Turning Face-up Defense summons off…" });
                return job(move || backend.set_defense_summons(&settings, on), move |result| Message::DefenseSet(on, result));
            }
            Message::DefenseSet(on, Ok(now)) => {
                self.busy = None;
                self.defense = Some(now);
                if now != on { self.fail(ctx, "The server didn't take the change."); return Task::none() }
                self.good(if on { "Face-up Defense summons are on from your next duel." } else { "Face-up Defense summons are off from your next duel." });
            }
            Message::DefenseSet(_, Err(error)) => { self.busy = None; self.fail(ctx, &error) }
            Message::DebugRead(Ok(on)) => self.debug = Some(on),
            Message::DebugRead(Err(_)) => self.debug = None,
            Message::DebugDuels(on) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.busy = Some(if on { "Turning Debug duels on…" } else { "Turning Debug duels off…" });
                return job(move || backend.set_debug_duels(&settings, on), move |result| Message::DebugSet(on, result));
            }
            Message::DebugSet(on, Ok(now)) => {
                self.busy = None;
                self.debug = Some(now);
                if now != on { self.fail(ctx, "The server didn't take the change."); return Task::none() }
                self.good(if on { "Debug duels are on from your next duel against the computer: type !dev help in its chat." } else { "Debug duels are off from your next duel." });
            }
            Message::DebugSet(_, Err(error)) => { self.busy = None; self.fail(ctx, &error) }
            Message::RevivalRead(Ok(rule)) => self.revival = Some(rule),
            Message::RevivalRead(Err(_)) => self.revival = None,
            Message::Revival(choice) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.busy = Some("Changing the revival rule…");
                return job(move || backend.set_revival_rule(&settings, choice.value), Message::RevivalSet);
            }
            Message::RevivalSet(Ok(now)) => {
                self.busy = None;
                let label = REVIVAL_CHOICES.iter().find(|c| c.value == now).map_or("Anime: any revival", |c| c.label);
                self.revival = Some(now);
                self.good(format!("Revival is now \u{201c}{label}\u{201d}. It starts from your next duel."));
            }
            Message::RevivalSet(Err(error)) => { self.busy = None; self.fail(ctx, &error) }
            // Closing the offer never stops a download: it goes on with its bar in Settings and its toast at the end.
            // Cancel, the ×, Escape: whichever dialog is open closes.
            Message::Minds(message) => {
                let (task, outcome) = self.minds.update(message, ctx);
                match outcome {
                    Some(minds::Outcome::Good(sentence)) => self.good(sentence),
                    Some(minds::Outcome::Fail(error)) => self.told(error),
                    // A provider's problem: what to do, its own words behind Details; nothing of ours to report.
                    Some(minds::Outcome::Problem { sentence, detail }) => self.note = Some(Note { good: false, sentence, details: detail, open: false, plain: true }),
                    // The window's clipboard; the dialog itself says it's copied.
                    Some(minds::Outcome::Copy(command)) => return Task::batch([task.map(Message::Minds), Task::done(Message::Copy(command))]),
                    None => {}
                }
                return task.map(Message::Minds);
            }
            Message::PicturesDialogClose => {
                self.dialog = None;
                self.minds.dialog = None;
                (self.confirm_reset, self.confirm_unlock, self.confirm_game_reset, self.confirm_banlist, self.confirm_deck, self.renaming) = (false, false, false, None, None, None);
            }
            Message::GetPictures => {
                if self.getting.is_some() { return Task::none() }
                // Started from the offer: the offer closes, and the bar under the switch shows the download.
                self.dialog = None;
                let (run, task) = begin_download(ctx);
                self.getting = Some(run);
                self.note = None;
                self.art_problem = None;
                return task;
            }
            Message::Pictures(pictures::Event::Progress(done, total)) => if let Some(run) = &mut self.getting { run.0 = done; run.1 = total },
            Message::Pictures(pictures::Event::Done(result)) => {
                self.getting = None;
                self.art_problem = None;
                match result {
                    Ok(out) => {
                        let (good, sentence) = pictures::download_sentence(&out);
                        if !good { self.art_problem = Some(if out.unreachable.is_some() { "The picture server can't be reached".to_owned() } else { format!("{} not fetched", out.failed.len()) }) }
                        if let Some(backend) = &ctx.backend { backend.diagnostics.line(&format!("Card pictures: {} saved, {} had, {} not fetched{}", out.saved.len(), out.had, out.failed.len(),
                            out.unreachable.as_deref().map(|why| format!(" (server not reached: {why})")).unwrap_or_default())) }
                        let mut sentence = sentence;
                        if good || !out.saved.is_empty() { sentence.push_str(if playing { " The open game shows them after you close it and press PLAY again." } else { " They show from the next PLAY." }) }
                        self.note = Some(Note { good, sentence, details: None, open: false, plain: false });
                    }
                    Err(error) => self.fail(ctx, &error),
                }
                return self.count_pictures(ctx);
            }
            Message::CancelPictures => if let Some((_, _, cancel)) = &self.getting { pictures::stop(cancel) },
            Message::AutoPictures(on) => return self.update(Message::Change(Change::CardPictures(on)), ctx, playing),
            Message::AddPictures => {
                let dir = yo3_launcher::art::folder_in(&ctx.root);
                self.busy = Some("Adding the pictures…");
                self.art_busy = self.busy;
                return Task::perform(async move {
                    let Some(file) = rfd::AsyncFileDialog::new().set_title("Add pictures from a file").add_filter("ZIP", &["zip"]).pick_file().await else { return Ok(None) };
                    let path = file.path().to_path_buf();
                    tokio::task::spawn_blocking(move || yo3_launcher::art::pack::import(&dir, &path)).await.map_err(|e| e.to_string())?.map(Some)
                }, Message::PicturesAdded);
            }
            Message::PicturesAdded(result) => {
                self.busy = None;
                self.art_busy = None;
                match result {
                    Ok(Some(done)) => {
                        let (good, mut sentence) = pictures::import_sentence(&done);
                        if done.faces + done.minis > 0 { sentence.push_str(if playing { " The open game shows them after you close it and press PLAY again." } else { " They show from the next PLAY." }) }
                        self.note = Some(Note { good, sentence, details: None, open: false, plain: false });
                        return self.count_pictures(ctx);
                    }
                    Ok(None) => {}
                    Err(error) => self.fail(ctx, &error),
                }
            }
            Message::SavePictures => {
                let dir = yo3_launcher::art::folder_in(&ctx.root);
                self.busy = Some("Saving the pictures…");
                self.art_busy = self.busy;
                return Task::perform(async move {
                    let Some(file) = rfd::AsyncFileDialog::new().set_title("Save pictures to a file").set_file_name("yo3-anime-pictures.zip").add_filter("ZIP", &["zip"]).save_file().await else { return Ok(None) };
                    let path = file.path().to_path_buf();
                    tokio::task::spawn_blocking(move || yo3_launcher::art::pack::export(&dir, &path)).await.map_err(|e| e.to_string())?.map(Some)
                }, Message::PicturesSaved);
            }
            Message::PicturesSaved(result) => {
                self.busy = None;
                self.art_busy = None;
                match result { Ok(Some(done)) => self.good(pictures::export_sentence(&done)), Ok(None) => {}, Err(error) => self.fail(ctx, &error) }
            }
            Message::Licences => self.licences = !self.licences,
            Message::PutBack(name) => {
                if playing { return Task::none() }
                let game = std::path::PathBuf::from(&ctx.settings.game_dir);
                return job(move || { yo3_desktop::foreign::put_back_allowed(&game, &name)?; Ok(yo3_desktop::foreign::moved_aside(&game)) }, Message::PutBackDone);
            }
            Message::PutBackDone(Ok(left)) => { self.moved = left; self.good("Put back: the file is in your game folder again, as before.") }
            Message::PutBackDone(Err(error)) => if error.contains("declined") { self.note = Some(Note { good: false, sentence: yo3_desktop::foreign::DECLINED_PUT_BACK.into(), details: None, open: false, plain: false }) } else { self.fail(ctx, &error) },
            Message::ToggleDetails => if let Some(note) = &mut self.note { note.open = !note.open },
            Message::Dismiss => if let Some(note) = self.note.take() { self.leaving = Some((note, std::time::Instant::now())) },
            Message::AutoUpdates(on) => return self.update(Message::Change(Change::AutoUpdates(on)), ctx, playing),
            Message::ChangeGame | Message::Account(_) | Message::Restore | Message::ShowUpdate | Message::Open(_) | Message::Copy(_) | Message::Report(_) | Message::Close => {}
        }
        Task::none()
    }

    pub fn view<'a>(&'a self, ctx: &'a Ctx, home: &'a home::State) -> Element<'a, Message> {
        let playing = home.playing();
        let mut tabs = column![].spacing(6);
        for section in Section::ALL {
            tabs = tabs.push(pill(section.title(), (section != self.section).then_some(Message::Section(section)), Kind::Tab { active: section == self.section }, Fill, 36));
        }
        tabs = tabs.push(Space::new().height(Fill)).push(pill("Back", Some(Message::Close), Kind::Secondary, Fill, 38));
        let body = match self.section {
            Section::Game => self.game(ctx, playing, home.direct_permission),
            Section::Accounts => home.multi.accounts_view().map(Message::Account),
            Section::Singleplayer => self.singleplayer(ctx, home, playing),
            Section::Advanced => self.advanced(ctx),
            Section::About => self.about(ctx),
        };
        // What is happening and what just happened float as toasts in the corner (the window lays them out).
        let content = column![body].spacing(16);
        let panel = yo3_skin::panel(Some(self.section.title()), scrollable(content.padding([0, 14])).id(SCROLL).height(Fill));
        let screen: Element<'_, Message> = row![container(tabs).width(200).height(Fill), container(panel).width(Fill).height(Fill)].spacing(16).padding([16, 18]).height(Fill).into();
        // Settings' own dialogs over it, then a dialog of the Accounts page (its forms): layers of a stack that is
        // always there, so the page under them keeps its scroll.
        let mut layers = iced::widget::Stack::new().push(screen);
        if let Some(dialog) = &self.dialog { layers = layers.push(yo3_skin::modal_layer(self.pictures_dialog(dialog), Message::PicturesDialogClose)) }
        else if let Some(confirm) = self.confirm_dialog() { layers = layers.push(yo3_skin::modal_layer(confirm, Message::PicturesDialogClose)) }
        else if let Some(dialog) = self.minds.dialog() { layers = layers.push(yo3_skin::modal_layer(dialog.map(Message::Minds), Message::Minds(minds::Message::Close))) }
        else if self.section == Section::Accounts && let Some((dialog, close)) = home.multi.account_dialog() {
            layers = layers.push(yo3_skin::modal_layer(dialog.map(Message::Account), Message::Account(close)));
        }
        layers.into()
    }

    /// The toasts of Settings: a job in progress (with its waiting bar), then the note of what just happened.
    pub fn toasts(&self) -> Vec<Element<'_, Message>> {
        let mut out = Vec::new();
        if let Some(busy) = self.busy.filter(|_| self.art_busy.is_none()) { out.push(yo3_skin::toast(yo3_skin::progress_bar(Bar::Starting, busy, 22.0), yo3_skin::Tone::Busy)) }
        let tone = |note: &Note| if note.good { yo3_skin::Tone::Good } else { yo3_skin::Tone::Bad };
        if let Some(note) = &self.note { out.push(yo3_skin::toast(self.note(note), tone(note))) }
        // The dismissed one slides out towards its corner (Settings' toasts sit bottom right).
        else if let Some((note, since)) = &self.leaving {
            out.push(yo3_skin::leaving(yo3_skin::toast(self.note(note), tone(note)), yo3_skin::leave_progress(*since, std::time::Instant::now()), false, 380));
        }
        out
    }

    /// The note on screen, as the bell keeps it.
    pub fn shown(&self) -> Option<home::Notice> {
        let note = self.note.as_ref()?;
        let mut notice = if note.good { home::Notice::good(note.sentence.clone()) } else { home::Notice::problem(note.sentence.clone(), None) };
        (notice.details, notice.plain) = (note.details.clone(), note.plain);
        Some(notice)
    }

    /// A dismissed note is sliding out.
    pub fn animating(&self) -> bool { self.leaving.is_some() }

    /// The dismissed note has finished sliding out.
    pub fn frame(&mut self, now: std::time::Instant) {
        if self.leaving.as_ref().is_some_and(|(_, since)| now.saturating_duration_since(*since) >= yo3_skin::LEAVE) { self.leaving = None }
    }

    /// A good note's sentence (it goes by itself after a few seconds); a problem, or one with more to read, stays until
    /// dismissed.
    pub fn good_toast(&self) -> Option<&str> { self.note.as_ref().filter(|n| n.good && n.details.is_none() && !n.open).map(|n| n.sentence.as_str()) }

    fn note<'a>(&'a self, note: &'a Note) -> Element<'a, Message> {
        crate::notice::view(crate::notice::Shown {
            summary: &note.sentence, details: note.details.as_deref(), open: note.open, good: note.good, when: None, action: None,
            report: (!note.good && !note.plain).then(|| Message::Report(note.details.clone().unwrap_or_else(|| note.sentence.clone()))),
            help: None, toggle: Message::ToggleDetails, dismiss: Message::Dismiss,
            copy: Message::Copy(yo3_desktop::notifications::copy_text(&note.sentence, note.details.as_deref(), None)),
        })
    }

    fn game<'a>(&'a self, ctx: &'a Ctx, playing: bool, needs_permission: bool) -> Element<'a, Message> {
        let folder = std::path::Path::new(&ctx.settings.game_dir).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Not chosen".into());
        let found = std::path::Path::new(&ctx.settings.game_dir).join("yo3.exe").is_file();
        let size = sizes(&ctx.settings.resolution);
        let chosen = size.iter().find(|s| s.value == if ctx.settings.resolution.is_empty() { "off" } else { ctx.settings.resolution.as_str() }).cloned();
        let direct_line = match &self.direct {
            Direct::Unknown => "Checking…".to_owned(),
            Direct::Off => "The game opens only from YO3 Revival.".to_owned(),
            Direct::On => "Starting yo3.exe itself signs you in to Singleplayer.".to_owned(),
            Direct::NextPlay => "Set up at the next PLAY.".to_owned(),
            Direct::Repair => "Needs repair: the next PLAY puts it right.".to_owned(),
            Direct::Conflict(_) => "Off: another program's file is in its place.".to_owned(),
        };
        let direct_below: Option<Element<'_, Message>> = (needs_permission && ctx.settings.direct_start).then(|| {
            row![text("Not set up yet: the game folder is protected and Windows hasn't allowed it.").size(13).color(color::INK_SOFT),
                yo3_skin::link("Ask again", Message::FixPermission, false)].spacing(8).align_y(Center).into()
        });
        let folder_line = if found { folder } else { format!("{folder}: the game isn't there") };
        column![
            yo3_skin::setting_group("Installation", vec![
                yo3_skin::setting("Game folder", folder_line, Some(pill("Change…", (!playing).then_some(Message::ChangeGame), Kind::Secondary, 120, 32)), None),
                yo3_skin::setting("Check files", "Finds what isn't right with the game's files, and how to fix it.",
                    Some(pill("Verify", (self.busy.is_none() && !playing).then_some(Message::Verify), Kind::Secondary, 120, 32)), None),
            ]),
            yo3_skin::setting_group("Playing", vec![
                yo3_skin::setting("Screen size", "The game draws its picture larger. From the next PLAY.",
                    Some(pick_list(size, chosen, |s: Size| Message::Change(Change::Resolution(s.value))).style(yo3_skin::choice).menu_style(yo3_skin::choice_menu).width(230).padding([6, 10]).into()), None),
                yo3_skin::setting("Open the game without the launcher", direct_line,
                    Some(toggler(ctx.settings.direct_start).on_toggle_maybe((!playing && self.busy.is_none()).then_some(Message::Direct)).style(yo3_skin::switch).size(22).into()), direct_below),
                yo3_skin::setting("Desktop shortcut", if self.shortcut { "On your desktop. Make it again if it stops working." } else { "A shortcut to YO3 Revival on your desktop." },
                    Some(pill(if self.shortcut { "Make again" } else { "Add" }, self.busy.is_none().then_some(Message::Shortcut), Kind::Secondary, 120, 32)), None),
                yo3_skin::setting("Destiny Draw animation", "The screen darkens and your card rises. From the next PLAY.",
                    Some(toggler(ctx.settings.destiny_movie).on_toggle_maybe(self.busy.is_none().then_some(|on| Message::Change(Change::DestinyMovie(on)))).style(yo3_skin::switch).size(22).into()), None),
            ]),
            self.card_pictures_view(ctx, playing),
        ].spacing(18).into()
    }

    /// The dialog of the Anime cards switch: what is about to be downloaded, the download, its result.
    fn pictures_dialog<'a>(&'a self, dialog: &'a Dialog) -> Element<'a, Message> {
        let close = Message::PicturesDialogClose;
        let (have, total) = self.pictures.unwrap_or((0, 0));
        let Dialog::Offer = dialog;
        let body: Element<'_, Message> = column![
            text("Anime cards are on. To see their anime artwork, YO3 Revival can get the card pictures now.").size(15).color(color::INK),
            text(format!("The download is {} from ProjectIgnis' picture server, one card at a time, and goes on in the background. {} \
                A card without a picture keeps the game's artwork. To get them automatically from now on, turn on Card pictures in Settings, Game.",
                pictures::SIZE_NOTE, missing_words(have, total))).size(14).color(color::INK_SOFT),
            Space::new().height(Fill),
            row![Space::new().width(Fill), pill("Not now", Some(close.clone()), Kind::Secondary, 130, 38), pill("Get pictures", Some(Message::GetPictures), Kind::Primary, 160, 38)].spacing(10)].spacing(14).into();
        yo3_skin::dialog("Card pictures", None, close, 520.0, 250.0, body)
    }

    /// The switch of the card setting `name`, or none while the server's value is unknown.
    fn card_toggle(&self, name: &'static str) -> Element<'_, Message> {
        let on = self.cards.map(|c| switch_on(c, name));
        toggler(on == Some(true)).on_toggle_maybe((self.busy.is_none() && on.is_some()).then_some(move |v| Message::CardSwitch(name, v)))
            .style(yo3_skin::switch).size(22).into()
    }

    /// Settings → Singleplayer's Card pool: the presets, the four groups as a grid (Legacy and Future by Boosters and
    /// Episodes), and the anime effects with the pictures' link while some are missing. Every value is your own
    /// server's, which the server owns.
    fn card_pool(&self, playing: bool, custom_mix: Option<yo3_data::added::Switches>) -> Vec<Element<'_, Message>> {
        let when = if playing { "With the game open, a change offers RESTART THE GAME." } else { "A change shows from the next game start." };
        let idle = self.busy.is_none() && self.cards.is_some();
        // Exactly one is lit: the preset in place, else Custom. The one in place stays pressable, so it shows as chosen
        // rather than greyed out (pressing it again changes nothing); Custom is greyed out until there is a mix to put back.
        let custom_lit = self.cards.is_some_and(|c| preset_of(c).is_none());
        let custom = if custom_lit { self.cards } else { custom_mix };
        let presets = row(PRESETS.iter().map(|(label, target)| {
            let kind = if self.cards == Some(*target) { Kind::Primary } else { Kind::Secondary };
            pill(*label, idle.then_some(Message::CardPreset(*target)), kind, 116, 34)
        }).chain(std::iter::once(pill("Custom", custom.filter(|_| idle).map(Message::CardPreset),
            if custom_lit { Kind::Primary } else { Kind::Secondary }, 116, 34)))).spacing(8);
        let line = preset_line(self.cards, custom.is_some());
        let head = yo3_skin::setting_tip("Presets", format!("2011 game has only the game's own cards. Printed cards adds every printed card it never had. Game's era \
            adds the cards of Duel Monsters, GX and 5D's, printed and anime, with the anime effects. Everything turns every card and effect \
            on. Custom puts back your own latest mix. {when}"), line, None, Some(presets.into()));
        let cell = |name: &'static str, words: &'static str| -> Element<'_, Message> {
            row![self.card_toggle(name), text(words).size(13).color(color::INK_SOFT)].spacing(10).align_y(Center).width(Fill).into()
        };
        let heading = |words: &'static str, width: f32| text(words).size(14).font(BODY_BOLD).color(color::INK).width(width);
        let column_head = |words: &'static str| text(words).size(14).font(BODY_BOLD).color(color::INK).width(Fill);
        let grid = column![
            row![Space::new().width(80), column_head("Boosters"), column_head("Episodes")].spacing(14),
            row![heading("Legacy", 80.0), cell("legacy-boosters", "Printed, up to 5D's"), cell("legacy-episodes", "Anime up to 5D's, manga, Boss Duels")].spacing(14).align_y(Center),
            row![heading("Future", 80.0), cell("future-boosters", "Printed, from ZEXAL on"), cell("future-episodes", "Anime from ZEXAL on")].spacing(14).align_y(Center),
        ].spacing(10);
        let groups = yo3_skin::setting_tip("Added cards", format!("The cards the game never had. Boosters are printed cards, Episodes the ones only seen in the \
            anime. Off, a group's cards stay in your trunk and decks but are Forbidden, NPCs play other cards in their place, and its packs \
            leave the shop. {when}"), "Legacy is the game's era, Future the series after it.", None, Some(grid.into()));
        let pictures: Option<Element<'_, Message>> = (self.anime_shown() && offer(self.pictures).is_some() && self.getting.is_none()).then(|| row![
            text("Some anime cards have no picture yet.").size(13).color(color::INK_SOFT),
            yo3_skin::link("Card pictures", Message::ShowPictures, false)].spacing(8).align_y(Center).into());
        let effects = yo3_skin::setting_tip("Anime Effects", format!("Off, the game's cards play as the game printed them. {when}"),
            if self.cards.is_none() { UNREAD } else { CARD_SWITCHES[4].2 }, Some(self.card_toggle(yo3_desktop::anime_cards::ANIME_EFFECTS)), pictures);
        vec![head, groups, effects]
    }

    /// The Destiny Draw switch of Settings → Singleplayer (#71): your own server's value, which the server owns.
    fn destiny_draw_view(&self) -> Element<'_, Message> {
        let idle = self.busy.is_none() && self.getting.is_none();
        let line = if self.destiny.is_none() { UNREAD } else { "Pick your draw once, when you are losing." };
        let switch = toggler(self.destiny == Some(true)).on_toggle_maybe((idle && self.destiny.is_some()).then_some(Message::DestinyDraw)).style(yo3_skin::switch).size(22);
        yo3_skin::setting_tip("Destiny Draw", "Once a duel, when you are in danger at your Draw Phase, you may draw one of your Deck's cards tagged Destiny (Edit Deck). Friends on your server have it too. From your next duel.",
            line, Some(switch.into()), None)
    }

    /// The Face-up Defense summons switch of Settings → Singleplayer: your own server's `face-up-defense-summons`, which the
    /// server owns.
    fn defense_summons_view(&self) -> Element<'_, Message> {
        let idle = self.busy.is_none() && self.getting.is_none();
        let line = if self.defense.is_none() { UNREAD } else { "Summon in Defense Position, as in the anime." };
        let switch = toggler(self.defense == Some(true)).on_toggle_maybe((idle && self.defense.is_some()).then_some(Message::DefenseSummons)).style(yo3_skin::switch).size(22);
        yo3_skin::setting_tip("Face-up Defense summons", "A Normal Summon (a Tribute Summon too) asks whether the monster goes in Attack or face-up \
            Defense Position, as in the anime. Official rules always put it in Attack Position. Set stays face-down. From your next duel.",
            line, Some(switch.into()), None)
    }

    /// The Debug duels switch of Settings → Singleplayer (#104): your own server's `debug-duels`, which the server owns.
    fn debug_duels_view(&self) -> Element<'_, Message> {
        let idle = self.busy.is_none() && self.getting.is_none();
        let line = if self.debug.is_none() { UNREAD } else { "Type !dev help in a duel's chat." };
        let switch = toggler(self.debug == Some(true)).on_toggle_maybe((idle && self.debug.is_some()).then_some(Message::DebugDuels)).style(yo3_skin::switch).size(22);
        yo3_skin::setting_tip("Debug duels", "In a duel against the computer, !dev commands in the chat put any card anywhere, summon it, set LP, draw and \
            more: to try a card or recreate a bug. Such a duel counts for nothing. From your next duel.", line, Some(switch.into()), None)
    }

    /// The Revival rule choice of Settings → Singleplayer: your own server's `revival-rule`, which the server owns.
    fn revival_view(&self) -> Element<'_, Message> {
        let idle = self.busy.is_none() && self.getting.is_none();
        let line = if self.revival.is_none() { UNREAD } else { "Which monsters can come back from the Graveyard." };
        let selected = self.revival.as_deref().and_then(|v| REVIVAL_CHOICES.iter().find(|c| c.value == v)).copied();
        let choices: Element<'_, Message> = if idle && self.revival.is_some() {
            pick_list(&REVIVAL_CHOICES[..], selected, Message::Revival).style(yo3_skin::choice).menu_style(yo3_skin::choice_menu).width(230).padding([6, 10]).into()
        } else {
            text(selected.map_or("Anime: any revival", |c| c.label)).size(15).color(color::INK).into()
        };
        yo3_skin::setting_tip("Revival", "Whether a monster never properly Summoned (a discarded Ritual Monster, a Synchro never Synchro Summoned) can be revived. \
            Official rules never allow it. Ignoring conditions lets the cards that ignore Summoning conditions (Illusion Gate) do it. \
            Anime lets every revival do it, Monster Reborn too. From your next duel.",
            line, Some(choices), None)
    }

    /// The anime card pictures (#60): how many there are and the three ways to get more.
    /// The bar of the anime pictures (#60) and its words: the download's progress, a wait of unknown length while a zip is
    /// read or written, what the last download stopped on, or how many pictures there are.
    pub(crate) fn pictures_bar(&self) -> (Bar, String) {
        let (have, total) = self.pictures.unwrap_or((0, 0));
        if let Some((done, all, cancel)) = &self.getting {
            return match (cancel.load(std::sync::atomic::Ordering::SeqCst), *done) {
                (true, _) => (Bar::Starting, "Stopping…".into()),
                (false, 0) => (Bar::Starting, "Starting…".into()),
                _ => (Bar::of(*done, *all), format!("{done} of {all}")),
            }
        }
        if let Some(busy) = self.art_busy { return (Bar::Starting, busy.to_owned()) }
        let fraction = if total == 0 { 0.0 } else { have as f32 / total as f32 };
        match (&self.art_problem, self.pictures) {
            (_, None) => (Bar::Starting, "Counting…".into()),
            (Some(problem), _) => (Bar::Failed(fraction), format!("{have} of {total} pictures ready: {problem}")),
            (None, Some(_)) if have >= total && total > 0 => (Bar::Done, format!("{have} of {total} pictures ready")),
            (None, Some(_)) => (Bar::Fraction(fraction), format!("{have} of {total} pictures ready")),
        }
    }

    /// The anime card pictures (#60): how many there are and the three ways to get more.
    /// Settings → Game's Card pictures: the anime cards' and the added cards' pictures from ProjectIgnis (the game's own
    /// cards keep their artwork), the switch that gets them by themselves, the bar and the three ways to get more.
    fn card_pictures_view<'a>(&'a self, ctx: &'a Ctx, playing: bool) -> Element<'a, Message> {
        let idle = self.getting.is_none() && self.busy.is_none();
        let all = self.pictures.is_some_and(|(have, total)| have >= total);
        let get = match &self.getting {
            Some(_) => pill("Cancel", Some(Message::CancelPictures), Kind::Secondary, 150, 32),
            None => yo3_skin::marked_pill(if self.pictures.is_some_and(|(have, _)| have > 0) { "Get the rest" } else { "Get pictures" }, yo3_skin::Mark::Download,
                (idle && !all && self.pictures.is_some()).then_some(Message::GetPictures), Kind::Primary, 160, 32),
        };
        let auto = toggler(ctx.settings.card_pictures).on_toggle_maybe(self.busy.is_none().then_some(Message::AutoPictures)).style(yo3_skin::switch).size(22);
        let tip = format!("From ProjectIgnis ({}); the game's own cards keep their artwork. Until then, an added card shows a stand-in. {}",
            pictures::SIZE_NOTE, if playing { "New pictures show from the game's next PLAY." } else { "They show from the next PLAY." });
        let (bar, words) = self.pictures_bar();
        // The bar and what fills it on one line: the download, then a zip of pictures added or saved (for a PC offline).
        let below: Element<'_, Message> = row![
            container(yo3_skin::progress_bar(bar, words, 22.0)).width(Fill), get,
            yo3_skin::icon_button(Icon::Upload, idle.then_some(Message::AddPictures), "Add pictures from a zip file", false),
            yo3_skin::icon_button(Icon::Disk, idle.then_some(Message::SavePictures), "Save the pictures to a zip file", false),
        ].spacing(6).align_y(Center).into();
        yo3_skin::setting_group("Card pictures", vec![
            yo3_skin::setting_tip("Download automatically", tip, "Pictures of the anime cards and the added ones.", Some(auto.into()), Some(below)),
        ])
    }

    fn singleplayer<'a>(&'a self, ctx: &'a Ctx, home: &'a home::State, playing: bool) -> Element<'a, Message> {
        let choices = home.banlists();
        let selected = choices.iter().find(|c| c.value == ctx.settings.banlist).cloned();
        let banlist: Element<'_, Message> = if playing {
            text(selected.map_or_else(|| yo3_desktop::DEFAULT_BANLIST.to_owned(), |b| b.name)).size(15).color(color::INK).into()
        } else {
            pick_list(choices, selected, |b: home::Banlist| Message::Change(Change::Banlist(b.value))).style(yo3_skin::choice).menu_style(yo3_skin::choice_menu)
                .width(230).padding([6, 10]).placeholder(yo3_desktop::DEFAULT_BANLIST).into()
        };
        column![
            yo3_skin::setting_group("Card pool", self.card_pool(playing, ctx.settings.custom_cards)),
            yo3_skin::setting_group("House rules", vec![
                self.destiny_draw_view(),
                self.revival_view(),
                self.defense_summons_view(),
                self.debug_duels_view(),
                yo3_skin::setting_tip("Banlist", "One of your own banlists, picked in the game's Edit Deck → Change Regulations, replaces it for your duels against the computer. From the next PLAY.",
                    if playing { "Change it while the game is closed." } else { "Your own server checks decks against it." }, Some(banlist), None),
            ]),
            self.minds.group().map(Message::Minds),
            yo3_skin::setting_group("Your data", vec![
                yo3_skin::setting("Backups", "One from each of your server's last starts.",
                    Some(row![yo3_skin::icon_button(Icon::Folder, Some(Message::OpenData), "Open the data folder", false),
                        yo3_skin::icon_button(Icon::History, (!playing).then_some(Message::Restore), "Restore a backup", false),
                        pill("Back up now", self.busy.is_none().then_some(Message::BackUp), Kind::Secondary, 140, 32)].spacing(4).align_y(Center).into()), None),
                yo3_skin::setting_tip("EDOPro decks", "Import an EDOPro deck (.ydk) into the game's Load Deck, save one of yours for EDOPro, or rename or delete one: the game follows at your next PLAY. Cards your server doesn't have are left out.", "Bring decks in, or save yours for EDOPro.",
                    Some(self.list_control(self.decks.len(), "deck", "decks", self.show_decks, Message::ShowDecks, Message::ImportDeck)), self.deck_lines(playing)),
                yo3_skin::setting_tip("Your banlists", BANLISTS_TIP, "For your duels against the computer.",
                    Some(self.list_control(self.banlists.len(), "banlist", "banlists", self.show_banlists, Message::ShowBanlists, Message::ImportBanlist)), self.banlist_lines()),
                yo3_skin::setting_tip("Unlock all cards", "In every artwork, for every player of your own server: once, and again only for cards an update adds.", "Three of every card.",
                    Some(self.unlock_control()), None),
                yo3_skin::setting("Reset", "Start your collection, decks and duel record again.",
                    Some(pill("Reset…", (self.busy.is_none() && !playing).then_some(Message::ResetData(false)), Kind::Secondary, 120, 32)), None),
            ]),
        ].spacing(18).into()
    }

    fn advanced<'a>(&'a self, ctx: &'a Ctx) -> Element<'a, Message> {
        let mut col = column![].spacing(18);
        if cfg!(not(windows)) {
            let field = |value: &'a str, which: Field, hint: &'static str| -> Element<'a, Message> {
                row![text_input(hint, value).on_input(move |v| Message::Draft(which, v)).on_submit(Message::Save(which)).style(yo3_skin::field).padding(7).size(15),
                    pill("Browse…", Some(Message::Browse(which)), Kind::Secondary, 110, 32), pill("Save", Some(Message::Save(which)), Kind::Primary, 90, 32)].spacing(8).align_y(Center).into()
            };
            col = col.push(yo3_skin::setting_group("Wine", vec![
                yo3_skin::setting("Wine prefix", "Empty for Wine's default. From the next PLAY.", None, Some(field(&self.prefix, Field::Prefix, "Wine's default prefix"))),
                yo3_skin::setting("Wine program", "Empty for the wine on your system. From the next PLAY.", None, Some(field(&self.wine, Field::Wine, "wine, from your system"))),
            ]));
        }
        col = col.push(yo3_skin::setting_group("Logs", vec![
            yo3_skin::setting("Detailed logs", "Your servers write more, for a problem report. From their next start.",
                Some(toggler(options::detailed(&ctx.settings)).on_toggle(|on| Message::Change(Change::DetailedLogs(on))).style(yo3_skin::switch).size(22).into()), None),
            yo3_skin::setting_tip("Send logs when something breaks", "When a game's connection breaks or it closes with an error, its logs go to the \
                server you played on, so the host can see what went wrong. Report a problem then needs no file. Passwords and keys are never in them.",
                "The host sees what went wrong.",
                Some(toggler(ctx.settings.problem_reports).on_toggle(|on| Message::Change(Change::ProblemReports(on))).style(yo3_skin::switch).size(22).into()), None),
            yo3_skin::setting("Your logs", "Export them for a problem report.",
                Some(row![yo3_skin::icon_button(Icon::Folder, Some(Message::OpenLogs), "Open the logs folder", false),
                    pill("Export logs…", Some(Message::ExportLogs), Kind::Secondary, 140, 32)].spacing(8).align_y(Center).into()), None),
        ]));
        if !self.moved.is_empty() {
            let rows = self.moved.iter().map(|name| yo3_skin::setting(name.as_str(), "Renamed so Windows doesn't load it with the game.",
                Some(pill("Put back", Some(Message::PutBack(name.clone())), Kind::Secondary, 120, 32)), None)).collect();
            col = col.push(yo3_skin::setting_group("Files moved aside", rows));
        }
        col.push(yo3_skin::setting_group("The game's own data", vec![
            yo3_skin::setting("Reset local game data", "When the game's screen or saved login is stuck.",
                Some(pill("Reset…", Some(Message::ResetGame(None)), Kind::Secondary, 120, 32)), None),
        ])).into()
    }

    fn about<'a>(&'a self, ctx: &'a Ctx) -> Element<'a, Message> {
        let mut updates = row![pill("Check for updates", self.busy.is_none().then_some(Message::CheckUpdates), Kind::Secondary, 190, 32)].spacing(14).align_y(Center);
        // A version found opens the same Update window as the footer (its notes, Download, Restart to install), not GitHub.
        if self.update.is_some() { updates = updates.push(yo3_skin::link("See the update", Message::ShowUpdate, false)) }
        let auto = toggler(ctx.settings.auto_updates).on_toggle_maybe(self.busy.is_none().then_some(Message::AutoUpdates)).style(yo3_skin::switch).size(22);
        let links = row![yo3_skin::web_link("Release notes", Message::Open(updates::RELEASES.into()), false), yo3_skin::web_link("The project", Message::Open(updates::REPOSITORY.into()), false),
            yo3_skin::link("Licences and credits", Message::Licences, false)].spacing(18);
        let licences: Option<Element<'_, Message>> = self.licences.then(|| text(LICENCES).size(14).color(color::INK).into());
        column![
            text(format!("YO3 Revival {} (beta)", yo3_tunnel::BUILD_VERSION.trim_start_matches('v'))).font(DISPLAY).size(22).color(color::NAVY),
            text("A private server and launcher to play Yu-Gi-Oh! ONLINE 3 again, with your own copy of the game.").size(15).color(color::INK),
            yo3_skin::setting_group("This version", vec![
                yo3_skin::setting("Updates", "Checked by itself; you hear when one is out.", Some(updates.into()), None),
                yo3_skin::setting_tip("Download updates automatically", "It downloads in the background. When this is off, you choose when, in its window.", "It installs only when you restart.", Some(auto.into()), None),
                yo3_skin::setting("More about it", "What changed, and who made what it uses.", Some(links.into()), licences),
            ]),
        ].spacing(14).into()
    }
}

/// A count with thousands separated by commas (5,030), as the game writes them.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn counts_are_grouped_by_thousands() {
        assert_eq!([0, 999, 1_000, 5_030, 1_234_567].map(super::grouped), ["0", "999", "1,000", "5,030", "1,234,567"]);
    }

    use super::*;

    fn ctx() -> Ctx { Ctx { root: std::env::temp_dir(), backend: None, store: None, settings: Default::default() } }

    #[test]
    fn our_own_loader_that_needs_repair_is_said_so_and_never_an_unowned_mod() {
        // #65 on Windows 11: the line read "the next PLAY sets it up" for a loader without its receipt.
        let own = direct_of(true, direct::State::NeedsRepair("receipt missing".into()));
        assert_eq!(own, Direct::Repair);
        assert_eq!(direct_of(true, direct::State::Disabled), Direct::NextPlay);
        assert!(matches!(direct_of(true, direct::State::Conflict("another".into())), Direct::Conflict(_)));
        assert_eq!(direct_of(false, direct::State::NeedsRepair("x".into())), Direct::Off, "the choice is off: nothing to repair");
        assert_eq!(direct_of(true, direct::State::Enabled), Direct::On);
    }

    /// Each setting the screen saves (the database round trip is `options`' tests): the window's copy changes at once,
    /// so the next Play reads it without a restart.
    #[test]
    fn a_saved_setting_is_the_one_the_next_play_reads() {
        let mut ctx = ctx();
        let mut state = State::new(&ctx, Section::Game);
        for change in [Change::Resolution("1440x1080".into()), Change::DirectStart(false), Change::Banlist("4".into()), Change::WinePrefix("/p".into()),
            Change::WineBinary("/w".into()), Change::DetailedLogs(true), Change::ProblemReports(false)] {
            let mut expected = ctx.settings.clone();
            match &change { Change::WinePrefix(v) => expected.wine_prefix = v.clone(), Change::WineBinary(v) => expected.wine_binary = v.clone(), other => other.apply(&mut expected).unwrap() }
            let _ = state.update(Message::Changed(change.clone(), Ok(Box::new(expected.clone()))), &mut ctx, false);
            assert_eq!(ctx.settings, expected, "{change:?}");
        }
        assert_eq!((ctx.settings.resolution.as_str(), ctx.settings.direct_start, ctx.settings.banlist.as_str(), options::detailed(&ctx.settings)), ("1440x1080", false, "4", true));
        let _ = state.update(Message::Changed(Change::Resolution("huge".into()), Err("Choose one of the screen sizes.".into())), &mut ctx, false);
        assert_eq!(ctx.settings.resolution, "1440x1080", "a refused value changes nothing");
        assert_eq!(state.note.as_ref().map(|n| (n.good, n.sentence.as_str())), Some((false, "Choose one of the screen sizes.")));
    }

    #[test]
    fn opening_the_game_section_again_counts_the_pictures_again() {
        // Live on Windows 11: pictures deleted by hand kept the old count while the player only switched sections. The count
        // shows in Game's Card pictures since #75.
        let ctx = ctx();
        let mut state = State::new(&ctx, Section::Singleplayer);
        assert!(state.recounts_on(Section::Game));
        assert!(!state.recounts_on(Section::Advanced), "only the section that shows the count");
        state.section = Section::Game;
        assert!(!state.recounts_on(Section::Game), "staying there is no reason to count");
        state.section = Section::About;
        state.getting = Some((3, 418, Arc::new(AtomicBool::new(false))));
        assert!(!state.recounts_on(Section::Game), "a running download keeps its own count");
    }

    #[test]
    fn the_card_pictures_line_counts_and_a_finished_download_says_when_the_pictures_show() {
        use yo3_launcher::art::get::Outcome;
        let mut ctx = ctx();
        let mut state = State::new(&ctx, Section::Game);
        let _ = state.update(Message::PicturesCounted((12, 418)), &mut ctx, false);
        assert_eq!(state.pictures, Some((12, 418)));
        // A download in progress shows its count; a refused second click starts nothing.
        state.getting = Some((0, 418, Arc::new(AtomicBool::new(false))));
        let _ = state.update(Message::Pictures(pictures::Event::Progress(40, 418)), &mut ctx, false);
        assert_eq!(state.getting.as_ref().map(|g| (g.0, g.1)), Some((40, 418)));
        let _ = state.update(Message::CancelPictures, &mut ctx, false);
        assert!(state.getting.as_ref().unwrap().2.load(std::sync::atomic::Ordering::SeqCst), "Cancel stops the run at its next card");
        let ended = |playing: bool, out: Outcome| {
            let mut ctx = self::tests::ctx();
            let mut state = State::new(&ctx, Section::Game);
            state.getting = Some((1, 2, Arc::new(AtomicBool::new(false))));
            let _ = state.update(Message::Pictures(pictures::Event::Done(Ok(out))), &mut ctx, playing);
            assert!(state.getting.is_none());
            state.note.unwrap()
        };
        let got = Outcome { saved: vec![1, 2, 3], ..Outcome::default() };
        assert_eq!((ended(false, got.clone()).good, ended(false, got.clone()).sentence), (true, "Got 3 pictures. They show from the next PLAY.".to_owned()));
        assert!(ended(true, got).sentence.contains("open game shows them after you close it"));
        let down = ended(false, Outcome { unreachable: Some("x".into()), ..Outcome::default() });
        assert!(!down.good && down.sentence.contains("Add from a file") && !down.sentence.contains("next PLAY"), "{}", down.sentence);
        assert!(yo3_desktop::words::technical(&down.sentence).is_none());
    }

    #[test]
    fn the_card_pictures_switch_is_saved_and_turning_it_on_gets_what_is_missing() {
        // #75: Settings → Game's switch; on with pictures missing, the download starts at once.
        let mut ctx = ctx();
        let mut state = State::new(&ctx, Section::Game);
        state.pictures = Some((10, 419));
        let mut on = ctx.settings.clone();
        on.card_pictures = true;
        let _ = state.update(Message::Changed(Change::CardPictures(true), Ok(Box::new(on))), &mut ctx, false);
        assert!(ctx.settings.card_pictures);
        assert!(state.getting.is_some(), "the missing pictures start downloading");
        let mut full = State::new(&ctx, Section::Game);
        full.pictures = Some((419, 419));
        let mut again = ctx.settings.clone();
        again.card_pictures = true;
        let _ = full.update(Message::Changed(Change::CardPictures(true), Ok(Box::new(again))), &mut ctx, false);
        assert!(full.getting.is_none(), "nothing to get");
    }

    #[test]
    fn the_pictures_bar_follows_the_download_the_wait_and_what_it_left() {
        let ctx = ctx();
        let mut state = State::new(&ctx, Section::Game);
        assert_eq!(state.pictures_bar(), (Bar::Starting, "Counting…".to_owned()));
        state.pictures = Some((12, 418));
        assert_eq!(state.pictures_bar(), (Bar::Fraction(12.0 / 418.0), "12 of 418 pictures ready".to_owned()));
        let cancel = Arc::new(AtomicBool::new(false));
        state.getting = Some((0, 418, cancel.clone()));
        assert_eq!(state.pictures_bar(), (Bar::Starting, "Starting…".to_owned()));
        state.getting = Some((209, 418, cancel.clone()));
        assert_eq!(state.pictures_bar(), (Bar::Fraction(0.5), "209 of 418".to_owned()));
        cancel.store(true, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(state.pictures_bar().1, "Stopping…");
        state.getting = None;
        state.busy = Some("Adding the pictures…");
        state.art_busy = state.busy;
        assert_eq!(state.pictures_bar(), (Bar::Starting, "Adding the pictures…".to_owned()), "a zip is read with a wait of unknown length");
        state.busy = None;
        state.art_busy = None;
        state.pictures = Some((400, 418));
        state.art_problem = Some("18 not fetched".into());
        assert_eq!(state.pictures_bar().1, "400 of 418 pictures ready: 18 not fetched");
        assert!(matches!(state.pictures_bar().0, Bar::Failed(f) if (f - 400.0 / 418.0).abs() < 1e-6));
        state.art_problem = None;
        state.pictures = Some((418, 418));
        assert_eq!(state.pictures_bar(), (Bar::Done, "418 of 418 pictures ready".to_owned()));
        // The words on the bar are plain.
        for words in ["Starting…", "Stopping…", "The picture server can't be reached", "400 of 418 pictures ready: 18 not fetched"] { assert_eq!(yo3_desktop::words::technical(words), None) }
    }

    #[test]
    fn the_offer_counts_the_missing_pictures_in_a_sentence() {
        assert_eq!(missing_words(0, 418), "None of the 418 cards has a picture yet.");
        assert_eq!(missing_words(167, 418), "251 of the 418 cards have no picture yet.");
        assert_eq!(missing_words(417, 418), "1 of the 418 cards has no picture yet.");
        assert_eq!(missing_words(418, 418), "Every card has a picture.");
    }

    #[test]
    fn the_card_switches_follow_the_servers_answer_and_an_open_game_needs_a_restart() {
        use yo3_data::added::Switches;
        let names: Vec<&str> = CARD_SWITCHES.iter().map(|(n, _, _)| *n).collect();
        assert_eq!(names, yo3_desktop::anime_cards::CARD_SWITCHES, "the same settings, in the same order");
        let mut ctx = ctx();
        let mut state = State::new(&ctx, Section::Singleplayer);
        assert_eq!(state.cards, None, "unread until the server answers");
        let _ = state.update(Message::CardsRead(Ok(Switches::DEFAULT)), &mut ctx, false);
        assert_eq!(state.cards, Some(Switches::DEFAULT));
        let _ = state.update(Message::CardSet("future-boosters", false, Ok(false)), &mut ctx, true);
        assert_eq!(state.cards.map(|c| c.future_boosters), Some(false));
        assert!(state.note.as_ref().is_some_and(|n| n.good && n.sentence.starts_with("Future Boosters are off") && n.sentence.contains("RESTART")), "the banlists are written at PLAY");
        let _ = state.update(Message::CardSet("future-boosters", false, Ok(false)), &mut ctx, false);
        assert!(state.note.as_ref().is_some_and(|n| n.good && n.sentence.contains("can't duel")), "off says what happens to decks");
        let _ = state.update(Message::CardSet("anime-effects", false, Ok(false)), &mut ctx, false);
        assert!(state.note.as_ref().is_some_and(|n| n.good && !n.sentence.contains("can't duel")), "the anime effects hold no card of their own");
        let _ = state.update(Message::CardSet("legacy-boosters", true, Ok(false)), &mut ctx, false);
        assert!(state.note.as_ref().is_some_and(|n| !n.good), "a server that didn't take it is an error");
        assert!(!state.anime_shown());
        let _ = state.update(Message::CardSet("future-episodes", true, Ok(true)), &mut ctx, false);
        assert!(state.anime_shown(), "an Episodes group on shows anime cards");
        let _ = state.update(Message::CardsRead(Err("x".into())), &mut ctx, false);
        assert_eq!(state.cards, None);
    }

    #[test]
    fn a_preset_sets_the_card_pool_and_turning_anime_cards_on_offers_their_pictures() {
        use yo3_data::added::Switches;
        let mut ctx = ctx();
        let mut state = State::new(&ctx, Section::Singleplayer);
        state.pictures = Some((10, 418));
        let _ = state.update(Message::CardsRead(Ok(Switches::PRINTED)), &mut ctx, false);
        let _ = state.update(Message::CardsSet(Switches::NONE, Ok(Switches::NONE)), &mut ctx, false);
        assert_eq!(state.cards, Some(Switches::NONE));
        assert!(state.note.as_ref().is_some_and(|n| n.good && n.sentence.starts_with("2011 game")), "named by its preset");
        assert!(state.dialog.is_none(), "no anime card: no pictures offered");
        let era = PRESETS[2].1;
        let _ = state.update(Message::CardsSet(era, Ok(era)), &mut ctx, true);
        assert!(state.note.as_ref().is_some_and(|n| n.sentence.starts_with("Game's era") && n.sentence.contains("RESTART")));
        assert_eq!(state.dialog, Some(Dialog::Offer), "anime cards came in play: their pictures");
        state.dialog = None;
        let _ = state.update(Message::CardSet("future-episodes", true, Ok(true)), &mut ctx, false);
        assert!(state.dialog.is_none(), "anime cards were in play already: no second offer");
        let _ = state.update(Message::CardsSet(era, Ok(era)), &mut ctx, false);
        let _ = state.update(Message::CardsSet(Switches::ALL, Ok(era)), &mut ctx, false);
        assert!(state.note.as_ref().is_some_and(|n| !n.good) && state.cards == Some(era), "a server that didn't take it is an error");
        assert_eq!(PRESETS.map(|(n, _)| n), ["2011 game", "Printed cards", "Game's era", "Everything"]);
        let mut seen = std::collections::HashSet::new();
        assert!(PRESETS.iter().all(|(_, s)| seen.insert(*s)), "each preset a different mix");
    }

    #[test]
    fn custom_is_lit_for_any_other_mix_and_remembers_the_latest() {
        use yo3_data::added::Switches;
        let mut ctx = ctx();
        assert_eq!(ctx.settings.custom_cards, None, "nothing to put back yet");
        assert_eq!(preset_line(Some(Switches::PRINTED), false), "Printed cards is in place. Change any group below to make your own mix.");
        assert_eq!(preset_line(Some(Switches::NONE), true), "2011 game is in place. Custom puts your own mix back.");
        assert_eq!(preset_line(Some(Switches::PRINTED.with(yo3_data::added::Group::FutureEpisodes, true)), true), "Custom: your own mix of the groups below.");
        assert_eq!(preset_line(None, false), UNREAD);
        // A switch makes a mix that is no preset: it is remembered, quietly (the switch's note stays).
        let mut state = State::new(&ctx, Section::Singleplayer);
        let _ = state.update(Message::CardsRead(Ok(Switches::PRINTED)), &mut ctx, false);
        let mix = Switches::PRINTED.with(yo3_data::added::Group::FutureEpisodes, true);
        let _ = state.update(Message::CardSet("future-episodes", true, Ok(true)), &mut ctx, false);
        assert_eq!(state.cards, Some(mix));
        let mut remembered = ctx.settings.clone();
        options::Change::CustomCards(mix).apply(&mut remembered).unwrap();
        let _ = state.update(Message::Changed(Change::CustomCards(mix), Ok(Box::new(remembered))), &mut ctx, false);
        assert_eq!(ctx.settings.custom_cards, Some(mix));
        assert!(state.note.as_ref().is_some_and(|n| n.sentence.starts_with("Future Episodes are on")), "the switch's note stays");
        // A preset keeps it; the remembered mix comes back as a preset does.
        let _ = state.update(Message::CardsSet(Switches::NONE, Ok(Switches::NONE)), &mut ctx, false);
        assert_eq!(ctx.settings.custom_cards, Some(mix));
        let _ = state.update(Message::CardsSet(mix, Ok(mix)), &mut ctx, false);
        assert!(state.note.as_ref().is_some_and(|n| n.sentence.starts_with("Your Custom mix")), "{:?}", state.note.as_ref().map(|n| &n.sentence));
    }

    #[test]
    fn the_destiny_draw_switch_follows_the_servers_answer_and_needs_no_restart() {
        let mut ctx = ctx();
        let mut state = State::new(&ctx, Section::Singleplayer);
        assert_eq!(state.destiny, None, "unread until the server answers");
        let _ = state.update(Message::DestinyRead(Ok(false)), &mut ctx, true);
        assert_eq!(state.destiny, Some(false));
        let _ = state.update(Message::DestinySet(true, Ok(true)), &mut ctx, true);
        assert_eq!(state.destiny, Some(true));
        assert!(state.note.as_ref().is_some_and(|n| n.good && !n.sentence.contains("RESTART")), "it starts at the next duel, with the game open too");
        let _ = state.update(Message::DestinySet(true, Ok(false)), &mut ctx, false);
        assert!(state.note.as_ref().is_some_and(|n| !n.good), "a server that didn't take it is an error");
        let _ = state.update(Message::DestinyRead(Err("x".into())), &mut ctx, false);
        assert_eq!(state.destiny, None);
    }

    #[test]
    fn the_defense_summons_switch_follows_the_servers_answer_and_needs_no_restart() {
        let mut ctx = ctx();
        let mut state = State::new(&ctx, Section::Singleplayer);
        assert_eq!(state.defense, None, "unread until the server answers");
        let _ = state.update(Message::DefenseRead(Ok(false)), &mut ctx, true);
        assert_eq!(state.defense, Some(false));
        let _ = state.update(Message::DefenseSet(true, Ok(true)), &mut ctx, true);
        assert_eq!(state.defense, Some(true));
        assert!(state.note.as_ref().is_some_and(|n| n.good && !n.sentence.contains("RESTART")), "it starts at the next duel, with the game open too");
        let _ = state.update(Message::DefenseSet(true, Ok(false)), &mut ctx, false);
        assert!(state.note.as_ref().is_some_and(|n| !n.good), "a server that didn't take it is an error");
        let _ = state.update(Message::DefenseRead(Err("x".into())), &mut ctx, false);
        assert_eq!(state.defense, None);
    }

    #[test]
    fn the_debug_duels_switch_follows_the_servers_answer_and_needs_no_restart() {
        let mut ctx = ctx();
        let mut state = State::new(&ctx, Section::Singleplayer);
        assert_eq!(state.debug, None, "unread until the server answers");
        let _ = state.update(Message::DebugRead(Ok(false)), &mut ctx, true);
        let _ = state.update(Message::DebugSet(true, Ok(true)), &mut ctx, true);
        assert_eq!(state.debug, Some(true));
        assert!(state.note.as_ref().is_some_and(|n| n.good && n.sentence.contains("!dev help")), "it says how to start");
        let _ = state.update(Message::DebugSet(true, Ok(false)), &mut ctx, false);
        assert!(state.note.as_ref().is_some_and(|n| !n.good), "a server that didn't take it is an error");
    }

    #[test]
    fn the_revival_choice_follows_the_servers_answer_and_needs_no_restart() {
        assert_eq!(REVIVAL_CHOICES.map(|c| c.value), yo3_server::engine::Revival::NAMES, "the server's three levels, in its order");
        let mut ctx = ctx();
        let mut state = State::new(&ctx, Section::Singleplayer);
        assert_eq!(state.revival, None, "unread until the server answers");
        let _ = state.update(Message::RevivalRead(Ok("official".into())), &mut ctx, true);
        assert_eq!(state.revival.as_deref(), Some("official"));
        let _ = state.update(Message::RevivalSet(Ok("graveyard-is-graveyard".into())), &mut ctx, true);
        assert_eq!(state.revival.as_deref(), Some("graveyard-is-graveyard"));
        assert!(state.note.as_ref().is_some_and(|n| n.good && n.sentence.contains("Anime: any revival") && !n.sentence.contains("RESTART")), "it starts at the next duel");
        let _ = state.update(Message::RevivalSet(Err("x".into())), &mut ctx, false);
        assert!(state.note.as_ref().is_some_and(|n| !n.good));
        let _ = state.update(Message::RevivalRead(Err("x".into())), &mut ctx, false);
        assert_eq!(state.revival, None);
    }

    #[test]
    fn a_deck_is_renamed_in_its_line_and_deleted_after_a_question() {
        let mut ctx = ctx();
        let mut state = State::new(&ctx, Section::Singleplayer);
        let _ = state.update(Message::DecksRead(Ok(vec!["Dragons".into(), "Spells".into()])), &mut ctx, false);
        // The pencil: the line is a field holding the name; Escape (the dialog close) takes it back.
        let _ = state.update(Message::RenameDeck(Some("Dragons".into())), &mut ctx, false);
        assert_eq!(state.renaming, Some(crate::deck_lines::Renaming::new("Dragons")));
        assert!(state.has_dialog(), "Escape cancels the rename before it leaves Settings");
        let _ = state.update(Message::RenameDraft("spells".into()), &mut ctx, false);
        assert!(!state.renaming.as_ref().unwrap().ready(&state.decks), "a name another deck has");
        let _ = state.update(Message::KeepDeckName, &mut ctx, false);
        assert!(state.busy.is_none(), "nothing asked of the server");
        let _ = state.update(Message::PicturesDialogClose, &mut ctx, false);
        assert_eq!(state.renaming, None);
        // A refused rename keeps the field as typed; a kept one closes it and says when the game shows it.
        let _ = state.update(Message::RenameDeck(Some("Dragons".into())), &mut ctx, false);
        let _ = state.update(Message::RenameDraft("Blue-Eyes".into()), &mut ctx, false);
        let _ = state.update(Message::DeckRenamed(Err("refused".into())), &mut ctx, false);
        assert_eq!(state.renaming.as_ref().map(|r| r.draft.as_str()), Some("Blue-Eyes"));
        let _ = state.update(Message::DeckRenamed(Ok("\"Dragons\" is now \"Blue-Eyes\".".into())), &mut ctx, false);
        assert!(state.renaming.is_none() && state.note.as_ref().is_some_and(|n| n.good && n.sentence.contains("next PLAY")));
        // The bin asks in a dialog first; Cancel (or Escape) takes it back.
        let _ = state.update(Message::DeleteDeckAsk(Some("Spells".into())), &mut ctx, false);
        assert!(state.has_dialog() && state.confirm_dialog().is_some());
        let _ = state.update(Message::PicturesDialogClose, &mut ctx, false);
        assert!(!state.has_dialog() && state.confirm_dialog().is_none());
        // While the game is open, Delete does nothing (the game would save the deck back).
        let _ = state.update(Message::DeleteDeck("Spells".into()), &mut ctx, true);
        assert!(state.busy.is_none());
    }

    #[test]
    fn the_anime_cards_switch_offers_the_download_only_when_pictures_are_missing() {
        assert_eq!((offer(None), offer(Some((418, 418))), offer(Some((167, 418))), offer(Some((0, 0)))), (None, None, Some(251), None));
        let mut ctx = ctx();
        let turn_on = |state: &mut State, ctx: &mut Ctx| { let _ = state.update(Message::CardSet("anime-effects", true, Ok(true)), ctx, false); };
        // Missing pictures: the dialog opens, the switch is on, and Not now only closes it.
        let mut state = State::new(&ctx, Section::Singleplayer);
        state.pictures = Some((167, 418));
        turn_on(&mut state, &mut ctx);
        assert_eq!((state.cards.map(|c| c.anime_effects), state.dialog.clone()), (Some(true), Some(Dialog::Offer)));
        assert!(state.has_dialog(), "Escape has a dialog to close before it leaves Settings");
        let _ = state.update(Message::PicturesDialogClose, &mut ctx, false);
        assert!(!state.has_dialog());
        assert_eq!((state.cards.map(|c| c.anime_effects), state.dialog.clone()), (Some(true), None), "Not now keeps the switch on");
        // Every picture there: no dialog.
        let mut full = State::new(&ctx, Section::Singleplayer);
        full.pictures = Some((418, 418));
        turn_on(&mut full, &mut ctx);
        assert_eq!((full.cards.map(|c| c.anime_effects), full.dialog.clone()), (Some(true), None));
        // A download under way, or Download automatically on: no question, the pictures come anyway.
        let mut running = State::new(&ctx, Section::Singleplayer);
        running.pictures = Some((167, 418));
        running.getting = Some((3, 418, Arc::new(AtomicBool::new(false))));
        turn_on(&mut running, &mut ctx);
        assert_eq!((running.cards.map(|c| c.anime_effects), running.dialog.clone()), (Some(true), None));
        ctx.settings.card_pictures = true;
        let mut quiet = State::new(&ctx, Section::Singleplayer);
        quiet.pictures = Some((167, 418));
        turn_on(&mut quiet, &mut ctx);
        assert!(quiet.dialog.is_none() && quiet.getting.is_some(), "it starts the download instead of asking");
        ctx.settings.card_pictures = false;
        // Turning it off never opens one.
        let _ = state.update(Message::CardSet("anime-effects", false, Ok(false)), &mut ctx, false);
        assert_eq!((state.cards.map(|c| c.anime_effects), state.dialog.clone()), (Some(false), None));
        // Not counted yet: the dialog waits for the count, and only if some are missing.
        let mut early = State::new(&ctx, Section::Singleplayer);
        turn_on(&mut early, &mut ctx);
        assert!(early.dialog.is_none() && early.offer_when_counted);
        let _ = early.update(Message::PicturesCounted((10, 418)), &mut ctx, false);
        assert_eq!(early.dialog, Some(Dialog::Offer));
        let mut early_full = State::new(&ctx, Section::Singleplayer);
        turn_on(&mut early_full, &mut ctx);
        let _ = early_full.update(Message::PicturesCounted((418, 418)), &mut ctx, false);
        assert!(early_full.dialog.is_none());
        // A server that kept the old value is an error, not a silent switch.
        let mut refused = State::new(&ctx, Section::Singleplayer);
        refused.pictures = Some((0, 418));
        let _ = refused.update(Message::CardSet("anime-effects", true, Ok(false)), &mut ctx, false);
        assert!(refused.dialog.is_none() && refused.cards.map(|c| c.anime_effects) == Some(false) && refused.note.as_ref().is_some_and(|n| !n.good));
    }

    #[test]
    fn a_question_before_an_act_is_a_dialog_and_lists_fold_under_their_rows() {
        let mut ctx = ctx();
        let mut state = State::new(&ctx, Section::Singleplayer);
        for ask in [Message::ResetData(false), Message::UnlockAsk(true), Message::ResetGame(None), Message::DeleteBanlistAsk(Some("My Goat".into()))] {
            let _ = state.update(ask.clone(), &mut ctx, false);
            assert!(state.has_dialog() && state.confirm_dialog().is_some(), "{ask:?} asks in a dialog");
            // Cancel, the × and Escape all send this.
            let _ = state.update(Message::PicturesDialogClose, &mut ctx, false);
            assert!(!state.has_dialog() && state.confirm_dialog().is_none(), "{ask:?} closes");
        }
        state.banlists = vec!["My Goat".into()];
        state.decks = vec!["Starter Deck".into()];
        assert!(state.banlist_lines().is_none() && state.deck_lines(false).is_none(), "folded at first");
        let _ = state.update(Message::ShowBanlists(true), &mut ctx, false);
        let _ = state.update(Message::ShowDecks(true), &mut ctx, false);
        assert!(state.banlist_lines().is_some() && state.deck_lines(false).is_some());
    }

    #[test]
    fn the_download_shows_only_under_the_switch_survives_leaving_settings_and_ends_in_a_toast() {
        use yo3_launcher::art::get::Outcome;
        let mut ctx = ctx();
        let mut state = State::new(&ctx, Section::Singleplayer);
        state.pictures = Some((0, 418));
        state.cards = Some(yo3_data::added::Switches::ALL);
        state.dialog = Some(Dialog::Offer);
        // A download under way: closing the offer (or Escape) leaves it running, with no dialog of its own.
        let cancel = Arc::new(AtomicBool::new(false));
        state.getting = Some((0, 418, cancel.clone()));
        let _ = state.update(Message::PicturesDialogClose, &mut ctx, false);
        assert!(!cancel.load(std::sync::atomic::Ordering::SeqCst) && state.dialog.is_none(), "closing the offer never stops it");
        let _ = state.update(Message::Pictures(pictures::Event::Progress(100, 418)), &mut ctx, false);
        assert_eq!(state.pictures_bar().1, "100 of 418");
        // Settings closes: the window keeps the run, and a new Settings shows it again where it got to.
        let run = state.take_pictures();
        assert!(state.getting.is_none() && run.as_ref().is_some_and(|r| (r.0, r.1) == (100, 418)));
        let mut again = State::new(&ctx, Section::Singleplayer);
        again.resume_pictures(run);
        assert_eq!(again.pictures_bar().1, "100 of 418");
        again.resume_pictures(None);
        assert!(again.getting.is_some(), "nothing to resume keeps what is there");
        // It ends in a toast (the note), never a dialog.
        let _ = again.update(Message::Pictures(pictures::Event::Done(Ok(Outcome { saved: vec![1, 2], ..Outcome::default() }))), &mut ctx, false);
        assert!(again.getting.is_none() && again.dialog.is_none());
        assert!(again.note.as_ref().is_some_and(|n| n.good && n.sentence.starts_with("Got 2 pictures.")));
        // The words are plain, and the open game is told how to see the change.
        let mut open = State::new(&ctx, Section::Singleplayer);
        let _ = open.update(Message::CardSet("anime-effects", true, Ok(true)), &mut ctx, true);
        let note = open.note.unwrap();
        assert!(note.sentence.contains("RESTART THE GAME") && yo3_desktop::words::technical(&note.sentence).is_none());
    }

    #[test]
    fn pictures_added_from_a_file_say_what_was_added_and_a_wrong_file_is_one_plain_sentence() {
        let mut ctx = ctx();
        let mut state = State::new(&ctx, Section::Game);
        let done = yo3_launcher::art::pack::Imported { faces: 2, minis: 0, kept: 1, refused: vec![], ignored: 0 };
        let _ = state.update(Message::PicturesAdded(Ok(Some(done))), &mut ctx, false);
        assert_eq!(state.note.as_ref().map(|n| n.sentence.as_str()), Some("Added 2 pictures. 1 of yours was kept. They show from the next PLAY."));
        let _ = state.update(Message::PicturesAdded(Err("That file is not a zip file.".into())), &mut ctx, false);
        assert_eq!(state.note.as_ref().map(|n| (n.good, n.sentence.as_str())), Some((false, "That file is not a zip file.")));
    }

    #[test]
    fn the_screen_sizes_start_with_the_games_own_and_keep_a_custom_one() {
        let list = sizes("");
        assert_eq!((list[0].value.as_str(), list[1].value.as_str()), ("off", "auto"));
        assert!(sizes("1366x1024").iter().any(|s| s.value == "1366x1024" && s.name == "1366 × 1024"));
        assert_eq!(sizes("1440x1080").len(), list.len(), "a listed size isn't added twice");
    }

    #[test]
    fn an_error_is_one_sentence_with_the_technical_text_behind_details() {
        let ctx = ctx();
        let mut state = State::new(&ctx, Section::Game);
        state.fail(&ctx, "The rules engine could not start: yo3-engine: missing cards.cdb\nEngine: /opt/yo3/yo3-engine\nExit status: 1");
        let note = state.note.clone().unwrap();
        assert_eq!(note.sentence, "The rules engine couldn't start: YO3 Revival needs repair.");
        assert!(note.details.unwrap().contains("cards.cdb"));
        assert!(yo3_desktop::words::technical(&note.sentence).is_none());
    }
}
