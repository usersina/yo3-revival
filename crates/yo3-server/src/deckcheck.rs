//! The check a deck passes before a duel, the client's own (`0x51AB00` -> `0x51AA80`, sizes `0x51AC50`, regulation
//! `0x51A9A0`/`0x51A930`) repeated on the server, since only a modified client skips it.
use std::collections::BTreeMap;

use yo3_data::Regulation;

use crate::front::{Deck, World};

/// Why a deck is refused (the client's codes: 2 sizes, 3 cards not owned, 4 regulation).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Sizes,
    NotOwned,
    Regulation,
    /// An added card (its CARD_Prop row) out of play: its group, or a group it is built on, is off. Refused whatever the
    /// banlist; the card stays the player's, and the deck duels again once the host turns the group on.
    OutOfPlay(u16),
}

/// The group that keeps the added card of `row` out of play now (its own, else the first it needs that is off), if any.
pub fn out_of_play(world: &World, row: u16) -> Option<yo3_data::added::Group> {
    let card = world.added.card(row).filter(|c| !c.token)?;
    let now = world.settings.now();
    std::iter::once(card.group()).chain(card.needs.iter().copied()).find(|g| !now.cards.on(*g))
}

/// The first card of `deck` out of play now ([`out_of_play`]).
pub fn out_card(world: &World, deck: &Deck) -> Option<u16> {
    deck.cards().find(|row| out_of_play(world, *row).is_some())
}

/// Why the card of `row` can't duel now, after its name: its group is off, or a group it is built on is.
pub fn out_reason(world: &World, row: u16) -> Option<String> {
    let off = out_of_play(world, row)?;
    let own = world.added.card(row).is_some_and(|c| c.group() == off);
    let what = if own { format!("is one of the {} cards", off.title()) } else { format!("is built on {} cards", off.title()) };
    Some(format!("{what}: this server has {} off, so a deck with it can't duel. Take it out, or ask the host to turn {} on.", off.title(), off.title()))
}

/// What an imported deck's answer adds while it holds cards out of play: they come (they stay in decks), but Select Deck
/// refuses the deck until they are out.
pub fn out_import_note(world: &World, deck: &Deck) -> Option<String> {
    let n = deck.cards().filter(|row| out_of_play(world, *row).is_some()).count();
    (n > 0).then(|| format!("{n} of its cards {} this server has off: it can't duel until they are taken out or the host turns them on.",
        if n == 1 { "is one" } else { "are ones" }))
}

/// The main deck holds 40 to 60 cards, the extra and side decks under 16 (`0x51AC50`).
fn sizes_fit(deck: &Deck) -> bool {
    (40..=60).contains(&deck.main.len()) && deck.extra.len() < 16 && deck.side.len() < 16
}

/// Fusion and Synchro Monsters only in the Extra Deck, and nothing else there, as the client's deck editor keeps them:
/// the rules engine moves such a card to the Extra Deck by itself, which would split the client's view from the duel.
/// Without the game's data (no kinds known) every deck passes.
fn in_their_decks(world: &World, deck: &Deck) -> bool {
    // The selected card profile's placement (#60): a card the profile makes a Main Deck card is not an Extra Deck one.
    let rows = world.card_view().extra_deck_rows;
    let extra = |row: &u16| rows.contains(row);
    rows.is_empty() || (!deck.main.iter().any(extra) && deck.extra.iter().all(extra))
}

/// Whether `owned` (copies by CARD_Prop row) covers the deck. Copies are counted per Konami id, so a card's other
/// artworks count too: more lenient than the client, which counts per row.
fn owns(world: &World, owned: &BTreeMap<u16, u32>, deck: &Deck) -> bool {
    let cid = |row: &u16| world.cards.get(row).map(|c| c.cid);
    let mut have: BTreeMap<Option<u16>, u32> = BTreeMap::new();
    for (row, &n) in owned {
        *have.entry(cid(row)).or_default() += n;
    }
    let mut want: BTreeMap<Option<u16>, u32> = BTreeMap::new();
    for row in deck.cards() {
        *want.entry(cid(&row)).or_default() += 1;
    }
    want.iter().all(|(card, n)| card.is_some() && have.get(card).copied().unwrap_or(0) >= *n)
}

