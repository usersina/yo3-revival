//! #75 against the real game files (skipped unless the game is installed, YO3_GAME_DIR or the default Wine path):
//! `engine/added-cards.json`'s rows extend every card file, the game's own rows stay as they were, and the new rows are
//! found by Konami id, by name, by text and in both display orders.
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use yo3_data::added::{Added, Group, Switches, extend_files};
use yo3_data::{CardDb, Ypk, default_game_dir};

fn game() -> Option<Ypk> {
    let dir = std::env::var_os("YO3_GAME_DIR").map(PathBuf::from).unwrap_or_else(default_game_dir);
    let path = dir.join("package/data002.ypk");
    if !path.is_file() { eprintln!("game not installed; skipping"); return None }
    Some(Ypk::open(path).unwrap())
}

fn added() -> Added {
    Added::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine")).unwrap()
}

fn u16s(b: &[u8]) -> Vec<u16> { b.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect() }

#[test]
fn the_added_cards_extend_the_games_files_and_leave_its_cards_alone() {
    let Some(ypk) = game() else { return };
    let added = added();
    assert!(!added.is_empty(), "engine/added-cards.json lists the first card");
    let read = |n: &str| ypk.read(n).unwrap();
    let out: HashMap<String, Vec<u8>> = extend_files(read, &added).unwrap().into_iter().collect();
    let file = |n: &str| out.get(&format!("data/bin#/{n}.bin")).cloned().unwrap_or_else(|| ypk.read(&format!("data/bin#/{n}.bin")).unwrap().unwrap());
    let original = CardDb::parse(&file_orig(&ypk, "CARD_Prop"), &file_orig(&ypk, "CARD_Indx_E"), &file_orig(&ypk, "CARD_Name_E"), &file_orig(&ypk, "CARD_Desc_E"));
    let extended = CardDb::parse(&file("CARD_Prop"), &file("CARD_Indx_E"), &file("CARD_Name_E"), &file("CARD_Desc_E"));
    assert_eq!(extended.len(), original.len() + added.cards.len());
    for card in original.iter() {
        let same = extended.by_row(card.row).unwrap();
        assert_eq!((same.words, &same.name, &same.desc), (card.words, &card.name, &card.desc), "row {} changed", card.row);
    }
    let quasar = extended.by_cid(9709).expect("Shooting Quasar Dragon by its Konami id");
    assert_eq!((quasar.row, quasar.name.as_str(), quasar.atk, quasar.def, quasar.level, quasar.kind), (4834, "Shooting Quasar Dragon", 4000, 4000, 12, 18));
    assert!(quasar.extra_deck() && quasar.desc.starts_with("1 Tuner Synchro Monster + 2+ non-Tuner Synchro Monsters\r"));
    // The id lookup: base + i -> row, as 0x536FF0 builds it (the lowest id of all rows: a stand-in may be below 3900).
    let base = extended.iter().map(|c| c.cid).filter(|&c| c != 0).min().unwrap();
    assert_eq!(u16s(&file("CARD_IntID"))[usize::from(9709 - base)], 4834);
    // Every language's index, names and texts; the readings' index and names.
    for lang in ["E", "F", "G", "I", "J", "K", "S", "R"] {
        let index = file(&format!("CARD_Indx_{lang}"));
        assert_eq!(index.len(), (4834 + added.cards.len() + 1) * 8, "CARD_Indx_{lang}");
        let lang_db = CardDb::parse(&file("CARD_Prop"), &index, &file(&format!("CARD_Name_{lang}")),
            &if lang == "R" { vec![] } else { file(&format!("CARD_Desc_{lang}")) });
        assert_eq!(lang_db.by_row(4834).map(|c| c.name.as_str()), Some("Shooting Quasar Dragon"), "{lang}");
    }
    // Both display orders hold the row once; Sort2 (alphabetical) between "Shooting Star Dragon"'s neighbours.
    for lang in ["E", "F", "G", "I", "J", "K", "S"] {
        for sort in ["CARD_Sort_", "CARD_Sort2_"] {
            let rows = u16s(&file(&format!("{sort}{lang}")));
            assert_eq!(rows.iter().filter(|&&r| r == 4834).count(), 1, "{sort}{lang}");
        }
    }
    let sort2 = u16s(&file("CARD_Sort2_E"));
    let at = sort2.iter().position(|&r| r == 4834).unwrap();
    let name = |i: usize| extended.by_row(sort2[i]).unwrap().name.to_lowercase();
    assert!(name(at - 1) <= "shooting quasar dragon".into() && name(at + 1) > "shooting quasar dragon".into(), "{} < Quasar < {}", name(at - 1), name(at + 1));
}

