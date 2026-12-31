//! Open to LAN (#37, #111), the window side: a switch in Singleplayer's "Your own server" panel that opens your own
//! server to friends. Change picks the network they come from (`hosting::Network`), the one
//! choice behind the server's listening address and the one its invites carry, also while it is open.
//! While open, the panel says where, who is online and gives invite links. Everything about the players (Kick, Ban) and
//! the server's name is in the server's page.
use std::time::Duration;
use iced::widget::{Space, column, container, pick_list, row, text, text_input, toggler};
use iced::{Alignment::Center, Element, Length::Fill, Subscription, Task};
use yo3_desktop::hosting::{self, Activity, Hosted, Network};
use yo3_desktop::options::Change;
use yo3_skin::{BODY_BOLD, Icon, Kind, color, pill};
use crate::app::{Ctx, dot, job};
use crate::error_presentation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field { Port, Share }

#[derive(Clone, Debug)]
pub enum Message {
    /// The switch: open your server to friends, or close it.
    Switch(bool),
    Opened(Result<Hosted, String>),
    Closed(Result<(), String>),
    Invite,
    Invited(Result<String, String>),
    Reach,
    Reached(bool),
    Tick,
    Polled(Result<Activity, String>),
    ToggleDetails,
    /// The network dialog (handled by the window too): opened, the choice, its fields, and Save.
    Options,
    Pick(Network),
    Edit(Field, String),
    Save,
    Saved(Result<Box<yo3_desktop::Settings>, String>),
    /// Handled by the window: your server's page, which lists who is online.
    Players,
    /// Handled by the window.
    Copy(String),
    /// Handled by the window: Help at a topic.
    Help(&'static str),
    /// Handled by the window: the dialog closes.
    Close,
}

/// One plain sentence, the technical text behind Details.
#[derive(Clone, Debug, Default)]
struct Note { good: bool, sentence: String, details: Option<String>, open: bool, port: bool }

#[derive(Default)]
pub struct State {
    pub hosted: Option<Hosted>,
    pub activity: Activity,
    /// The dialog: the networks offered, the one picked, the address typed for the internet, and the port.
    networks: Vec<Network>,
    pick: Option<Network>,
    share: String,
    port: String,
    /// Whether the open server answered at the address it shares, once checked.
    reached: Option<bool>,
    /// The open server's network, for the panel.
    network: String,
    busy: Option<&'static str>,
    note: Option<Note>,
    /// The dialog's own problem (a refused choice).
    options_note: Option<String>,
    /// The last invite link made, for one friend.
    invite: Option<String>,
    polling: bool,
}

impl State {
    /// The dialog opened: the saved choices.
    pub fn open_options(&mut self, ctx: &Ctx) {
        let s = &ctx.settings;
        (self.networks, self.pick) = hosting::networks(s);
        self.port = s.listen_port.to_string();
        self.share = s.host_share.clone();
        (self.options_note, self.reached) = (None, None);
    }

    /// What Save would change, or why it can't.
    fn choices(&self, s: &yo3_desktop::Settings) -> Result<Vec<Change>, &'static str> {
        let port = self.port.parse::<u16>().map_err(|_| "Choose a port from 1024 to 65535.")?;
        let network = self.pick.as_ref().ok_or("Choose a network.")?;
        if *network == Network::Internet && self.share.trim().is_empty() { return Err("Type the address your friends dial.") }
        let mut all = vec![Change::HostPort(port)];
        all.extend(hosting::network_changes(s, network, &self.share));
        Ok(all)
    }

    /// The dialog's choices differ from the saved ones.
    fn changed(&self, s: &yo3_desktop::Settings) -> bool {
        let network = |s: &yo3_desktop::Settings| (s.listen_port, s.host_bind.clone(), s.host_bind_interface.clone(), s.host_share.clone());
        let Ok(changes) = self.choices(s) else { return true };
        let mut new = s.clone();
        changes.iter().any(|c| c.apply(&mut new).is_err()) || network(&new) != network(s)
    }