/// Checks `deck` for a duel under `regulation` (an id of the client's lists; an unknown id or 0 means the login one),
/// with `owned` the player's collection (CARD_Prop row -> copies, borrowed cards included). Without the game's data
/// (no regulations) every deck passes.
pub fn check(world: &World, regulation: u32, owned: &BTreeMap<u16, u32>, deck: &Deck) -> Result<(), Refusal> {
    if let Some(row) = out_card(world, deck) {
        return Err(Refusal::OutOfPlay(row));
    }
    let Some(rules) = pick(world, regulation) else { return Ok(()) };
    if !sizes_fit(deck) || !in_their_decks(world, deck) {
        return Err(Refusal::Sizes);
    }
    if !owns(world, owned, deck) {
        return Err(Refusal::NotOwned);
    }
    // cards missing from the table were refused above, so every row has an id
    let cids = || deck.cards().filter_map(|row| world.cards.get(&row).map(|c| c.cid));
    if !rules.allows(cids()) {
        return Err(Refusal::Regulation);
    }
    // A card the rules engine lacks can't be played: refused like a banned card.
    if cids().any(|cid| crate::engine::NOT_IN_THE_ENGINE.contains(&cid)) {
        return Err(Refusal::Regulation);
    }
    Ok(())
}

fn pick(world: &World, regulation: u32) -> Option<Regulation> {
    world.regulation(regulation).or_else(|| world.regulations.get(&crate::front::LOGIN_REGULATION).cloned())
}

/// The most problems [`explain`] lists: the chat window shows a few lines at once.
pub const MAX_PROBLEMS: usize = 6;

/// What is wrong with `deck` for a duel under `regulation` (as [`check`] decides it, every reason and not only the
/// first), in a player's words naming the cards: empty when [`check`] passes it. The game's own check refuses a deck
/// without saying why ("There are no valid Decks available.", Select Deck's "Invalid Deck"), and a refusal at the
/// duel's start shows only the disconnect dialog, so the server says it in the chat. At most [`MAX_PROBLEMS`], the last
/// saying how many more.
pub fn explain(world: &World, regulation: u32, owned: &BTreeMap<u16, u32>, deck: &Deck) -> Vec<String> {
    cut(problems(world, regulation, owned, deck).into_iter().map(|p| p.text).collect())
}

/// What kind of thing is wrong: a deck's problems are counted by it ([`verdict`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrong { Size, NotOwned, NotAllowed, WrongDeck }

/// A list of a deck, by the letter Edit Deck's Take out names it with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum List { Main, Extra, Side }
impl List {
    pub fn letter(self) -> char { match self { List::Main => 'm', List::Extra => 'e', List::Side => 's' } }
    pub fn of(self, deck: &Deck) -> &[u16] { match self { List::Main => &deck.main, List::Extra => &deck.extra, List::Side => &deck.side } }
}

/// One thing wrong with a deck.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub kind: Wrong,
    /// The card (a CARD_Prop row of it), None for a list's size.
    pub row: Option<u16>,
    /// The card's name, or the list's.
    pub name: String,
    /// The problem in a few words, beside the name.
    pub short: String,
    /// The same as a sentence of its own.
    pub text: String,
    /// How many copies out of the deck would end it (0: that wouldn't), and of which list when not of any.
    pub take: u32,
    pub from: Option<List>,
}

