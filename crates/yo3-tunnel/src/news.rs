//! News text: the Information panel's entries are Markdown (a title and a body each). The launcher draws the body as
//! Markdown, a `progress` block as a progress bar; the game's own Information list takes plain text ([`plain`]).
//!
//! A progress block is a fenced block whose language is `progress`, one `key: value` per line:
//!
//! ```text
//! ```progress
//! label: Server costs this month
//! raised: 120
//! goal: 300
//! unit: €
//! link: https://github.com/sponsors/usersina
//! button: Donate
//! ```
//! ```
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

use crate::News;

/// A progress block's values: how far `raised` is towards `goal`, shown with `unit` before the numbers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    pub label: String,
    pub raised: f64,
    pub goal: f64,
    pub unit: String,
    /// An `https` link to follow (where to give, say); anything else is left out.
    pub link: Option<String>,
    /// The link's words ("Donate"); "Open the page" when left out.
    pub button: String,
}

impl Progress {
    /// The block's lines read as `key: value`; None without a positive goal or a raised amount (a block cut short).
    pub fn parse(code: &str) -> Option<Progress> {
        let mut progress = Progress::default();
        let mut raised = None;
        for line in code.lines() {
            let Some((key, value)) = line.split_once(':') else { continue };
            let value = value.trim();
            match key.trim().to_ascii_lowercase().as_str() {
                "label" => progress.label = value.to_string(),
                "raised" => raised = number(value),
                "goal" => progress.goal = number(value).unwrap_or(0.0),
                "unit" => progress.unit = value.chars().take(8).collect(),
                "link" => progress.link = https(value).then(|| value.to_string()),
                "button" => progress.button = value.chars().take(32).collect(),
                _ => {}
            }
        }
        progress.raised = raised?.max(0.0);
        if progress.button.is_empty() { progress.button = "Open the page".into() }
        (progress.goal > 0.0 && progress.goal.is_finite() && progress.raised.is_finite()).then_some(progress)
    }

    /// How much of the goal is raised, from 0 to 1.
    pub fn fraction(&self) -> f32 { (self.raised / self.goal).clamp(0.0, 1.0) as f32 }

    /// "€120 of €300" (whole numbers without decimals).
    pub fn amounts(&self) -> String { format!("{0}{1} of {0}{2}", self.unit, amount(self.raised), amount(self.goal)) }
}

fn number(text: &str) -> Option<f64> { text.replace([',', '_', ' '], "").parse::<f64>().ok().filter(|n| n.is_finite()) }

fn amount(n: f64) -> String { if n.fract() == 0.0 { format!("{n:.0}") } else { format!("{n:.2}") } }

/// Whether a link may be opened from the news: `https` only (no `file:`, `javascript:`, a program's own scheme).
pub fn https(url: &str) -> bool {
    let url = url.trim();
    url.len() > "https://".len() && url[..8].eq_ignore_ascii_case("https://") && !url.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// The Markdown options the launcher and [`plain`] agree on: tables and strikethrough, as GitHub writes them.
pub fn options() -> Options { Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH }

/// `markdown` as the game's Information list shows it: the words, a list item per line after "• ", a link's words then
/// its address in brackets, a progress block as "label: €120 of €300", an image as its alt text; blank lines kept between
/// paragraphs, never more than one.
pub fn plain(markdown: &str) -> String {
    let mut out = String::new();
    let mut links: Vec<String> = Vec::new();
    let mut fence: Option<(String, String)> = None;
    for event in Parser::new_ext(markdown, options()) {
        if let Some((language, code)) = &mut fence {
            match event {
                Event::Text(t) => code.push_str(&t),
                Event::End(TagEnd::CodeBlock) => {
                    let block = match (language.as_str(), Progress::parse(code)) {
                        ("progress", Some(p)) if p.label.is_empty() => p.amounts(),
                        ("progress", Some(p)) => format!("{}: {}", p.label, p.amounts()),
                        ("progress", None) => String::new(),
                        _ => code.trim_end().to_string(),
                    };
                    out.push_str(&block);
                    out.push_str("\n\n");
                    fence = None;
                }
                _ => {}
            }
            continue;
        }
        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                let language = match kind { CodeBlockKind::Fenced(l) => l.trim().to_ascii_lowercase(), CodeBlockKind::Indented => String::new() };
                fence = Some((language, String::new()));
            }
            Event::Text(t) | Event::Code(t) => out.push_str(&t),
            Event::SoftBreak => out.push(' '),
            Event::HardBreak => out.push('\n'),
            Event::Start(Tag::Item) => out.push_str("• "),
            Event::Start(Tag::Link { dest_url, .. }) => links.push(dest_url.to_string()),
            Event::End(TagEnd::Link) => {
                if let Some(url) = links.pop().filter(|u| !u.is_empty() && !out.ends_with(u.as_str())) { out.push_str(&format!(" ({url})")) }
            }
            Event::End(TagEnd::Item | TagEnd::TableRow | TagEnd::TableHead) => out.push('\n'),
            Event::End(TagEnd::TableCell) => out.push_str("  "),
            Event::End(TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::List(_) | TagEnd::BlockQuote(_) | TagEnd::Table) => out.push_str("\n\n"),
            Event::Rule => out.push_str("\n\n"),
            _ => {}
        }
    }
    // One blank line at most, no trailing spaces, nothing at either end.
    let mut lines: Vec<&str> = Vec::new();
    for line in out.lines().map(str::trim_end) {
        if line.is_empty() && lines.last().is_none_or(|l| l.is_empty()) { continue }
        lines.push(line);
    }
    while lines.last().is_some_and(|l| l.is_empty()) { lines.pop(); }
    lines.join("\n")
}

