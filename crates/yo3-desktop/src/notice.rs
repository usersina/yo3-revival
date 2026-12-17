//! One look for every notification, wherever it shows (a toast on the main screen, in Settings or Setup, or a line in the
//! bell's list): its dot and sentence with a copy button and a dismiss button beside them, when it came (in the bell),
//! its details when opened, then its links: its own action or Report, Help, and Details (a problem's technical text) or
//! Show more (a sentence too long to show whole, or what else there is to say of something done).
use iced::widget::{Space, column, container, row, scrollable, text};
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

/// The most height a toast's opened details take before they scroll.
const MOST: f32 = 260.0;

pub fn view<'a, M: Clone + 'a>(shown: Shown<'a, M>) -> Element<'a, M> {
    let shade = if shown.good { color::GOOD } else { color::BAD };
    let cut = yo3_desktop::notifications::cut(shown.summary);
    let more = cut.is_some() || shown.details.is_some();
    let label = match (cut.is_some() || shown.good, shown.open) { (true, false) => "Show more", (true, true) => "Show less", (false, false) => "Details", (false, true) => "Hide details" };
    let summary = cut.filter(|_| !shown.open).unwrap_or_else(|| shown.summary.to_owned());
    let head = row![
        container(Space::new().width(9).height(9)).style(move |_| dot(shade)),
        text(summary).size(14).font(BODY_BOLD).color(color::INK).width(Fill),
        yo3_skin::icon_button(Icon::Copy, Some(shown.copy), "Copy", false),
        yo3_skin::icon_button(Icon::Cross, Some(shown.dismiss), "Dismiss", false),
    ].spacing(6).align_y(Center);
    let mut body = column![head].spacing(4);
    let listed = shown.when.is_some();
    if let Some(when) = shown.when { body = body.push(row![Space::new().width(11), text(when).size(12).color(color::INK_SOFT)]) }
    if shown.open && let Some(details) = shown.details {
        let details = details_text(details, shown.good);
        // A toast stays a corner of the window however long its details are; the bell's list scrolls by itself.
        body = if listed { body.push(details) } else {
            body.push(container(scrollable(details).spacing(6)).max_height(MOST))
        };
    }
    let mut links = row![].spacing(14);
    match (shown.action, shown.report) {
        (Some((label, action)), _) => links = links.push(yo3_skin::link(label, action, false)),
        (None, Some(report)) => links = links.push(yo3_skin::link("Report", report, false)),
        (None, None) => {}
    }
    if let Some(help) = shown.help { links = links.push(yo3_skin::link("Help", help, false)) }
    if more { links = links.push(yo3_skin::link(label, shown.toggle, false)) }
    body.push(links).into()
}

/// A notification's details. Good news may come in parts, a heading over its indented lines (a deck's left-out cards by
/// reason): the headings stand out. A problem's technical text is shown as it is.
fn details_text<'a, M: 'a>(details: &'a str, good: bool) -> Element<'a, M> {
    if !good { return text(details).size(13).color(color::INK_SOFT).width(Fill).into() }
    let mut parts = column![].spacing(10).width(Fill);
    for part in details.split("\n\n") {
        let mut lines = column![].spacing(2).width(Fill);
        let titled = part.contains("\n  ");
        for line in part.lines() {
            lines = lines.push(match line.strip_prefix("  ") {
                Some(line) => container(text(line).size(13).color(color::INK_SOFT)).padding(iced::Padding { left: 8.0, right: 10.0, ..iced::Padding::ZERO }),
                None if titled => container(text(line).size(13).font(BODY_BOLD).color(color::INK)),
                None => container(text(line).size(13).color(color::INK_SOFT)),
            });
        }
        parts = parts.push(lines);
    }
    parts.into()
}