    /// Opens the server to friends, or, open already, starts it again with the new choice.
    fn open(&mut self, ctx: &Ctx) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        let settings = ctx.settings.clone();
        let again = self.hosted.is_some();
        self.busy = Some(if again { "Restarting your server…" } else { "Opening your server to friends…" });
        self.note = None;
        job(move || { if again { backend.close_server(&settings)?; } backend.open_server(&settings) }, Message::Opened)
    }

    fn fail(&mut self, ctx: &Ctx, error: &str) {
        if let Some(backend) = &ctx.backend { backend.diagnostics.error(error) }
        let shown = error_presentation::present(error, error_presentation::Hint::General, &crate::app::masks(ctx));
        let port = shown.summary.contains("port");
        self.note = Some(Note { good: false, sentence: shown.summary, details: shown.diagnosis, open: false, port });
    }

    fn good(&mut self, sentence: &str) { self.note = Some(Note { good: true, sentence: sentence.into(), ..Note::default() }) }

    /// Closed by itself (the server stopped, or something stopped it): the panel forgets what it showed.
    fn forget(&mut self) {
        self.hosted = None;
        self.activity = Activity::default();
        self.invite = None;
    }

    pub fn update(&mut self, message: Message, ctx: &mut Ctx) -> Task<Message> {
        match message {
            Message::Switch(true) => return self.open(ctx),
            Message::Switch(false) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.busy = Some("Closing your server to friends…");
                self.note = None;
                return job(move || backend.close_server(&settings), Message::Closed);
            }
            Message::Opened(result) => {
                self.busy = None;
                match result {
                    Ok(hosted) => {
                        self.forget();
                        self.hosted = Some(hosted);
                        self.network = hosting::networks(&ctx.settings).1.map(|n| n.name()).unwrap_or_default();
                        return Task::done(Message::Tick);
                    }
                    // A restart that failed left it closed.
                    Err(error) => { if ctx.backend.as_ref().is_none_or(|b| !b.open_to_friends()) { self.forget() } self.fail(ctx, &error) }
                }
            }
            Message::Closed(result) => {
                self.busy = None;
                match result {
                    Ok(()) => { self.forget(); self.good("Your server is closed to friends.") }
                    Err(error) => self.fail(ctx, &error),
                }
            }
            Message::Invite => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                return job(move || backend.hosting_invite(&settings), Message::Invited);
            }
            // Each friend gets their own link: it carries a single-use code, and goes to the clipboard at once.
            Message::Invited(Ok(code)) => {
                let Some(hosted) = &self.hosted else { return Task::none() };
                let link = yo3_desktop::multiplayer::link_with_code(&hosted.server, &code);
                self.invite = Some(link.clone());
                return Task::done(Message::Copy(link));
            }
            Message::Invited(Err(error)) => self.fail(ctx, &error),
            Message::Reach => {
                let Some(hosted) = self.hosted.clone() else { return Task::none() };
                self.busy = Some("Checking…");
                return Task::perform(async move { hosting::reachable(&hosted).await }, Message::Reached);
            }
            Message::Reached(ok) => { self.busy = None; self.reached = Some(ok) }
            Message::Tick => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                if self.hosted.is_none() || self.polling || self.busy.is_some() { return Task::none() }
                self.polling = true;
                let settings = ctx.settings.clone();
                return job(move || backend.hosting_activity(&settings), Message::Polled);
            }
            Message::Polled(result) => {
                self.polling = false;
                // Asked before a restart or a close began, answered while it runs: what it saw is over.
                if self.busy.is_some() { return Task::none() }
                match result {
                    Ok(activity) => self.activity = activity,
                    // It stopped (a crash, Reset, a restore, or a stop from elsewhere): no longer open.
                    Err(_) if ctx.backend.as_ref().is_some_and(|b| !b.open_to_friends() || b.live(&ctx.settings).is_none()) => {
                        if let Some(backend) = &ctx.backend { backend.forget_open() }
                        self.forget();
                        self.note = Some(Note { good: false, sentence: "Your server stopped, so it is closed to friends.".into(), ..Note::default() });
                    }
                    Err(_) => {}
                }
            }
            Message::ToggleDetails => if let Some(note) = &mut self.note { note.open = !note.open },
            Message::Options => self.open_options(ctx),
            Message::Pick(network) => (self.pick, self.options_note, self.reached) = (Some(network), None, None),
            Message::Edit(field, value) => {
                let value: String = value.chars().filter(|c| !c.is_control()).take(64).collect();
                match field { Field::Port => self.port = value.chars().filter(char::is_ascii_digit).take(5).collect(), Field::Share => self.share = value }
                (self.options_note, self.reached) = (None, None);
            }
            Message::Save => {
                if self.hosted.is_some() && !self.changed(&ctx.settings) { return Task::done(Message::Close) }
                let changes = match self.choices(&ctx.settings) { Ok(changes) => changes, Err(why) => { self.options_note = Some(why.into()); return Task::none() } };
                let Some(store) = ctx.store.clone() else { return Task::none() };
                self.options_note = None;
                // All of them or none: checked together first, so a refused one leaves the saved choice whole.
                let mut check = ctx.settings.clone();
                return Task::perform(async move {
                    for change in &changes { change.apply(&mut check).map_err(|e| format!("{e:#}"))? }
                    store.run(move |db| { for change in &changes { db.change(change)?; } db.settings() }).await.map(Box::new).map_err(|e| format!("{e:#}"))
                }, Message::Saved);
            }
            Message::Saved(Ok(settings)) => {
                ctx.settings = *settings;
                self.note = None;
                let open = self.hosted.is_some();
                let close = Task::done(Message::Close);
                return if open { Task::batch([close, self.open(ctx)]) } else { close };
            }
            Message::Saved(Err(error)) => self.options_note = Some(error_presentation::present(&error, error_presentation::Hint::General, &crate::app::masks(ctx)).summary),
            Message::Copy(_) | Message::Help(_) | Message::Close | Message::Players => {}
        }
        Task::none()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        if self.hosted.is_some() { iced::time::every(Duration::from_secs(5)).map(|_| Message::Tick) } else { Subscription::none() }
    }

    /// The panel's part under the banlist: the switch, and while open where the friends are, who is online and invites.
    /// `playing`: the game is open, so the switch waits for it to close.
    pub fn panel(&self, playing: bool) -> Element<'_, Message> {
        let idle = self.busy.is_none();
        let switch = toggler(self.hosted.is_some()).on_toggle_maybe((idle && !playing).then_some(Message::Switch)).style(yo3_skin::switch).size(20);
        let switch: Element<'_, Message> = if playing && idle { yo3_skin::hint(switch, "Close the game first: opening or closing your server restarts it.") } else { switch.into() };
        let mut top = row![switch, text("Open to LAN").size(15).font(BODY_BOLD).color(color::INK),
            yo3_skin::help_tip("Friends join your server with an invite link and play with you. You keep your own cards and decks, and your server's \
                rules are theirs too. It stays open while YO3 Revival is open."), Space::new().width(Fill)].spacing(8).align_y(Center);
        if idle { top = top.push(yo3_skin::link("Change", Message::Options, false)) }
        let mut col = column![top].spacing(10);
        if self.hosted.is_some() && idle { col = col.push(self.open_view()) }
        if let Some(busy) = self.busy { col = col.push(text(busy).size(13).color(color::INK_SOFT)) }
        if let Some(note) = &self.note { col = col.push(self.note(note)) }
        col.into()
    }

    /// How many friends are online (your own players are not in the list), for the footer and the quit warning.
    pub fn friends_online(&self) -> usize { if self.hosted.is_some() { self.activity.players.len() } else { 0 } }

    fn open_view(&self) -> Element<'_, Message> {
        let online: Element<'_, Message> = match self.friends_online() {
            0 => text("no friends online yet").size(14).color(color::INK_SOFT).into(),
            n => yo3_skin::hint(yo3_skin::web_link(if n == 1 { "1 friend online".to_owned() } else { format!("{n} friends online") }, Message::Players, false),
                "See them, or kick or ban one, in your server's page"),
        };
        let state = row![container(Space::new().width(9).height(9)).style(|_| dot(color::GOOD)), text(format!("{} ·", self.network)).size(14).color(color::INK), online].spacing(7).align_y(Center);
        let mut invite = row![pill("Copy an invite link", Some(Message::Invite), Kind::Primary, 190, 32),
            yo3_skin::help_tip("One link for each friend: it works once, for a week. They paste it under Multiplayer, ⋯, Add a server.")].spacing(8).align_y(Center);
        if let Some(link) = &self.invite {
            invite = invite.push(text("Copied").size(13).color(color::INK_SOFT)).push(yo3_skin::icon_button(Icon::Copy, Some(Message::Copy(link.clone())), "Copy the same link again", false));
        }
        column![state, invite].spacing(10).into()
    }

    fn note<'a>(&'a self, note: &'a Note) -> Element<'a, Message> {
        let shade = if note.good { color::GOOD } else { color::BAD };
        let mut links = row![].spacing(14);
        if note.port && self.hosted.is_none() { links = links.push(yo3_skin::link("Change port", Message::Options, false)) }
        if !note.good { links = links.push(yo3_skin::link("Help", Message::Help(if note.port { "port" } else { "reach" }), false)) }
        if note.details.is_some() { links = links.push(yo3_skin::link(if note.open { "Hide details" } else { "Details" }, Message::ToggleDetails, false)) }
        let mut col = column![row![container(Space::new().width(9).height(9)).style(move |_| dot(shade)), text(&note.sentence).size(13).font(BODY_BOLD).color(color::INK).width(Fill)]
            .spacing(8).align_y(Center)].spacing(6);
        if note.open && let Some(details) = &note.details { col = col.push(text(details).size(13).color(color::INK_SOFT)).push(yo3_skin::link("Copy", Message::Copy(details.clone()), false)) }
        col.push(links).into()
    }

    /// The dialog: the network friends come from, the address they dial over the internet, the port, and while open whether
    /// the server answers there.
    pub fn options(&self, settings: &yo3_desktop::Settings, playing: bool) -> Element<'_, Message> {
        let (open, idle) = (self.hosted.is_some(), self.busy.is_none());
        let label = |name: &'static str, tip: &'static str| row![text(name).size(14).font(BODY_BOLD).color(color::INK), yo3_skin::help_tip(tip)].spacing(6).align_y(Center).width(110);
        let mut height = 224.0;
        let mut form = column![row![
            label("Network", "Where friends join from. All networks suits a home network. Pick one connection, such as your VPN's (NetBird, Tailscale), to \
                take friends only there, or Internet for friends elsewhere."),
            pick_list(&self.networks[..], self.pick.clone(), Message::Pick).placeholder("Not connected now: choose one").style(yo3_skin::choice).menu_style(yo3_skin::choice_menu)
                .width(Fill).padding([6, 8]).text_size(15),
        ].align_y(Center)].spacing(10);
        if self.pick == Some(Network::Internet) {
            height += 72.0;
            form = form.push(row![
                label("Address", "Your public address (search \"what is my IP\"), or a name such as play.example.com. Invite links carry it."),
                text_input("play.example.com", &self.share).on_input(|v| Message::Edit(Field::Share, v)).on_submit(Message::Save).style(yo3_skin::field).padding(7).size(15),
            ].align_y(Center));
            form = form.push(row![Space::new().width(110), text("Your router must forward the port to this PC.").size(13).color(color::INK_SOFT), Space::new().width(8),
                yo3_skin::link("How", Message::Help("reach"), false)].align_y(Center));
        }
        let mut foot = row![label("Port", "Change it only if another program uses it. Friends who joined before then need a new link."),
            text_input("7443", &self.port).on_input(|v| Message::Edit(Field::Port, v)).on_submit(Message::Save).style(yo3_skin::field).padding(7).size(15).width(90),
            Space::new().width(Fill)].align_y(Center);
        let changed = self.changed(settings);
        if open && !changed && idle { foot = foot.push(yo3_skin::link("Check that it answers", Message::Reach, false)) }
        let mut col = column![form, foot].spacing(10);
        let friends = self.friends_online();
        let said = if let Some(problem) = &self.options_note { Some((color::BAD, problem.clone())) }
            else if open && changed && playing { Some((color::BAD, "Close the game first: your server restarts.".to_owned())) }
            else if open && changed && friends > 0 { Some((color::BAD, format!("Your server restarts: {} online will be disconnected.", if friends == 1 { "the friend".to_owned() } else { format!("the {friends} friends") }))) }
            else if !idle { Some((color::INK_SOFT, "Checking…".to_owned())) }
            else { match self.reached {
                Some(true) => Some((color::GOOD, "Your server answers at that address.".to_owned())),
                Some(false) => Some((color::BAD, "This PC got no answer there. Some routers cause that, so ask a friend to try.".to_owned())),
                None => None,
            } };
        if let Some((shade, words)) = said {
            height += 34.0;
            col = col.push(row![container(Space::new().width(9).height(9)).style(move |_| dot(shade)), text(words).size(14).color(color::INK).width(Fill)].spacing(8).align_y(Center));
        }
        let (label, width) = if open && changed { ("Save and restart", 170) } else if open { ("Done", 110) } else { ("Save", 110) };
        let save = (idle && self.pick.is_some() && !(open && changed && playing)).then_some(Message::Save);
        yo3_skin::dialog("Open to LAN", Some(Message::Help("host")), Message::Close, 560.0, height,
            column![col, Space::new().height(Fill), row![Space::new().width(Fill), pill("Cancel", Some(Message::Close), Kind::Secondary, 110, 38),
                pill(label, save, Kind::Primary, width, 38)].spacing(10)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Ctx { Ctx { root: std::env::temp_dir(), backend: None, store: None, settings: Default::default() } }
    fn hosted() -> Hosted {
        let server = hosting::hosted_server("Friday duels", "192.168.1.20", 7443, &"ab".repeat(32)).unwrap();
        Hosted { link: yo3_desktop::multiplayer::link_for(&server), server, local_network: true }
    }

    #[test]
    fn the_dialog_starts_on_every_network_and_the_internet_needs_an_address() {
        let mut ctx = ctx();
        let mut state = State::default();
        let _ = state.update(Message::Options, &mut ctx);
        assert!(matches!(state.pick, Some(Network::All(..))) && state.networks.last() == Some(&Network::Internet));
        assert!(state.port == "7443" && !state.changed(&ctx.settings));
        let _ = state.update(Message::Pick(Network::Internet), &mut ctx);
        let _ = state.update(Message::Save, &mut ctx);
        assert_eq!(state.options_note.as_deref(), Some("Type the address your friends dial."));
        let _ = state.update(Message::Edit(Field::Share, "play.example.com".into()), &mut ctx);
        assert!(state.options_note.is_none() && state.changed(&ctx.settings));
        for change in state.choices(&ctx.settings).unwrap() { change.apply(&mut ctx.settings).unwrap() }
        assert_eq!((ctx.settings.host_share.as_str(), ctx.settings.host_bind.as_str()), ("play.example.com", "0.0.0.0"));
        assert!(!state.changed(&ctx.settings));
    }

    #[test]
    fn an_open_server_shows_what_to_share_and_closing_forgets_it() {
        let mut ctx = ctx();
        let mut state = State::default();
        let _ = state.update(Message::Opened(Ok(hosted())), &mut ctx);
        assert!(state.hosted.as_ref().is_some_and(|h| h.link.starts_with("yo3revival://server?")));
        // One invite per friend: its link carries the code, for their sign-up.
        let _ = state.update(Message::Invited(Ok("ABCD-EFGH-JKLM-NPQR".into())), &mut ctx);
        assert_eq!(yo3_desktop::multiplayer::invite_code(state.invite.as_ref().unwrap()).as_deref(), Some("ABCD-EFGH-JKLM-NPQR"));
        let _ = state.update(Message::Closed(Ok(())), &mut ctx);
        assert!(state.hosted.is_none() && state.invite.is_none());
        assert!(state.note.as_ref().is_some_and(|n| n.good));
    }

    #[test]
    fn friends_are_online_only_while_your_server_is_open() {
        let mut state = State { activity: Activity { online: 2, players: vec!["Joey".into()] }, ..State::default() };
        assert_eq!(state.friends_online(), 0, "closed: nobody");
        state.hosted = Some(hosted());
        assert_eq!(state.friends_online(), 1);
    }

    #[test]
    fn a_restart_is_not_taken_for_a_stopped_server() {
        let mut ctx = ctx();
        let mut state = State { hosted: Some(hosted()), polling: true, busy: Some("Restarting your server…"), ..State::default() };
        let _ = state.update(Message::Polled(Err("no answer".into())), &mut ctx);
        assert!(state.hosted.is_some() && state.note.is_none() && !state.polling);
        let _ = state.update(Message::Tick, &mut ctx);
        assert!(!state.polling, "nothing is asked until it is back");
    }

    #[test]
    fn a_port_in_use_says_so_in_one_line_and_offers_change_port() {
        let mut ctx = ctx();
        let mut state = State::default();
        let _ = state.update(Message::Opened(Err("TCP port 7443 is already used by another program.".into())), &mut ctx);
        let note = state.note.clone().unwrap();
        assert!(!note.good && note.port, "{note:?}");
        assert!(yo3_desktop::words::technical(&note.sentence).is_none());
    }
}
