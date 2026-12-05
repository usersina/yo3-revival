//! Open to friends (#37, #111), the window side: a switch in Singleplayer's "Your own server" panel that opens your own
//! server to friends, like a game's "Open to LAN". While open, the panel lists who is online (Kick, Ban), copies invite
//! links and shows the address to share. Its Options dialog holds the server's name, port, listening address and the
//! address friends dial.
use std::time::Duration;
use iced::widget::{Space, column, container, pick_list, row, text, text_input, toggler};
use iced::{Alignment::Center, Element, Length::Fill, Subscription, Task};
use yo3_desktop::hosting::{self, Activity, Hosted};
use yo3_desktop::network::BindAddress;
use yo3_desktop::options::Change;
use yo3_skin::{BODY_BOLD, Icon, Kind, color, pill};
use crate::app::{Ctx, dot, job};
use crate::error_presentation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field { Name, Port, Share }

#[derive(Clone, Debug)]
pub enum Message {
    /// The switch: open your server to friends, or close it.
    Switch(bool),
    Opened(Result<Hosted, String>),
    Closed(Result<(), String>),
    Invite,
    Invited(Result<String, String>),
    /// Kick a friend, or ask to ban them (`Ban`), then the confirmation (`BanConfirmed`, `None`: not now).
    Kick(String),
    Ban(String),
    BanConfirmed(Option<String>),
    Moderated(Result<String, String>),
    Reach,
    Reached(bool),
    Tick,
    Polled(Result<Activity, String>),
    ToggleDetails,
    /// The Options dialog: opened (handled by the window too), its fields, and Save.
    Options,
    Edit(Field, String),
    Listen(BindAddress),
    Save,
    Saved(Result<Box<yo3_desktop::Settings>, String>),
    /// Handled by the window.
    Copy(String),
    /// Handled by the window: Help at a topic.
    Help(&'static str),
    /// Handled by the window: the Options dialog closes.
    Close,
}

/// One plain sentence, the technical text behind Details.
#[derive(Clone, Debug, Default)]
struct Note { good: bool, sentence: String, details: Option<String>, open: bool, port: bool }

#[derive(Default)]
pub struct State {
    pub hosted: Option<Hosted>,
    pub activity: Activity,
    name: String,
    port: String,
    share: String,
    /// What the server can listen on (`hosting::listen_choices`) and the choice.
    listen: Vec<BindAddress>,
    bind: Option<BindAddress>,
    busy: Option<&'static str>,
    note: Option<Note>,
    /// The Options dialog's own problem (a refused choice).
    options_note: Option<String>,
    /// The last invite made: the code for one friend and the link that carries it.
    invite: Option<(String, String)>,
    /// The friend whose ban waits for a Yes.
    ban: Option<String>,
    polling: bool,
}

/// How many friends the panel lists by name; the rest are counted.
const LISTED: usize = 4;

impl State {
    /// The Options dialog opened: the form shows the saved choices.
    pub fn open_options(&mut self, ctx: &Ctx) {
        let s = &ctx.settings;
        self.name = if s.host_name.is_empty() { hosting::DEFAULT_NAME.into() } else { s.host_name.clone() };
        self.port = s.listen_port.to_string();
        self.share = s.host_share.clone();
        self.listen = hosting::listen_choices();
        // The saved choice, by its interface (its address may have changed) or its address; else every interface.
        self.bind = self.listen.iter().find(|b| s.host_bind_interface.is_some() && b.interface_id == s.host_bind_interface
                && b.address.is_ipv4() == s.host_bind.parse::<std::net::IpAddr>().map_or(true, |ip| ip.is_ipv4()))
            .or_else(|| self.listen.iter().find(|b| b.interface_id.is_none() && b.address.to_string() == s.host_bind))
            .or_else(|| self.listen.first()).cloned();
        self.options_note = None;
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
        self.ban = None;
    }