/// A news file written as Markdown (`deploy/news.md`): each `## ` heading starts an entry, its words the title, what
/// follows up to the next one its body. What comes before the first is a note to whoever edits it, left out; a `## `
/// inside a fenced block stays in the body.
pub fn entries(markdown: &str) -> Vec<News> {
    let mut entries: Vec<News> = Vec::new();
    let mut fenced = false;
    for line in markdown.lines() {
        let fence = line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~");
        match line.strip_prefix("## ") {
            Some(title) if !fenced => entries.push(News { title: title.trim().to_string(), body: String::new() }),
            _ => if let Some(entry) = entries.last_mut() { entry.body.push_str(line); entry.body.push('\n') },
        }
        if fence { fenced = !fenced }
    }
    for entry in &mut entries { entry.body = entry.body.trim().to_string() }
    entries
}

/// `body` in at most `n` characters, cut between paragraphs (a fenced block, such as a progress block, is one) so no
/// Markdown is cut in half, then "…"; a first paragraph longer than that is cut where it reaches it.
pub fn shorten(body: &str, n: usize) -> String {
    if body.chars().count() <= n { return body.to_string() }
    let mut blocks: Vec<String> = vec![String::new()];
    let mut fenced = false;
    for line in body.lines() {
        let fence = line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~");
        if line.trim().is_empty() && !fenced {
            if blocks.last().is_some_and(|b| !b.is_empty()) { blocks.push(String::new()) }
            continue;
        }
        let block = blocks.last_mut().expect("one block");
        if !block.is_empty() { block.push('\n') }
        block.push_str(line);
        if fence { fenced = !fenced }
    }
    let room = n.saturating_sub(3);
    let mut kept = String::new();
    for block in blocks.iter().filter(|b| !b.is_empty()) {
        let longer = if kept.is_empty() { block.chars().count() } else { kept.chars().count() + 2 + block.chars().count() };
        if longer > room { break }
        if !kept.is_empty() { kept.push_str("\n\n") }
        kept.push_str(block);
    }
    if kept.is_empty() { return body.chars().take(n.saturating_sub(1)).collect::<String>() + "…" }
    kept + "\n\n…"
}

