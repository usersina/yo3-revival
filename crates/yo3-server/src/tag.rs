//! Tag duels against the computer (#97): the Tag Duel Hall's roster and each account's choice.
//!
//! The Hall (the connection DLL's own Flash movie on the map, `tools/mod/flash/tag-hall`) reads the roster at
//! `/web/tag/roster` through the launcher's relay and saves the player's four seats at `/web/tag/choose`. Its partner and
//! the opponents are NPC ids: a character's slot picks the portrait and name, its level (`id - 120 - 3 * slot`) the deck,
//! as Kaiba Corporation lists them. An NPC duel against the chosen leader at that level is then a tag duel
//! (`duel.rs`, `DuelSession::engine_opening`).
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::{json, Value as Json};

use crate::front::World;

/// The first NPC id: NPC slot `k`'s levels are `120 + 3k` to `122 + 3k` (yo3_data::added).
pub const FIRST_NPC: u32 = 120;

/// The anime's tag teams, by the characters' names, for the Hall's Anime pairs tab: (leader, partner).
pub const ANIME_PAIRS: &[(&str, &str)] = &[
    ("Weevil Underwood", "Rex Raptor"),
    ("Valon", "Alister"),
    ("Yami Marik", "Odion"),
    ("Rafael", "Valon"),
    ("Noah Kaiba", "Zigfried von Schroeder"),
    ("Aporia", "Primo"),
    ("Antinomy", "Primo"),
    ("Misty Tredwell", "Roman Goodwin"),
    ("Sartorius", "Axel Brodie"),
    ("Yubel", "Camula"),
];

/// A player's four seats: the opposing leader and partner and their own partner, each an NPC id (character and level).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    pub leader: u32,
    pub leader_partner: u32,
    pub partner: u32,
}

/// The saved choices, by account (an account's players share them: the Hall asks through its launcher's session), kept
/// in server.db's `tag_teams.json` domain once the server has a data folder: `{"teams": [{"user_id", "leader",
/// "leader_partner", "partner"}]}`, NPC ids only.
#[derive(Default)]
pub struct Choices {
    teams: HashMap<u32, Choice>,
    file: Option<PathBuf>,
}

impl Choices {
    /// The choices kept in `file` (read now if it exists, written after each change).
    pub fn load(file: &Path) -> Choices {
        let saved = crate::store::read_or_keep(file, "tag teams");
        let mut teams = HashMap::new();
        for t in saved["teams"].as_array().into_iter().flatten() {
            let id = |k: &str| t[k].as_u64().and_then(|n| u32::try_from(n).ok());
            if let (Some(user), Some(leader), Some(leader_partner), Some(partner)) =
                (id("user_id"), id("leader"), id("leader_partner"), id("partner"))
            {
                teams.insert(user, Choice { leader, leader_partner, partner });
            }
        }
        Choices { teams, file: Some(file.to_path_buf()) }
    }
    pub fn get(&self, user_id: u32) -> Option<Choice> {
        self.teams.get(&user_id).copied()
    }
    pub fn set(&mut self, user_id: u32, choice: Choice) {
        self.teams.insert(user_id, choice);
        let Some(file) = &self.file else { return };
        let mut users: Vec<&u32> = self.teams.keys().collect();
        users.sort_unstable();
        let teams: Vec<Json> = users.into_iter().map(|u| {
            let c = self.teams[u];
            json!({ "user_id": u, "leader": c.leader, "leader_partner": c.leader_partner, "partner": c.partner })
        }).collect();
        if let Err(e) = crate::store::write(file, &json!({ "teams": teams })) {
            tracing::warn!("tag teams not saved to {}: {e}", file.display());
        }
    }
}

/// An NPC id's face value for the tag marker (`translate::TAG_FACE`): its slot (the face pictures' number,
/// `data/face/np<slot>f<n>.png`) and its level << 12 (the DLL puts the id, so the duel's lines are that level's).
pub fn face(id: u32) -> u32 {
    slot(id) | (id.saturating_sub(FIRST_NPC) % 3) << 12
}

