//! Tag duels against the computer (#97): the Tag Duel Hall's roster and each account's choice.
//!
//! The Hall (the connection DLL's own Flash movie on the map, `tools/mod/flash/tag-hall`) reads the roster at
//! `/web/tag/roster` through the launcher's relay and saves the player's four seats at `/web/tag/choose`. Its partner and
//! the opponents are NPC ids: a character's slot picks the portrait and name, its level (`id - 120 - 3 * slot`) the deck,
//! as Kaiba Corporation lists them. An NPC duel against the chosen leader at that level is then a tag duel
//! (`duel.rs`, `DuelSession::engine_opening`).
use std::collections::HashMap;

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

/// The saved choices, by account (an account's players share them: the Hall asks through its launcher's session).
#[derive(Default)]
pub struct Choices(HashMap<u32, Choice>);

impl Choices {
    pub fn get(&self, user_id: u32) -> Option<Choice> {
        self.0.get(&user_id).copied()
    }
    pub fn set(&mut self, user_id: u32, choice: Choice) {
        self.0.insert(user_id, choice);
    }
}

/// An NPC id's slot (its character).
pub fn slot(id: u32) -> u32 {
    id.saturating_sub(FIRST_NPC) / 3
}

/// The roster for the Hall, one line per NPC id, ordered by slot then level: `id|slot|level|series|name|deck title`, then
/// one `pair|leader slot|partner slot` line per anime pair whose characters this server has, then the account's saved
/// choice (`choice|leader|leader partner|partner`) if any. Plain lines, as ActionScript 2 has no JSON; `|` and line
/// ends are taken out of names.
pub fn roster(world: &World, choice: Option<Choice>) -> String {
    let clean = |s: &str| s.replace(['|', '\n', '\r'], " ");
    let mut ids: Vec<u32> = world.npcs.clone();
    ids.sort_unstable();
    ids.dedup();
    let mut out = String::new();
    for id in &ids {
        let Some(name) = world.npc_names.get(id) else { continue };
        let series = world.npc_series.get(id).copied().unwrap_or(match slot(*id) {
            0..=8 => 0,
            9..=16 => 1,
            _ => 2,
        });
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
    out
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

    #[test]
    fn an_npc_ids_slot_is_its_character() {
        assert_eq!(slot(120), 0);
        assert_eq!(slot(122), 0);
        assert_eq!(slot(195), 25);
    }
}