/// Everything wrong with `deck`, in [`explain`]'s order.
pub fn problems(world: &World, regulation: u32, owned: &BTreeMap<u16, u32>, deck: &Deck) -> Vec<Problem> {
    let mut out: Vec<Problem> = vec![];
    let cid = |row: &u16| world.cards.get(row).map(|c| c.cid);
    let name = |row: &u16| -> String {
        world.added.cards.iter().find(|c| c.row == *row).map(|c| c.name.clone()).or_else(|| cid(row).and_then(|c| world.card_names.get(&c).cloned()))
            .unwrap_or_else(|| format!("card {row}"))
    };
    let of = |kind, row: u16, short: String, text: String, take: u32| Problem { kind, row: Some(row), name: name(&row), short, text, take, from: None };
    let copies = |list: &[u16], row: u16| list.iter().filter(|r| **r == row).count() as u32;
    let all: Vec<u16> = deck.cards().collect();
    let mut seen = vec![];
    for &row in &all {
        if seen.contains(&row) { continue }
        if let (Some(group), Some(why)) = (out_of_play(world, row), out_reason(world, row)) {
            seen.push(row);
            out.push(of(Wrong::NotAllowed, row, format!("{} are off here", group.title()), format!("{} {why}", name(&row)), copies(&all, row)));
        }
    }
    let Some(rules) = pick(world, regulation) else { return out };
    let size = |name: &str, n: usize, short: String, needs: &str| Problem { kind: Wrong::Size, row: None, name: name.into(), short,
        text: format!("The {name} has {n} card{}: {needs}.", if n == 1 { "" } else { "s" }), take: 0, from: None };
    let n = deck.main.len();
    if n < 40 { out.push(size("Main Deck", n, format!("{n} card{}, add {}", if n == 1 { "" } else { "s" }, 40 - n), "it needs 40 to 60")) }
    if n > 60 { out.push(size("Main Deck", n, format!("{n} cards, {} too many", n - 60), "it needs 40 to 60")) }
    for (title, list) in [("Extra Deck", &deck.extra), ("Side Deck", &deck.side)] {
        if list.len() >= 16 { out.push(size(title, list.len(), format!("{} cards, {} too many", list.len(), list.len() - 15), "at most 15")) }
    }
    let rows = world.card_view().extra_deck_rows;
    if !rows.is_empty() {
        for (list, extra, says) in [(List::Main, false, "belongs in the Extra Deck"), (List::Extra, true, "can't be in the Extra Deck")] {
            let mut seen = vec![];
            for row in list.of(deck).iter().filter(|r| rows.contains(r) != extra) {
                if seen.contains(row) { continue }
                seen.push(*row);
                let short = if extra { "Not an Extra Deck card" } else { "Belongs in the Extra Deck" };
                out.push(Problem { from: Some(list), ..of(Wrong::WrongDeck, *row, short.into(), format!("{} {says}.", name(row)), copies(list.of(deck), *row)) });
            }
        }
    }
    // Cards held, counted per card (any artwork), as `owns` counts them.
    let mut have: BTreeMap<u16, u32> = BTreeMap::new();
    for (row, &n) in owned { if let Some(c) = cid(row) { *have.entry(c).or_default() += n } }
    let mut want: Vec<(u16, u16, u32)> = vec![]; // (card, a row of it, copies)
    for &row in &all {
        let Some(c) = cid(&row) else {
            out.push(of(Wrong::NotAllowed, row, "No card of this server".into(), format!("{} is no card of this server.", name(&row)), 1));
            continue
        };
        match want.iter_mut().find(|(w, _, _)| *w == c) { Some(w) => w.2 += 1, None => want.push((c, row, 1)) }
    }
    for &(c, row, n) in &want {
        let held = have.get(&c).copied().unwrap_or(0);
        if held < n {
            let short = if held == 0 { "You have none".into() } else { format!("You have {held} of {n}") };
            out.push(of(Wrong::NotOwned, row, short, format!("You hold {held} {} but the deck has {n}.", name(&row)), n - held));
        }
    }
    let banlist = banlist_name(world, rules.id);
    for &(c, row, n) in &want {
        let limit = rules.limit(c);
        let mut no = |short: String, text: String, take| out.push(of(Wrong::NotAllowed, row, short, text, take));
        if Regulation::NEVER_ALLOWED.contains(&c) { no("Never allowed".into(), format!("{} may never be in a deck.", name(&row)), n) }
        else if limit == 0 && rules.forbidden().contains(&c) { no("Forbidden".into(), format!("{} is Forbidden in {banlist}.", name(&row)), n) }
        // A format's list (no copies of a card it doesn't name) leaves the card out rather than forbidding it.
        else if limit == 0 { no(format!("Not in {banlist}"), format!("{} isn't one of {banlist}'s cards.", name(&row)), n) }
        else if n > limit { no(format!("{n} copies, {limit} allowed"), format!("{}: {n} copies, but {banlist} allows {limit}.", name(&row)), n - limit) }
        if crate::engine::NOT_IN_THE_ENGINE.contains(&c) { no("Can't be played yet".into(), format!("{} can't be played on this server yet.", name(&row)), n) }
    }
    out
}

pub fn banlist_name(world: &World, id: u32) -> String {
    world.banlist_names().iter().find(|(known, _)| *known == id).map_or_else(|| "this banlist".to_owned(), |(_, n)| n.clone())
}

/// The problems in a line: "4 not owned · 2 not allowed · Main Deck: 36 cards, add 4". None when there are none.
pub fn verdict(problems: &[Problem]) -> Option<String> {
    let of = |kind| problems.iter().filter(move |p| p.kind == kind);
    let n = |kind| of(kind).map(|p| p.take.max(1)).sum::<u32>();
    let counted = [(Wrong::NotOwned, "not owned"), (Wrong::NotAllowed, "not allowed"), (Wrong::WrongDeck, "in the wrong deck")];
    let parts: Vec<String> = counted.into_iter().filter(|(k, _)| n(*k) > 0).map(|(k, what)| format!("{} {what}", n(k)))
        .chain(of(Wrong::Size).map(|p| format!("{}: {}", p.name, p.short))).collect();
    (!parts.is_empty()).then(|| parts.join("  ·  "))
}