/// An NPC id's slot (its character).
pub fn slot(id: u32) -> u32 {
    id.saturating_sub(FIRST_NPC) / 3
}

/// The tab of the character list an NPC id is under: 0 Yu-Gi-Oh!, 1 GX, 2 5D's.
pub fn series(known: &std::collections::HashMap<u32, u32>, id: u32) -> u32 {
    known.get(&id).copied().unwrap_or(match slot(id) {
        0..=8 => 0,
        9..=16 => 1,
        _ => 2,
    })
}

/// The pictures of the duel's flag (its cockpit's `countryFlag`, 0x501F40): a country by its place in the client's table,
/// a character by their series.
#[derive(Clone, Debug, Default)]
pub struct Flags {
    countries: Vec<String>,
    series: std::collections::HashMap<u32, u32>,
}

impl Flags {
    pub fn of(world: &World) -> Flags {
        Flags { countries: world.countries.clone(), series: world.npc_series.clone() }
    }
    /// A country code's flag (0x51BC80: 1 is the table's first), 0 for one the client doesn't have.
    pub fn country(&self, code: &str) -> u32 {
        self.countries.iter().position(|c| c == code).map_or(0, |at| at as u32 + 1)
    }
    pub fn series(&self, npc: u32) -> u32 {
        series(&self.series, npc)
    }
    /// A character's mark (0x501FD8: 0xC9 + `npc_type`).
    pub fn npc(&self, npc: u32) -> u32 {
        0xC9 + self.series(npc)
    }
}

/// The roster for the Hall, one line per NPC id, ordered by slot then level: `id|slot|level|series|name|deck title`, then
/// one `pair|leader slot|partner slot` line per anime pair whose characters this server has, then the account's saved
/// choice (`choice|leader|leader partner|partner`) if any, the account's player in the game (`you|name`) if known, then
/// every banlist the player may pick for duels against the computer (`banlist|id|name`, the game's, the host's and the
/// players', as Edit Deck's Change Regulations lists them) and the account's own now (`mine|id`, `banlist` here: the
/// login one when it has none), then each player's LP at the start of a duel against the computer (`lp|N`: the server's
/// start-lp, or its testing `--duel-lp`) and a turn's seconds in a duel among people (`turn|N`, 0 without a clock). The team screen shows
/// your banlist on your seat's Select Deck and both among its terms. Plain lines, as ActionScript 2 has no JSON; `|` and
/// line ends are taken out of names.
pub fn roster(world: &World, choice: Option<Choice>, you: Option<&str>, banlist: u32) -> String {
    let clean = |s: &str| s.replace(['|', '\n', '\r'], " ");
    let mut ids: Vec<u32> = world.npcs.clone();
    ids.sort_unstable();
    ids.dedup();
    let mut out = String::new();
    for id in &ids {
        let Some(name) = world.npc_names.get(id) else { continue };
        let series = series(&world.npc_series, *id);
        let title = world.npc_titles.get(id).map(String::as_str).unwrap_or("");
        out.push_str(&format!("{id}|{}|{}|{series}|{}|{}\n", slot(*id), (id - FIRST_NPC) % 3, clean(name), clean(title)));
    }
    let slot_of = |name: &str| ids.iter().find(|id| world.npc_names.get(id).is_some_and(|n| n == name)).map(|id| slot(*id));
    for (leader, partner) in ANIME_PAIRS {
        if let (Some(a), Some(b)) = (slot_of(leader), slot_of(partner)) {
            out.push_str(&format!("pair|{a}|{b}\n"));
        }
    }
    if let Some(c) = choice {
        out.push_str(&format!("choice|{}|{}|{}\n", c.leader, c.leader_partner, c.partner));
    }
    if let Some(name) = you {
        out.push_str(&format!("you|{}\n", clean(name)));
    }
    for (id, name) in world.banlist_names() {
        out.push_str(&format!("banlist|{id}|{}\n", clean(&name)));
    }
    out.push_str(&format!("mine|{banlist}\n"));
    // As an NPC duel starts (duel.rs): the testing LP, else the live setting.
    out.push_str(&format!("turn|{}\n", world.settings.now().turn_seconds));
    out.push_str(&format!("lp|{}\n", world.test_lp.unwrap_or_else(|| world.settings.now().start_lp)));
    out
}