    pub fn update(&mut self, message: Message, ctx: &mut Ctx) -> Task<Message> {
        match message {
            Message::Switch(true) => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                let settings = ctx.settings.clone();
                self.busy = Some("Opening your server to friends…");
                self.note = None;
                return job(move || backend.open_server(&settings), Message::Opened);
            }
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
                    Ok(hosted) => { self.forget(); self.hosted = Some(hosted); return Task::done(Message::Tick) }
                    Err(error) => self.fail(ctx, &error),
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
                self.invite = Some((code, link.clone()));
                return Task::done(Message::Copy(link));
            }
            Message::Invited(Err(error)) => self.fail(ctx, &error),
            Message::Kick(player) => return self.moderate(ctx, player, false),
            Message::Ban(player) => self.ban = Some(player),
            Message::BanConfirmed(None) => self.ban = None,
            Message::BanConfirmed(Some(player)) => { self.ban = None; return self.moderate(ctx, player, true) }
            Message::Moderated(result) => {
                self.busy = None;
                match result { Ok(sentence) => { self.good(&sentence); return Task::done(Message::Tick) } Err(error) => self.fail(ctx, &error) }
            }
            Message::Reach => {
                let Some(hosted) = self.hosted.clone() else { return Task::none() };
                self.busy = Some("Checking…");
                return Task::perform(async move { hosting::reachable(&hosted).await }, Message::Reached);
            }
            Message::Reached(ok) => {
                self.busy = None;
                if ok { self.good("Your server answered at the address you share.") } else {
                    self.note = Some(Note { good: false, sentence: "This PC couldn't reach your server at the address you share. Friends outside your network may not either.".into(),
                        details: None, open: false, port: false });
                }
            }
            Message::Tick => {
                let Some(backend) = ctx.backend.clone() else { return Task::none() };
                if self.hosted.is_none() || self.polling { return Task::none() }
                self.polling = true;
                let settings = ctx.settings.clone();
                return job(move || backend.hosting_activity(&settings), Message::Polled);
            }
            Message::Polled(result) => {
                self.polling = false;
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
            Message::Edit(field, value) => {
                let value: String = value.chars().filter(|c| !c.is_control()).take(64).collect();
                match field { Field::Name => self.name = value, Field::Port => self.port = value.chars().filter(char::is_ascii_digit).take(5).collect(), Field::Share => self.share = value }
            }
            Message::Listen(choice) => self.bind = Some(choice),
            Message::Save => {
                let Some(store) = ctx.store.clone() else { return Task::none() };
                let Ok(port) = self.port.parse::<u16>() else { self.options_note = Some("Choose a port from 1024 to 65535.".into()); return Task::none() };
                let bind = self.bind.as_ref().map_or_else(|| Change::HostBind("0.0.0.0".into(), None), |b| Change::HostBind(b.address.to_string(), b.interface_id.clone()));
                let changes = [Change::HostName(self.name.clone()), Change::HostPort(port), bind, Change::HostShare(self.share.clone())];
                self.options_note = None;
                // Each choice is checked as it is saved; a refused one is the player's to fix.
                return Task::perform(async move {
                    store.run(move |db| { for change in &changes { db.change(change)?; } db.settings() }).await.map(Box::new).map_err(|e| format!("{e:#}"))
                }, Message::Saved);
            }
            Message::Saved(Ok(settings)) => { ctx.settings = *settings; self.note = None; return Task::done(Message::Close) }
            Message::Saved(Err(error)) => self.options_note = Some(error_presentation::present(&error, error_presentation::Hint::General, &crate::app::masks(ctx)).summary),
            Message::Copy(_) | Message::Help(_) | Message::Close => {}
        }
        Task::none()
    }

    fn moderate(&mut self, ctx: &Ctx, player: String, ban: bool) -> Task<Message> {
        let Some(backend) = ctx.backend.clone() else { return Task::none() };
        let settings = ctx.settings.clone();
        self.busy = Some(if ban { "Banning…" } else { "Kicking…" });
        job(move || backend.moderate(&settings, &player, ban), Message::Moderated)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        if self.hosted.is_some() { iced::time::every(Duration::from_secs(5)).map(|_| Message::Tick) } else { Subscription::none() }
    }

