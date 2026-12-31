//! The main screen: Singleplayer (your own server on this computer) and Multiplayer, around one Play button that
//! always says what happens next (#29). Your own server starts with Play and stops a grace period after the game
//! exits; a game opened without the launcher counts as playing.
use std::time::{Duration, Instant};
use iced::widget::{Space, column, container, row, text};
use iced::{Alignment::Center, Element, Length::Fill, Subscription, Task};
use yo3_desktop::{Readiness, notifications};
use yo3_desktop::direct::DirectProblem;
use yo3_desktop::singleplayer::{self, Backup};
use yo3_skin::{BODY_BOLD, Kind, color, pill};
use crate::app::{Ctx, dot, job};
use crate::multi;
use crate::error_presentation::{self, Hint};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tab { #[default] Single, Multi }

/// After this long without the game, Starting offers Cancel.
pub const CANCEL_AFTER: Duration = Duration::from_secs(30);

/// Where a Play is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step { Server, Game }

/// What the launcher knows about the game right now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Game {
    /// The last check of the game folder and our files; `None` while it runs.
    pub readiness: Option<Readiness>,
    /// Play was pressed: the step it is on and since when.
    pub starting: Option<(Step, Instant)>,
    /// The game Play started is running.
    pub running: bool,
    /// The game's window is up (the connection DLL said so).
    pub ready: bool,
    /// The server pins another card profile than the game loaded (#60): Restart the game is offered.
    pub stale: bool,
    /// When Close game (or Cancel) was asked for; forced after `singleplayer::CLOSE_TIMEOUT`.
    pub closing: Option<Instant>,
    /// A game of this prefix opened without the launcher.
    pub outside: bool,
    /// Games Play as… started that are running (#64), besides the one Play started.
    pub extras: usize,
    /// The game's card files for your own server's added cards are being built (the first start after an update).
    pub preparing: bool,
    /// How far they are, for PREPARING…'s line (`Backend::preparing_line`), read at each tick.
    pub preparing_line: Option<String>,
}

impl Game {
    /// Play was pressed and the game hasn't shown its window yet: Starting, or Waiting.
    pub fn launching(&self) -> Option<Instant> {
        self.starting.map(|(_, since)| since)
    }
}

/// The Play button's state: its label, what a click does and the line above it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Play { Checking, Preparing, SetUp, Repair, Retry, Ready, StartingServer, StartingGame, Waiting, Playing, Stale, Outside, Closing }

impl Play {
    pub fn of(game: &Game) -> Self {
        if game.closing.is_some() { return Play::Closing }
        if let Some((step, _)) = game.starting { return match step { Step::Server => Play::StartingServer, Step::Game => Play::StartingGame } }
        if game.running { return if !game.ready { Play::Waiting } else if game.stale { Play::Stale } else { Play::Playing } }
        if game.outside { return Play::Outside }
        if game.preparing { return Play::Preparing }
        match &game.readiness {
            None => Play::Checking,
            Some(Readiness::Ready) => Play::Ready,
            Some(Readiness::GameProblem(_)) => Play::SetUp,
            Some(Readiness::ComponentProblem(_)) => Play::Repair,
            Some(Readiness::ValidationProblem(_)) => Play::Retry,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Play::Checking => "CHECKING…", Play::Preparing => "PREPARING…", Play::SetUp => "SET UP", Play::Repair => "REPAIR", Play::Retry => "RETRY", Play::Ready => "PLAY",
            Play::StartingServer | Play::StartingGame | Play::Waiting => "STARTING…", Play::Playing | Play::Stale | Play::Outside => "PLAYING",
            Play::Closing => "CLOSING…",
        }
    }
    /// What a click sends; `None` draws the button disabled.
    pub fn action(self) -> Option<Message> {
        match self {
            Play::SetUp => Some(Message::SetUp), Play::Repair => Some(Message::RepairCheck), Play::Retry => Some(Message::Recheck),
            Play::Ready => Some(Message::Play), _ => None,
        }
    }
    /// The game is on its way up or down for a time nobody can tell: its line is shown on a waiting bar.
    pub fn waiting(self) -> bool { matches!(self, Play::Preparing | Play::StartingServer | Play::StartingGame | Play::Waiting | Play::Closing) }
    pub fn status(self) -> &'static str {
        match self {
            Play::Checking => "Checking your game and YO3 Revival's files…",
            Play::Preparing => "Preparing the new cards for your game…",
            Play::SetUp => "We can't find your game.",
            Play::Repair => "Some of YO3 Revival's files need repair.",
            Play::Retry => "The last check didn't finish.",
            Play::Ready => "",
            Play::StartingServer => "Starting your server…",
            Play::StartingGame => "Starting the game…",
            Play::Waiting => "Waiting for the game's window…",
            Play::Playing => "The game is running.",
            Play::Stale => "The server changed its cards. Restart the game to see them.",
            Play::Outside => "The game is open (started without the launcher).",
            Play::Closing => "Closing the game…",
        }
    }
    /// Starting states, where Cancel appears after `CANCEL_AFTER`.
    pub fn cancellable(self) -> bool { matches!(self, Play::StartingServer | Play::StartingGame | Play::Waiting) }

    /// While the game is starting, open or closing, the big button on either tab follows it: CLOSE GAME while it is
    /// open, CANCEL once a start has hung for `CANCEL_AFTER`, else a disabled label. `None`: the game isn't busy.
    pub fn busy(self, launching_since: Option<Instant>) -> Option<Busy> {
        let hung = launching_since.is_some_and(|since| since.elapsed() >= CANCEL_AFTER);
        let button = |label, action, line| Some(Busy { label, action, line });
        match self {
            _ if self.cancellable() && hung => button("CANCEL", Some(BusyAction::Cancel), "This is taking longer than usual."),
            Play::Playing | Play::Waiting => button("CLOSE GAME", Some(BusyAction::Close), self.status()),
            Play::Stale => button("RESTART THE GAME", Some(BusyAction::Restart), self.status()),
            // Preparing too: a Play on either tab would have the helper build the same files at the same time.
            Play::Preparing | Play::StartingServer | Play::StartingGame | Play::Outside | Play::Closing => button(self.label(), None, self.status()),
            _ => None,
        }
    }
}

/// What the big button does while the game is busy.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BusyAction { Close, Cancel, Restart }

/// The big button while the game is busy: its label, what it does (none: disabled) and the line above it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Busy { pub label: &'static str, pub action: Option<BusyAction>, pub line: &'static str }