/// A character's three decks for the Hall's Select Deck (the game's deck_holder_d.swf, answered by the team screen):
/// per level a `deck|level|title` line, then each card as `m|row|<cid>_<art>` (main), `e|...` (extra) or `s|...` (side): its
/// CARD_Prop row (the game's card window shows a row) and thumbnail (`data/mini/<cid>_<art>.png`), then `count|main|normal|effect|ritual|spell|trap|extra|fusion|synchro|side`
/// with Edit Deck's colours (yo3_data::Card::kind: 0 Normal, 4-5 Ritual, 13 Spell, 14 Trap, 2-3 Fusion, 17-19 Synchro,
/// any other monster Effect).
pub fn decks(world: &World, slot: u32) -> String {
    let clean = |s: &str| s.replace(['|', '\n', '\r'], " ");
    let mut out = String::new();
    for level in 0..3 {
        let id = FIRST_NPC + 3 * slot + level;
        let Some(deck) = world.npc_deck(id).map(|d| world.place_deck(&d)) else { continue };
        out.push_str(&format!("deck|{level}|{}\n", clean(world.npc_titles.get(&id).map(String::as_str).unwrap_or(""))));
        let mut counts = [0u32; 10];
        for (tag, rows) in [("m", &deck.main), ("e", &deck.extra), ("s", &deck.side)] {
            for row in rows.iter() {
                let Some(card) = world.cards.get(row) else { continue };
                let art = world.card_arts.get(row).copied().unwrap_or(1).max(1);
                out.push_str(&format!("{tag}|{row}|{}_{art}\n", card.cid));
                let kind = world.card_kinds.get(&card.cid).copied().unwrap_or(1);
                match tag {
                    "m" => {
                        counts[0] += 1;
                        counts[match kind { 0 => 1, 4 | 5 => 3, 13 => 4, 14 => 5, _ => 2 }] += 1;
                    }
                    "e" => {
                        counts[6] += 1;
                        if (17..=19).contains(&kind) { counts[8] += 1 } else { counts[7] += 1 }
                    }
                    _ => counts[9] += 1,
                }
            }
        }
        out.push_str(&format!("count|{}\n", counts.map(|c| c.to_string()).join("|")));
    }
    out
}

/// The player's own decks' cards for the Hall's Select Deck (`/web/tag/cards?r=ROW,ROW,...&b=BANLIST`, the connection DLL
/// reading the game's deck store): per known CARD_Prop row a `row|<cid>_<art>|kind|limit` line, the thumbnail as in
/// [`decks`], the card's kind (yo3_data::Card::kind) for the counts and the copies banlist `b` allows (0-3, the holder's
/// forbidden/limited/semi-limited marks; 3 without a banlist the server knows). Unknown rows and words are left out; at
/// most 400 rows.
pub fn cards(world: &World, query: &str) -> String {
    let mut out = String::new();
    let get = |key: &str| query.split('&').find_map(|pair| pair.strip_prefix(key)?.strip_prefix('='));
    let regulation = get("b").and_then(|b| b.parse::<u32>().ok()).and_then(|b| world.regulation(b));
    for row in get("r").unwrap_or("").split(',').take(400).filter_map(|r| r.parse::<u16>().ok()) {
        let Some(card) = world.cards.get(&row) else { continue };
        let art = world.card_arts.get(&row).copied().unwrap_or(1).max(1);
        let kind = world.card_kinds.get(&card.cid).copied().unwrap_or(1);
        let limit = regulation.as_ref().map_or(3, |r| {
            if yo3_data::Regulation::NEVER_ALLOWED.contains(&card.cid) { 0 } else { r.limit(card.cid).min(3) }
        });
        out.push_str(&format!("{row}|{}_{art}|{kind}|{limit}\n", card.cid));
    }
    out
}