pub(crate) fn cut(mut out: Vec<String>) -> Vec<String> {
    if out.len() > MAX_PROBLEMS {
        let more = out.len() - (MAX_PROBLEMS - 1);
        out.truncate(MAX_PROBLEMS - 1);
        out.push(format!("…and {more} more."));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn world() -> World {
        let mut world = World::new((1..=20).collect());
        world.cards = (1..=60u16).map(|row| (row, crate::translate::CardStats { cid: 4000 + row, atk: 0, def: 0, level: 0, attribute: 0, race: 0 })).collect();
        world.card_names = (1..=60u16).map(|row| (4000 + row, format!("Card {row}"))).collect::<HashMap<_, _>>();
        let mut rule = yo3_data::Regulation { id: 4, kind: 0, status: 0, name_id: 0, lists: [vec![4001], vec![4002], vec![], vec![]], default_limit: 3,
            record: yo3_proto::Message::record() };
        rule.lists[1].push(4002);
        world.regulations = [(4, rule.clone()), (crate::front::LOGIN_REGULATION, rule)].into();
        world.banlists = vec![(4, "Season 16".into())];
        world
    }

    #[test]
    fn a_deck_is_explained_card_by_card_and_a_good_one_not_at_all() {
        let world = world();
        let deck = |main: Vec<u16>| Deck { id: 1, name: "D".into(), main, extra: vec![], side: vec![], protector: 0 };
        let all: BTreeMap<u16, u32> = (1..=60u16).map(|r| (r, 3)).collect();
        // A legal deck: 40 cards, three each of 13 and one more, all held.
        let good: Vec<u16> = (10..=22).flat_map(|r| [r; 3]).chain([23]).collect();
        assert!(explain(&world, 4, &all, &deck(good.clone())).is_empty());
        assert_eq!(check(&world, 4, &all, &deck(good.clone())), Ok(()));
        // Card 1 Forbidden, two of Card 2 (Limited), 38 cards, and one card not held.
        let mut bad: Vec<u16> = (10..=21).flat_map(|r| [r; 3]).collect();
        bad.extend([1, 2, 2]);
        let mut held = all.clone();
        held.insert(10, 2);
        let said = explain(&world, 4, &held, &deck(bad.clone()));
        assert_eq!(said, ["The Main Deck has 39 cards: it needs 40 to 60.", "You hold 2 Card 10 but the deck has 3.",
            "Card 1 is Forbidden in Season 16.", "Card 2: 2 copies, but Season 16 allows 1."], "{said:?}");
        assert!(check(&world, 4, &held, &deck(bad.clone())).is_err(), "the check refuses what explain lists");
        // A format (no copies of a card it doesn't name): a card outside it is left out, not Forbidden.
        let mut format = super::tests::world();
        let rule = format.regulations.get_mut(&4).unwrap();
        rule.default_limit = 0;
        rule.lists[3] = (4010..=4022).collect();
        let said = explain(&format, 4, &all, &deck((10..=22).flat_map(|r| [r; 3]).chain([30]).collect()));
        assert_eq!(said, ["Card 30 isn't one of Season 16's cards."]);
        // As the problem list has them: what to take out, and how the whole is summed up.
        let all_of = problems(&world, 4, &held, &deck(bad.clone()));
        let few: Vec<(&str, &str, u32)> = all_of.iter().map(|p| (p.name.as_str(), p.short.as_str(), p.take)).collect();
        assert_eq!(few, [("Main Deck", "39 cards, add 1", 0), ("Card 10", "You have 2 of 3", 1), ("Card 1", "Forbidden", 1), ("Card 2", "2 copies, 1 allowed", 1)]);
        assert_eq!(verdict(&all_of).as_deref(), Some("1 not owned  ·  2 not allowed  ·  Main Deck: 39 cards, add 1"));
        assert_eq!(verdict(&problems(&world, 4, &all, &deck(good.clone()))), None);
        // Many problems: the list stops at six lines, the last counting the rest.
        let many: Vec<u16> = (1..=2).chain((30..=40).flat_map(|r| [r; 4])).collect();
        let said = explain(&world, 4, &BTreeMap::new(), &deck(many));
        assert_eq!(said.len(), MAX_PROBLEMS);
        assert!(said.last().unwrap().starts_with("…and "), "{said:?}");
    }
}