/// One plain sentence, with the technical text behind Details and one action: its own (Retry, Fix…) or Report.
#[derive(Clone, Debug)]
pub struct Notice { pub summary: String, pub details: Option<String>, pub open: bool, pub action: Option<(&'static str, Message)>,
    /// Not a problem (a backup put back): no Report, no Help.
    pub good: bool,
    /// Shown on both tabs, not only your own server's panel: a game opened directly may have played either.
    pub everywhere: bool,
    /// A player's own slip (a wrong password, a used invite code): nothing to report.
    pub plain: bool,
    /// Its id in the bell's list (`notifications::Entry::id`, also when it came); 0 until it is there.
    pub id: i64,
    /// Dismissed from the bell at this time: it slides out (`yo3_skin::leaving`), then goes.
    pub leaving: Option<Instant> }

impl Notice {
    pub fn good(summary: impl Into<String>) -> Self { Self { summary: summary.into(), details: None, open: false, action: None, good: true, everywhere: false, plain: false, id: 0, leaving: None } }
    pub fn problem(summary: impl Into<String>, action: Option<(&'static str, Message)>) -> Self { Self { summary: summary.into(), details: None, open: false, action, good: false, everywhere: false, plain: false, id: 0, leaving: None } }
    /// A saved notification, as the bell shows it after a restart (what it could do went with the launcher that raised it).
    pub fn saved(entry: notifications::Entry) -> Self {
        Self { details: entry.details, good: entry.good, plain: entry.plain, everywhere: true, id: entry.id, ..Self::problem(entry.summary, None) }
    }
    /// What is saved of it.
    pub fn entry(&self) -> notifications::Entry {
        notifications::Entry { id: self.id, summary: self.summary.clone(), details: self.details.clone(), good: self.good, plain: self.plain }
    }
    /// The same notification as `other`: the same sentence and details.
    fn same(&self, other: &Notice) -> bool { self.summary == other.summary && self.details == other.details }
    /// A game opened directly couldn't play (#33): said once, on whichever tab is open.
    pub fn direct(problem: &DirectProblem) -> Self { Self { details: Some(problem.reason.clone()), everywhere: true, ..Self::problem(problem.summary(), None) } }
    /// Another program's `winmm.dll` runs inside the game (#65): said at each Play, in the bell, without stopping it.
    pub fn foreign_winmm(file: &std::path::Path) -> Self {
        Self { details: Some(format!("{}\nWindows loads this file into the game every time it starts. It isn't a YO3 Revival file: if it came \
            with another mod or a game folder copied from another PC, move it out of the game folder while you play with YO3 Revival.", file.display())), everywhere: true,
            ..Self::problem("Another program's file in your game folder runs inside the game beside YO3 Revival and can break it, \
                for example by disconnecting you in the shop.", None) }
    }
    /// The notice for the game folder in `settings`, if another program's `winmm.dll` is there.
    pub fn foreign_winmm_in(settings: &yo3_desktop::Settings) -> Option<Self> {
        yo3_desktop::direct::foreign_winmm(std::path::Path::new(&settings.game_dir)).map(|file| Self::foreign_winmm(&file))
    }
}

/// A banlist choice: the value saved for the server, the name shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Banlist { pub value: String, pub name: String }
impl std::fmt::Display for Banlist { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.name) } }

#[derive(Clone, Debug)]
pub struct Live { running: bool, ready: bool, stale: bool, outside: bool, failure: Option<String>, direct: Option<DirectProblem>, held: Option<yo3_desktop::foreign::Held>,
    games: Vec<yo3_desktop::games::GameInfo>, extra_failures: Vec<String> }

#[derive(Clone, Debug)]
pub enum Message {
    Tab(Tab),
    Play,
    ServerStarted(Result<(), String>),
    Started(Result<bool, String>),
    /// Multiplayer's Play: whether the sign-in's session still plays.
    SessionChecked(Result<yo3_tunnel::Token, yo3_desktop::multiplayer::Problem>),
    Cancel,
    Cancelled(Result<(), String>),
    /// Set up direct start in a protected game folder (asks for permission once).
    CloseGame,
    /// Restart the game (the server changed its card profile): closes it, and plays again once it is gone.
    RestartGame,
    GameClosed(Result<(), String>),
    /// Play as…'s game started, or why not (#64).
    ExtraStarted(Result<(), String>),
    /// An extra game that ignored its Close, to force (its id).
    ForceClose(u64),
    /// The grace period after the game exited is over (its generation).
    GraceOver(u64),
    /// Handled by the window: the "Open to LAN" part of Your own server (`host`).
    Friends(crate::host::Message),
    ServerStopped(Result<(), String>),
    /// Manage your server: its dashboard opens in the browser.
    Manage,
    Managed(Result<(), String>),
    /// The problem reports the helper sent (ID, server), read when a game started (`false`: only noted) or ended
    /// (`true`: a new one goes in the bell, so the player knows a report went and where).
    Reports(Result<Vec<(String, String)>, String>, bool),
    Banlists(Vec<(u32, String)>),
    /// Reads your own server's banlists and its choice again: its dashboard, or its start, may have changed them.
    ReadBanlist,
    /// Your own server's banlist (`Backend::banlist`), or why it can't be read.
    BanlistRead(Result<String, String>),
    Tick,
    Polled(Result<Live, String>),
    Recheck,
    /// The REPAIR button: checks the files again first, and asks for the repair only if they still need it.
    RepairCheck,
    Checked(Readiness, Option<String>),
    /// The added cards' game files were built (`Backend::prepare_added_cards`).
    Prepared(Result<(), String>),
    FingerprintSaved(Result<(), String>),
    /// Handled by the window: open setup at the Game step (Set up, or the missing-game banner's Fix).
    SetUp,
    /// Handled by the window: explain the repair.
    Repair,
    /// Handled by the window: list the server's backups to restore one.
    Restore,
    RestoreBackup(Backup),
    Restored(Result<(), String>),
    ToggleDetails,
    Dismiss,
    /// A direct start's problem was shown, and forgotten.
    DirectShown,
    /// The title bar's bell: open or close the notifications.
    Bell(bool),
    /// A notification's Details in the bell (its id).
    InboxDetails(i64),
    /// Dismiss a notification from the bell (its id): it slides out, then goes, from the saved list too.
    InboxDismiss(i64),
    /// The bell's Clear all.
    InboxClear,
    /// The notifications saved before this start, read from `launcher.db`.
    Saved(Vec<notifications::Entry>),
    /// A frame while a dismissed notification slides out.
    Frame(Instant),
    /// The funding goals already celebrated, read from `launcher.db`.
    Funded(std::collections::BTreeSet<String>),
    Multi(multi::Message),
    /// Handled by the window: a server needs a newer launcher (What's new when the update is known, else the releases page).
    Releases,
    /// Handled by the window: the What's new dialog of the update (#32).
    WhatsNew,
    /// Handled by the window: restart into the downloaded update (#32).
    RestartToInstall,
    /// Handled by the window: Settings at a section.
    Settings(crate::settings::Section),
    /// Handled by the window: another program's file or provider stopped the start before the game ran (#68), with what
    /// was found; the dialog offers Move it aside and Continue anyway.
    Foreign(yo3_desktop::foreign::Held),
    /// Handled by the window: Report a problem with this error's text.
    Report(String),
    /// Handled by the window: Help at a topic.
    Help(&'static str),
    /// Handled by the window.
    Copy(String),
    /// The project's news for the Singleplayer tab, fetched (or the cached or built-in lines).
    News(Vec<yo3_tunnel::News>),
    /// Handled by the window: a link in the Information panel (opened only if it is `https`).
    Link(String),
}

#[derive(Default)]
pub struct State {
    pub tab: Tab,
    pub game: Game,
    banlists: Vec<(u32, String)>,
    /// Your own server's banlist as it says (`None` until read, or when it can't be).
    pub banlist: Option<String>,
    notice: Option<Notice>,
    polling: bool,
    /// Your server's dashboard is opening (its server may be starting first).
    managing: bool,
    /// Bumped by each Play and each game exit: only the latest grace period may stop your server.
    grace: u64,
    /// Cancel was asked for while a start job was still running; its result is cleaned up when it arrives.
    cancelled: bool,
    /// A Play's start chain (server, session check, game) has a job in flight whose result has not arrived yet.
    start_pending: bool,
    /// Restart the game was pressed: once the game is gone and the check passed, Play starts it again.
    restart_when_ready: bool,
    /// REPAIR was pressed: once the check answers, the repair dialog opens only if the files still need it.
    repair_after_check: bool,
    /// When the Play that is now waiting for the game's window was pressed.
    waiting_since: Option<Instant>,
    /// The Multiplayer tab (#30).
    pub multi: multi::State,
    /// The last Play couldn't set up direct start: the game folder needs permission once (Settings → Game).
    pub direct_permission: bool,
    /// The Multiplayer server the last Play was for, so its Allow sets direct start up for it (None: Singleplayer).
    allow_for: Option<yo3_desktop::multiplayer::Server>,
    /// A downloaded, checked update (its version): the ribbon above PLAY (#32). Set by the window.
    pub update_ready: Option<String>,
    /// The notifications behind the title bar's bell, newest first: notices about both tabs (a game opened directly that
    /// couldn't play, an update that didn't install, a permission to give), every toast shown, and those saved before.
    pub inbox: Vec<Notice>,
    /// How many came since the bell was last opened (toasts were seen as they came, so they don't count).
    pub unread: usize,
    /// Where the bell's list is saved (`launcher.db`); None in tests.
    pub store: Option<yo3_desktop::store::Store>,
    clock: notifications::Clock,
    /// The toast just dismissed, sliding out, and since when.
    leaving_toast: Option<(Notice, Instant)>,
    pub bell_open: bool,
    /// The problem reports' IDs known already, so only a game's new one is told.
    reports_known: std::collections::HashSet<String>,
    /// The Information panel's entries on each tab, parsed when they change.
    info_single: crate::info::Info,
    info_multi: crate::info::Info,
    /// The funding goals celebrated already (None until read from `launcher.db`: nothing shines before).
    funded: Option<std::collections::BTreeSet<String>>,
}

impl State {
    /// Direct start is set up in the protected game folder (Settings' tick): Settings stops saying it needs permission.
    pub fn permission_granted(&mut self) { self.direct_permission = false }

    /// Reads the problem reports the helper sent, for [`Message::Reports`].
    fn read_reports(ctx: &Ctx, tell: bool) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        crate::app::job(move || Ok(backend.recent_reports()), move |r| Message::Reports(r, tell))
    }

    /// A notice for the bell (one about both tabs), or for your own server's panel.
    fn tell(&mut self, notice: Notice) {
        if notice.everywhere { let unread = !self.bell_open; self.record(notice, unread) } else { self.notice = Some(notice) }
    }

    /// Puts `notice` at the top of the bell's list and saves it (`unread`: counted on the bell). The same one told again
    /// moves up with its new time instead of showing twice.
    pub fn record(&mut self, mut notice: Notice, unread: bool) {
        let gone: Vec<i64> = self.inbox.iter().filter(|n| n.same(&notice)).map(|n| n.id).collect();
        self.inbox.retain(|n| !n.same(&notice));
        notice.id = self.clock.next(notifications::now_ms());
        (notice.open, notice.leaving, notice.everywhere) = (false, None, true);
        let entry = notice.entry();
        self.inbox.insert(0, notice);
        let dropped: Vec<i64> = self.inbox.drain(self.inbox.len().min(notifications::KEEP)..).map(|n| n.id).collect();
        if unread { self.unread += 1 }
        if let Some(store) = &self.store {
            store.spawn(move |db| { db.remove_notifications(&gone)?; db.remove_notifications(&dropped)?; db.add_notification(&entry) });
        }
    }

    /// The toast on screen now, as the bell keeps it.
    pub fn shown(&self) -> Option<&Notice> { self.notice.as_ref() }

    /// Something is sliding out, so the window draws each frame.
    pub fn animating(&self) -> bool { self.leaving_toast.is_some() || self.inbox.iter().any(|n| n.leaving.is_some()) }

    /// Notifications that have finished sliding out go.
    fn frame(&mut self, now: Instant) {
        let done = |since: Instant| now.saturating_duration_since(since) >= yo3_skin::LEAVE;
        if self.leaving_toast.as_ref().is_some_and(|(_, since)| done(*since)) { self.leaving_toast = None }
        self.inbox.retain(|n| !n.leaving.is_some_and(done));
    }

    /// Multiplayer's Play, once its sign-in is known to play: the game on the selected server.
    fn play_multiplayer(&mut self, ctx: &mut Ctx, session: yo3_tunnel::Token) -> Task<Message> {
        let (Some(backend), Some((server, signed))) = (ctx.backend.clone(), self.multi.session()) else { self.game.starting = None; return Task::none() };
        let settings = ctx.settings.clone();
        let played = self.multi.played(ctx).map(Message::Multi);
        self.allow_for = Some(server.clone());
        let clean_game = self.multi.clean_game(&server);
        let user = signed.user.clone();
        let start = job(move || backend.play_signed_in(&settings, &server, &user, &session, clean_game), Message::Started);
        Task::batch([played, start])
    }

    pub fn update(&mut self, message: Message, ctx: &mut Ctx) -> Task<Message> {
        let task = self.update_inner(message, ctx);
        self.lift_multi_notices();
        let server_news: Vec<_> = self.multi.news().into_iter().map(|(title, body)| yo3_tunnel::News { title, body }).collect();
        self.info_multi.show(&server_news);
        self.celebrate_goals();
        task
    }

    /// A funding goal the news shows met for the first time shines once; one no longer met is forgotten, so it
    /// shines again when met again (next month's costs). `launcher.db` remembers which.
    fn celebrate_goals(&mut self) {
        let Some(funded) = &mut self.funded else { return };
        let (mut met, mut unmet) = (vec![], vec![]);
        for info in [&mut self.info_single, &mut self.info_multi] {
            for (key, is_met) in info.goals() {
                if is_met && !funded.contains(&key) {
                    info.celebrate(key.clone());
                    funded.insert(key.clone());
                    met.push(key);
                } else if !is_met && funded.remove(&key) {
                    unmet.push(key);
                }
            }
        }
        if !(met.is_empty() && unmet.is_empty()) && let Some(store) = &self.store {
            store.spawn(move |db| db.save_funded(&met, &unmet));
        }
    }