fn file_orig(ypk: &Ypk, n: &str) -> Vec<u8> { ypk.read(&format!("data/bin#/{n}.bin")).unwrap().unwrap() }

/// A banlist file as the game reads it (0x52DB30, 0x51A930): its four lists and the copies of an unlisted card.
fn banlist(blob: &[u8]) -> yo3_data::Regulation {
    let rule = yo3_proto::decode_file(blob).unwrap();
    let list = |k: &str| rule.get(k).and_then(yo3_proto::Value::as_bytes).map(|b| b.as_chunks::<2>().0.iter().map(|c| u16::from_be_bytes(*c)).collect()).unwrap_or_default();
    yo3_data::Regulation { id: 0, kind: 0, status: 0, name_id: 0, lists: ["card0", "card1", "card2", "card3"].map(list),
        default_limit: rule.get("addition_card").and_then(yo3_proto::Value::as_u32).unwrap_or(3), record: rule }
}

#[test]
fn every_banlist_forbids_the_cards_out_of_play_and_nothing_else() {
    // The server serves the added cards with the groups it has off (`off_groups`): the launcher then writes each of the
    // game's 20 banlists (Unlimited too) with the cards out of play allowed no copy, so Edit Deck marks them and the
    // game's own deck check refuses them. The cards in play and the game's own keep their limits; all on, nothing.
    let Some(ypk) = game() else { return };
    let added = added();
    let read = |n: &str| ypk.read(n).unwrap();
    let all = Added::parse(&added.render_for(&Switches::ALL)).unwrap();
    assert!(all.off_groups.is_empty() && extend_files(read, &all).unwrap().iter().all(|(n, _)| !n.starts_with("data/regulation/")));
    // D - Boost (an anime card) names D - Force (a Legacy Booster): it needs both.
    let boost = added.cards.iter().find(|c| c.name == "D - Boost").expect("D - Boost");
    assert_eq!((boost.group(), &boost.needs), (Group::LegacyEpisodes, &vec![Group::LegacyBoosters]));
    for group in Group::ALL {
        assert!(added.cards.iter().filter(|c| !c.token && c.group() == group).count() > 100, "{group:?}");
        let switches = Switches::ALL.with(group, false);
        let off = Added::parse(&added.render_for(&switches)).unwrap();
        assert!(off.hash() != all.hash(), "another folder of files for the launcher");
        let out: HashMap<String, Vec<u8>> = extend_files(read, &off).unwrap().into_iter().collect();
        assert!(out.contains_key("data/regulation/3.y3r"), "Unlimited, which forbids nothing of its own, is written too");
        for id in [1, 3, 20] {
            let name = format!("data/regulation/{id}.y3r");
            let game = banlist(&ypk.read(&name).unwrap().expect("the game's banlist"));
            let ours = out.get(&name).map_or_else(|| game.clone(), |b| banlist(b));
            for card in added.cards.iter().filter(|c| !c.token) {
                let want = if card.in_play(&switches) { game.limit(card.cid) } else { 0 };
                assert_eq!(ours.limit(card.cid), want, "{group:?} off, banlist {id}: {}", card.name);
            }
            for cid in [4007, 4342, 4966] {
                assert_eq!(ours.limit(cid), game.limit(cid), "banlist {id}: card {cid} keeps its limit");
            }
        }
    }
}