/// What a news entry must be, for the game's list and the launcher alike: a title of 1 to 128 characters and a body of at
/// most 2048 (the sizes mail keeps), 1 to 10 entries (the game indexes the first, and crashes on an empty list).
pub fn check(entries: &[News]) -> Result<(), String> {
    if entries.is_empty() || entries.len() > 10 { return Err(format!("news is 1 to 10 entries, not {}", entries.len())) }
    for entry in entries {
        if entry.title.trim().is_empty() || entry.title.chars().count() > 128 { return Err(format!("\"{}\": a title is 1 to 128 characters", entry.title)) }
        if entry.body.chars().count() > 2048 { return Err(format!("\"{}\": its body is longer than 2048 characters", entry.title)) }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_gets_the_words_without_the_markup() {
        let md = "Welcome **back**, *duelist*!\n\n- Packs are `cheaper`\n- [The guide](https://example.org/guide) has more\n\n# Soon\nA ~~bug~~ fix.";
        assert_eq!(plain(md), "Welcome back, duelist!\n\n• Packs are cheaper\n• The guide (https://example.org/guide) has more\n\nSoon\n\nA bug fix.");
        assert_eq!(plain("<https://example.org>"), "https://example.org", "an autolink isn't written twice");
        assert_eq!(plain("plain words stay"), "plain words stay");
    }

    #[test]
    fn a_progress_block_is_a_bar_for_the_launcher_and_a_line_for_the_game() {
        let block = "label: Server costs\nraised: 120\ngoal: 300\nunit: €\nlink: https://example.org/give";
        let p = Progress::parse(block).unwrap();
        assert_eq!((p.label.as_str(), p.raised, p.goal, p.amounts(), p.link.as_deref()), ("Server costs", 120.0, 300.0, "€120 of €300".into(), Some("https://example.org/give")));
        assert!((p.fraction() - 0.4).abs() < 1e-6);
        assert_eq!(Progress::parse("raised: 500\ngoal: 300").unwrap().fraction(), 1.0, "past the goal: full");
        assert_eq!(Progress::parse("raised: 1,250.5\ngoal: 2 000").unwrap().amounts(), "1250.50 of 2000");
        assert!(Progress::parse("label: x\ngoal: 300").is_none() && Progress::parse("raised: 3\ngoal: 0").is_none(), "cut short or no goal");
        assert_eq!(Progress::parse("raised: 1\ngoal: 2\nlink: javascript:alert(1)").unwrap().link, None, "https only");
        assert_eq!(p.button, "Open the page", "the link's words by default");
        assert_eq!(Progress::parse("raised: 1\ngoal: 2\nbutton: Donate").unwrap().button, "Donate");
        let md = format!("Thanks!\n\n```progress\n{block}\n```\n\nMore soon.");
        assert_eq!(plain(&md), "Thanks!\n\nServer costs: €120 of €300\n\nMore soon.");
    }

    #[test]
    fn a_shortened_body_keeps_whole_paragraphs_and_blocks() {
        let body = "First paragraph.\n\n```progress\nraised: 1\n\ngoal: 2\n```\n\nA third one that is rather long.";
        assert_eq!(shorten(body, 500), body, "it fits");
        let cut = shorten(body, 60);
        assert_eq!(cut, "First paragraph.\n\n```progress\nraised: 1\n\ngoal: 2\n```\n\n…", "the block whole, the rest left out");
        assert!(cut.chars().count() <= 60);
        assert_eq!(shorten("one very long paragraph", 10), "one very …", "a first paragraph too long is cut");
    }

    #[test]
    fn only_https_links_open() {
        assert!(https("https://github.com/usersina/yo3-revival") && https("HTTPS://example.org"));
        for bad in ["http://example.org", "file:///etc/passwd", "javascript:alert(1)", "https://", "https://a b", "yo3://x", ""] { assert!(!https(bad), "{bad}") }
    }

    #[test]
    fn a_markdown_news_file_is_one_entry_per_heading() {
        let md = "# Notes for editors: this line is left out\n\n## Beta\nWelcome **back**.\n\n## Funding\n```progress\n## not a title\nraised: 1\ngoal: 2\n```\n";
        let got = entries(md);
        assert_eq!(got, vec![News { title: "Beta".into(), body: "Welcome **back**.".into() },
            News { title: "Funding".into(), body: "```progress\n## not a title\nraised: 1\ngoal: 2\n```".into() }]);
        assert!(check(&got).is_ok());
        assert!(check(&[]).is_err() && check(&[News { title: " ".into(), body: String::new() }]).is_err());
        assert!(check(&[News { title: "t".into(), body: "x".repeat(2049) }]).is_err());
    }
}