    /// The project's news for the Singleplayer tab: the built-in lines now, then the signed file from GitHub (or the
    /// last good copy) when it comes.
    pub fn load_news(&mut self, ctx: &Ctx) -> Task<Message> {
        self.info_single.show(&yo3_desktop::news::built_in());
        let root = ctx.root.clone();
        Task::perform(async move { yo3_desktop::news::latest(&root).await }, Message::News)
    }

    /// The Multiplayer tab's problem or result becomes the screen's toast, as every other notice: what went wrong never
    /// sits as a line in the server panel (where a long form would hide it).
    fn lift_multi_notices(&mut self) {
        if let Some((problem, action)) = self.multi.take_problem() {
            let action = action.map(|(label, m)| (label, Message::Multi(m)));
            self.notice = Some(Notice { plain: action.is_none(), ..Notice::problem(problem, action) });
        }
        if let Some(note) = self.multi.take_note() { self.notice = Some(Notice::good(note)) }
        if let Some(trouble) = self.multi.take_trouble() { self.notice = Some(Notice { plain: true, ..Notice::problem(trouble, None) }) }
    }

    fn update_inner(&mut self, message: Message, ctx: &mut Ctx) -> Task<Message> {
        match message {
            Message::Tab(tab) => {
                self.tab = tab;
                if tab == Tab::Multi { return self.multi.load(ctx).map(Message::Multi) }
            }
            Message::Multi(multi::Message::Play) => {
                let busy = self.game.running || self.game.starting.is_some() || self.game.outside;
                let (Some(_), Some((server, signed)), false) = (ctx.backend.clone(), self.multi.session(), busy) else { return Task::none() };
                self.cancelled = false;
                self.start_pending = true;
                self.game.starting = Some((Step::Game, Instant::now()));
                self.notice = None;
                // The session to play on, known to play before the game starts: a device that stays signed in gets a
                // fresh one; a plain sign-in's own is checked (a kick, a ban or a newer sign-in elsewhere ends it, and
                // the game would only say it has no connection).
                return Task::perform(async move {
                    use yo3_desktop::multiplayer as mp;
                    match &signed.device_token {
                        Some(token) => mp::resume(&server, token).await.map(|resumed| resumed.session),
                        None => mp::session_alive(&server, &signed.session).await.map(|()| signed.session),
                    }
                }, Message::SessionChecked);
            }
            Message::SessionChecked(result) => {
                if self.cancelled { self.start_pending = false; return self.clean_up(ctx) }
                match result {
                    Ok(session) => return self.play_multiplayer(ctx, session),
                    Err(problem) => { self.start_pending = false; self.game.starting = None; self.multi.play_refused(problem); }
                }
            }
            Message::Multi(multi::Message::Remedy(yo3_desktop::multiplayer::Remedy::Update)) => return Task::done(Message::Releases),
            Message::Multi(multi::Message::CloseGame) => return self.update(Message::CloseGame, ctx),
            Message::Multi(multi::Message::RestartGame) => return self.update(Message::RestartGame, ctx),
            // Play as… (#64): another game as the other account, started once its sign-in is known.
            Message::Multi(multi::Message::PlayAsStart(server, signed)) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                let clean_game = self.multi.clean_game(&server);
                return job(move || {
                    // Asked once more at the start, so a host who just turned the clean-game policy on is heard.
                    let clean_game = match tokio::runtime::Builder::new_current_thread().enable_all().build().map(|rt| rt.block_on(yo3_desktop::multiplayer::status(&server))) {
                        Ok(yo3_desktop::multiplayer::Status::Online { clean_game, .. }) => clean_game,
                        _ => clean_game,
                    };
                    backend.play_extra(&settings, &server, &signed.user, &signed.session, clean_game)
                }, Message::ExtraStarted);
            }
            Message::Multi(multi::Message::CloseGameId(id)) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let ask = job(move || backend.close_game(id), Message::GameClosed);
                let force = Task::perform(tokio::time::sleep(singleplayer::CLOSE_TIMEOUT), move |()| Message::ForceClose(id));
                return Task::batch([ask, force]);
            }
            Message::ForceClose(id) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                return job(move || { if backend.games().iter().any(|g| g.id == id) { backend.force_close_game(&settings, id)? } Ok(()) }, Message::GameClosed);
            }
            Message::ExtraStarted(result) => {
                let _ = self.multi.update(multi::Message::StartDone, ctx);
                if let Err(error) = result { self.fail(ctx, error) }
            }
            Message::Multi(multi::Message::Cancel) => return self.update(Message::Cancel, ctx),
            Message::Multi(multi::Message::Copy(text)) => {
                let task = self.multi.update(multi::Message::Copy(text.clone()), ctx).map(Message::Multi);
                return Task::batch([task, Task::done(Message::Copy(text))]);
            }
            Message::Multi(message) => return self.multi.update(message, ctx).map(Message::Multi),
            Message::Releases | Message::WhatsNew | Message::RestartToInstall => {}
            Message::Play => {
                if Play::of(&self.game) != Play::Ready { return Task::none() }
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.grace += 1;
                self.cancelled = false;
                self.start_pending = true;
                self.game.starting = Some((Step::Server, Instant::now()));
                self.notice = None;
                self.allow_for = None;
                // Your own server first (reused when it is still running from the last game).
                return job(move || backend.start_server(&settings).map(|_| ()), Message::ServerStarted);
            }
            Message::ServerStarted(result) => {
                if self.cancelled { self.start_pending = false; return self.clean_up(ctx) }
                match result {
                    Ok(()) => {
                        let Some(backend) = ctx.backend.clone() else { return Task::none() };
                        let settings = ctx.settings.clone();
                        let since = self.game.launching().unwrap_or_else(Instant::now);
                        self.game.starting = Some((Step::Game, since));
                        return job(move || {
                            // Opening yo3.exe without the launcher keeps working with your own server, when setup chose it.
                            let needs_permission = settings.direct_start && match backend.auto_direct(&settings) {
                                yo3_desktop::direct::AutoDirect::Ready => false,
                                yo3_desktop::direct::AutoDirect::NeedsPermission => true,
                                yo3_desktop::direct::AutoDirect::Skipped(why) => { backend.diagnostics.warn(&format!("Direct start not set up: {why}")); false }
                            };
                            backend.play(&settings, &settings.local_account)?;
                            Ok(needs_permission)
                        }, Message::Started);
                    }
                    Err(error) => {
                        self.start_pending = false;
                        self.game.starting = None;
                        let damaged = singleplayer::damaged_database(&error);
                        self.fail(ctx, error);
                        if damaged && let Some(notice) = &mut self.notice {
                            notice.summary = "Your singleplayer data couldn't be opened. A backup from an earlier start can replace it.".into();
                            notice.action = Some(("Restore a backup", Message::Restore));
                        }
                        return self.check(ctx);
                    }
                }
            }
            Message::Started(result) => {
                self.start_pending = false;
                // A game that appears after Cancel is closed here, whatever Cancel's own clean-up found.
                if self.cancelled { return self.clean_up(ctx) }
                let since = self.game.launching();
                self.game.starting = None;
                // What the notice said about the game (it was already running, it failed) is over once a start settles.
                self.clear_game_notice();
                match result {
                    Ok(needs_permission) => {
                        self.game.running = true;
                        self.game.ready = false;
                        // Waiting for the window keeps the Play's start time, for Cancel.
                        self.waiting_since = since;
                        // Not said: Settings → Game shows it beside its tick, which asks for the permission (no notice
                        // at every Play, the player's request).
                        self.direct_permission = needs_permission;
                    }
                    Err(error) => {
                        self.fail(ctx, error);
                        // The game never got to say what else runs in it (#68): the old file in its folder is the first suspect.
                        if let Some(notice) = Notice::foreign_winmm_in(&ctx.settings) { self.tell(notice) }
                        self.start_grace(); return Task::batch([self.check(ctx), self.grace_timer()])
                    }
                }
            }
            Message::Cancel => {
                self.cancelled = true;
                if let Some(backend) = &ctx.backend { backend.cancel_server_start() }
                return self.clean_up(ctx);
            }
            Message::Cancelled(result) => {
                // The start is still in flight: its result will clean up again; until then Play stays unavailable.
                if self.start_pending { if let Err(error) = result { self.fail(ctx, error) } return Task::none() }
                self.game = Game { readiness: self.game.readiness.clone(), ..Game::default() };
                self.waiting_since = None;
                self.cancelled = false;
                if let Err(error) = result { self.fail(ctx, error) }
                return self.check(ctx);
            }
            Message::CloseGame => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                self.game.closing = Some(Instant::now());
                return job(move || backend.stop_game(), Message::GameClosed);
            }
            Message::RestartGame => {
                self.restart_when_ready = true;
                return self.update(Message::CloseGame, ctx);
            }
            Message::GameClosed(result) => if let Err(error) = result { self.fail(ctx, error) },
            Message::GraceOver(generation) => {
                if generation != self.grace || self.game.running || self.game.starting.is_some() || self.game.outside { return Task::none() }
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                // A server open to friends keeps running for them.
                return job(move || backend.stop_idle_server(&settings), Message::ServerStopped);
            }
            Message::ServerStopped(result) => if let Err(error) = result { self.fail(ctx, error) },
            Message::Manage => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                if self.managing { return Task::none() }
                let settings = ctx.settings.clone();
                self.managing = true;
                return job(move || crate::external::open_private(&backend.dashboard_link(&settings)?), Message::Managed);
            }
            Message::Managed(result) => {
                self.managing = false;
                if let Err(error) = result { self.fail(ctx, error) }
            }
            Message::Banlists(list) => { self.banlists = list; return self.read_banlist(ctx) }
            Message::ReadBanlist => return self.load_banlists(ctx),
            Message::BanlistRead(read) => self.banlist = read.ok(),
            Message::News(news) => self.info_single.show(&news),
            Message::Tick => {
                if self.game.preparing && let Some(backend) = &ctx.backend { self.game.preparing_line = backend.preparing_line() }
                // Close game that the game ignored: force it.
                if let Some(since) = self.game.closing && since.elapsed() >= singleplayer::CLOSE_TIMEOUT && let Some(backend) = ctx.backend.clone() {
                    let settings = ctx.settings.clone();
                    self.game.closing = Some(Instant::now());
                    return job(move || backend.force_stop_game(&settings), Message::GameClosed);
                }
                if self.polling || self.game.starting.is_some() { return Task::none() }
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.polling = true;
                return job(move || Ok(Live { running: backend.game_running(), ready: backend.game_ready(), stale: backend.game_profile_stale(),
                    outside: backend.game_open_elsewhere(&settings), failure: backend.game_failure(), direct: backend.direct_problem(), held: backend.take_held(),
                    games: backend.games(), extra_failures: backend.take_extra_failures() }), Message::Polled);
            }
            Message::Polled(result) => {
                self.polling = false;
                let Ok(live) = result else { return Task::none() };
                // The games Play as… started (#64): listed, counted for the update and the window's close, and said once if one failed.
                self.game.extras = live.games.iter().filter(|g| !g.is_main()).count();
                let _ = self.multi.update(multi::Message::Games(live.games.clone()), ctx);
                for failure in live.extra_failures.iter().cloned() { self.fail(ctx, failure) }
                if self.game.starting.is_some() { return Task::none() }
                let ended = self.game.running && !live.running;
                let started = !self.game.running && live.running;
                if live.running != self.game.running { self.clear_game_notice() }
                self.game.running = live.running;
                self.game.ready = live.ready;
                self.game.stale = live.running && live.stale;
                self.game.outside = live.outside;
                if live.ready { self.waiting_since = None }
                // A game opened directly that couldn't play (#33): said once, after it closed.
                if let Some(problem) = live.direct && !live.outside && !live.running && let Some(backend) = ctx.backend.clone() {
                    self.tell(Notice::direct(&problem));
                    return job(move || { backend.clear_direct_problem(&problem); Ok(()) }, |_: Result<(), String>| Message::DirectShown);
                }
                if ended {
                    // Closed or cancelled by the player: its forced exit status is not a failure (a game that fell over alone is).
                    let asked = self.game.closing.is_some() || self.cancelled;
                    self.game.closing = None;
                    self.waiting_since = None;
                    // Another program's file or provider stopped the start (#68): the window says so in its dialog.
                    let held = live.held.map(|held| Task::done(Message::Foreign(held)));
                    if let Some(failure) = live.failure.filter(|_| !asked) {
                        self.fail(ctx, failure);
                        if !self.game.ready && let Some(notice) = Notice::foreign_winmm_in(&ctx.settings) { self.tell(notice) }
                    }
                    // Your server waits a little, so a quick relaunch reuses it; the game folder may have changed
                    // while it ran (an update, an antivirus), so check again for the next Play.
                    self.start_grace();
                    let reports = Self::read_reports(ctx, true);
                    return Task::batch([self.check(ctx), self.grace_timer(), reports].into_iter().chain(held));
                }
                if started { return Self::read_reports(ctx, false) }
            }
            Message::Reports(Ok(reports), tell) => {
                for (id, server) in reports {
                    if self.reports_known.insert(id.clone()) && tell {
                        // The helper sent it by itself after the game broke: say so, where it went, and offer a report.
                        let to = self.multi.server_named_at(&server).unwrap_or(server);
                        self.tell(Notice { everywhere: true, action: Some(("Report a problem", Message::Report(String::new()))),
                            ..Notice::good(format!("The game broke, so its logs were sent to {to} (problem report {id}): its host can read them.")) });
                    }
                }
            }
            Message::Reports(Err(_), _) => {}
            Message::Recheck => return self.check(ctx),
            Message::RepairCheck => { self.repair_after_check = true; return self.check(ctx) }
            Message::Checked(readiness, fingerprint) => {
                self.game.readiness = Some(readiness);
                let prepare = self.prepare_cards(ctx);
                // Live on Windows 11: a file put back by hand left REPAIR on the button until a restart.
                if std::mem::take(&mut self.repair_after_check) && matches!(self.game.readiness, Some(Readiness::ComponentProblem(_))) {
                    return Task::done(Message::Repair);
                }
                // A restart (the server changed its cards): the game is gone and the check passed, so it starts again.
                if self.restart_when_ready && !self.game.running && matches!(self.game.readiness, Some(Readiness::Ready)) {
                    self.restart_when_ready = false;
                    return Task::batch([prepare, self.play_again(ctx)]);
                }
                // The full check passed for a changed game: remember it, so the next start is quick again.
                if let (Some(fingerprint), Some(store)) = (fingerprint, ctx.store.clone()) && fingerprint != ctx.settings.game_fingerprint {
                    ctx.settings.game_fingerprint = fingerprint.clone();
                    let settings = ctx.settings.clone();
                    return Task::batch([prepare, Task::perform(async move { store.run(move |db| db.save_settings(&settings)).await.map_err(|e| format!("{e:#}")) }, Message::FingerprintSaved)]);
                }
                return prepare;
            }
            Message::Prepared(result) => {
                self.game.preparing = false;
                self.game.preparing_line = None;
                // The helper builds them at Play instead: only slower, so it is said in the log, not in a dialog.
                if let (Err(error), Some(backend)) = (result, &ctx.backend) { backend.diagnostics.line(&format!("Added cards not prepared ahead: {error}")) }
            }
            Message::FingerprintSaved(result) => if let Err(error) = result { self.fail(ctx, error) },
            Message::RestoreBackup(backup) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.notice = None;
                return job(move || backend.restore_backup(&settings, &backup), Message::Restored);
            }
            Message::Restored(result) => match result {
                Ok(()) => { self.notice = Some(Notice::good("The backup is back in place. Press PLAY.")); return self.read_banlist(ctx) }
                Err(error) => self.fail(ctx, error),
            },
            Message::ToggleDetails => if let Some(notice) = &mut self.notice { notice.open = !notice.open },
            Message::Dismiss => if let Some(notice) = self.notice.take() { self.leaving_toast = Some((notice, Instant::now())) },
            Message::DirectShown => {}
            Message::Bell(open) => { self.bell_open = open; if open { self.unread = 0 } }
            Message::InboxDetails(id) => if let Some(n) = self.inbox.iter_mut().find(|n| n.id == id) { n.open = !n.open },
            Message::InboxDismiss(id) => if let Some(n) = self.inbox.iter_mut().find(|n| n.id == id && n.leaving.is_none()) {
                n.leaving = Some(Instant::now());
                if let Some(store) = &self.store { store.spawn(move |db| db.remove_notifications(&[id])) }
            },
            Message::InboxClear => {
                let now = Instant::now();
                for n in &mut self.inbox { n.leaving.get_or_insert(now); }
                self.unread = 0;
                if let Some(store) = &self.store { store.spawn(|db| db.clear_notifications()) }
            }
            Message::Saved(entries) => {
                // Told before the saved list came (a problem at startup): kept above it.
                for entry in entries {
                    self.clock.after(entry.id);
                    if !self.inbox.iter().any(|n| n.id == entry.id) { self.inbox.push(Notice::saved(entry)) }
                }
                self.inbox.sort_by_key(|n| std::cmp::Reverse(n.id));
                self.inbox.truncate(notifications::KEEP);
            }
            Message::Frame(now) => self.frame(now),
            Message::Funded(goals) => self.funded = Some(goals),
            Message::SetUp | Message::Repair | Message::Restore | Message::Foreign(_) | Message::Settings(_) | Message::Report(_) | Message::Help(_) | Message::Copy(_) | Message::Link(_) | Message::Friends(_) => {}
        }
        Task::none()
    }

    /// Stops what a cancelled Play started: the game by force, then your server.
    fn clean_up(&mut self, ctx: &Ctx) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        let settings = ctx.settings.clone();
        self.game.closing = Some(Instant::now());
        job(move || {
            backend.force_stop_game(&settings)?;
            backend.stop_idle_server(&settings)?;
            Ok(())
        }, Message::Cancelled)
    }

    /// A notice about the game's state goes when that state changes.
    fn clear_game_notice(&mut self) { self.notice = None }

    fn start_grace(&mut self) { self.grace += 1 }

    /// A good sentence on the main screen (Move it aside worked, #68).
    pub fn good(&mut self, sentence: String) { self.notice = Some(Notice::good(sentence)) }

    /// What Escape does on the main screen: leave a Multiplayer form, like its Back button.
    pub fn escape(&self) -> Option<Message> {
        if self.tab != Tab::Multi { return None }
        self.multi.escape().map(Message::Multi)
    }

    /// Plays again, on the same tab: the player's Continue anyway, or Move it aside (#68), once the dialog is closed.
    pub fn play_again(&mut self, ctx: &mut Ctx) -> Task<Message> {
        if self.allow_for.is_some() { self.update(Message::Multi(multi::Message::Play), ctx) } else { self.update(Message::Play, ctx) }
    }

    fn grace_timer(&self) -> Task<Message> {
        let generation = self.grace;
        Task::perform(tokio::time::sleep(singleplayer::GRACE), move |()| Message::GraceOver(generation))
    }

    /// Checks the game folder and YO3 Revival's own files in the background. When `yo3.exe` is unchanged since the last
    /// full check, only YO3 Revival's own files are looked at again (#28); Play checks the game itself anyway.
    /// After a passed check, the added cards' game files when this version hasn't built them yet (`Play::Preparing`):
    /// not while a game runs or a restart is due (that game's helper has them already).
    fn prepare_cards(&mut self, ctx: &Ctx) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        if self.game.preparing || self.game.running || self.restart_when_ready || !matches!(self.game.readiness, Some(Readiness::Ready))
            || !backend.added_cards_needed(&ctx.settings) { return Task::none() }
        self.game.preparing = true;
        let settings = ctx.settings.clone();
        job(move || backend.prepare_added_cards(&settings), Message::Prepared)
    }

    pub fn check(&mut self, ctx: &Ctx) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        if self.game.running || self.game.starting.is_some() { return Task::none() }
        self.game.readiness = None;
        let settings = ctx.settings.clone();
        Task::perform(async move {
            tokio::task::spawn_blocking(move || {
                if let Some(quick) = backend.quick_readiness(&settings) { return (quick, None) }
                match backend.verify_setup(&settings) {
                    Ok(()) => (Readiness::Ready, yo3_desktop::setup_check::fingerprint(std::path::Path::new(&settings.game_dir)).ok()),
                    Err(error) => (match backend.readiness(&settings) { Readiness::Ready => Readiness::ValidationProblem(format!("{error:#}")), problem => problem }, None),
                }
            }).await.unwrap_or_else(|error| (Readiness::ValidationProblem(error.to_string()), None))
        }, |(readiness, fingerprint)| Message::Checked(readiness, fingerprint))
    }

    /// The names of the banlists your own server has, read in the background (the game's data takes a moment).
    pub fn load_banlists(&self, ctx: &Ctx) -> Task<Message> {
        let (backend, settings) = (ctx.backend.clone(), ctx.settings.clone());
        Task::perform(async move { tokio::task::spawn_blocking(move || match backend {
            Some(backend) => backend.server_banlists(&settings),
            None => yo3_desktop::banlists(std::path::Path::new(&settings.game_dir)),
        }).await.unwrap_or_default() }, Message::Banlists)
    }

    /// Your own server's banlist, asked of it (or of its saved settings while it is stopped).
    pub fn read_banlist(&self, ctx: &Ctx) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        let settings = ctx.settings.clone();
        job(move || backend.banlist(&settings), Message::BanlistRead)
    }

    /// A notice about an update (one that didn't start, or a failed restart), on both tabs, the reason behind Details.
    pub fn update_notice(&mut self, ctx: &Ctx, summary: String, details: String) {
        if let Some(backend) = &ctx.backend { backend.diagnostics.line(&format!("{summary} {details}")) }
        let details = error_presentation::present(&details, Hint::General, &crate::app::masks(ctx)).diagnosis.or(Some(details));
        self.tell(Notice { details, everywhere: true, ..Notice::problem(summary, None) });
    }

    /// Shows one plain sentence for `error`, with the technical text (paths masked) behind Details.
    pub fn fail(&mut self, ctx: &Ctx, error: String) {
        if let Some(backend) = &ctx.backend { backend.diagnostics.error(&error) }
        let hint = match &self.game.readiness {
            Some(Readiness::ComponentProblem(_)) => Hint::Component,
            Some(Readiness::GameProblem(_)) => Hint::GameFolder,
            // A start that finds our own files from another release (Play as…, a game that didn't pass Readiness) says so
            // and offers the same Repair as the main button.
            _ if error_presentation::is_component(&error) => Hint::Component,
            _ => Hint::General,
        };
        let shown = error_presentation::present(&error, hint, &crate::app::masks(ctx));
        let action = match hint { Hint::Component => Some(("Repair", Message::Repair)), Hint::GameFolder => Some(("Fix", Message::SetUp)), Hint::General => None };
        self.notice = Some(Notice { details: shown.diagnosis, ..Notice::problem(shown.summary, action) });
    }

    /// Play started a game, or a game opened without the launcher is up.
    pub fn playing(&self) -> bool { self.game.running || self.game.starting.is_some() || self.game.outside || self.game.extras > 0 }

    /// The banlists to choose from (the server's default first).
    pub fn banlists(&self) -> Vec<Banlist> { banlist_choices(&self.banlists) }

    /// The banlist your own server has now, by name; `None` until it is read. A list gone since is shown as it is saved.
    pub fn chosen_banlist(&self) -> Option<Banlist> {
        let value = self.banlist.clone()?;
        Some(self.banlists().into_iter().find(|c| c.value == value).unwrap_or_else(|| Banlist { name: format!("{value} (not found)"), value }))
    }

    /// Since when Play has been starting or waiting for the game's window, for Cancel.
    pub fn launching_since(&self) -> Option<Instant> { self.game.launching().or(self.waiting_since) }

    /// `shown`: the main screen is what the window shows (no Settings or dialog over it), so the Multiplayer tab's
    /// server list refreshes only while someone can see it.
    pub fn subscription(&self, shown: bool) -> Subscription<Message> {
        let tick = iced::time::every(Duration::from_secs(2)).map(|_| Message::Tick);
        if shown && self.tab == Tab::Multi {
            Subscription::batch([tick, iced::time::every(crate::multi::REFRESH).map(|_| Message::Multi(crate::multi::Message::Refresh))])
        } else { tick }
    }

    /// `friends`: the "Open to LAN" part of Your own server (the window's `host`).
    pub fn view<'a>(&'a self, ctx: &'a Ctx, friends: Element<'a, Message>) -> Element<'a, Message> {
        let playing = self.playing();
        let busy = Play::of(&self.game).busy(self.launching_since());
        let side = match self.tab { Tab::Single => self.singleplayer(friends), Tab::Multi => self.multi.view(busy, self.game.preparing_line.as_deref()).map(Message::Multi) };
        let info = match self.tab { Tab::Single => &self.info_single, Tab::Multi => &self.info_multi };
        let news = info.view().map(|crate::info::Open(url)| Message::Link(url));
        let panels = row![
            container(yo3_skin::panel(Some("Information"), news)).width(Fill).height(Fill),
            container(column![self.ribbon(playing)].spacing(8).push(side)).width(372).height(Fill),
        ].spacing(16).height(Fill);
        let mut page = column![].spacing(10).padding([16, 18]).height(Fill);
        // The game folder moved or was removed since setup: say so plainly, with the fix, instead of a broken button.
        if game_missing(&ctx.settings) {
            page = page.push(container(row![
                container(Space::new().width(10).height(10)).style(|_| dot(color::BAD)),
                text("We can't find your game.").size(15).font(BODY_BOLD).color(color::INK),
                Space::new().width(Fill),
                pill("Fix", Some(Message::SetUp), Kind::Primary, 90, 32),
            ].spacing(10).align_y(Center)).padding([6, 12]).style(|_| container::Style {
                background: Some(color::PANEL_TOP.into()), border: iced::Border { color: color::BAD, width: 1.5, radius: 4.0.into() }, ..container::Style::default() }));
        }
        // Notices float as a toast in the corner (the window lays it out); those about both tabs are behind the bell.
        page.push(panels).into()
    }

    /// Your server's page is being opened (Manage your server, here or in Settings).
    pub fn managing(&self) -> bool { self.managing }

    fn singleplayer<'a>(&'a self, friends: Element<'a, Message>) -> Element<'a, Message> {
        let play = Play::of(&self.game);
        let (label, action, line, kind) = match play.busy(self.launching_since()) {
            Some(busy) => (busy.label, busy.action.map(|a| match a { BusyAction::Close => Message::CloseGame, BusyAction::Cancel => Message::Cancel, BusyAction::Restart => Message::RestartGame }), busy.line,
                if busy.action.is_some() { Kind::Primary } else { Kind::Play }),
            None => (play.label(), play.action(), play.status(), Kind::Play),
        };
        let line = self.game.preparing_line.as_deref().filter(|_| play == Play::Preparing).unwrap_or(line);
        // A start or a close that takes a while shows a waiting bar with its line; other states, the line alone.
        let status: Element<'_, Message> = if play.waiting() { yo3_skin::progress_bar(yo3_skin::Bar::Starting, line, 22.0) } else { text(line).size(14).color(color::INK_SOFT).into() };
        // The banlist is your server's setting, chosen in Settings → Singleplayer or in its dashboard.
        let banlist = text(self.chosen_banlist().map_or_else(|| "…".to_owned(), |b| b.name)).size(15).color(color::INK).width(Fill);
        let manage: Element<'_, Message> = if self.managing { text("Opening your server's page…").size(14).color(color::INK_SOFT).into() } else {
            row![yo3_skin::web_link("Manage your server", Message::Manage, false),
                yo3_skin::help_tip("Opens in your browser, already signed in: players, cards and BP to give, events, codes, backups and the \
                    server's settings. Only this PC can open it. Your server stays on until you close YO3 Revival.")].spacing(8).align_y(Center).into()
        };
        yo3_skin::panel(Some("Your own server"), column![
            text("Duel the NPCs, open packs and build decks. Cards you earn here stay on this PC.").size(15).color(color::INK),
            row![text("Banlist").font(BODY_BOLD).size(15).color(color::INK).width(74), banlist,
                yo3_skin::link("Change", Message::Settings(crate::settings::Section::Singleplayer), false)].align_y(Center),
            friends,
            manage,
            Space::new().height(Fill),
            status,
            pill(label, action, kind, Fill, 70),
        ].spacing(14))
    }

    /// "Update X is ready · Restart to install" above PLAY, on both tabs; while the game runs it says when instead.
    fn ribbon(&self, playing: bool) -> Element<'_, Message> {
        let Some(version) = &self.update_ready else { return Space::new().into() };
        let (line, restart) = yo3_desktop::updates::flow::ribbon(version, playing);
        let mut content = row![
            container(Space::new().width(9).height(9)).style(|_| dot(color::WARN)),
            iced::widget::mouse_area(text(line).size(14).font(BODY_BOLD).color(color::ON_DARK)).on_press(Message::WhatsNew)
                .interaction(iced::mouse::Interaction::Pointer),
        ].spacing(8).align_y(Center);
        if restart { content = content.push(yo3_skin::link("Restart to install", Message::RestartToInstall, true)) }
        container(content).padding([7, 12]).width(Fill).style(|_| container::Style {
            background: Some(iced::Background::Gradient(iced::gradient::Linear::new(0.0).add_stop(0.0, color::STRIP_LOW).add_stop(1.0, color::STRIP_TOP).into())),
            border: iced::Border { color: color::WARN, width: 1.5, radius: 4.0.into() }, ..container::Style::default() }).into()
    }

    /// The notice of the moment as a toast, whichever tab it was raised on: it floats over the corner instead of moving
    /// the panels (the player's request, 2026-11-20).
    pub fn toast(&self) -> Option<Element<'_, Message>> {
        let tone = |n: &Notice| if n.good { yo3_skin::Tone::Good } else { yo3_skin::Tone::Bad };
        if let Some(notice) = &self.notice { return Some(yo3_skin::toast(notice_view(notice, Message::ToggleDetails, Message::Dismiss, None), tone(notice))) }
        // The dismissed one slides out towards its corner (the main screen's toasts sit bottom left).
        let (notice, since) = self.leaving_toast.as_ref()?;
        let card = yo3_skin::toast(notice_view(notice, Message::ToggleDetails, Message::Dismiss, None), tone(notice));
        Some(yo3_skin::leaving(card, yo3_skin::leave_progress(*since, Instant::now()), true, 380))
    }

    /// A good toast's sentence (it goes by itself after a few seconds); a problem, or one with more to read, stays until
    /// dismissed.
    pub fn good_toast(&self) -> Option<&str> { self.notice.as_ref().filter(|n| n.good && n.details.is_none() && !n.open).map(|n| n.summary.as_str()) }

    /// The bell's list: each notice with its links, or a line saying there is nothing.
    pub fn inbox_view(&self) -> Element<'_, Message> {
        let (now, now_ms) = (Instant::now(), notifications::now_ms());
        let mut head = row![text("Notifications").size(16).font(yo3_skin::DISPLAY).color(color::NAVY).width(Fill)].align_y(Center);
        if self.inbox.iter().any(|n| n.leaving.is_none()) { head = head.push(yo3_skin::link("Clear all", Message::InboxClear, false)) }
        let mut list = column![].spacing(8);
        if self.inbox.is_empty() { list = list.push(text("Nothing new.").size(14).color(color::INK_SOFT)) }
        for notice in &self.inbox {
            // A row sliding out keeps a fixed width (the list's, `BELL_ROW`): it moves rather than squeezing.
            let width = if notice.leaving.is_some() { iced::Length::Fixed(BELL_ROW) } else { Fill };
            let line: Element<'_, Message> = container(notice_view(notice, Message::InboxDetails(notice.id), Message::InboxDismiss(notice.id), Some(notifications::when(notice.id, now_ms))))
                .padding([8, 10]).width(width)
                .style(|_| container::Style { background: Some(color::ROW.into()), border: iced::Border { color: color::CHROME_DARK, width: 1.0, radius: 3.0.into() }, ..container::Style::default() }).into();
            list = list.push(match notice.leaving { Some(since) => yo3_skin::leaving(line, yo3_skin::leave_progress(since, now), false, Fill), None => line });
        }
        let body = column![head, iced::widget::scrollable(list).spacing(6).height(iced::Length::Shrink)].spacing(10);
        container(body).padding(12).width(400).max_height(480).style(|_| container::Style {
            background: Some(color::PANEL_TOP.into()), border: iced::Border { color: color::CHROME_EDGE, width: 1.0, radius: 4.0.into() },
            shadow: iced::Shadow { color: iced::Color { a: 0.45, ..iced::Color::BLACK }, offset: iced::Vector::new(0.0, 4.0), blur_radius: 12.0 },
            ..container::Style::default() }).into()
    }
}