#[test]
fn the_anime_collection_pack_holds_the_anime_only_cards_and_names_itself_in_every_language() {
    // Pack 300's file (pack 1's record with its own id, texts, picture and cards) and the UI text tables with its name
    // and description, read back as the game reads them.
    let Some(ypk) = game() else { return };
    let mut added = yo3_data::added::Added { first_row: 5, ..Default::default() };
    let card = |row: u16, rarity: u32, anime_only: bool, token: bool| yo3_data::added::AddedCard { row, cid: 9000 + row, passcode: 1, name: format!("C{row}"),
        desc: String::new(), a: 0, b: rarity << 24, genre: 0, anime_only, token, boss: false, needs_more: false, group: None, needs: vec![], stand_ins: vec![], note: String::new() };
    let boss = yo3_data::added::AddedCard { boss: true, ..card(10, 0, true, false) };
    added.cards = vec![card(5, 0, true, false), card(6, 4, true, false), card(7, 0, true, false), card(8, 0, false, false), card(9, 0, true, true), boss];
    assert_eq!(yo3_data::added::anime_pack_tiers(&added), vec![vec![5, 7], vec![6]], "Commons, then Rares; the printed card, the Token and the Boss Duel card left out");
    let read = |n: &str| ypk.read(n).ok().flatten();
    let mut files = yo3_data::added::pack_files(&read, &added).unwrap();
    files.extend(yo3_data::added::text_files(&read, &added).unwrap());
    let pack = files.iter().find(|(n, _)| n == "data/pack/300.y3a").expect("the pack file");
    let record = yo3_proto::decode_file(&pack.1).unwrap();
    assert_eq!(record.get("pack_image").and_then(yo3_proto::Value::as_str).as_deref(), Some("YO3_ANIME_1.png"));
    assert_eq!(record.get("name_id").and_then(yo3_proto::Value::as_str).as_deref(), Some("23120"));
    assert_eq!(record.get("pack").and_then(yo3_proto::Value::as_bytes), Some(&[0, 5, 0, 7, 0, 6][..]));
    let tables: Vec<_> = files.iter().filter(|(n, _)| n.starts_with("data/text/txttbl_")).collect();
    assert_eq!(tables.len(), 7, "every language");
    for (name, table) in tables {
        let texts = yo3_data::parse_texts(table);
        assert_eq!(texts.get(&23120).map(String::as_str), Some("Anime Collection"), "{name}");
        let before = yo3_data::parse_texts(&ypk.read(name).unwrap().unwrap());
        assert_eq!(texts.len(), before.len() + 2 + 2 * yo3_data::added::SPECIAL_PACKS.len() + 75, "{name}: the game's texts all kept, and its 75 NPC decks' titles");
        assert_eq!(texts.get(&23000), before.get(&23000), "{name}: pack 1's name unchanged");
    }
}