/// A banlist's cards for the team screen's Change Regulations (`/web/tag/banlist?b=BANLIST`, the game's deck_edit_reg.swf
/// answered by the team screen): `default|COPIES` (of a card in no list), then a `COPIES|row|<cid>_<art>` line per listed
/// card, the thumbnail as in [`decks`]; each list in card-row order, so the game's cards come before the added ones.
pub fn banlist(world: &World, query: &str) -> Option<String> {
    let regulation = world.regulation(query.strip_prefix("b=")?.parse().ok()?)?;
    // A card with several artworks has a row each: its first.
    let mut rows: HashMap<u16, u16> = HashMap::new();
    for (row, card) in &world.cards {
        rows.entry(card.cid).and_modify(|r| *r = (*r).min(*row)).or_insert(*row);
    }
    let mut out = format!("default|{}\n", regulation.default_limit);
    for (copies, list) in regulation.lists.iter().enumerate() {
        let mut listed: Vec<(u16, u16)> = list.iter().filter_map(|cid| Some((*rows.get(cid)?, *cid))).collect();
        listed.sort_unstable();
        listed.dedup();
        for (row, cid) in listed {
            out.push_str(&format!("{copies}|{row}|{cid}_{}\n", world.card_arts.get(&row).copied().unwrap_or(1).max(1)));
        }
    }
    Some(out)
}