    /// The panel's part under the banlist: the switch, and while open who is online, invites and the address. `own`: your
    /// own player's name (not listed for Kick or Ban); `playing`: the game is open, so the switch waits for it to close.
    pub fn panel(&self, own: &str, playing: bool) -> Element<'_, Message> {
        let idle = self.busy.is_none();
        let switch = toggler(self.hosted.is_some()).on_toggle_maybe((idle && !playing).then_some(Message::Switch)).style(yo3_skin::switch).size(20);
        let switch: Element<'_, Message> = if playing && idle { yo3_skin::hint(switch, "Close the game first: opening or closing your server restarts it.") } else { switch.into() };
        let mut top = row![switch, text("Open to friends").size(15).font(BODY_BOLD).color(color::INK),
            yo3_skin::help_tip("Friends on your network, or anyone you give your address to, join your server with an invite link and play with \
                you. You keep your own cards and decks, and Settings' card options are your server's rules. It stays open while YO3 Revival \
                is open.")].spacing(8).align_y(Center);
        if self.hosted.is_none() { top = top.push(Space::new().width(Fill)).push(yo3_skin::link("Options", Message::Options, false)) }
        let mut col = column![top].spacing(8);
        if let Some(hosted) = &self.hosted { col = col.push(self.open_view(hosted, own)) }
        if let Some(busy) = self.busy { col = col.push(text(busy).size(13).color(color::INK_SOFT)) }
        if let Some(note) = &self.note { col = col.push(self.note(note)) }
        col.into()
    }

    /// Who is online besides your own player.
    fn friends<'a>(&'a self, own: &str) -> Vec<&'a String> { self.activity.players.iter().filter(|p| !p.eq_ignore_ascii_case(own)).collect() }

    /// How many friends are online (your own player not counted), for the footer and the quit warning.
    pub fn friends_online(&self, own: &str) -> usize { if self.hosted.is_some() { self.friends(own).len() } else { 0 } }

    fn open_view<'a>(&'a self, hosted: &'a Hosted, own: &str) -> Element<'a, Message> {
        let idle = self.busy.is_none();
        let friends = self.friends(own);
        let online = match friends.len() { 0 => "No friends online yet".to_owned(), 1 => "1 friend online".to_owned(), n => format!("{n} friends online") };
        let mut col = column![row![container(Space::new().width(9).height(9)).style(|_| dot(color::GOOD)),
            text(online).size(14).color(color::INK)].spacing(8).align_y(Center)].spacing(6);
        for friend in friends.iter().take(LISTED) {
            let actions: Element<'a, Message> = if self.ban.as_deref() == Some(friend.as_str()) {
                row![text("Ban?").size(13).font(BODY_BOLD).color(color::BAD), yo3_skin::link("Yes", Message::BanConfirmed(Some((*friend).clone())), false),
                    yo3_skin::link("No", Message::BanConfirmed(None), false)].spacing(10).align_y(Center).into()
            } else if idle {
                row![yo3_skin::link("Kick", Message::Kick((*friend).clone()), false), yo3_skin::link("Ban", Message::Ban((*friend).clone()), false)].spacing(12).into()
            } else { Space::new().into() };
            col = col.push(row![text(friend.as_str()).size(14).color(color::INK).width(Fill), actions].padding(iced::Padding { left: 17.0, ..iced::Padding::ZERO }).align_y(Center));
        }
        if friends.len() > LISTED { col = col.push(text(format!("and {} more", friends.len() - LISTED)).size(13).color(color::INK_SOFT)) }
        let mut invite = row![pill("Copy an invite link", idle.then_some(Message::Invite), Kind::Primary, 190, 32)].spacing(8).align_y(Center);
        invite = invite.push(yo3_skin::help_tip("Each friend gets their own link. It works once, for a week, and fills in their sign-up: they paste it \
            under Multiplayer, ⋯, Add a server."));
        col = col.push(invite);
        if let Some((code, link)) = &self.invite {
            col = col.push(row![text(format!("Copied {code}: send it to one friend.")).size(13).color(color::INK_SOFT).width(Fill),
                yo3_skin::icon_button(Icon::Copy, Some(Message::Copy(link.clone())), "Copy this invite again", false)].align_y(Center));
        }
        col = col.push(row![text("Address").size(14).font(BODY_BOLD).color(color::INK).width(74), text(&hosted.server.address).size(14).color(color::INK).width(Fill),
            yo3_skin::icon_button(Icon::Copy, Some(Message::Copy(hosted.server.address.clone())), "Copy the address", false)].align_y(Center));
        let mut reach = row![].spacing(6).align_y(Center);
        if hosted.local_network {
            reach = reach.push(text("Works on your network only.").size(13).color(color::INK_SOFT))
                .push(yo3_skin::help_tip("For friends elsewhere, close your server to friends, then under Options type your public address, with the port \
                    forwarded on your router."));
        }
        reach = reach.push(Space::new().width(Fill)).push(yo3_skin::link("Check reachability", Message::Reach, false));
        col.push(reach).into()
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

    /// The Options dialog: the server's name, port, where it listens and the address friends dial.
    pub fn options(&self) -> Element<'_, Message> {
        let input = |label: &'static str, placeholder: &str, value: &str, field: Field, tip: Option<&'static str>| row![
            row![text(label).size(14).font(BODY_BOLD).color(color::INK)].extend(tip.map(yo3_skin::help_tip)).spacing(6).align_y(Center).width(140),
            text_input(placeholder, value).on_input(move |v| Message::Edit(field, v)).on_submit(Message::Save).style(yo3_skin::field).padding(7).size(15),
        ].align_y(Center);
        let listen = row![
            row![text("Listen on").size(14).font(BODY_BOLD).color(color::INK), yo3_skin::help_tip("Where your server takes friends' connections. Every \
                interface (0.0.0.0) by default. Pick one of this PC's addresses, as your home network's or a VPN's (NetBird, Tailscale), to take \
                friends only there.")].spacing(6).align_y(Center).width(140),
            pick_list(&self.listen[..], self.bind.clone(), Message::Listen).style(yo3_skin::choice).menu_style(yo3_skin::choice_menu).width(Fill).padding([6, 8]).text_size(15),
        ].align_y(Center);
        // Left empty, friends get the chosen address, or this PC's network address when it listens on every interface.
        let default = match &self.bind { Some(b) if !b.address.is_unspecified() => b.address.to_string(),
            _ => hosting::lan_address().map_or_else(|| "this PC's network address".to_owned(), |ip| ip.to_string()) };
        let mut col = column![
            text("How friends reach your server when you open it to them. These apply the next time you open it.").size(15).color(color::INK),
            input("Server name", hosting::DEFAULT_NAME, &self.name, Field::Name, None),
            input("Port", "7443", &self.port, Field::Port, Some("Your server's port, for you and for friends.")),
            listen,
            input("Address to share", &default, &self.share, Field::Share, Some("The address friends dial, carried in their invite links. \
                Left empty, it is the address you listen on, or this PC's network address: friends on your network reach it. \
                For friends on the internet, type your public address (search \"what is my IP\") or a name such as play.example.com, \
                with the port forwarded on your router to this PC.")),
        ].spacing(10);
        if let Some(problem) = &self.options_note {
            col = col.push(row![container(Space::new().width(9).height(9)).style(|_| dot(color::BAD)), text(problem).size(14).font(BODY_BOLD).color(color::INK).width(Fill)]
                .spacing(8).align_y(Center));
        }
        let height = if self.options_note.is_some() { 380.0 } else { 350.0 };
        yo3_skin::dialog("Open to friends: options", Some(Message::Help("host")), Message::Close, 600.0, height,
            column![col, Space::new().height(Fill), row![Space::new().width(Fill), pill("Cancel", Some(Message::Close), Kind::Secondary, 110, 38),
                pill("Save", Some(Message::Save), Kind::Primary, 110, 38)].spacing(10)])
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
    fn the_options_listen_on_every_interface_by_default_and_keep_the_address_to_share() {
        let mut ctx = ctx();
        let mut state = State::default();
        state.open_options(&ctx);
        assert_eq!(state.bind.as_ref().map(|b| b.address.to_string()).as_deref(), Some("0.0.0.0"), "every interface by default");
        assert_eq!((state.name.as_str(), state.port.as_str()), (hosting::DEFAULT_NAME, "7443"), "your server's own port");
        let _ = state.update(Message::Edit(Field::Share, "play.example.com".into()), &mut ctx);
        assert_eq!(state.share, "play.example.com");
        ctx.settings.host_share = "203.0.113.7".into();
        ctx.settings.listen_port = 7450;
        let mut again = State::default();
        again.open_options(&ctx);
        assert_eq!((again.share.as_str(), again.port.as_str()), ("203.0.113.7", "7450"));
    }

    #[test]
    fn an_open_server_shows_what_to_share_and_closing_forgets_it() {
        let mut ctx = ctx();
        let mut state = State::default();
        let _ = state.update(Message::Opened(Ok(hosted())), &mut ctx);
        assert!(state.hosted.as_ref().is_some_and(|h| h.link.starts_with("yo3revival://server?")));
        // One invite per friend: its link carries the code, for their sign-up.
        let _ = state.update(Message::Invited(Ok("ABCD-EFGH-JKLM-NPQR".into())), &mut ctx);
        assert_eq!(state.invite.as_ref().unwrap().0, "ABCD-EFGH-JKLM-NPQR");
        assert_eq!(yo3_desktop::multiplayer::invite_code(&state.invite.as_ref().unwrap().1).as_deref(), Some("ABCD-EFGH-JKLM-NPQR"));
        let _ = state.update(Message::Closed(Ok(())), &mut ctx);
        assert!(state.hosted.is_none() && state.invite.is_none());
        assert!(state.note.as_ref().is_some_and(|n| n.good));
    }

    #[test]
    fn a_ban_waits_for_yes() {
        let mut ctx = ctx();
        let mut state = State::default();
        let _ = state.update(Message::Opened(Ok(hosted())), &mut ctx);
        let _ = state.update(Message::Ban("Joey".into()), &mut ctx);
        assert_eq!(state.ban.as_deref(), Some("Joey"), "asked first");
        let _ = state.update(Message::BanConfirmed(None), &mut ctx);
        assert!(state.ban.is_none() && state.busy.is_none(), "No bans nobody");
        // Your own player isn't one of your friends online.
        state.activity = Activity { online: 2, players: vec!["Duelist".into(), "Joey".into()] };
        assert_eq!(state.friends_online("duelist"), 1);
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