#[test]
fn a_printed_pack_holds_its_batches_cards_and_names_itself_in_every_language() {
    // Pack 301 (Fusion Dimension): the printed cards whose note starts with one of its batches, by rarity, nothing
    // anime-only, no Token; its file beside the Anime Collection's and its texts 23122-23123 in every table.
    let Some(ypk) = game() else { return };
    let card = |row: u16, rarity: u32, anime_only: bool, note: &str| yo3_data::added::AddedCard { row, cid: 9000 + row, passcode: 1,
        name: format!("C{row}"), desc: String::new(), a: 0, b: rarity << 24, genre: 0, anime_only, token: false, boss: false, needs_more: false, group: None, needs: vec![], stand_ins: vec![], note: note.into() };
    let added = yo3_data::added::Added { first_row: 5, cards: vec![card(5, 0, false, "Post-5D's batch 1: Frightfur (Sora, ARC-V)"),
        card(6, 2, false, "Post-5D's batch 2: Predaplant (Yuri, ARC-V)"), card(7, 0, false, "first added card"),
        card(8, 0, true, "Post-5D's batch 1: an anime card"), card(9, 4, false, "Post-5D's batch 1: Frightfur")], ..Default::default() };
    let pack = &yo3_data::added::PRINTED_PACKS[0];
    assert_eq!(yo3_data::added::printed_pack_tiers(&added, pack), vec![vec![5], vec![9], vec![6]], "Common, Rare, Ultra; other batches and anime-only cards left out");
    let read = |n: &str| ypk.read(n).ok().flatten();
    let mut files = yo3_data::added::pack_files(&read, &added).unwrap();
    let anime = files.iter().find(|(n, _)| n == "data/pack/300.y3a").expect("the Anime Collection, with the anime-only card");
    assert_eq!(yo3_proto::decode_file(&anime.1).unwrap().get("pack").and_then(yo3_proto::Value::as_bytes), Some(&[0, 8][..]));
    files.extend(yo3_data::added::text_files(&read, &added).unwrap());
    let file = files.iter().find(|(n, _)| n == "data/pack/301.y3a").expect("the pack file");
    let record = yo3_proto::decode_file(&file.1).unwrap();
    assert_eq!(record.get("pack_image").and_then(yo3_proto::Value::as_str).as_deref(), Some("YO3_FUSION_1.png"));
    assert_eq!(record.get("name_id").and_then(yo3_proto::Value::as_str).as_deref(), Some("23122"));
    assert_eq!(record.get("pack").and_then(yo3_proto::Value::as_bytes), Some(&[0, 5, 0, 9, 0, 6][..]));
    for (name, table) in files.iter().filter(|(n, _)| n.starts_with("data/text/txttbl_")) {
        let texts = yo3_data::parse_texts(table);
        assert_eq!(texts.get(&23122).map(String::as_str), Some("Fusion Dimension"), "{name}");
        assert!(texts.get(&23123).is_some_and(|d| d.contains("Frightfurs")), "{name}");
    }
}

/// The Special Packs (#137): their texts free in the game's tables, their pictures the game's, and their file named as the
/// present window reads it, without cards.
#[test]
fn the_special_packs_have_free_texts_and_pictures_the_game_ships() {
    let Some(ypk) = game() else { return };
    let read = |n: &str| ypk.read(n).ok().flatten();
    let files = yo3_data::added::pack_files(&read, &yo3_data::added::Added::default()).unwrap();
    let game = yo3_data::parse_texts(&read("data/text/txttbl_E.bin").unwrap());
    let mut texts = std::collections::HashSet::new();
    for pack in &yo3_data::added::SPECIAL_PACKS {
        assert!(!yo3_data::added::PRINTED_PACKS.iter().any(|p| p.id == pack.id), "{}: a printed pack's id", pack.name);
        for id in [pack.name_text, pack.desc_text] {
            assert!(yo3_data::added::PRINTED_PACK_TEXTS.iter().any(|r| r.contains(&id)) && texts.insert(id) && !game.contains_key(&id), "text {id}");
            assert!(!yo3_data::added::PRINTED_PACKS.iter().any(|p| p.name_text == id || p.desc_text == id), "text {id} is a printed pack's");
        }
        for share in yo3_data::added::SPECIAL_ODDS { assert!(pack.description.contains(&format!("{share}%")), "{}: {share}% told", pack.name) }
        assert!(read(&format!("data/img/pack/{}", pack.image)).is_some(), "{}: {}", pack.name, pack.image);
        let file = files.iter().find(|(n, _)| *n == format!("data/pack/{}.y3a", pack.id)).expect("the pack file");
        let record = yo3_proto::decode_file(&file.1).unwrap();
        assert_eq!(record.get("name_id").and_then(yo3_proto::Value::as_str), Some(pack.name_text.to_string()));
        assert_eq!(record.get("pack").and_then(yo3_proto::Value::as_bytes), Some(&[][..]));
    }
    assert_eq!(yo3_data::added::SPECIAL_ODDS.iter().sum::<u32>(), 100);
}

