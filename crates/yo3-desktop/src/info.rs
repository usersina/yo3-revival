//! The main screen's Information panel: each entry's title, then its body drawn as Markdown (bold, lists, links,
//! tables), a `progress` block as the skin's progress bar with its link (yo3_tunnel::news has the block's format).
//! Entries are parsed once when they change, not on every frame.
use iced::widget::{column, container, markdown, row, scrollable, text, Space};
use iced::{Center, Element, Fill, Font, Padding};
use yo3_skin::{color, Bar, Kind, Mark, BODY, BODY_BOLD};
use yo3_tunnel::news::{self, Progress};
use yo3_tunnel::News;

/// A link the reader followed. The panel's owner opens it only if [`news::https`] allows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Open(pub String);

struct Entry { title: String, body: Vec<markdown::Item> }

/// The parsed entries, and the news they came from (to parse again only when it changes).
#[derive(Default)]
pub struct Info { entries: Vec<Entry>, source: Vec<News> }

impl Info {
    pub fn new(news: &[News]) -> Self {
        let entries = news.iter().map(|n| Entry { title: news::plain(&n.title), body: markdown::parse(&n.body).collect() }).collect();
        Info { entries, source: news.to_vec() }
    }

    /// Shows `news` from now on, parsing it only if it differs from what is shown.
    pub fn show(&mut self, news: &[News]) { if self.source != news { *self = Info::new(news) } }

    /// Each entry a light card on the panel's grey well (one background from top to bottom, however few entries),
    /// a navy mark before its title, scrolling when they don't fit.
    pub fn view(&self) -> Element<'_, Open> {
        let mut list = column![].spacing(8).padding(8);
        for entry in &self.entries {
            let mark = container(Space::new().width(3).height(16)).style(|_| container::Style { background: Some(color::NAVY.into()),
                border: iced::border::rounded(1), ..container::Style::default() });
            let title = row![mark, text(&entry.title).font(BODY_BOLD).size(16).color(color::NAVY)].spacing(8).align_y(Center);
            let body = markdown::view_with(&entry.body, settings(), &Viewer);
            list = list.push(container(column![title, body].spacing(6)).padding([12, 14]).width(Fill).style(|_| container::Style {
                background: Some(iced::Color { a: 0.7, ..iced::Color::WHITE }.into()),
                border: iced::Border { color: iced::Color { a: 0.45, ..color::CHROME_DARK }, width: 1.0, radius: 4.0.into() },
                ..container::Style::default() }));
        }
        container(scrollable(list).height(Fill)).width(Fill).height(Fill)
            .style(|_| container::Style { background: Some(color::ROW_ALT.into()), text_color: Some(color::INK),
                border: iced::Border { color: color::CHROME_DARK, width: 1.0, radius: 2.0.into() }, ..container::Style::default() })
            .into()
    }
}

/// The skin's text for Markdown: Barlow at the panel's size, headings only a little larger, links in the links' blue.
fn settings() -> markdown::Settings {
    let mut settings = markdown::Settings::with_text_size(15, markdown::Style {
        font: BODY,
        inline_code_highlight: iced::advanced::text::Highlight { background: iced::Color { a: 0.08, ..color::INK }.into(), border: iced::border::rounded(3) },
        inline_code_padding: Padding::ZERO.left(2).right(2),
        inline_code_color: color::INK,
        inline_code_font: Font::MONOSPACE,
        code_block_font: Font::MONOSPACE,
        link_color: color::LINK,
    });
    (settings.h1_size, settings.h2_size, settings.h3_size) = (18.into(), 17.into(), 16.into());
    (settings.h4_size, settings.code_size, settings.spacing) = (15.into(), 13.into(), 8.into());
    settings
}

struct Viewer;

impl<'a> markdown::Viewer<'a, Open> for Viewer {
    fn on_link_click(url: markdown::Uri) -> Open { Open(url) }

    /// A `progress` block is a bar; any other block its lines in a light box (the default box is dark).
    fn code_block(&self, settings: markdown::Settings, language: Option<&'a str>, code: &'a str, _lines: &'a [markdown::Text]) -> Element<'a, Open> {
        if language == Some("progress") {
            return Progress::parse(code).map_or_else(|| Space::new().into(), progress);
        }
        container(text(code.trim_end()).font(settings.style.code_block_font).size(settings.code_size).color(color::INK)).padding(6).width(Fill)
            .style(|_| container::Style { background: Some(iced::Color { a: 0.06, ..color::INK }.into()), border: iced::border::rounded(3), ..container::Style::default() })
            .into()
    }
}

/// A progress block: its label with how much over the bar ("$5 of $15", the raised part in bold), and the link as a
/// button beside the bar.
fn progress<'a>(p: Progress) -> Element<'a, Open> {
    let percent = format!("{:.0}%", p.fraction() * 100.0);
    let (raised, goal) = p.amounts().split_once(" of ").map(|(r, g)| (r.to_string(), format!(" of {g}"))).unwrap_or_default();
    let head = row![
        text(p.label.clone()).font(BODY_BOLD).size(15).color(color::INK),
        Space::new().width(Fill),
        text(raised).font(BODY_BOLD).size(15).color(color::NAVY),
        text(goal).size(15).color(color::INK_SOFT),
    ].align_y(Center);
    let mut bar = row![yo3_skin::still_bar(Bar::Fraction(p.fraction()), percent, 20.0)].spacing(12).align_y(Center);
    if let Some(link) = p.link { bar = bar.push(yo3_skin::marked_pill(p.button, Mark::Web, Some(Open(link)), Kind::Primary, 128, 32)) }
    column![head, bar].spacing(6).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn news(title: &str, body: &str) -> News { News { title: title.into(), body: body.into() } }

    #[test]
    fn entries_are_parsed_again_only_when_they_change() {
        let mut info = Info::new(&[news("`Beta`", "**Welcome**\n\n- one\n- two")]);
        assert_eq!(info.entries[0].title, "Beta", "a title shows its words");
        assert_eq!(info.entries[0].body.len(), 2, "a paragraph and a list");
        let before = info.entries.as_ptr();
        info.show(&[news("`Beta`", "**Welcome**\n\n- one\n- two")]);
        assert_eq!(info.entries.as_ptr(), before, "the same news: kept as parsed");
        info.show(&[news("Funding", "```progress\nraised: 1\ngoal: 2\n```")]);
        assert!(matches!(&info.entries[0].body[0], markdown::Item::CodeBlock { language: Some(l), .. } if l == "progress"));
    }

    #[test]
    fn links_come_out_as_written_for_the_owner_to_check() {
        assert_eq!(<Viewer as markdown::Viewer<'_, Open>>::on_link_click("https://example.org".into()), Open("https://example.org".into()));
    }
}
