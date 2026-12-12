//! The main screen's Information panel: each entry's title, then its body drawn as Markdown (bold, lists, links,
//! tables), a `progress` block as the skin's progress bar with its link (yo3_tunnel::news has the block's format).
//! Entries are parsed once when they change, not on every frame. A goal met turns its bar gold ([`yo3_skin::funded_bar`]),
//! with one pass of light the first time the launcher sees it met (`launcher.db` remembers, see [`Info::goals`]).
use iced::widget::{column, container, markdown, row, scrollable, text, Space};
use std::cell::Cell;
use std::collections::BTreeSet;
use std::time::Instant;
use iced::{Center, Element, Fill, Font, Padding};
use yo3_skin::{color, Bar, Kind, Mark, BODY, BODY_BOLD};
use yo3_tunnel::news::{self, Progress};
use yo3_tunnel::News;

/// A link the reader followed. The panel's owner opens it only if [`news::https`] allows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Open(pub String);

struct Entry { title: String, body: Vec<markdown::Item> }

/// How long after the panel first shows a goal's shine it may still start: a panel drawn again later (another tab and
/// back) shows the gold bar still.
const SHINE_WINDOW: std::time::Duration = std::time::Duration::from_secs(3);

/// The parsed entries, and the news they came from (to parse again only when it changes).
#[derive(Default)]
pub struct Info {
    entries: Vec<Entry>,
    source: Vec<News>,
    /// The goals to celebrate with a shine ([`goal_key`]), and when the panel first showed them.
    shining: BTreeSet<String>,
    shine_from: Cell<Option<Instant>>,
}

/// A progress block's goal, the same from one news file to the next while its entry's title, its label, unit and goal stay.
pub fn goal_key(title: &str, p: &Progress) -> String { format!("{title}|{}|{}{}", p.label, p.unit, p.goal) }

/// Whether a progress block's goal is met.
fn met(p: &Progress) -> bool { p.raised >= p.goal }

impl Info {
    pub fn new(news: &[News]) -> Self {
        let entries = news.iter().map(|n| Entry { title: news::plain(&n.title), body: markdown::parse(&n.body).collect() }).collect();
        Info { entries, source: news.to_vec(), ..Info::default() }
    }

    /// Shows `news` from now on, parsing it only if it differs from what is shown.
    pub fn show(&mut self, news: &[News]) { if self.source != news { *self = Info::new(news) } }

    /// Each progress block's goal ([`goal_key`]) and whether it is met.
    pub fn goals(&self) -> Vec<(String, bool)> {
        self.entries.iter().flat_map(|e| e.body.iter().map(move |item| (&e.title, item))).filter_map(|(title, item)| match item {
            markdown::Item::CodeBlock { language: Some(l), code, .. } if l == "progress" => Progress::parse(code).map(|p| (title, p)),
            _ => None,
        }).map(|(title, p)| (goal_key(title, &p), met(&p))).collect()
    }

    /// The goals that shine when the panel is next shown.
    #[cfg(test)]
    pub fn shining(&self) -> &BTreeSet<String> { &self.shining }

    /// Celebrates goal `key` with one shine, the next time the panel is shown.
    pub fn celebrate(&mut self, key: String) {
        self.shining.insert(key);
        self.shine_from.set(None);
    }