#[test]
fn every_card_of_the_post_5ds_batches_is_in_a_pack() {
    // The committed list: each printed card of a batch a printed pack names (not its Tokens) is in that pack, and the pack
    // has every tier.
    let added = added();
    for pack in &yo3_data::added::PRINTED_PACKS {
        let tiers = yo3_data::added::printed_pack_tiers(&added, pack);
        let rows: std::collections::HashSet<u16> = tiers.iter().flatten().copied().collect();
        let batch: Vec<_> = added.cards.iter().filter(|c| !c.anime_only && !c.token && pack.notes.iter().any(|n| c.note.starts_with(n))).collect();
        assert!(!batch.is_empty(), "{}: no cards", pack.name);
        assert!(batch.iter().all(|c| rows.contains(&c.row)), "{}: a batch card outside the pack", pack.name);
        assert_eq!(tiers.len(), 4, "{}: Common, Rare, Super and Ultra all present", pack.name);
    }
    // And no batch was added without a pack to get its cards from.
    let forgotten: Vec<_> = added.cards.iter().filter(|c| c.note.starts_with("Post-5D's batch") && !c.token)
        .filter(|c| !yo3_data::added::PRINTED_PACKS.iter().any(|p| p.notes.iter().any(|n| c.note.starts_with(n))))
        .map(|c| (&c.name, &c.note)).collect();
    assert!(forgotten.is_empty(), "in no pack: {forgotten:?}");
}

/// The custom NPC slots (`CUSTOM_NPC_SLOTS`, 25-99) have their texts to themselves in every language: the name and help
/// (`0x5208 + 2 * slot`), each level's deck title (`deck_title_text`) and the 300 lines
/// (`62000 + 300 * slot`). The next slot's name is a text the game has, which `with_texts` would overwrite.
#[test]
fn the_custom_npc_slots_texts_are_free_in_every_language() {
    use yo3_data::added::{AddedNpc, AddedNpcLevel, CUSTOM_NPC_SLOTS, LANGUAGES};
    let Some(ypk) = game() else { return };
    let npc = |slot: u32| AddedNpc { slot, name: "N".into(), help: "H".into(), series: 0, body: 0, figure: None, cutin_bg: None, ace: None, trump: None,
        levels: (0..3).map(|_| AddedNpcLevel { title: "T".into(), anime_title: None, classic_title: None, deck: vec![], extra: vec![], anime_deck: vec![], anime_extra: vec![], anime_waiting: vec![], classic_deck: vec![], classic_extra: vec![] }).collect(),
        lines: (0..300).map(|n| (n.to_string(), "L".into())).collect() };
    for lang in LANGUAGES {
        let texts = yo3_data::parse_texts(&ypk.read(&format!("data/text/txttbl_{lang}.bin")).unwrap().unwrap());
        let taken = |id: &u32| texts.get(id).is_some_and(|t| !t.is_empty());
        // The game's unlisted 26th NPC's texts, which no screen shows (the roster leaves it out; Dartz has taken them
        // since he came): its name and help (21050-21051, "メインNPC名前" in J and K, empty elsewhere). Neither the
        // client's code nor its Flash screens name either (checked 2026-11-27).
        let placeholder = |id: u32| matches!(id, 21050 | 21051);
        for slot in CUSTOM_NPC_SLOTS {
            for (id, _) in npc(slot).texts().into_iter().filter(|(id, _)| !placeholder(*id)) {
                assert!(!taken(&id), "{lang}: slot {slot}'s text {id} is the game's {:?}", texts[&id]);
            }
        }
        let next = npc(CUSTOM_NPC_SLOTS.end() + 1).texts();
        assert!(next.iter().any(|(id, _)| taken(id)), "{lang}: the slot after the last has free texts too");
    }
}