/// The width of a row in the bell's list (the list's 400 less its padding and the scrollbar's room).
const BELL_ROW: f32 = 366.0;

/// A notice in the shared look (`notice::view`): `when` it came, in the bell.
fn notice_view(notice: &Notice, details: Message, dismiss: Message, when: Option<String>) -> Element<'_, Message> {
    let problem = !notice.good;
    crate::notice::view(crate::notice::Shown {
        summary: &notice.summary, details: notice.details.as_deref(), open: notice.open, good: notice.good, when,
        action: notice.action.as_ref().map(|(label, action)| (*label, action.clone())),
        report: (problem && !notice.plain).then(|| Message::Report(notice.details.clone().unwrap_or_else(|| notice.summary.clone()))),
        help: problem.then(|| Message::Help(crate::help::topic_for(&notice.summary))),
        toggle: details, dismiss,
        copy: Message::Copy(notifications::copy_text(&notice.summary, notice.details.as_deref(), (notice.id > 0).then_some(notice.id))),
    })
}

/// Setup was finished, but `yo3.exe` isn't where it was.
pub fn game_missing(settings: &yo3_desktop::Settings) -> bool {
    settings.setup_complete && !std::path::Path::new(&settings.game_dir).join("yo3.exe").is_file()
}

/// Revival Season follows the server default. The original lists keep their game IDs.
fn banlist_choices(lists: &[(u32, String)]) -> Vec<Banlist> {
    let mut choices = vec![Banlist { value: String::new(), name: yo3_desktop::DEFAULT_BANLIST.into() }];
    choices.extend(lists.iter().filter(|(_, name)| name != yo3_desktop::DEFAULT_BANLIST).map(|(id, name)| Banlist {
        value: id.to_string(),
        name: if name.trim().eq_ignore_ascii_case("unlimited") { "Unlimited".into() } else { name.clone() },
    }));
    choices
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(readiness: Option<Readiness>) -> Game { Game { readiness, ..Game::default() } }

    #[test]
    fn a_multiplayer_problem_is_the_screens_toast_not_a_line_in_the_panel() {
        let mut ctx = Ctx { root: std::env::temp_dir(), backend: None, store: None, settings: Default::default() };
        let mut home = State { tab: Tab::Multi, ..State::default() };
        let _ = home.update(Message::Multi(multi::Message::Registered(Err(yo3_desktop::multiplayer::Problem::InviteInvalid))), &mut ctx);
        let notice = home.notice.clone().expect("a toast");
        assert!(!notice.good && notice.plain && notice.summary.contains("invite code"), "{notice:?}");
        assert!(home.multi.take_problem().is_none(), "said once, in the toast");
    }
    const ALL: [Play; 13] = [Play::Checking, Play::Preparing, Play::SetUp, Play::Repair, Play::Retry, Play::Ready, Play::StartingServer, Play::StartingGame,
        Play::Waiting, Play::Playing, Play::Stale, Play::Outside, Play::Closing];

    /// Every Play state, from the facts that lead to it (#29's table without the Multiplayer rows, which need #30).
    #[test]
    fn every_play_state_is_reached_from_its_facts() {
        let now = Instant::now();
        let ready = || game(Some(Readiness::Ready));
        let cases: [(Game, Play); 13] = [
            (game(None), Play::Checking),
            (Game { preparing: true, ..ready() }, Play::Preparing),
            (game(Some(Readiness::GameProblem("no yo3.exe".into()))), Play::SetUp),
            (game(Some(Readiness::ComponentProblem("no dll".into()))), Play::Repair),
            (game(Some(Readiness::ValidationProblem("timeout".into()))), Play::Retry),
            (ready(), Play::Ready),
            (Game { starting: Some((Step::Server, now)), ..ready() }, Play::StartingServer),
            (Game { starting: Some((Step::Game, now)), ..ready() }, Play::StartingGame),
            (Game { running: true, ..ready() }, Play::Waiting),
            (Game { running: true, ready: true, ..ready() }, Play::Playing),
            (Game { running: true, ready: true, stale: true, ..ready() }, Play::Stale),
            (Game { outside: true, ..ready() }, Play::Outside),
            (Game { running: true, ready: true, closing: Some(now), ..ready() }, Play::Closing),
        ];
        let reached: Vec<Play> = cases.iter().map(|(facts, expected)| { assert_eq!(Play::of(facts), *expected, "{facts:?}"); *expected }).collect();
        assert_eq!(reached, ALL, "every state has a case");
    }

    #[test]
    fn only_states_with_a_next_step_are_clickable_and_every_disabled_one_explains_itself() {
        for play in ALL {
            assert_eq!(play.action().is_some(), matches!(play, Play::SetUp | Play::Repair | Play::Retry | Play::Ready), "{play:?}");
            assert!(play == Play::Ready || !play.status().is_empty(), "{play:?} needs a line saying why");
        }
        assert!(ALL.iter().filter(|p| p.cancellable()).eq([Play::StartingServer, Play::StartingGame, Play::Waiting].iter()));
    }

    /// While the game is busy the big button follows it on either tab: CLOSE GAME while it is open, CANCEL once a start
    /// hangs, a disabled label otherwise; never a disabled PLAYING with a small link beside it.
    #[test]
    fn the_big_button_closes_the_game_and_cancels_a_hung_start() {
        let now = Instant::now();
        let long_ago = now.checked_sub(CANCEL_AFTER + Duration::from_secs(1)).unwrap();
        let busy = |play: Play, since| play.busy(since).map(|b| (b.label, b.action));
        assert_eq!(busy(Play::Playing, None), Some(("CLOSE GAME", Some(BusyAction::Close))));
        assert_eq!(busy(Play::Waiting, Some(now)), Some(("CLOSE GAME", Some(BusyAction::Close))));
        assert_eq!(busy(Play::Stale, None), Some(("RESTART THE GAME", Some(BusyAction::Restart))), "the server changed its cards");
        assert_eq!(Play::of(&Game { running: true, ready: false, stale: true, ..game(Some(Readiness::Ready)) }), Play::Waiting, "a game still starting is not offered a restart");
        assert_eq!(busy(Play::Waiting, Some(long_ago)), Some(("CANCEL", Some(BusyAction::Cancel))));
        assert_eq!(busy(Play::StartingGame, Some(now)), Some(("STARTING…", None)));
        assert_eq!(busy(Play::StartingServer, Some(long_ago)), Some(("CANCEL", Some(BusyAction::Cancel))));
        assert_eq!(busy(Play::Outside, None), Some(("PLAYING", None)), "a game opened elsewhere isn't ours to close");
        assert_eq!(busy(Play::Closing, None), Some(("CLOSING…", None)));
        for (play, bar) in [(Play::StartingServer, true), (Play::StartingGame, true), (Play::Waiting, true), (Play::Closing, true), (Play::Ready, false), (Play::Playing, false), (Play::Stale, false), (Play::Repair, false)] {
            assert_eq!(play.waiting(), bar, "{play:?}");
        }
        for idle in [Play::Ready, Play::Checking, Play::SetUp, Play::Repair, Play::Retry] { assert_eq!(busy(idle, None), None) }
    }

    /// The bell's list: a notice told again moves up instead of showing twice; only notices meant for the bell count as
    /// unread; a dismissed one slides out before it goes; Clear all empties it; the saved list joins below what was told
    /// at startup; and a dismissed toast slides out too.
    /// A funding goal met shines once: not again on the next start, and again only once it was unmet in between (next
    /// month's costs). Nothing shines before `launcher.db` says what was celebrated.
    #[test]
    fn a_funding_goal_met_shines_once_and_again_after_it_was_unmet() {
        let mut ctx = crate::app::Ctx { root: std::env::temp_dir(), backend: None, store: None, settings: Default::default() };
        let news = |raised: u32| Message::News(vec![yo3_tunnel::News { title: "Funding".into(),
            body: format!("```progress\nlabel: Server costs\nraised: {raised}\ngoal: 15\nunit: $\n```") }]);
        let key = "Funding|Server costs|$15".to_string();
        let mut state = State::default();
        let _ = state.update(news(15), &mut ctx);
        assert!(state.info_single.shining().is_empty(), "not before the celebrated goals are known");
        let _ = state.update(Message::Funded(Default::default()), &mut ctx);
        assert!(state.info_single.shining().contains(&key), "met, never celebrated: it shines");
        assert!(state.funded.as_ref().unwrap().contains(&key), "and is remembered");

        // The next start: remembered, so it stays still.
        let mut state = State::default();
        let _ = state.update(Message::Funded([key.clone()].into()), &mut ctx);
        let _ = state.update(news(20), &mut ctx);
        assert!(state.info_single.shining().is_empty(), "celebrated already");
        // A new month starts from nothing: forgotten, so meeting it again shines.
        let _ = state.update(news(3), &mut ctx);
        assert!(!state.funded.as_ref().unwrap().contains(&key));
        let _ = state.update(news(15), &mut ctx);
        assert!(state.info_single.shining().contains(&key), "met again");
    }

    #[test]
    fn the_bells_list_keeps_dismisses_clears_and_reloads_notifications() {
        let mut state = State::default();
        let mut ctx = crate::app::Ctx { root: std::env::temp_dir(), backend: None, store: None, settings: Default::default() };
        let problem = |s: &str| Notice { details: Some("why".into()), ..Notice::problem(s, None) };
        state.record(problem("A"), false);
        state.record(Notice::good("B"), true);
        state.record(problem("A"), false);
        assert_eq!(state.inbox.iter().map(|n| n.summary.as_str()).collect::<Vec<_>>(), ["A", "B"], "told again: moved up, once");
        assert_eq!(state.unread, 1, "toasts were seen as they came");
        assert!(state.inbox[0].id > state.inbox[1].id && state.inbox[1].id > 0, "newest first, each with its own id");
        let copy = notifications::copy_text("A", Some("why"), Some(state.inbox[0].id));
        assert!(copy.starts_with("A\n\nwhy\n\n"), "{copy}");

        let (a, b) = (state.inbox[0].id, state.inbox[1].id);
        let _ = state.update(Message::InboxDismiss(a), &mut ctx);
        assert!(state.inbox[0].leaving.is_some() && state.animating(), "it slides out first");
        let start = state.inbox[0].leaving.unwrap();
        let _ = state.update(Message::Frame(start + yo3_skin::LEAVE / 2), &mut ctx);
        assert_eq!(state.inbox.len(), 2, "halfway out: still drawn");
        let _ = state.update(Message::Frame(start + yo3_skin::LEAVE), &mut ctx);
        assert_eq!((state.inbox.len(), state.inbox[0].id, state.animating()), (1, b, false), "then it goes");

        // A problem at startup, then the list saved last time: the new one stays on top, ids carry on after the saved.
        state.record(problem("Startup problem"), true);
        let saved = vec![notifications::Entry { id: 7, summary: "Old".into(), details: None, good: true, plain: false }];
        let _ = state.update(Message::Saved(saved), &mut ctx);
        assert_eq!(state.inbox.last().map(|n| (n.summary.as_str(), n.action.is_none())), Some(("Old", true)), "below, with no action");
        assert_eq!(state.inbox[0].summary, "Startup problem");

        let _ = state.update(Message::InboxClear, &mut ctx);
        assert!(state.inbox.iter().all(|n| n.leaving.is_some()) && state.unread == 0, "Clear all: every one slides out");
        let _ = state.update(Message::Frame(Instant::now() + yo3_skin::LEAVE), &mut ctx);
        assert!(state.inbox.is_empty());

        state.notice = Some(problem("Toast"));
        let _ = state.update(Message::Dismiss, &mut ctx);
        assert!(state.notice.is_none() && state.toast().is_some() && state.animating(), "the toast slides out");
        let _ = state.update(Message::Frame(Instant::now() + yo3_skin::LEAVE), &mut ctx);
        assert!(state.toast().is_none() && !state.animating());
    }

    /// Restart the game (#60): the click closes the game and remembers to play again; Play starts only once the game is gone and
    /// the check passed, and the offer is a state of the running game only.
    #[test]
    fn restart_the_game_plays_again_only_after_the_game_is_gone() {
        let mut state = State::default();
        let mut ctx = crate::app::Ctx { root: std::env::temp_dir(), backend: None, store: None, settings: Default::default() };
        state.game.running = true;
        state.game.ready = true;
        state.game.stale = true;
        let _ = state.update(Message::RestartGame, &mut ctx);
        assert!(state.restart_when_ready);
        // The game is still running when a check passes: nothing starts.
        let _ = state.update(Message::Checked(Readiness::Ready, None), &mut ctx);
        assert!(state.restart_when_ready, "still waiting for the game to close");
        state.game.running = false;
        let _ = state.update(Message::Checked(Readiness::Ready, None), &mut ctx);
        assert!(!state.restart_when_ready, "the game is gone and the check passed: it plays again");
        // A check that found a problem does not play, and keeps waiting.
        state.restart_when_ready = true;
        let _ = state.update(Message::Checked(Readiness::GameProblem("no yo3.exe".into()), None), &mut ctx);
        assert!(state.restart_when_ready);
    }

    #[test]
    fn a_game_open_without_the_launcher_blocks_a_second_one() {
        let outside = Game { outside: true, ..game(Some(Readiness::Ready)) };
        assert_eq!(Play::of(&outside), Play::Outside);
        assert!(Play::of(&outside).action().is_none(), "a second game can't be started");
    }

    #[test]
    fn only_the_latest_grace_period_may_stop_your_server() {
        let mut state = State::default();
        state.start_grace();
        let first = state.grace;
        state.start_grace(); // Play again, or the game exited again
        assert_ne!(first, state.grace);
        let mut ctx = crate::app::Ctx { root: std::env::temp_dir(), backend: None, store: None, settings: Default::default() };
        // An old timer does nothing (and without a backend nothing could be stopped anyway).
        let _ = state.update(Message::GraceOver(first), &mut ctx);
        assert_eq!(state.game, Game::default());
    }

    /// Settings' Fix permission (or the notice's Allow) sets direct start up: the main screen stops asking for permission.
    /// On Windows 11 a Multiplayer server's refused direct start was said only on the Singleplayer panel, while the player
    /// looked at Multiplayer: shown once there, unseen, and gone. A direct start's problem shows on either tab.
    #[test]
    fn a_direct_starts_problem_shows_on_either_tab() {
        let problem = DirectProblem { refusal: "FailedToConnect".into(), reason: "refused".into(), at: "now".into() };
        let mut state = State::default();
        state.tell(Notice::direct(&problem));
        assert!(state.notice.is_none(), "not on your own server's panel: the game opened directly may have played either");
        assert_eq!((state.inbox.len(), state.unread), (1, 1), "behind the bell, counted");
        assert_eq!(state.inbox[0].details.as_deref(), Some("refused"));
        state.tell(Notice::direct(&problem));
        assert_eq!(state.inbox.len(), 1, "the same notice once");
        let _ = state.update(Message::Bell(true), &mut crate::app::Ctx { root: std::env::temp_dir(), backend: None, store: None, settings: Default::default() });
        assert_eq!(state.unread, 0, "opening the bell reads them");
        state.tell(Notice::problem("Your singleplayer data couldn't be opened.", None));
        assert!(state.notice.is_some() && state.inbox.len() == 1, "your own server's notices stay on its panel");
    }

    /// Play as… with the bundle's connection DLL from another release than the launcher (Windows 11): the start's error
    /// said only "Something went wrong"; now it is the repair sentence with the Repair button.
    #[test]
    fn a_start_refused_for_our_files_of_another_release_offers_repair() {
        let ctx = crate::app::Ctx { root: std::env::temp_dir(), backend: None, store: None, settings: Default::default() };
        let mut state = State { game: game(Some(Readiness::Ready)), ..State::default() };
        state.fail(&ctx, "Connection DLL validation failed: C:\\Revival\\yo3-auth.dll: Connection DLL release v0.1.3 does not match application v0.1.4. Repair with files from the same bundle.".into());
        let notice = state.notice.as_ref().expect("said");
        assert_eq!(notice.summary, "Some of YO3 Revival's files need repair.");
        assert!(notice.action.is_some());
    }

    #[test]
    fn a_foreign_loader_warning_is_visible_from_both_tabs_without_blocking_play() {
        for tab in [Tab::Single, Tab::Multi] {
            let mut state = State { tab, game: game(Some(Readiness::Ready)), ..State::default() };
            let file = std::path::Path::new("test-game/winmm.dll");
            state.tell(Notice::foreign_winmm(file));
            assert_eq!(Play::of(&state.game), Play::Ready, "the warning doesn't disable Play");
            assert!(state.notice.is_none(), "the warning belongs in the shared bell");
            assert_eq!((state.inbox.len(), state.unread), (1, 1));
            let notice = &state.inbox[0];
            assert!(notice.everywhere && !notice.good);
            assert!(notice.details.as_ref().unwrap().contains(&file.display().to_string()));
            state.tell(Notice::foreign_winmm(file));
            assert_eq!(state.inbox.len(), 1, "repeated Play keeps one warning");
        }
    }

    /// Another program's file stopped the start (#68): the start simply ends here, with no error sentence of its own; the
    /// window opens its dialog from the message. A start that failed for another reason keeps saying so.
    #[test]
    fn a_start_held_for_what_runs_in_the_game_ends_without_an_error_notice() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap(); // the grace timer
        let _inside = runtime.enter();
        let mut ctx = crate::app::Ctx { root: std::env::temp_dir(), backend: None, store: None, settings: Default::default() };
        let live = |failure: Option<String>, held| Message::Polled(Ok(Live { running: false, ready: false, stale: false, outside: false, failure, direct: None, held, games: vec![], extra_failures: vec![] }));
        let held = yo3_desktop::foreign::Held { findings: vec![], blocked: false, clean: false };
        let mut state = State { game: Game { running: true, ..game(Some(Readiness::Ready)) }, polling: true, ..State::default() };
        let _ = state.update(live(None, Some(held)), &mut ctx);
        assert!(!state.game.running && state.notice.is_none() && state.inbox.is_empty(), "the dialog speaks, not a notice");
        let mut state = State { game: Game { running: true, ..game(Some(Readiness::Ready)) }, polling: true, ..State::default() };
        let _ = state.update(live(Some("The game could not start.".into()), None), &mut ctx);
        assert!(state.notice.is_some(), "any other failure is still said");
    }

    /// Games from Play as… (#64) count as playing: an update waits until every game is closed, and the window asks before
    /// it closes them; the Polled list is what says so.
    #[test]
    fn games_from_play_as_hold_an_update_and_are_counted_when_polled() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let _inside = runtime.enter();
        let mut ctx = crate::app::Ctx { root: std::env::temp_dir(), backend: None, store: None, settings: Default::default() };
        let mut state = State { polling: true, ..State::default() };
        assert!(!state.playing());
        let extra = yo3_desktop::games::GameInfo { id: 2, user: "Joey".into(), server: "Friends".into(), server_key: "k".into() };
        let live = Live { running: false, ready: false, stale: false, outside: false, failure: None, direct: None, held: None, games: vec![extra], extra_failures: vec!["The game as Joey stopped unexpectedly.".into()] };
        let _ = state.update(Message::Polled(Ok(live)), &mut ctx);
        assert_eq!(state.game.extras, 1);
        assert!(state.playing(), "no update while another game runs, though the main one is closed");
        assert!(state.notice.is_some(), "a game that failed is said");
        let none = Live { running: false, ready: false, stale: false, outside: false, failure: None, direct: None, held: None, games: vec![], extra_failures: vec![] };
        state.polling = true;
        let _ = state.update(Message::Polled(Ok(none)), &mut ctx);
        assert!(!state.playing());
    }

    #[test]
    fn a_play_that_needs_permission_for_direct_start_says_nothing_and_settings_shows_it() {
        // The player's request (2026-11-20): no "needs permission… Allow" notice at every Play, on either tab. Settings →
        // Game's tick asks for it; until then Settings shows it there.
        let mut ctx = ctx();
        for multiplayer in [false, true] {
            let mut state = State { allow_for: multiplayer.then(|| yo3_desktop::multiplayer::Server { name: "Friends".into(), address: "play.example.com".into(),
                server_name: "Friends".into(), identities: vec![], official: false, description: String::new(), saved_user: None, last_used: 0 }), ..State::default() };
            let _ = state.update(Message::Started(Ok(true)), &mut ctx);
            assert!(state.direct_permission, "Settings knows");
            assert!(state.notice.is_none() && state.inbox.is_empty() && state.unread == 0, "nothing said");
            state.permission_granted();
            assert!(!state.direct_permission);
        }
    }

    fn ctx() -> crate::app::Ctx { crate::app::Ctx { root: std::env::temp_dir(), backend: None, store: None, settings: Default::default() } }
    fn starting() -> State { State { start_pending: true, game: Game { starting: Some((Step::Game, Instant::now())), ..game(Some(Readiness::Ready)) }, ..State::default() } }

    /// Cancel, then the cancel's own clean-up finishing, then the game's start arriving: the game is still closed and
    /// Play does not come back as a running game (the race that left "already running" on screen).
    #[test]
    fn a_game_that_appears_after_cancel_is_not_adopted() {
        let mut ctx = ctx();
        let mut state = starting();
        let _ = state.update(Message::Cancel, &mut ctx);
        let _ = state.update(Message::Cancelled(Ok(())), &mut ctx);
        assert!(state.game.starting.is_some() && state.cancelled, "still settling: Play is not offered again");
        let _ = state.update(Message::Started(Ok(false)), &mut ctx);
        assert!(!state.game.running, "the late game is cleaned up, not adopted");
        assert!(state.cancelled && !state.start_pending);
        let _ = state.update(Message::Cancelled(Ok(())), &mut ctx);
        assert!(!state.cancelled && state.game.starting.is_none() && !state.game.running);
    }

    /// Started arriving before the clean-up result: the same end.
    #[test]
    fn started_before_the_cancel_result_is_cleaned_up_too() {
        let mut ctx = ctx();
        let mut state = starting();
        let _ = state.update(Message::Cancel, &mut ctx);
        let _ = state.update(Message::Started(Ok(false)), &mut ctx);
        assert!(!state.game.running);
        let _ = state.update(Message::Cancelled(Ok(())), &mut ctx);
        assert!(!state.game.running && !state.cancelled && state.game.starting.is_none());
    }

    /// A game that failed to start while Cancel was pending: the start's failure still settles the state.
    #[test]
    fn a_failed_start_after_cancel_settles() {
        let mut ctx = ctx();
        let mut state = starting();
        let _ = state.update(Message::Cancel, &mut ctx);
        let _ = state.update(Message::Cancelled(Ok(())), &mut ctx);
        let _ = state.update(Message::Started(Err("The game could not start.".into())), &mut ctx);
        let _ = state.update(Message::Cancelled(Ok(())), &mut ctx);
        assert!(state.game.starting.is_none() && !state.cancelled && !state.game.running);
    }

    /// A notice about the game's state ("already running") goes when the state changes; the permission ask stays.
    #[test]
    fn a_game_state_notice_is_cleared_when_the_state_changes() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let _inside = runtime.enter();
        let mut ctx = ctx();
        let live = |running| Message::Polled(Ok(Live { running, ready: false, stale: false, outside: false, failure: None, direct: None, held: None, games: vec![], extra_failures: vec![] }));
        let mut state = State { polling: true, ..State::default() };
        state.notice = Some(Notice::problem("The game is already running.", None));
        let _ = state.update(live(true), &mut ctx);
        assert!(state.game.running && state.notice.is_none(), "running now: the old red notice goes");
        state.notice = Some(Notice::problem("The game is already running.", None));
        state.polling = true;
        let _ = state.update(live(true), &mut ctx);
        assert!(state.notice.is_some(), "no change, no clearing");
        state.polling = true;
        let _ = state.update(live(false), &mut ctx);
        assert!(!state.game.running && state.notice.is_none(), "closed: gone again");
        state.notice = Some(Notice::problem("already running", None));
        let _ = state.update(Message::Started(Ok(false)), &mut ctx);
        assert!(state.notice.is_none(), "a settled start clears it");
    }

    /// Cancel (or Close game) kills the game by force, and the poll that sees it end finds a failed exit status: that is
    /// the player's own doing, not a failure to say (live on Windows 11: Cancel left "The game could not start").
    #[test]
    fn a_game_the_player_cancelled_or_closed_leaves_no_failure_notice() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let _inside = runtime.enter();
        let mut ctx = ctx();
        let ended = |failure: &str| Message::Polled(Ok(Live { running: false, ready: false, stale: false, outside: false, failure: Some(failure.into()), direct: None, held: None, games: vec![], extra_failures: vec![] }));
        let mut state = State { polling: true, cancelled: true, game: Game { running: true, closing: Some(Instant::now()), ..Game::default() }, ..State::default() };
        let _ = state.update(ended("The game could not start (exit code: 1)."), &mut ctx);
        assert!(state.notice.is_none(), "the cancelled game's exit status is not a failure");
        let mut state = State { polling: true, game: Game { running: true, ..Game::default() }, ..State::default() };
        let _ = state.update(ended("The game stopped unexpectedly (exit code: 1)."), &mut ctx);
        assert!(state.notice.is_some(), "a game that fell over by itself is still said");
    }

    /// Play as another account with this release's files damaged: said as a toast, seen from either tab, with the Repair
    /// link (the failure used to land on the Singleplayer panel only).
    #[test]
    fn a_failed_play_as_says_so_on_the_multiplayer_tab() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let _inside = runtime.enter();
        let mut ctx = ctx();
        let mut state = State { tab: Tab::Multi, ..State::default() };
        let _ = state.update(Message::ExtraStarted(Err("Connection DLL validation failed: yo3-auth.dll: Connection DLL release v0.1.3 does not match application v0.1.4. Repair with files from the same bundle.".into())), &mut ctx);
        let notice = state.notice.as_ref().expect("a notice");
        assert!(matches!(notice.action, Some(("Repair", Message::Repair))), "with the Repair link");
        assert!(state.toast().is_some(), "a toast, whichever tab is open");
    }

    /// REPAIR checks the files again first: put right by hand, the button is PLAY again and no repair dialog opens.
    #[test]
    fn repair_checks_again_and_asks_only_when_the_files_still_need_it() {
        let mut ctx = ctx();
        let mut state = State { game: game(Some(Readiness::ComponentProblem("no dll".into()))), ..State::default() };
        assert!(matches!(Play::of(&state.game).action(), Some(Message::RepairCheck)));
        let _ = state.update(Message::RepairCheck, &mut ctx);
        assert!(state.repair_after_check);
        let _ = state.update(Message::Checked(Readiness::Ready, None), &mut ctx);
        assert!(!state.repair_after_check);
        assert_eq!(Play::of(&state.game), Play::Ready, "fixed by hand: PLAY");
    }

    #[test]
    fn the_banlist_shown_is_the_servers() {
        let mut state = State { banlists: vec![(4, "Season 13".into()), (21, "Revival Season".into())], ..State::default() };
        assert_eq!(state.chosen_banlist(), None, "not read yet: no guess");
        let mut shown = |value: &str| { state.banlist = Some(value.into()); state.chosen_banlist().unwrap().name };
        assert_eq!((shown(""), shown("4"), shown("23")), ("Revival Season".into(), "Season 13".into(), "23 (not found)".into()));
    }

    #[test]
    fn the_default_banlist_comes_first_and_ids_are_saved() {
        assert_eq!(banlist_choices(&[]), [Banlist { value: String::new(), name: "Revival Season".into() }]);
        let choices = banlist_choices(&[(4, "Season 13".into()), (9, "unlimited".into()), (16, "Season 16".into()), (21, "Revival Season".into())]);
        let names: Vec<_> = choices.iter().map(|c| (c.value.as_str(), c.name.as_str())).collect();
        assert_eq!(names, [("", "Revival Season"), ("4", "Season 13"), ("9", "Unlimited"), ("16", "Season 16")]);
    }
}