/// A choice from `/web/tag/choose?l=ID&o=ID&p=ID` (leader, its partner, the player's partner): None unless all three are
/// NPC ids of this server.
pub fn parse_choice(world: &World, query: &str) -> Option<Choice> {
    let mut get = HashMap::new();
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            get.insert(k, v.parse::<u32>().ok()?);
        }
    }
    let known = |k: &str| get.get(k).copied().filter(|id| world.npcs.contains(id));
    Some(Choice { leader: known("l")?, leader_partner: known("o")?, partner: known("p")? })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Hall's Select Deck (deck_holder_d.swf) reads each card's thumbnail name and the counts by kind.
    #[test]
    fn a_characters_decks_list_each_level_with_its_cards_and_counts_issue_97() {
        let mut world = World::new(vec![]);
        let card = |cid| crate::translate::CardStats { cid, atk: 0, def: 0, level: 0, attribute: 0, race: 0 };
        for (row, cid, kind, art) in [(1, 4007, 0, 1), (2, 4041, 1, 2), (3, 5000, 13, 1), (4, 6000, 17, 1), (5, 7000, 14, 1)] {
            world.cards.insert(row, card(cid));
            world.card_kinds.insert(cid, kind);
            world.card_arts.insert(row, art);
        }
        world.npc_titles.insert(123, "Blue-Eyes".into());
        let deck = |main: Vec<u16>, extra: Vec<u16>| crate::front::Deck { id: 0, name: String::new(), main, extra, side: vec![5], protector: 0 };
        world.npc_decks.insert(123, deck(vec![1, 1, 2, 3], vec![4]));
        world.npc_decks.insert(125, deck(vec![2], vec![]));
        assert_eq!(decks(&world, 1), "deck|0|Blue-Eyes\nm|1|4007_1\nm|1|4007_1\nm|2|4041_2\nm|3|5000_1\ne|4|6000_1\ns|5|7000_1\n\
            count|4|2|1|0|1|0|1|0|1|1\ndeck|2|\nm|2|4041_2\ns|5|7000_1\ncount|1|0|1|0|0|0|0|0|0|1\n");
    }

    /// The team screen's Change Regulations: each list's cards by copies allowed, a card once, in row order.
    #[test]
    fn a_banlists_cards_are_listed_by_copies_allowed_issue_97() {
        let mut world = World::new(vec![]);
        for (row, cid, art) in [(9, 4007, 2), (2, 4007, 1), (3, 4041, 1), (4, 5000, 1)] {
            world.cards.insert(row, crate::translate::CardStats { cid, atk: 0, def: 0, level: 0, attribute: 0, race: 0 });
            world.card_arts.insert(row, art);
        }
        world.regulations.insert(20, yo3_data::Regulation { id: 20, kind: 0, status: 0, name_id: 0,
            lists: [vec![4041, 4007], vec![9999], vec![5000], vec![]], default_limit: 3, record: yo3_proto::Message::record() });
        assert_eq!(banlist(&world, "b=20").unwrap(), "default|3\n0|2|4007_1\n0|3|4041_1\n2|4|5000_1\n");
        assert_eq!((banlist(&world, "b=21"), banlist(&world, "")), (None, None));
    }

    /// The player's own decks (#97): each known row's thumbnail and kind, unknown rows and words left out.
    #[test]
    fn the_players_own_cards_come_with_their_thumbnail_and_kind_issue_97() {
        let mut world = World::new(vec![]);
        let card = |cid| crate::translate::CardStats { cid, atk: 0, def: 0, level: 0, attribute: 0, race: 0 };
        world.cards.insert(1, card(4007));
        world.cards.insert(3, card(5000));
        world.card_kinds.insert(4007, 0);
        world.card_kinds.insert(5000, 13);
        world.card_arts.insert(3, 2);
        assert_eq!(cards(&world, "r=1,2,x,3"), "1|4007_1|0|3\n3|5000_2|13|3\n");
        assert_eq!(cards(&world, "q=1"), "");
        // Under a banlist each card says the copies it allows: the holder marks forbidden, limited and semi-limited ones.
        let lists = [vec![4007], vec![], vec![], vec![]];
        let banlist = yo3_data::Regulation { id: 20, kind: 0, status: 0, name_id: 0, lists, default_limit: 3, record: yo3_proto::Message::record() };
        world.regulations.insert(20, banlist);
        assert_eq!(cards(&world, "r=1,3&b=20"), "1|4007_1|0|0\n3|5000_2|13|3\n");
        assert_eq!(cards(&world, "r=1&b=99"), "1|4007_1|0|3\n", "a banlist the server doesn't know limits nothing");
    }

    /// The team screen's banlist (#97): every one the player may pick and theirs now, after the roster.
    #[test]
    fn the_roster_lists_the_banlists_and_the_players_own_issue_97() {
        let mut world = World::new(vec![]);
        world.banlists = vec![(3, "Unlimited".into()), (20, "Season 16".into())];
        let roster = roster(&world, None, Some("Yugi"), 20);
        assert!(roster.ends_with("you|Yugi\nbanlist|3|Unlimited\nbanlist|20|Season 16\nmine|20\nturn|180\nlp|8000\n"), "{roster}");
    }

    /// The team screen's rules line says the LP a duel against the computer starts with: the live start-lp setting.
    #[test]
    fn the_roster_says_the_starting_lp_issue_97() {
        let world = World::new(vec![]);
        world.settings.set("start-lp", "4000").unwrap();
        assert!(roster(&world, None, None, 20).ends_with("mine|20\nturn|180\nlp|4000\n"));
    }

    /// The Hall's choice survives a restart (it lived in memory only before).
    #[test]
    fn a_saved_team_is_read_back_after_a_restart_issue_97() {
        let dir = std::env::temp_dir().join(format!("yo3-tag-teams-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("tag_teams.json");
        let mut choices = Choices::load(&file);
        choices.set(7, Choice { leader: 123, leader_partner: 127, partner: 121 });
        let again = Choices::load(&file);
        assert_eq!(again.get(7), Some(Choice { leader: 123, leader_partner: 127, partner: 121 }));
        assert_eq!(again.get(8), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_tag_face_is_the_slot_and_the_level() {
        assert_eq!(face(120), 0);
        assert_eq!(face(128), 2 | 2 << 12);
        assert_eq!(face(196), 25 | 1 << 12);
    }

    #[test]
    fn an_npc_ids_slot_is_its_character() {
        assert_eq!(slot(120), 0);
        assert_eq!(slot(122), 0);
        assert_eq!(slot(195), 25);
    }
}