/// The custom NPCs drawn from a figure are kept between builds (`Build::npc_cache`): an update that changes no NPC draws
/// none again and gives the same files, an NPC that changed is drawn again and its old drawing goes, and the progress
/// counts every NPC.
#[test]
fn a_custom_npcs_drawing_is_kept_until_it_changes() {
    use std::sync::{Arc, atomic::Ordering::Relaxed};
    use yo3_data::added::{Build, Progress, npc_files_with};
    let Some(ypk) = game() else { return };
    let mut added = added();
    let figure = added.npcs.iter().position(|n| n.figure.as_deref().is_some_and(|f| f.starts_with("avatar:"))).expect("an NPC drawn from a figure");
    added.npcs = vec![added.npcs[figure].clone()];
    let cache = std::env::temp_dir().join(format!("yo3-npc-cache-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache);
    let reads = std::sync::atomic::AtomicUsize::new(0);
    let read = |n: &str| { reads.fetch_add(1, Relaxed); ypk.read(n).unwrap() };
    let progress = Arc::new(Progress::default());
    let build = Build { npc_cache: Some(cache.clone()), progress: Some(progress.clone()) };
    let entries = || std::fs::read_dir(&cache).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect::<Vec<_>>();
    let drawn = npc_files_with(&read, &added, &build).unwrap();
    let drawing = reads.swap(0, Relaxed);
    assert_eq!((progress.characters.load(Relaxed), progress.characters_total.load(Relaxed)), (1, 1));
    let first = entries();
    assert_eq!(first.len(), 1, "one entry: {first:?}");
    let kept = npc_files_with(&read, &added, &build).unwrap();
    assert_eq!(kept, drawn, "the kept files are the drawn ones");
    // Not drawn again: a kept drawing reads only its body (and the game's 25 portraits, as every build), none of its parts
    // (drawing Dartz read 61 files, the mannequin he falls back to without `assets/konami-based` 44, keeping either 26).
    let keeping = reads.load(Relaxed);
    assert!(keeping + 10 < drawing, "not drawn again: {keeping} reads, drawing took {drawing}");
    added.npcs[0].name.push_str(" II");
    npc_files_with(&read, &added, &build).unwrap();
    let after = entries();
    assert!(after.len() == 1 && after != first, "the changed NPC's new drawing replaced the old: {after:?}");
    let _ = std::fs::remove_dir_all(&cache);
}

#[test]
fn the_text_ids_we_reserve_are_free_in_every_language() {
    // Our own texts must not replace the game's: every id range we write into the UI text tables is empty in all seven.
    let Some(ypk) = game() else { return };
    use yo3_data::added::*;
    let mut ranges: Vec<(&str, std::ops::Range<u32>)> = vec![("the Anime Collection", ANIME_PACK_NAME..ANIME_PACK_DESC + 1),
        ("the banlists' names", BANLIST_NAME_TEXT..BANLIST_NAME_TEXT + MAX_BANLISTS as u32),
        ("official decks", OFFICIAL_DECK_TEXTS + 2..OFFICIAL_DECK_TEXTS + 2 * u32::from(OFFICIAL_DECK_SLOTS)),
        ("avatar items", AVATAR_TEXTS)];
    ranges.extend(PRINTED_PACK_TEXTS.iter().map(|r| ("printed packs", r.clone())));
    for lang in LANGUAGES {
        let table = ypk.read(&format!("data/text/txttbl_{lang}.bin")).ok().flatten().expect("the table");
        let texts = yo3_data::parse_texts(&table);
        for (what, range) in &ranges {
            let taken: Vec<u32> = range.clone().filter(|id| texts.contains_key(id)).collect();
            assert!(taken.is_empty(), "{what}: {lang} already has {taken:?}");
        }
    }
}
