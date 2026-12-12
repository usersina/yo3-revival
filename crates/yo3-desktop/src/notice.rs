//! One look for every notification, wherever it shows (a toast on the main screen, in Settings or Setup, or a line in the
//! bell's list): its dot and sentence with a copy button and a dismiss button beside them, when it came (in the bell),
//! its details when opened, then its links: its own action or Report, Help, Details.
use iced::widget::{Space, column, container, row, text};
use iced::{Alignment::Center, Element, Length::Fill};
use yo3_skin::{BODY_BOLD, Icon, color};
use crate::app::dot;

/// What a notification shows and what each of its buttons sends.
pub struct Shown<'a, M> {
    pub summary: &'a str,
    pub details: Option<&'a str>,
    /// Its details are shown.
    pub open: bool,
    pub good: bool,
    /// When it came ("5 min ago"), in the bell's list.
    pub when: Option<String>,
    /// Its own action (Retry, Fix…), else Report for a problem that isn't the player's own slip.
    pub action: Option<(&'a str, M)>,
    pub report: Option<M>,
    pub help: Option<M>,
    pub toggle: M,
    pub copy: M,
    pub dismiss: M,
}

pub fn view<'a, M: Clone + 'a>(shown: Shown<'a, M>) -> Element<'a, M> {
    let shade = if shown.good { color::GOOD } else { color::BAD };
    let head = row![
        container(Space::new().width(9).height(9)).style(move |_| dot(shade)),
        text(shown.summary).size(14).font(BODY_BOLD).color(color::INK).width(Fill),
        yo3_skin::icon_button(Icon::Copy, Some(shown.copy), "Copy", false),
        yo3_skin::icon_button(Icon::Cross, Some(shown.dismiss), "Dismiss", false),
    ].spacing(6).align_y(Center);
    let mut body = column![head].spacing(4);
    if let Some(when) = shown.when { body = body.push(row![Space::new().width(11), text(when).size(12).color(color::INK_SOFT)]) }
    if shown.open && let Some(details) = shown.details { body = body.push(text(details).size(13).color(color::INK_SOFT)) }
    let mut links = row![].spacing(14);
    match (shown.action, shown.report) {
        (Some((label, action)), _) => links = links.push(yo3_skin::link(label, action, false)),
        (None, Some(report)) => links = links.push(yo3_skin::link("Report", report, false)),
        (None, None) => {}
    }
    if let Some(help) = shown.help { links = links.push(yo3_skin::link("Help", help, false)) }
    if shown.details.is_some() { links = links.push(yo3_skin::link(if shown.open { "Hide details" } else { "Details" }, shown.toggle, false)) }
    body.push(links).into()
}