    /// Each entry a light card on the panel's grey well (one background from top to bottom, however few entries),
    /// a navy mark before its title, scrolling when they don't fit.
    pub fn view(&self) -> Element<'_, Open> {
        let from = *self.shine_from.get().get_or_insert_with(Instant::now);
        self.shine_from.set(Some(from));
        let shining = if from.elapsed() < SHINE_WINDOW { Some(&self.shining) } else { None };
        let mut list = column![].spacing(8).padding(8);
        for entry in &self.entries {
            let mark = container(Space::new().width(3).height(16)).style(|_| container::Style { background: Some(color::NAVY.into()),
                border: iced::border::rounded(1), ..container::Style::default() });
            let title = row![mark, text(&entry.title).font(BODY_BOLD).size(16).color(color::NAVY)].spacing(8).align_y(Center);
            let body = markdown::view_with(&entry.body, settings(), &Viewer { shining, title: &entry.title });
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

/// Draws the Markdown, with the goals that shine now.
struct Viewer<'a> { shining: Option<&'a BTreeSet<String>>, title: &'a str }

impl<'a> markdown::Viewer<'a, Open> for Viewer<'a> {
    fn on_link_click(url: markdown::Uri) -> Open { Open(url) }

    /// A `progress` block is a bar; any other block its lines in a light box (the default box is dark).
    fn code_block(&self, settings: markdown::Settings, language: Option<&'a str>, code: &'a str, _lines: &'a [markdown::Text]) -> Element<'a, Open> {
        if language == Some("progress") {
            return Progress::parse(code).map_or_else(|| Space::new().into(), |p| {
                let shine = self.shining.is_some_and(|keys| keys.contains(&goal_key(self.title, &p)));
                progress(p, shine)
            });
        }
        container(text(code.trim_end()).font(settings.style.code_block_font).size(settings.code_size).color(color::INK)).padding(6).width(Fill)
            .style(|_| container::Style { background: Some(iced::Color { a: 0.06, ..color::INK }.into()), border: iced::border::rounded(3), ..container::Style::default() })
            .into()
    }
}

/// A progress block: its label with how much over the bar ("$5 of $15", the raised part in bold), and the link as a
/// button beside the bar. A goal met is gold: the bar says FUNDED (with how far past the goal it went, "FUNDED · 146%",
/// the part past the goal brighter), shines once when `shine`, and the link's button is a quieter one.
fn progress<'a>(p: Progress, shine: bool) -> Element<'a, Open> {
    let funded = met(&p);
    let (raised, goal) = p.amounts().split_once(" of ").map(|(r, g)| (r.to_string(), format!(" of {g}"))).unwrap_or_default();
    let head = row![
        text(p.label.clone()).font(BODY_BOLD).size(15).color(color::INK),
        Space::new().width(Fill),
        text(raised).font(BODY_BOLD).size(15).color(if funded { color::GOLD_INK } else { color::NAVY }),
        text(goal).size(15).color(color::INK_SOFT),
    ].align_y(Center);
    let meter = if funded {
        let ratio = p.raised / p.goal;
        let words = if ratio >= 1.005 { format!("FUNDED · {:.0}%", ratio * 100.0) } else { "FUNDED".into() };
        yo3_skin::funded_bar((1.0 / ratio) as f32, words, 20.0, shine)
    } else {
        yo3_skin::still_bar(Bar::Fraction(p.fraction()), format!("{:.0}%", p.fraction() * 100.0), 20.0)
    };
    let mut bar = row![meter].spacing(12).align_y(Center);
    let kind = if funded { Kind::Secondary } else { Kind::Primary };
    if let Some(link) = p.link { bar = bar.push(yo3_skin::marked_pill(p.button, Mark::Web, Some(Open(link)), kind, 128, 32)) }
    column![head, bar].spacing(6).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn news(title: &str, body: &str) -> News { News { title: title.into(), body: body.into() } }

    #[test]
    fn a_progress_block_names_its_goal_and_whether_it_is_met() {
        let block = |raised: u32| format!("Costs\n\n```progress\nlabel: Server costs this month\nraised: {raised}\ngoal: 15\nunit: $\n```");
        let info = Info::new(&[news("Funding", &block(22)), news("Other", "no bar here")]);
        assert_eq!(info.goals(), [("Funding|Server costs this month|$15".to_string(), true)], "past the goal is met");
        assert_eq!(Info::new(&[news("Funding", &block(14))]).goals(), [("Funding|Server costs this month|$15".to_string(), false)]);
        // Both draw (the gold bar with what came past the goal, the blue one) without a panic.
        let _ = Info::new(&[news("Funding", &block(22))]).view();
        let _ = Info::new(&[news("Funding", &block(14))]).view();
    }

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
