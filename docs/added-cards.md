# Adding cards the game never had

Yu-Gi-Oh! ONLINE 3 closed in 2012 with 4834 cards. YO3 Revival can add cards printed since then, each played by its
real effects in duels and shown in the game like its own cards: Edit Deck, the trunk, the card panel, the duel field.
The first is **Shooting Quasar Dragon** (#75). This guide is for whoever adds the next ones: one card or a batch.

**Contents**

- [What a card needs](#what-a-card-needs)
- [Add one card](#add-one-card)
- [Test it](#test-it)
- [Its picture](#its-picture)
- [Its anime version](#its-anime-version)
- [Anime-only cards](#anime-only-cards)
- [The card switches](#the-card-switches)
- [Infinite ATK and LP](#infinite-atk-and-lp)
- [Give it to players](#give-it-to-players)
- [Which cards to add](#which-cards-to-add)
- [Add a batch](#add-a-batch)
- [How it reaches the game](#how-it-reaches-the-game)
- [Rules that never bend](#rules-that-never-bend)
- [When something goes wrong](#when-something-goes-wrong)

## What a card needs

Nothing about a card is typed by hand. Its name, text, type, attribute, race, Level and stats come from the pinned
EDOPro card database, its Konami id from the pinned `engine/card-ids.json`, and its effects from ProjectIgnis' card
script (all fetched by `engine/fetch.sh`). The client's own way of writing a card down is learned from the game's cards.
So a card can be added when:

- **The client can show it.** The card uses a kind and attribute the client can display, and a monster Type the client or DLL knows. Fusion, Synchro, Ritual,
  Effect, Tuner and Normal monsters work, and every kind of Spell and Trap the game has (Normal, Quick-Play, Continuous,
  Equip, Field and Ritual Spells; Normal, Continuous and Counter Traps); **Xyz, Link and Pendulum cards can't be added**
  (the client has no such kind and no place on the field for them). The packed row holds ATK and DEF in tens up to 5100
  (or `?`). [An active card profile can supply exact stats](client-internals.md#card-profiles-issue-60), but the add
  tool does not generate such overrides for added rows. Levels are 1 to 12. Four Types no game card has are taught to the client by the connection DLL (`tools/mod/new-types.h`,
  [client internals](client-internals.md#types-the-game-never-had)): **Illusion, Creator God, Wyrm and Yokai** are its races
  25–28 (`NEW_RACES` in the tool). Cyberse is not one (no Duel Monsters, GX or 5D's card is). A few kinds the
  client lacks are **shown as one it has** while the engine, which reads the database, plays the real one (`shown_type`
  and `FUSION_SPELL_SHOWN`): a Toon Fusion as a Fusion (Blue-Eyes Toon Ultimate Dragon), a Tuner Token as a Token
  (Sudri's Phantom Glimmer Token: the Synchro takes its Tuner from the engine), a Fusion Spell as a Fusion Effect
  Monster, as the game shows the printed Hermos Fusions (the anime's Big Bang Dragon Blow, LIGHT Warrior Level 1 with
  `?` ATK and DEF), and, as before, an Armor monster or a Magnet Warrior as an Effect Monster. A kind the panel's header
  can't say starts the card's text instead, as "[Anime]" does an anime card's (`hidden_kinds`): "[Tuner]" on the
  Token, "[Toon]" on the Toon Fusion, "[Equip Trap]" on an Equip Trap (the manga's Fit of Rage), shown as a Continuous
  Trap while the engine equips it.
- **The game doesn't have it already** (a card the game has keeps its row and is only changed through the
  [anime versions](anime-cards.md)).
- **Its script works under the rules the duels use.** Duels run EDOPro's core in Master Rule 2 mode (no Extra Monster
  Zone, no Pendulum Zones). A card from 2013 on may use mechanics the game never had: Pendulum Call is a Spell the
  client can show, but it works on Pendulum Zones. `--find` reads each card's script and notes the lines that use Xyz
  Materials or Monsters, Link, Pendulum Zones and Scales or the Extra Monster Zone, or a card with no script ("read
  first"). Read those lines: drop the card, or add it with `--checked` when they are harmless (a filter that only skips
  Xyz Monsters). About one card in eight that fits otherwise gets a note.
- **The client has a card for each Token it makes.** The client shows a Token only by a card of its own: the game's 75
  Token cards, or an added Token. `--find` reads the card's script, and its anime version's, for `Duel.CreateToken` and
  refuses the card while one of its Tokens is neither: add the Token in the same batch, by its name or `token:PASSCODE`
  (Blackwing - Steam the Cloak with "Steam Token"). A Token is a row like any added card, under a stand-in, with its
  passcode in the table's `token` column; the build marks it `"token": true` (kind 10, the game's Tokens' kind), and
  `"anime_only"` when only the anime database has it (the anime Gadget Box's Gadget Token). The server finds a Token's
  card by its id or name, shatters it when it leaves the field, and never gives or deals one. A Token whose card's effect
  gives its Type, Attribute or Level (a copy: Spirit Illusion's Doppelganger Token, Natural Selection's, Cell Division's)
  has none of its own in the database: its row stands in with Fiend, DARK, Level 1, and the engine's field report brings
  the real ones as it is summoned (the monster's record carries a Type or Attribute other than the row's). A Token made
  straight into a Spell & Trap Zone as an equip card (Reckless Parasite's) appears there like a card played there.
- **The pinned data knows it.** A card newer than the pins needs `engine/fetch.sh --update`
  ([development](development.md#the-rules-engine)).

`task cards:find` (`tools/engine/added-cards.py --find`) checks all of these for you, the script's by its notes.

**A newer card's id.** The client keeps a card's Konami id in 14 bits (16383 at most) and finds a card through a table
that starts at its lowest id (3900). Cards printed from about 2017 on have Konami ids beyond that, so such a card gets a
**stand-in id**: the lowest id from 3900 that no card has (not the game's, no Konami card's in the pinned data, no other
added card's). When those run out, it is the highest free id below 3900: no card has one, and the client's table then
starts at the lowest added id instead ([client internals](client-internals.md#card-ids-the-14-bit-field-and-the-lookups-range)). A launcher older than the release that
brought those ids can't prepare a list with one, and its game starts with no added card at all: before the first such
card reaches a server, raise its `min-launcher` setting to that release. `--find` picks it and writes it in the line's `stand_in` column; the client, the server and the rules
engine (`engine/added-cards.json`'s `cid`) all know the card by it, and `konami_id` keeps the real one. Everything that
takes a card's id (a scenario test, `--duel-field`, `tools/engine/cardtext.py`, the picture's file name) takes the
stand-in. The ids are few: on 2026-11-26 1,002 were free, and the anime-only batches still to add need about 860 of
them (837 cards and their Tokens). `--find` and `--add` end with the count (`Stand-in ids: N free after these`), and
`--find` gives none of the last 100 (`STAND_IN_RESERVE`), kept for fixes and for printed cards whose Konami ids are past
16383; a card that would need one is refused with the reason.

**What the tool also writes.** Edit Deck's **Search Key** filters (Special Summon, Destroy monster, Pierce, Flip
Effect...) read a card's genre bits (`CARD_Genre`). The tool learns them from the game's own cards: each genre bit is
set from the EDOPro categories and type flags that mark it on the game's cards with at least 85% precision (95% over
all), so Shooting Quasar Dragon is found under Special Summon, Cancel out Effect, Destroy monster, Multiple Attack and
Synchro. Bits with no such rule (Recover cards from Graveyard, Hand destruction, Increase/Decrease ATK/DEF, about half
of the game's marks) are left unset. A card's **rarity** (the gold or silver frame of the new-card reveal) is the
table's optional `rarity` column: empty for Common, or `rare`, `super`, `ultra`. The pinned data has no rarity, so
`--find` leaves it empty.

## Its group: the four files

The table is four files in `engine/added/`, one per group. A card's group is the switch that puts it in play, so a host
can choose, say, the 2011 game alone, or the game's era with its anime and none of the later series:

| File | Group | What goes in it |
| --- | --- | --- |
| `legacy-boosters.tsv` | Legacy Boosters | Printed cards for the game's era: DM, GX and 5D's decks, their archetypes and support, the era's other cards |
| `future-boosters.tsv` | Future Boosters | Printed cards of later series: ZEXAL, ARC-V and VRAINS decks, and the later staples imported decks asked for |
| `legacy-episodes.tsv` | Legacy Episodes | Anime-only cards of DM, GX and 5D's; the manga's (Yu-Gi-Oh! R) and the Boss Duel cards ride along |
| `future-episodes.tsv` | Future Episodes | Anime-only cards from ZEXAL on (Don Thousand's Boss Duel cards too) |

A printed card goes in a Boosters file, an anime-only card in an Episodes file (the build refuses the other way round);
a Token goes with the cards of its batch. Legacy or Future is the series the card's deck or duelist comes from, not its
print date: a later printing for an archetype of the game's era (a new Blue-Eyes) is Legacy. Rows still count across the
four files in one order, so a card can move to another group's file without changing its row: the generated
`engine/added-cards.json` gives each card its `group`.

The client has [room for 16,384 rows](client-internals.md#what-the-game-holds-a-fixed-number-of), the game's own included; a
test fails before the added cards pass them.

## Add one card

1. **Check it fits**, by its English name (any case), its passcode, or `cid:N` (its Konami id):

   ```bash
   task cards:find -- "Black Rose Moonlight Dragon"
   task cards:find -- 18847598           # a passcode: names that differ between sources, homonyms
   ```

   It says `ok`, or why the card can't be added, and under an `ok` the script lines to read first, if any. It also
   prints the lines both tables will get (the next row, the Konami id, the stand-in id when it needs one; for a printed
   card, the line for `engine/anime/cards.tsv`, which every card a player can hold has) and what
   `tools/engine/anime-map.py` will make of its anime version: mapped, or held and why, with the fix when there is a
   usual one (a "?" ATK the anime database spells 0 needs a corrected record in `engine/anime/records.json`).
2. **Add it**, with a note for the table (who asked, the issue):

   ```bash
   task cards:add -- "Black Rose Moonlight Dragon" --group legacy-boosters --note "asked by Alice (#80)"
   ```

   `--group` names [its file](#its-group-the-four-files). This writes its line at the end of that file and a printed card's line in `engine/anime/cards.tsv` (in
   id order), then runs the three generators: `tools/engine/added-cards.py` (`engine/added-cards.json`, the file the
   server and the launcher read), `tools/engine/anime-map.py` and `tools/engine/anime-pictures.py` (Desktop's
   [picture list](#its-picture)). It writes nothing unless every card fits, nor while a card has notes you haven't
   read (`--checked` once you have). The build refuses anything wrong with the table (a row out of order, a card the
   game has, a kind the client can't show, a Konami id beyond 16383 without a stand-in, a stand-in some card already
   has); a table edited by hand is checked the same way.
3. **Write its scenario tests** and check it live ([test it](#test-it)), then `task check:added`.
4. **Record it:** the card in `docs/features.md`'s row for added cards, and a line in `CHANGELOG.md` in players' words.

The data steps take a minute. Most of the work is step 3: each effect needs a test that plays it.

## Test it

**Without writing anything**, every added card is already covered by two tests: `added_cards_smoke.rs` puts each one on
the field (and a copy in hand) and plays two turns each way through the real core, so a script that errors or a card the
client's view can't follow fails at once; and the duel check's `duels_with_the_added_cards` self-plays duels full of
added cards (anime versions off, then on with the anime-only ones). `task check:added` runs them, with the added
cards' scenarios and the generated files' checks, after a fresh build of the rules engine.

The smoke test runs in tiers, so it keeps up as the cards grow:

| Where | What plays |
| ----- | ---------- |
| Every run (`cargo nextest run`, `task check`, CI) | Every card's script loads and registers its effects: one duel per mode starts with every added card in a Deck (a second). Then today's tenth plays its two turns (rows ending in the day's digit, so each card plays within ten days; `YO3_SMOKE_SLICE=n` picks another) |
| `task check:smoke` (after changing cards) | That tenth and the cards changed since the newest release tag, the working tree included: new or changed rows of the group files in `engine/added/`, cards whose own script in `engine/overrides/` changed, and cards calling a function a changed shared procedure there defines (`proc_equip.lua`'s `aux.AddEquipProcedure`...) |
| `task check:added`, `tools/check.py rust` and the release job | Every card, in the release build (about five minutes for 500 cards; the debug build took most of an hour) |

`YO3_SMOKE=all`, `changed` or rows (`5217-5258,5300`) picks the cards by hand.

**A scenario test for each effect** in `crates/yo3-server/tests/added_cards.rs`. A scenario plays a duel through the
real rules engine and checks both players' views of the board after every step, the same check every duel gets with
`--duel-check`. Two ways to start:

- **From the game's cards**, when how it is summoned is the point (`Scenario::start` with both decks, then
  `Summon`, `SpSummon`, `Activate`, `Attack`, `Chain`, `EndTurn`): Quasar's test Synchro Summons it from two Ally of
  Justice Catastor and Formula Synchron, all cards of the game.
- **With the board in place** (`Scenario::start_field`, the spawn tool): the card already on the field, in a hand or
  the Graveyard, so one effect is tested without the turns it takes to summon. `Spawn { team, place, cid }` with `place`
  one of `Hand`, `Monster`, `MonsterDefense`, `MonsterSet`, `Spell`, `SpellSet`, `Grave`, `Banished`; a spawned
  card comes from that player's deck or Extra Deck, so put it there.

**The per-card fuzz** (`tests/card_fuzz.rs`, `task check:fuzz`): each chosen card plays self-played duels from its
player's opening hand (an Extra Deck card from the Extra Deck), anime versions off and, when it has one, on, with the
cards its text names in quotes in the same Deck ("Toon World", "Destiny HERO"), so its conditions can come up. The card's
player takes an action with it whenever one is on offer, three times in four. A failing duel fails the test (the
client's view leaving the engine's, a script error, an answer slower than 5 s); the report (`target/tmp/card-fuzz.json` for chosen cards, `card-fuzz-0.json`
to `-7.json` for the default every-15th, played in eight tests side by side; and the flagged cards on stderr) lists each effect a player activates, read from its script, that never activated, and
each that resolved at least twice without showing a declared outcome (a Special Summon that never came:
`duelcheck/promises.rs`). Those are the cards a scenario test should look at. Choose the cards with
`YO3_FUZZ_ROWS=5206-5300` (rows) or `YO3_FUZZ_CARDS=11173,5180`, and `YO3_FUZZ_DUELS=8` for a batch (3 by default; the
default run takes every 15th added card). Votis also plays a separate fixed Deck full of same-name targets,
so its conditional banish and search do not depend on the random card pool. Its report names the fixture. A missing
result in random play alone is a coverage lead, not proof of a broken effect: the legal target might not be available
or the player may decline an optional choice.

Choices are steered as a player makes them: `s.prefer(&[(team, cid)])` for the cards picked (targets, discards,
Tributes), `s.prefer_most(true)` to pick as many of them as the choice allows ("up to 2", "any number"),
`s.choose_options(&[i])` for an effect's options ("Select effect to activate"), `s.declare_card(Some(cid))` for a
declared card name, `s.declare_number(Some(n))` for a declared number, `s.prefer_position(..)` for a position and
`s.decline(&[cid])` to say no to those cards' optional triggers ("use this effect?" is yes by default; a chance to chain
an optional effect already passes unless the plan says `Chain`). A one-card-at-a-time choice (a Tribute asked card by
card) takes the preferred cards only with `prefer_most(true)`; `prefer` replaces the whole list, so a test that ends a
turn keeps the fillers in it for the hand-size discard.

Each test names the card text it checks, and asserts the result, not only that nothing broke:
`s.attack_of(team, cid)`, `s.count(team, place, cid)`, `s.lp(team)`, and `s.problems.is_empty()` after each step (a
difference between the engine and the players' views).

```rust
let field = [Spawn { team: 0, place: Monster, cid: QUASAR }, Spawn { team: 1, place: Hand, cid: DARK_HOLE }];
let mut s = Scenario::start_field(&dir, 5, 8000, [(&[KURIBOH; 40], &[SHOOTING_STAR]), (&[KURIBOH; 40], &[])], &field).unwrap();
s.run_both([&[EndTurn, Chain(QUASAR)], &[Activate(DARK_HOLE)]]).unwrap();
assert!(s.problems.is_empty(), "{:#?}", s.problems);
assert_eq!(s.attack_of(0, QUASAR), Some(4000), "Dark Hole was negated");
```

The self-played duels play an added card by its scripts at random; a scenario is what proves each effect does what
its text says.

Pitfalls the 2026-11-25 batch's scenarios met (`tests/anime_printed_*.rs`):

- **Only cards a player can hold.** An id the game lacks still runs in the engine; a newer added card goes by its
  stand-in, not its Konami id. `python3 tools/engine/check-test-ids.py FILE...` lists any other. In a new test, name the
  card instead: `scenario::card("Giant Axe Mummy")` gives the id the client knows (the game's cards and the added ones,
  from the repository's tables), and panics when no card or several have the name.
- **A spawned Fusion, Synchro or Ritual Monster was never properly summoned**, so nothing revives it from the Graveyard:
  summon it in the test when an effect revives it.
- **The anime Kuriboh** (anime cards on) negates an attack on itself and takes its ATK as damage, and offers to reduce
  damage from the hand: a filler deck of Kuriboh changes battles with anime cards on.
- **Check the helper card's own data** (`tools/engine/cardtext.py`): a "Rock" that is a Pyro tests nothing.

**NPC luck.** `task cards:find` flags chance mechanics in the selected script. Run
`python3 tools/engine/script-risks.py --luck` to review the whole pool, including the game's cards, additions, mapped
anime versions and local overrides. A match is a review hint. Reading the top of a Deck can also be a cost or a check.

- Coin tosses, dice and random selections use shared engine hooks. Check which result helps, who rolls and who
  benefits. For example, Snipe Hunter needs 2 through 5, and Needle Wall must roll again on 6.
- For a new guess or excavation, check the actual script's first read during resolution. Add its passcode and
  eligibility rule to `crates/yo3-engine/src/luck.lua` when appropriate. Test both versions if the anime script differs.
- Leave ordinary draws alone. Only Heart of the Underdog and the anime Berserker Soul get help on a single
  draw for a repeated reveal. Both stop getting help at two cards left. Test with and without a useful card in
  `crates/yo3-server/tests/npc_luck.rs`. For an NPC reaction use a public engine event in `signatures.rs`.

**Two patterns that broke duels**, which `task cards:find` points out under "script:" without holding the card back
(`tools/engine/script-risks.py` lists them for every script the engine plays):

- **A first card used unchecked after a cost**: a script checks that a target exists, pays its cost, then takes the first
  card chosen and uses it (`local tc=Duel.GetFirstTarget()` then `tc:IsRelateToEffect(e)`). When the cost leaves nothing
  to choose (the anime Orichalcos Sword of Sealing's discard set off a card that wiped the field), the Lua error stops
  the effect halfway; a live duel logs it and goes on, the self-play fails. Read the lines; when the cost can do that,
  write an override with a check (`engine/overrides/proc_equip.lua`, `c511004015.lua`).
- **An effect that widens a summon's materials** (Synchro Materials from the hand, Ritual Materials from the Graveyard):
  each time the engine lists the summons it searches more combinations, and the anime T.G. Cyber Magician (any monster
  in the hand) froze it past the live server's 30 s, until `engine/overrides/proc_synchro.lua` remembered the Synchro
  procedure's checks (`tests/synchro_memo.rs` holds its answers equal to ProjectIgnis'). `tests/material_search.rs` puts
  every such card on a crowded board and wants the summons listed within 5 s; `task check:added` runs it. The self-play fails any answer slower than 5 s too
  (`task check:selfplay` for 300 duels).

**Live**, on the headless client ([which tool sees what](development.md#which-tool-sees-what)), never the player's own
setup: a scratch server (`task dev:server`), then either

- `tools/dev/scratch-server.py admin give-cards TestPlayer1 "Card Name"` and Edit Deck (the new-card reveal, the card
  panel, the trunk's row and its search), or
- the server's `--duel-field 0:hand:ID,1:mzone:ID` testing aid (`task dev:server -- -- --duel-field ... --duel-check`):
  every duel starts with those cards in place. Against the computer (an NPC duel, one client) team 0 is you, so the card
  is in your hand from the first turn, whatever the shuffle; between two players team 0 goes first. `--duel-check`
  catches any difference between the game and the engine.

`tools/client/vclient.sh npc` takes the client from the map into a duel against the computer (the talk, the deck, the
janken, going first; `--second`). An added card shows the "Artwork not found" picture until its own arrives (to see
one, [its picture](#its-picture)), so which card is which isn't always visible: `tools/client/vclient.sh duel` lists each side's hand, field and Graveyard by name,
and the question the duel asks now with each choice by name, in the dialog's order (from the scratch server's log, with
`--duel-check` on).

Look at: its name, type line, Level, attribute, race, ATK/DEF and text in the card panel; it sits in the Extra Deck
when it should; its summon animation; each effect's dialogs on both clients; no `ERROR duel check` in the server log.

## Its picture

The game draws a card from two pictures: a 200x290 face and a 50x72 thumbnail. The launcher makes them on the player's
PC, for every card of Desktop's picture list (`engine/anime/pictures.tsv`, which `task cards:add` updates through
`tools/engine/anime-pictures.py`; it is compiled into Desktop, so a new card's place in it reaches players with the
next release). The first of these a card has wins ([which picture](anime-cards.md#artwork)):

1. **The player's own**, in the `pics` folder as EDOPro has it: `pics/<passcode>.jpg` or `.png`, beside `anime-art` in
   the launcher's data folder or beside `yo3.exe` ([players' guide](launcher.md#card-pictures)). It works for every
   card of the list, an added card included, by its anime passcode first and then its official one.
2. **A face the player put in `anime-art/card` by hand** (200x290, named by the id the client knows).
3. **The project's own pictures**, shipped in the launcher: the owner's artwork for the manga Gods and the anime Divine
   Serpent Geh, as 200x290 faces (`crates/yo3-launcher/assets/pics/`, made by `tools/engine/shipped-pictures.py`,
   listed in `crates/yo3-launcher/src/art/pics.rs`'s `SHIPPED`). A picture goes there only when the owner gives it.
4. **A downloaded picture**: ProjectIgnis' picture server, by the card's passcode (Desktop's **Card pictures**,
   [how](anime-cards.md#artwork)). The project hosts none of these.
5. **The stand-in**, "Artwork not found" (`crates/yo3-launcher/assets/no-picture.png`, the project's own picture).
   `tools/engine/no-picture.py IMAGE` crops any image to a card's shape and writes it at 200x290 to replace it.

To see a card's picture on the headless client, point `YO3_ANIME_ART` at an empty folder of your own (never the
player's): the launcher fills it with the shipped pictures and with any `pics/<passcode>.png` beside it (the folder's
parent's `pics`), so a picture of the card there shows it. A picture already made at 200x290 can go in
`card/<id>.png` instead (the id the client knows: the Konami id or the stand-in id).

**A Field Spell's duel field.** The game draws a face-up Field Spell's field from `data/field/<id>_1.png` (512x512), which
it has for each of its own Field Spells and for no added one. Desktop fetches EDOPro's (`field/<passcode>.png` on the
same picture server) with the card pictures, into `anime-art/field/<id>.png`; the list is `engine/anime/fields.tsv`
(every added card whose row is a Field Spell: kind 13, subtype 2), which `tools/engine/anime-pictures.py` builds with
the picture list. At each start the launcher copies each one beside the added cards (`field/<id>.png`), where the DLL
serves it; a Field Spell without one gets `field/<id>.none`, and the DLL then shows the plain board for it. To check
one on the headless client, put a 512x512 PNG at `field/<id>.png` in your `YO3_ANIME_ART` folder.

## Its anime version

With `anime-effects` on, an added card can play as its anime version like any card of the game: add its row
to `engine/anime/cards.tsv` (Konami id or stand-in id, name, passcode, anime passcode, `Anime`, a note), run
`tools/engine/anime-map.py` and then `tools/engine/anime-pictures.py` (the picture list then asks for the anime picture,
its official one standing in). Test it with `Scenario::start_anime` or `start_anime_field`, and live with
`yo3-server set anime-effects on`. The [anime cards page](anime-cards.md) has the rules for anime versions.

An anime version the client can't show (its Token has a Type the client has no card of, it keeps cards as Xyz Materials)
is kept out: the row's anime passcode stays empty and its status is `Kept`, and the card plays its printed effect with
anime cards on too (Gathering Light, Nine-Tailed Fox, Poisonous Viper). Write that row before `--find`: it then leaves the anime
version's Tokens out of the card's check, and `--add` keeps the row.

## Anime-only cards

A card never printed, one the anime showed (**Orichalcos Gigas**, the first, row 4835), can be added too. It has no
Konami id and no official data: its data and script are ProjectIgnis' anime ones (the pinned unofficial database and
`unofficial/`), and it plays only with its Episodes group on.

- **Find it** by name or `anime:PASSCODE`: `tools/engine/added-cards.py --find "Orichalcos Gigas"`. It must be marked
  Anime in the unofficial database, or Video Game when the anime showed it too (Absurd Stealer: ProjectIgnis took its
  text from the Tag Force games; found by `anime:PASSCODE` only), never a manga version or a copy of a printed card (an
  anime version of a printed card is [its anime version](#its-anime-version)), and have a script that registers effects,
  not a placeholder, and that needs no Speed Counters (a Riding Duel's, which the game never had); a Normal Monster
  needs none (Ninja Soldier Katana, Tom Thumb: the engine plays it bare, as it does the game's own). An anime passcode
  that is already a printed card's anime version (`engine/anime-cards.json`) is refused: that card plays it.
- **An Armor monster** (Valon's Psychic Armor Head and the others, the database's `TYPE_ARMOR`) is an Effect Monster to
  the client, its text saying it is an Armor monster; the engine reads the database itself and plays the Armor rules
  (one Armor attacker a turn, an attack moved to another Armor monster). A Fusion that is an Equip Spell (Big Bang Dragon
  Blow, The Claw of Hermos's) is shown as a Fusion Effect Monster (`FUSION_SPELL_SHOWN`, above). The line has an
  empty Konami id, a stand-in id and the passcode in the `anime` column. The Magnet Warriors' poles (Σ+, Ω−) are
  hidden the same way: the client shows an Effect Monster, the engine keeps the pole.
- **EDOPro's Boss Duel cards** (passcodes 95000000–95000042, `BOSS_DUEL` in the tool: Darkness's, Pegasus's, Don
  Thousand's and Z-ONE's boss versions of their anime cards and their Tokens; `ot` 8, found by
  `anime:PASSCODE` like an anime card) are added as themselves, anime-only, their text starting "[Boss Duel]" instead
  of "[Anime]", and every one a deck can hold is **Forbidden** in Revival Season (made for one boss against several
  players). Their monsters have no Level, Attribute or Type in the pinned row, which the client can't show: a corrected
  record (`engine/anime/records.json`, `boss_duel`, `upstream_script`) gives each the card it stands for (Toon Summoned
  Skull's Level 6 DARK Fiend), the tool and the rules engine read it, and their Tokens are Normal Tokens. Their scripts
  take Level, Attribute and Type away again on the field (the boss rule); the rules engine's guards keep them
  (`crates/yo3-engine/src/guards.lua`), so an effect for "a Level 4 or lower" or "a Fiend" meets what the card panel
  says. An ATK or DEF above the row's 5110 is the engine's number on the field, where the five-digit label and the card
  panel show it short ("100k"); in Edit Deck the anime profile lists Numerronius by its 10,000/1,000, while Numerronia's
  100,000 is more than the client's lists hold (a signed 16-bit word) and stays "?". Their own rules hold:
  Numerronia "cannot attack", and its controller's opponent loses at their End Phase if they declared no attack that
  turn (a test duel with it on the field ends at the first player's End Phase). Their picture is the card they stand for
  (`tools/engine/anime-pictures.py`), EDOPro's own being a stand-in drawing. The Boss Duel rule card
  (95000000) is a duel mode, not a card (it takes the Decks over at the start), and the Command Duel cards (95200000 on)
  are not boss cards: both stay out.
- **The cards still to add**, with why and what each takes (most planned for v0.2.0): [Anime cards still to add](anime-left-out.md).
- **Its text** starts with the `[Anime]` line, like every anime card. Its genre bits come from its script's effects and
  its type (the unofficial database numbers its categories its own way).
- **With anime cards off** it is Forbidden in every banlist the game has, Unlimited too: the server tells the launcher
  (`anime_only_banned` in `/web/added-cards`), the launcher writes the game's 20 banlists with the anime-only cards in
  their Forbidden list (`yo3_data::added::extend_files`, beside the card files), and the connection DLL hands the game
  those (`tools/mod/added-cards-logic.h`). Edit Deck shows them with the Forbidden mark and the game's own deck check
  refuses a deck with one, before any matchmaking. A change of the setting reaches the banlists at the next PLAY, like
  the card profile. It stays in trunks and decks, and every duel with a deck holding it is still refused at Select Deck
  (Auto Duel, NPC duels, hosted duels, events), whatever the banlist, with a chat line: "Orichalcos Gigas is an anime
  card: this server has anime cards off, so a deck with it can't duel." `give-cards` gives it, and says so. The rules
  engine loads it only with the setting on.
- **Review it like an anime version**: its script is the community's reconstruction of what the anime showed; a card
  whose anime text is unknown waits. Test it with `Scenario::start_anime` or `start_anime_field`.

### After 5D's: how many could come (2026-12-18)

The anime-only cards of ZEXAL, ARC-V and VRAINS, counted before adding any (#138). The list is Yugipedia's three
anime-card galleries (3,680 entries), without their Xyz, Link, Pendulum and Token sections, matched by name against
the pinned databases: 1,707 printed cards (the small groups and archetype batches above), 1,154 anime-only cards with a
ProjectIgnis script and 122 with none. Each of the 1,154 went through `added-cards.py --find`; the ones it accepted
were added to a throwaway copy of the tables and fuzzed (`card_fuzz`, both modes), and their pictures looked up on the
picture server.

| Anime-only cards with a script | ZEXAL | ARC-V | VRAINS | Total |
| --- | ---: | ---: | ---: | ---: |
| Accepted, no blocking notes, fuzz passed | 391 | 261 | 85 | 737 |
| Accepted, script reads Xyz, Pendulum or Link, fuzz passed | 114 | 44 | 78 | 236 |
| Accepted, a Lua error in the fuzz | 12 | 6 | 5 | 23 |
| Refused: needs a Token the client has no card for | 8 | 7 | 16 | 31 |
| Refused: a kind (Pendulum, Link) or Type (Cyberse) the client can't show | 0 | 91 | 30 | 121 |
| Refused: already added, or other | 0 | 6 | 0 | 6 |
| No script in the pinned data (not counted above) | 34 | 66 | 22 | 122 |

- **About 740 can come as they are**, most of them ZEXAL's: enough for the free ids below 3900
  ([card ids](client-internals.md#card-ids-the-14-bit-field-and-the-lookups-range)). Every accepted card has a picture.
- **The 236 that read Xyz, Pendulum or Link** load and play, but those lines are dead here (ZEXAL's are mostly Number
  and Rank-Up support): judge them card by card, as the small groups were.
- **The Lua errors**, each a scenario test and an override before its batch: Deep Anglerfish, Ferocious Flora, Flip
  Flap, Level Doubler, Counter Meowsure, Desert Field, Photon Wing, Bug Switch, Xyz Coat, Neutrino Dowsing, Hyper
  Quick! and Chaos Rising (ZEXAL); Magnet Chameleon, Shaman Battleguard, Montage Fusion, Raidraptor - Rig, Lyrilusc -
  Bird Song and Sky Illusion (ARC-V); Effect Cowl, Link Processing Failure, Dimension Link, Hydradrive Rebuild and
  TA.I.med Technique (VRAINS); and D-Soul Burst, whose gallery name differs from the database's, so the table
  doesn't count it.
- **The Token cards** wait for their Tokens' rows, as earlier anime batches gave them.

ZEXAL's are in the work list as batches 35 to 49 (`engine/added/anime-batches.tsv`, `anime-batches.py --list`):
`tools/engine/anime-galleries.py ZEXAL` reads the gallery and each card's page (its decks) into
`logs/anime-galleries/ZEXAL.csv`, and `anime-batches.py --append` that file adds the series' batches by deck after
the others, without touching them: 35 to 46 the 412 ready cards (Yuma's first), 47 to 49 the 117 whose scripts read
Xyz, Pendulum or Link, to judge card by card. ARC-V and VRAINS follow the same way.

**Batch 35** (rows 8830-8866, `tests/anime_only_35.rs`): 37 of Yuma's 45 cards, the first in ids below 3900
(stand-ins 3809-3845). Left out: the six that read Xyz Monsters (Utopia Sword, Utopian Hope, Numbers Evocation,
Numbers Impact, Gagagamirror, Overlay Banish), Voltage Summon (Kurivolt's Tokens, an Xyz Monster's) and V Call, whose
"V" monsters are all an Xyz Monster's or a Link's. Four overrides: Double Bind turns on the stats-changed procedure its
event needs, the two Statues come only in face-up Attack Position (the live check found the game asking), and the Boss
Duel's Don Thousand/Spell A ends a copy whose event has passed (it stopped a fuzz duel on Rose Curse's Lua error). Flip Flap, on the count's Lua-error list, plays cleanly: that error was another card's.

**Batch 36** (rows 8867-8915, `tests/anime_only_36.rs`): 48 of Reginald Kastle's and Yuma's cards and the Fish Spawn
Token (stand-ins 3761-3809). Left out: Number Spell Caster (it Tributes a "Number", all Xyz Monsters) and Aqua Mirage (only
an Xyz Material); Session Draw stays, for its draw. Three overrides: Plate Salvage without its turn count (the count's
effect was read after it could be deleted, stopping four fuzz duels), Transaction Summon's "500 less battle damage" no
longer healing the difference, and Final Offering activatable at all (it asked for a hand card able to go to the hand).
Courageous Heart, Trap Reborn and Desperate Guard pay half of ∞ as nothing (`tests/infinite_lp.rs`); Hide and Shark needs
2000 or less LP.

**Batch 37** (rows 8916-8950, `tests/anime_only_37.rs`): 35 of Kite Tenjo's and Vector's cards (stand-ins 3726-3760).
Left out: Destiny Overlay (an Xyz Summon), Cursed Chaos and Chaos Rising ("Number C" monsters) and Galaxy Shockwave (no
"Galaxy" monster in the game or added). The "Photon" monsters a player holds are Photon Thrasher and the batch's Photon
Specter. One override: Giant Sky Sword waited for a monster under another player's control, which its text does not ask.
Card of Adversity's script asks for a Special Summoned monster on the opponent's side ("including a Special Summoned
monster"), kept as it is. At ∞ (`tests/infinite_lp.rs`): Mirror Shade pays nothing, and Evil 1's "LP - 1" is ∞ again, so
∞ LP stay; Giant Sky Sword needs 1000 or less LP.

**Batch 38** (rows 8951-8976, `tests/anime_only_38.rs`): 26 of Cathy Katherine's, Trey's and Mizar's cards (stand-ins
3700-3725). Left out, having nothing to work with here: Number Lifter, Atlandis Invitation, Tachyon
Drive, Tachyon Cannon and Tachyon Unit (all Xyz Monsters' support). Chronomaly Resonance, Palenque Sarcophagus, Heart of
Stone, Thunder Pot, Orichalcum Mirage and Galaxy Rebirth, and batch 37's Galaxy Shockwave, waited for the printed monsters
they name (after 5D's, batches 13 and 14) and came with them. Sunken Kingdom stays for its WATER
monsters' 300 ATK. Three overrides: Ergosphere wants its dragon face-up, Dragon King's Demise counts the ATK the Dragons had
on the field, and Catnip Turbine goes only on a monster of its player's.

**Batches 39 to 46** (rows 9099-9323, `tests/anime_only_39_to_42.rs` and `tests/anime_only_43_to_49.rs`): 219 cards and the
Woof, Pooch Party, Balloon, Infection Bug, Tomato and Raft Tokens. They close the list of ZEXAL's ready cards. Left out, by
batch, each about Xyz Monsters or with nothing to work on here:

| Batch | Left out |
| --- | --- |
| 39 | Rank-Up Rising, Card of Ascension, Chaos Barrier, Hundred Summon, Chaos Tempest Draw, Chaos Hundred Universe, Space Gate, Monopole Chain |
| 40 | Xyz Plant |
| 41 | Deep Anglerfish (its "Jr." doesn't exist, and its script is broken) |
| 43 | Number Karma, Number Lockdown, Comic Field, Ordeal of the Hero, Chaos Alliance |
| 44 | Infection Medium, Land of Frozen Flames |
| 45 | Mosquito Commando, Ninjitsu Art of Mosquito Combustion |
| 46 | Parallel Unit, Solid Overlay, Mysterious Monolith |

**Batches 47 to 49** (rows 9324-9330), judged card by card: 7 of the 117 whose scripts read Xyz Monsters do something without
one. The other 110 do nothing here, or shut the game down without Xyz Monsters to play (Xyz Colosseum, Rank Domination and
Xyz Frame stop every other attack), or put a card under another (Magical Tomb), which the client can't show.

Twenty-two overrides for these batches (`engine/overrides/README.md`), each with its scenario. Elastic Space's keeps the
engine alive: the per-card fuzz found its script stopping it. Gimmick Puppet
Princess, Pompadour Blizzardon and Magnet Chameleon never did anything before theirs. Space Ration, Split Defender, Shining Reborn and Traitor Fog are Limited in Revival Season. At ∞
(`tests/infinite_lp.rs`): Take a Chance, Hyper Burning and Direct Magnet leave ∞ LP as they are.

## The card switches

Each [group](#its-group-the-four-files) is a live setting of the host's, and the anime versions of the game's own cards
a fifth:

| Setting | Default | What it puts in play |
| --- | --- | --- |
| `legacy-boosters` | off | The printed cards the game never had, for the game's era (DM, GX, 5D's) |
| `future-boosters` | off | The printed cards of later series (ZEXAL, ARC-V, VRAINS) |
| `legacy-episodes` | off | The anime-only cards of DM, GX and 5D's, the manga's and the Boss Duel cards |
| `future-episodes` | off | The anime-only cards from ZEXAL on |
| `anime-effects` | off | The game's own cards as the anime played and drew them ([anime versions](anime-cards.md)) |

All five off is the game as it closed in 2011, and a new server starts so. A server from before the groups keeps the
printed cards it played: at its first start with them, a data folder that had saved nothing about More Cards (it was on
by default) gets both Boosters groups on, once (`store::keep_printed_cards`). `set anime-cards on|off` and `set more-cards on|off`, the two settings
before the groups, still work: `anime-cards` sets both Episodes groups and `anime-effects`, `more-cards` both Boosters
groups, and a server that had one saved moves it over at its next start. The printed added cards are still the **More**
cards for players (the Edit Deck mark below).

- **A card is in play** while its group is on and every group it **needs** is (`needs` in `added-cards.json`): a card
  whose script names an added card of another group by passcode (D - Boost names D - Force, the alchemy cards name Chaos
  Distill), or whose archetype has added cards only in another group. `tools/engine/added-cards.py` works them out.
- **A card out of play** is Forbidden: the server lists the groups that are off (`off_groups` in `/web/added-cards`;
  `anime_only_banned` and `more_banned` too, for launchers before the groups, when both groups of a kind are off), and
  the launcher writes those cards into the Forbidden list of every banlist the game has, Unlimited too. A format banlist
  (unlisted cards allowed none) that still names one by id has it struck from its lists. Edit Deck shows them Forbidden
  after the next PLAY.
- **Nothing is deleted.** They stay in trunks and decks, and a deck holding one is refused at Select Deck (Auto Duel,
  NPC duels, hosted duels, events) whatever the banlist, with a chat line naming the group: "Card Advance is one of the
  Future Boosters cards: this server has Future Boosters off, so a deck with it can't duel.", or "D - Boost is built on
  Legacy Boosters cards…". `give-cards` gives one and says so. Turning the group on again restores everything.
- **Revival Season** has rows that exist only because of the printed added cards. `engine/added/banlist.tsv`'s
  `without_more` column gives their copies without them, written into the list as `#more-off` lines that EDOPro skips.
  With both Boosters groups off the server checks decks and serves the launcher that version
  ([the banlist](banlist.md#with-more-cards-off)).
- **NPC and official decks** play their cards out of play by **stand-ins**. `engine/added/native.tsv` gives every printed
  added card (and every anime-only card built on one) its stand-ins, the game's own cards of the same frame (a Tuner for
  a Tuner, a Quick-Play Spell for a Quick-Play Spell), best first: the same archetype, the same effect categories
  (destroy, draw, search, Special Summon…), Level, Attribute and Type, the closest ATK, then the cards our decks play
  most. `tools/engine/native-standins.py` writes it; a row you correct by hand and mark `checked` stays as it is when it
  runs again (`--check`: every card has a row, every stand-in is a game card). `added-cards.json` carries each card's
  `stand_ins` and Revival Season's limits, with the added cards (`limits`) and without (`native_limits`, while both
  Boosters groups are off); the server resolves a deck when it is played (`Added::resolve`): each card out of play takes
  its first stand-in in play that fits those limits, one already in the deck first. The deck's **own copies past the
  limits** are replaced the same way, so every NPC and official deck keeps to Revival Season whatever the switches: with
  both Boosters groups off a second Reinforcement of the Army becomes The Warrior Returning Alive. The game's own limited
  cards have their rows in `native.tsv` for this (`native_stand_ins`); an Extra Deck copy with no stand-in is left out.
  The decks are written for every card in play, and play as written then. An anime-only card has
  no stand-in: an NPC's anime deck holding one out of play gives way to its printed deck.
- **A deck at least half out of play retires** instead (also one whose stand-ins run out): stand-ins would make it
  another deck. An NPC's level plays its **2011 deck** then, one of the game's own cards only (`classic_deck` in its file,
  [NPC decks](npc-decks.md#the-2011-decks)), which also comes first while both Boosters groups are off. Without one, a
  game NPC's level plays the client's own preset deck and a custom NPC's isn't offered (picking it says so in the chat;
  no level of ours is left so); an official deck leaves the Official tab. With every combination of the switches, every deck still offered is in play and passes
  the deck check under Revival Season (`tests/custom_npc.rs`).
- **The shop**: a pack of added cards deals only its cards in play, and leaves the shelf when it has none (the client
  has no sold-out or greyed state for a pack, [protocol](protocol.md)): Blister's printed packs need a Boosters group on,
  the Anime Collection an Episodes group. `where` names the condition. The game's own packs, Trade Card pools and the
  shop's rentals hold none.
- **Destiny cards and titles** need nothing of their own: Destiny Draw draws from the duel's deck, which Select Deck
  already refused, and a collection title counts the cards a player holds, which the switches don't take away.
- **The rules engine** loads the anime data while an Episodes group or `anime-effects` is on; with `anime-effects` off
  the game's cards keep their own effects (`YO3_ANIME_EFFECTS=0`, in the engine's identity).
- **Desktop** shows the five as Settings → Singleplayer → Card pool ([launcher](launcher.md#card-switches)), the staff
  dashboard as its Cards group.
- **Telling people.** Turning a group off answers the host with how many players hold a saved deck with cards that
  leave play ("2 players have 3 saved decks with cards that leave play: Select Deck refuses them…"). An EDOPro import
  with cards out of play brings them in and says the deck can't duel until they are on.
- **Recordings** note the switches a duel was played with (`"cards"` in the header, by setting; `"anime"` and `"more"`
  as before); the recorded decks and answers replay whatever the switches are later, and `tools/monkey/duel-replay.py`
  gives the engine the same anime effects.

### The "More" mark in Edit Deck

Players see which cards are More cards, whatever the setting: the connection DLL reads their rows from the server
(`/web/card-tags/more`, `first-last` lines, `card_tags::more_listing`) as Edit Deck's trunk opens.

- More is one of the card's pills, not a mark of its own: the trunk's rows keep only the game's NEW! (a MORE! picture
  there was tried and dropped, 2026-12-20).
- The card panel shows a **More** pill beside the card's tags, and the deck's cards a More tab (bit 128 of the masks the
  movies read, which no tag uses).
- Filter by Tag has a **More** button (its tenth character): it keeps the More cards, with any other tags chosen. It is
  not a tag a player sets, so the Tag dialog hides it while tagging a card.

Checked under Wine (2026-12-20): the More filter and the panel's pill. The deck's tab was not
seen live (the test deck was full).

## Infinite ATK and LP

ProjectIgnis' scripts give an infinite ATK as 9,999,999. The engine makes ∞ one value (`crates/yo3-engine/src/guards.lua`):
any LP, ATK or DEF of 9,999,999 or more becomes exactly 19,999,998, which finite changes leave as it is (+1000, -700,
half, double), while an "ATK becomes X" or "LP becomes X" still applies. So a new card scripted that way has it with
nothing more to do: ∞ on the field (the connection DLL), a tie with another ∞, its battle damage and effect damage of
9,999,999 or more take every LP (∞ LP too), Avatar matches it rather than going 1 above, and Dreadroot leaves it alone.
A card that takes or gives LP as ATK (Ra's "pay all but 1", Granel) turns ∞ LP into ∞ ATK the same way
(`tests/infinite_lp.rs`). Two kinds need a look:

- **A printed ∞** (the card itself says "ATTACK ∞", like the anime Divine Serpent Geh): its script can only give it as
  ATK "?" and an effect, which Skill Drain would negate and other cards would change. Add its passcode to
  `PRINTED_INFINITY` in `crates/yo3-engine/src/guards.lua`: it then keeps ∞ in a Monster Zone whatever negates its
  effects, other cards' ATK changes don't touch it, and its original ATK is ∞ too (white on the field, where an effect's ∞
  is blue; the card profile's "?" accepts it). Its DEF stays an ordinary number. Test it as
  `tests/manga_gods.rs` tests Geh (`skill_drain_leaves_a_printed_infinity`, `other_cards_leave_a_printed_infinity`).
- **An effect that makes an ATK ∞** (Obelisk's Soul Energy Max, a spell "its ATK becomes ∞"): read how the script sets
  it. A final value (`EFFECT_SET_ATTACK_FINAL`, as Soul Energy Max) is what the card keeps; an amount added
  (`EFFECT_UPDATE_ATTACK`) is ∞ too while the total is 9,999,999 or more, and other cards' finite changes leave it. Give it a
  scenario test with Dreadroot, The Seal of Orichalcos and Avatar beside it, and add it to the Gods' self-play pool
  (`duel_check.rs` `duels_with_the_gods`) if it meets the Gods.

`task cards:find` points these cards out under "at ∞", without holding them back: a script that sets LP, works an amount
out from LP, or makes an ∞ of its own (9,999,999), and a card whose ATK is "?" with an ∞ in its script (maybe a printed
∞). Before adding one:

- **Script ∞ as 9,999,999**, in an override too: the engine makes anything from there up its one ∞. Never `math.huge` or
  `0x7fffffff`: the core works in 32 bits, and a sum past them wraps into a negative ATK or LP.
- **A printed ∞ ATK goes in `PRINTED_INFINITY`** (above). A printed ∞ DEF has no rule yet: ask before adding one.
- **No loop once per LP point.** A list as long as the LP is fine (Bark of Dark Ruler builds 200,000 entries at ∞, and a
  declaration of more than 255 numbers reaches the player as 255, up to the largest), a loop over every LP point is 20
  million steps.
- **Give it a case at ∞** in `crates/yo3-server/tests/infinite_lp.rs`: the card played with ∞ LP or against an ∞ ATK,
  what the LP and ATK become, and `clean` (both players' views). The rules to check it by are above: a finite change
  leaves ∞, an amount that is itself ∞ moves as is, "becomes X" is X, ∞ against ∞ ties. If it is a card many decks will
  hold, add it to `duel_check.rs` `duels_at_infinite_lp`'s pool too (both players at ∞, self-played).

## Give it to players

The printed cards of the later batches are sold in their era's pack ([below](#packs-of-printed-cards)); the others are
in none yet. A host gives any of them: `yo3-server give-cards PLAYER "Card Name" [--count N]` (or the admin
panel's Accounts page); the player sees it at their next map visit.

### Packs of printed cards

A pack of printed cards gathers whole batches (`yo3_data::added::PRINTED_PACKS`: each pack names the start of its
batches' notes in the group files of `engine/added/`), and the cards' `rarity` column puts them in its tiers (four Commons and one
rarer card a pack, as the game's booster packs). It is sold like a booster pack (`pack-cost`), with anime cards on or
off, listed after the Anime Collection and before the game's packs. Printed packs' ids are 301-306 (307-309 are the Special Packs, `SPECIAL_PACKS`, which take every printed card in play by rule, so a batch needs nothing there: the next pack is 310) and their texts 23122-23129 for the first four, then 23208-23299, 23218 on free ([our text ids](client-internals.md#our-ui-text-ids)). **Fusion
Dimension** (pack 301, 2026-12-19) holds batches 1 and 2, Sora's and Yuri's: 79 cards, 11 Ultra, 22 Super, 23 Rare and
23 Common. It shows the Anime Collection's picture until the owner draws its own (`pack_picture` in the launcher's
`added.rs` names it, `YO3_FUSION_1.png`). A new batch for an era goes in that era's pack by its note; a new era's pack
is a new entry with its next text pair, and its rarities.

## Which cards to add

The owner's scope for printed cards: the Duel Monsters, GX and 5D's eras, never ZEXAL's mechanics. Four rules find the
candidates, each a mode of `task cards:archetypes` (`tools/engine/archetype-cards.py`), whose output is a `--find-file`
for [a batch](#add-a-batch). Every mode leaves out the game's own cards, the added ones, alternative artworks and the
kinds the client can't show (Xyz, Link, Pendulum, Tokens, and the Cyberse Type), and `engine/added/named.tsv`'s `skip`
rows: cards whose effects need what the game never had (Xyz Energy, Astral Kuriboh). `--find` then says whether each
card really fits. On 2026-12-13 every mode but `--generic --later` lists none: the Duel Monsters, GX and 5D's cards the
client can show are all added.

| Mode                      | Finds                                                                                                       | Decided by                                                                                                                                                                                                                      | Example                                          |
| ------------------------- | ----------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------ |
| (none) `[--by-archetype]` | every card of a game card's archetype, printed in any year                                                  | `engine/added/archetypes.tsv`, per EDOPro set code: `in`; `out` (a generic name group: Fusion, Synchro; or a later series the game's cards only share a name with, its reason starting "later": Photon, Gimmick Puppet); `block` (a later series inside an `in` one: Speedroid inside -roid) | Blue-Eyes Alternative White Dragon               |
| `--named [--by-name]`     | cards that name a game card in quotes without being in its archetype                                        | `engine/added/named.tsv`, per named card: `in`; `out` (staples whose namers are mostly later: Polymerization); `skip` (a card never listed, by any mode)                                                                                                | Dark Magical Circle, Kaibaman the Legend         |
| `--supporters`            | cards in no `in` archetype that work with one: their script's `listed_series`, or a quoted name that has a ProjectIgnis SET_ constant | the archetype table                                                                                                                                                                                         | The White Stone of Ancients ("Blue-Eyes")        |
| `--generic [--later]`     | cards in no archetype at all (a generic name group counts as none), printed before ZEXAL's first Xyz Monster: its Konami id, 9575, is the cut (the game's newest card is 9448). `--later`: the ones from the cut on | the era: the era's cards are candidates; later ones only by the owner's choice, card by card                                                                                                       | Maxx "C", Droll & Lock Bird; later: Tour Guide From the Underworld |

A mode notes what its table doesn't decide yet (a game card's archetype or a named card, after a data update): decide it.
Neither the tables nor the modes find an added card's own partners (`--named` reads only the game's names): check a
Ritual Monster's Spell and a Contact Fusion's materials by hand.

What each rule brought, and what it left out:

- **Archetypes (2026-12-07):** 1,118 candidates in 157 archetypes; `--find` passed 1,069, 29 more needed their Tokens in
  the same batch, and 20 had a Type the client had no card of then (Cyberse, Wyrm). Added that day as rows 6394-7478
  (1,085 with 11 Tokens) in batches 1-36, in era order (each archetype by its first card's Konami id), each row's note
  naming its batch ("DM/GX/5D's archetype batch N"). Left out: Astral Kuriboh, Galactikuriboh, Sacrifice Level-Up and
  Cybersal Cyclone (their scripts are about Xyz or Link Monsters) and the Mecha Phantom Beasts (ZEXAL, blocked). The Wyrm
  cards (the four Metaphys) followed as batch 47 and Blackwing - Sudri the Phantom Glimmer with its Tuner Token as batch
  48, once the client learnt the new Types and shown kinds ([above](#what-a-card-needs)); Cyberse stays out.
- **Named cards (2026-12-07):** 293 candidates naming 118 game cards; `--find` passed 288, added as rows 7479-7766
  (batches 37-45, "DM/GX/5D's support batch N", each card under the oldest game card it names). The five of the new
  Types (Chimera the Illusion Beast, Cornfield Coatl, Mirror Swordknight, Dark-Eyes Illusionist Faceless Mage; Holactie
  the Creator of Light) followed in batch 47.
- **Partner cards (2026-12-07):** the batch tests (`tests/archetype_01.rs` to `archetype_46.rs`, about 1,100 scenarios in
  the [anime batches' tiers](#add-a-batch)) found eight cards that only a missing card can Summon or play: Light and
  Darkness Ritual, Punishment Dragon, ABC-Dragon Buster and its three Union pieces, and the Voiceless Voice's Prayers and
  Lo. Added as rows 7767-7774 (batch 46).
- **Supporters (2026-12-08):** an imported Blue-Eyes deck lost The White Stone of Ancients, The Melody of Awakening Dragon
  and Dragon Revival Rhapsody, added as rows 7791-7793 (batch 49; the last two are generic Dragon cards the owner asked
  for). `--supporters` then listed 103: 100 went in as rows 7794-7894 (batch 50, with Lefty Driver, whom Righty Driver
  Summons), tested in `tests/archetype_50_1.rs`-`archetype_50_4.rs`. Left out: Beast Magic Attack and Mythical
  Institution (about Pendulum Mythical Beasts) and The Six Shinobi (six "Six Samurai" on the field; the client has five
  Monster Zones).
- **Generic cards (2026-12-09):** `--generic` listed 120, the era's cards Konami never put in the game (OCG-only
  cards, promos, the last sets before it closed). Three are about Xyz (Xyz Energy and Reinforced Space, whose scripts use
  Xyz Materials, and Xyz Effect) and stay out. The other 117 went in as rows 7895-8024 (batch 51, "DM/GX/5D's generic
  batch 51", Konami id order) with the 13 Tokens 11 of them make, each Token just before its card (Praying Mantis' Baby
  Mantis Token, Division's two Machine Tokens…); only the Tokens took stand-in ids. Twelve anime versions were initially `Kept`
  ([above](#its-anime-version)): Nine-Tailed Fox's makes a Fox Token of a Type the client has no card of, Poisonous Viper's
  is typed as a Token (the engine took it out of the Deck, the smoke found it), Armament Reincarnation's equips copies of
  Equip cards it makes out of nothing, Promotion's, Reptia Egg's and Born from Draconis' summon monsters the client has no
  card of, or none an effect may summon (the fuzz found these), and the anime's Yokai family (Onmoraki, Long-Tailed Black
  Horse, Daidara-Bocchi, Nurikabe, Haunted Shrine, Enma's Judgment) is of, or works with, a race the client had no type for at the
  time. The seven Yokai-family versions are now supported. Tested in `tests/generic_51_1.rs`-`generic_51_6.rs` (the well-known cards, every Token maker, a seeded 30% of the rest,
  `random.Random(51)`, and every card the fuzz flagged). `--generic --later` lists 5,601 since ZEXAL (Tour Guide From
  the Underworld, Ash Blossom & Joyous Spring, Infinite Impermanence): too many, and too far past the game's balance,
  to add as a block; the owner picks from them. Most of the era's well-known staples were already the game's (Effect
  Veiler, Gorz the Emissary of Darkness, Tragoedia, Fiendish Chain).
- **A theme from a deck (2026-12-10):** an imported "Waking the Dragons" deck (the Wicked Gods and Relinquished) lost
  17 cards. None of the four rules catches them: printed since 2020 with no game archetype (the Lady of Lament's set code
  is not one of the game's), naming no game card, they support the old villains by mechanic (Tributing the opponent's
  monsters, Fiend Rituals, Divine-Beasts). They went in by hand as rows 8111-8127 (the Torment Token Lair of Darkness
  makes just before it): the four Ladies of Lament, Darklight, Ultimate Divine-Beast, Vouiburial, Jongleur-Ghoul
  Illusionist, Darkest Diabolos, Soul Crossing, Mirage Mirror Force, Lair of Darkness, Northern Crossfire, Distrust
  Paranoia, Ahrima and Dark Eye Nightmare, tested in `tests/waking_dragons.rs` (32 scenarios). Two of the deck's
  passcodes (26511269, 63250533) are newer than the pinned data. A deck the owner imports is the way to find such cards:
  `--find-file` on its passcodes lists what is missing.
- **After 5D's, batch 1 (2026-12-18):** the owner widened the scope to the later anime's printed decks that play
  without Xyz, Pendulum or Link, one deck per batch. A survey of every later EDOPro set code (the cards the client can
  show, and how many of their scripts use those mechanics) put the Fusion, Synchro and Ritual decks of the ARC-V anime
  first. Batch 1 is Sora's: every Fluffal, Edge Imp and Frightfur card and their supporters (Toy Vendor, Suture Rebirth,
  Fusion Fright Waltz), 44 cards as rows 8258-8301 ("Post-5D's batch 1: Frightfur (Sora, ARC-V)"). Left out: Edge Imp
  Cotton Eater, Fluffal Angel and Frightfur Meister (Pendulum Monsters). Five scripts `--find` noted read their own
  chosen target, which always exists (`--checked`). Tested in `tests/frightfur.rs` (23 scenarios: the searches, each way
  the deck Fusion Summons, its revives and the Fusion Monsters' effects); Revival Season limits Frightfur Patchwork to
  two and Frightfur Tiger to one. They are in the Fusion Dimension pack (pack 301).
- **After 5D's, batch 2 (2026-12-19):** Yuri's: every Predaplant and Predap card the client can show, with the Starving
  Venom Fusion Dragons (Starving Venom, Greedy Venom, of the Four Heavenly Dragons, Predapower) and Thorns of Violet
  Poison, 35 cards as rows 8302-8336 ("Post-5D's batch 2: Predaplant (Yuri, ARC-V)"). Left out: Predaplant Verte
  Anaconda (a Link Monster), Predaplant Spider Orchid and Bufolicula, Starving Venemy Dragon, Starving Venemy Lethal Dose
  Dragon, Starving Venom Wing Dragon and Odd-Eyes Venom Dragon (Pendulum Monsters). Tested in `tests/predaplant.rs` (22 scenarios: the searches, the Predator Counters and what they
  open, each way the deck Fusion Summons, its revives and the Fusion Monsters' effects); Revival Season limits
  Predaprime Fusion to one. They are in the Fusion Dimension pack with Sora's (rarities: the aces Ultra, the engine
  Super).
- **After 5D's, batch 3 (2026-12-21):** Zuzu's: every Melodious card the client can show, with Ostinato, Fortissimo and
  1st Movement Solo, 22 cards as rows 8340-8361 ("Post-5D's batch 3: Melodious (Zuzu, ARC-V)"). Left out: Refrain and
  Couplet the Melodious Songstress (Pendulum Monsters) and Bloom Harmonist the Melodious Composer (a Link Monster);
  Brilliant Rose and Crystal Rose were added before. Melodious Concerto's script also takes Pendulum Zone cards as
  material (none here) and Shopina's uses its target after a check: both added `--checked`. Tested in
  `tests/melodious.rs` (16 scenarios: the summons from the hand, the searches and revives, each way the deck Fusion
  Summons, Ostinato's End Phase, the Fusion Monsters' effects); Revival Season limits Ostinato to one. They are in the
  Fusion Dimension pack (rarities: the four Maestra and Choir Fusions Ultra, the engine Super).
- **After 5D's, batch 4 (2026-12-21):** the Synchro decks: Yugo's Speedroids and Hi-Speedroids and Rin's Windwitches,
  with Clear Wing Synchro Dragon of the Four Heavenly Dragons, Crystal Wing Synchro Dragon and the Speedroid and Windwitch
  Spells and Traps, 50 cards and the Speedroid Token (Block-n-Roll's) as rows 8362-8412 ("Post-5D's batch 4: Speedroid and
  Windwitch (Yugo and Rin, ARC-V)"). Left out: Speedroid Colonel Clackers, Dominobutterfly, Hexasaucer, Marble Machine,
  Passinglider, Wing Synchron and Clear Wing Fast Dragon (Pendulum Monsters) and Hi-Speedroid Rubber Band Shooter (a Link
  Monster); Clear Wing Synchro Dragon was added before. Eight scripts `--find` noted read their own chosen target, which
  always exists (`--checked`); Speedroid Wheel's lost LP has its case at ∞ in `tests/infinite_lp.rs`. Tested in
  `tests/speedroid.rs` (24 scenarios: the Speedroids' summons and searches, their Spells, each Synchro Summon with its
  effect, the Windwitches' burn and Crystal Bell's Fusion). Hi-Speedroid Chanbara gains its 200 ATK on a direct attack too,
  as ProjectIgnis plays it. Revival Season limits Speedroid Terrortop and Hi-Speedroid Kitedrake to one. They are the first
  cards of the Synchro Dimension pack (pack 302; rarities: the six aces Ultra, the engine Super).
- **After 5D's, batch 5 (2026-12-21):** Gong's: every Superheavy Samurai the client can show, 39 cards as rows 8413-8451
  ("Post-5D's batch 5: Superheavy Samurai (Gong, ARC-V)"); the archetype has no Spells or Traps of its own (its cards want
  none in the Graveyard). Left out: Commander Shanawo, General Coral, General Jade, Monk Big Benkei and Prodigy Wakaushi
  (Pendulum Monsters) and Scarecrow (a Link Monster); Ninja Sarutobi and Stealth Ninja were added before. Security's search
  of a Pendulum Monster in the Extra Deck and Thief's Pendulum Zone choice never come up without Pendulums; twelve scripts
  read their own chosen target (`--checked`). Tested in `tests/superheavy.rs` (19 scenarios: the summons from the hand
  and the "no Spells or Traps in the Graveyard" condition, the searches and revives, the Soul monsters as equips,
  attacking in Defense Position, each Synchro Summon with its effect, Thief). No Revival Season limits. They are in the
  Synchro Dimension pack (rarities: the five aces Ultra, the engine Super).
- **After 5D's, batch 6 (2026-12-21):** Shinji's: every Battlewasp, 16 cards as rows 8452-8467 ("Post-5D's batch 6:
  Battlewasp (Shinji, ARC-V)") with Revival Swarm and Summoning Swarm. Two scripts read their own chosen target
  (`--checked`). Tested in `tests/battlewasp.rs` (15 scenarios: the summons from the hand, Rapier placing Battlewasp
  Wind, the searches and revives, Pin's and Dart's damage, Twinbow's second attack, Nest at an attack, each Synchro
  Summon with Hama's second attack and Ballista's banish). No Revival Season limits. They are in the Synchro Dimension
  pack (rarities: the three Level 8 and 12 Synchros Ultra).
- **After 5D's, batch 7 (2026-12-21):** Aura's: the Prediction Princesses, 10 cards as rows 8468-8477 ("Post-5D's batch 7:
  Prediction Princess (Aura, ARC-V)") with Black Cat-astrophe and both Ritual Spells. Left out: Prediction Princess
  Tarotreith, a Ritual Effect Monster that must be Ritual Summoned (type 0x2000a1, which no game card has); Underworld
  Ritual of Prediction stays for Tarotrei. Tested in `tests/prediction_princess.rs` (11 scenarios: each Flip effect,
  Tarotrei's Ritual Summon with each Ritual Spell, Bibliomuse Set again when Tributed, Tarotrei turning a monster
  face-down, Prediction Ritual's search, Black Cat-astrophe). No Revival Season limits. They are in a new pack, the
  Ritual Dimension (pack 303, texts 23126-23127; rarities: Tarotrei and Bibliomuse Ultra).
- **After 5D's, batch 8 (2026-12-21):** the small groups, judged by the owner on the agent's per-card calls (a card
  stays out when its text needs Xyz, Pendulum or Link), split by the anime each card first appeared in. ZEXAL's: 178
  cards as rows 8478-8655 ("Post-5D's batch 8: ZEXAL's printed cards in no deck of their own"), small groups
  (Bounzer, Butterspy, Malicevorous, Super Defense Robot, Crashbug) and cards in no archetype, with D.D. Esper Star
  Sparrow and Garbage Lord that Beast-Warrior Puma, Ironhammer the Giant and Garbage Ogre name. Left out as dead here:
  the cards that need an archetype the game doesn't have (Accellight, Reverse Breaker, Release, Reverse, Burst, Guard
  Go!, Stonehenge Methods, Last Counter, Dimension Wanderer, Luminous Dragon Ritual, Inzektor Dragonfly, Madolche
  Chateau) and Gorgonic Golem (Gorgonic is an Xyz archetype). Eight scripts read their own chosen target
  (`--checked`); Contract with Don Thousand (printed and anime), Draw of Fate and Soul Strike have cases at ∞ in
  `tests/infinite_lp.rs`. The card fuzz stopped the anime Heartfelt Appeal on a Lua error when the opponent had no
  face-up monster left as it resolved: `engine/overrides/c511247013.lua`. Tested in `tests/small_groups_zexal.rs` (18
  scenarios). No Revival Season limits. They are in
  a new pack, ZEXAL Duelists (pack 304, texts 23128-23129; rarities by a rule: Extra Deck and Level 7+ monsters Super,
  Level 5-6 Rare, Spells and Traps that negate, wipe, search or Special Summon Rare, three aces Ultra).
- **After 5D's, batch 9 (2026-12-21):** ARC-V's small groups, the same way: 86 cards as rows 8656-8741 ("Post-5D's
  batch 9: ARC-V's printed cards in no deck of their own"): Yosenju, Aquaactress, the new Goyo, the Star Fusions with
  their materials, Doodle Beasts and cards in no archetype. Left out as dead here: the cards that need Performapal,
  Performage, Raidraptor, Dark Contract, Spellbook, Yang Zing (Yazi, Chaofeng) or Flower Cardian (Fraud
  Freeze, Super Koi Koi, Flower Gathering and Stacking, which wait for the Flower Cardian batch); Baxia stays, as it works
  with any Wyrm. Blazing Mirror Force has cases at ∞ in `tests/infinite_lp.rs` (the anime Geh's original ATK is 0; at ∞
  LP there is no damage taken to pass on). The added cards' smoke lost the anime Tenma the Sky Star from the hand: upstream types it a Token
  (0x4021), as it did Iron Hans; a record in `engine/anime/records.json` gives it the official Effect Monster type, and
  the anime map now holds any version typed a Token until it has one. Seven added cards of batches 3, 8 and 9 (Bloom
  Diva and Prima, Jumbo Drill, Raijin, Idaten, Goyo Emperor and King) play as printed: their anime scripts call archetype
  helpers the core lacks (`Kept` rows); Senko and Todoroki's anime rows have no script, and the anime Draw of Fate is not
  reviewed. Tested in `tests/small_groups_arcv.rs` (13 scenarios). No Revival Season
  limits: Quaking, Storming and Blazing Mirror Force are no stronger than Mirror Force, which any deck may play three of.
  They are in a new pack, ARC-V Duelists (pack 305, texts 23208-23209; rarities by batch 8's rule, Shura the Combat
  Star, Goyo Emperor and Mobius the Mega Monarch Ultra).
- **After 5D's, batch 10 (2026-12-21):** VRAINS' small groups, the same way: 42 cards as rows 8742-8783 ("Post-5D's
  batch 10: VRAINS' printed cards in no deck of their own"): the Fairy Tails and cards in no archetype. Left out as dead
  here: the cards that need Salamangreat, Dinowrestler, Rokket, Tindangle, Altergeist or Decode Talker, and Grid Rod and
  Security Block (Cyberse monsters, which the game has none of); Speedburst Dragon, Gameciel and Gravity Balance stay, as
  their first effects work alone. Transaction Rollback reads the copied Trap only when there is one
  (`engine/overrides/c6351147.lua`, the card tool's "label read by a copy"); its anime version also checked another
  Transaction Rollback in the Graveyard, which checked the Graveyard again without end (`c511009701.lua`; Copycat's case
  in `tests/boss_duel.rs`). Red Reboot and Transaction Rollback pay half of ∞ LP and keep ∞ (`tests/infinite_lp.rs`).
  Tested in `tests/small_groups_vrains.rs` (10 scenarios). No Revival Season limits. They are in a new pack, VRAINS
  Duelists (pack 306, texts 23210-23211; rarities by batch 8's rule, Cracking Dragon, Arkbrave Dragon and Fairy Tail -
  Snow Ultra).
- **After 5D's, batch 11 (2026-12-21):** the Flower Cardians (ARC-V), held back from batch 9 for a batch of their own:
  every card named "Flower Cardian" or naming them, 23 as rows 8784-8806 ("Post-5D's batch 11: Flower Cardian (ARC-V)"):
  the twelve hanafuda monsters, Boardefly, Moonflowerviewing, Lightshower and Lightflare, and Super Koi Koi, Flower
  Gathering, Flower Stacking, Recardination, Super All In! and Fraud Freeze. Nothing needed an override; the three that
  widen Synchro materials are on `tests/material_search.rs`'s crowded board. Both Super Koi Koi (printed: LP set to ∞ -
  3000; anime: 3000 damage) and Super All In! (halves the LP) keep ∞ (`tests/infinite_lp.rs`). Tested in
  `tests/flower_cardian.rs` (6 scenarios). No Revival Season limits. They join the Synchro Dimension pack (302;
  Lightflare Ultra).
- **After 5D's, batch 12 (2026-12-21):** Celina's Lunalights (ARC-V): every card named "Lunalight" or naming them, 23 as
  rows 8807-8829 ("Post-5D's batch 12: Celina's Lunalight (ARC-V)"), the Lunalight Token among them; the game already
  knew 18 of them by their Konami ids. Lunalight Wolf and Lunalight Tiger are Pendulum Monsters: left out. Black Sheep's
  Fusion Material search also takes a Lunalight Pendulum from the Extra Deck, which never has one here; its Graveyard
  half works. The five scripts the card tool flags for a first card unchecked read their own targets: no override.
  Lunalight Masquerade widens Fusion Materials (`tests/material_search.rs`). Tested in `tests/lunalight.rs` (5
  scenarios). No ∞ cases and no Revival Season limits. They join the Fusion Dimension pack (301; Leo Dancer Ultra).
- **After 5D's, batch 13 (2027-01-02):** Kite's Photon and Galaxy (ZEXAL), the first of the partners ZEXAL's anime-only
  support needs: the 38 monsters that do something without an Xyz Monster, and Luminous Dragon Ritual, as rows 8977-9015
  ("Post-5D's batch 13: Kite Tenjo's Photon and Galaxy (ZEXAL)"). Left out: Photon Slasher and Galaxy-Eyes Tachyon Primal,
  which only work beside an Xyz Monster, and the two themes' printed Spells and Traps. Galactikuriboh came off
  `named.tsv`'s skip list: most of its effects want no Xyz Monster. Rows 9034 and 9035 are the anime-only Galaxy Shockwave and
  Galaxy Rebirth. Galaxy-Eyes Photon Dragon, Galaxy Tyranno and Photon Caesar stay printed with anime versions on: their
  anime effects are about Xyz Monsters, and the anime dragon could only come out by its own Tribute. Tested in
  `tests/photon_galaxy.rs` (34 scenarios).
- **After 5D's, batch 14 (2027-01-02):** Trey's Chronomaly (ZEXAL): its 18 monsters as rows 9016-9033 ("Post-5D's batch 14:
  Trey's Chronomaly (ZEXAL)"), and the anime-only Chronomaly Resonance, Palenque Sarcophagus, Heart of Stone, Thunder Pot and
  Orichalcum Mirage as rows 9036-9040. Palenque Sarcophagus (two cards for nothing) is Limited in Revival Season. Two
  overrides: Resonance does nothing when the hand has no monster left to bring, and Heart of Stone answers only its player's
  attacks. Tested in `tests/chronomaly.rs` (22 scenarios). Both batches join the ZEXAL Duelists pack (304).
- **After 5D's, batches 15 to 20 (2027-01-02):** the other partners ZEXAL's anime-only support needs, 58 monsters as rows
  9041-9098: Quattro's Gimmick Puppets (13), Alito's Battlin' Boxers (12), Nistro's Heroic Challengers (11), Yuma's Gagaga
  (12), Trey and Quinton's Heraldic Beasts (8), D.D. Jet Iron and Coach Captain Bearman. Left out, as they only work with an
  Xyz Monster: Gimmick Puppet Nightmare, Rouge Doll and Cattle Scream; Battlin' Boxer Shadow; Heroic Challenger - Extra Sword;
  Gagaga Ganbara Knight, Gagaga Magician - Gagaga Magic and Gagaga Girl - Cell Phone Subtraction; Heraldic Beast Twin-Headed
  Eagle and Unicorn. The themes' printed Spells and Traps were not asked for. Twelve have anime versions; Gagaga Girl, Heroic
  Challenger - Double Lance, Heraldic Beast Leo, Gimmick Puppet Magnet Doll and Battlin' Boxer Switchitter stay printed with
  anime versions on. Tested in `tests/zexal_partner_themes.rs`. They join the ZEXAL Duelists pack (304).

### Yu-Gi-Oh! R and GX manga coverage

The R batch adds **80 cards** (six printed counterparts and 74 manga-only cards), plus Mantis Egg's Baby Mantis
Token. The six printed cards work in both modes. The manga-only cards use the existing **Anime cards** setting.
There is no separate manga setting. Alpha-Wave Emission uses the game's Field Spell kind, not a new Virus category.

The GX additions include the printed Crow Tengu and Gozuki. With **Anime cards** on, those two plus Haunted Shrine,
Enma's Judgment, Onmoraki, Long-Tailed Black Horse, Daidara-Bocchi, Nurikabe and Nine-Tailed Fox use their manga
versions. The manga Fox Token has its own row (8108), separate from the printed Zombie Token. With the setting off,
those cards keep their printed rules and the manga Token is not loaded.

This is not a complete GX Yokai catalogue. Fire Wagon (Kasha), Goka, Mezuki, Red Ogre and Shutendoji still use their
printed versions. Fate of the Living, Ghostly Reinforcements, Ittan Momen, Night of One Hundred Horrors,
Phantasmagoria, Saber of Malice, Spirits Rest and Vindictive Spirits are not added or mapped.

Test the current batch with `cargo nextest run --release -p yo3-server --test manga_r` and fuzz rows 8025–8110 and 8128 with
`YO3_FUZZ_ROWS=8025-8110 YO3_FUZZ_DUELS=8 task check:fuzz`. The fuzzer skips Tokens.

#### Remaining R catalogue entries

| Count | Cards | Why they wait |
| ---: | --- | --- |
| 7 | Blue on Blue, Gem of Lycanthropy, Lycanthrope, Mirage, Polarizing Prism, Probability Change, Strike Back | No matching playable entry in the pinned data. Each needs a sourced record and script or a verified upstream equivalent. |
| 6 | Amulet of Affection, Cross Counter Trap, Domain of the Dark Ruler, Fit of Rage, Sand Fortress, Stairway to the Underworld | The supplied entries use an Equip Trap combination or a Spell/Trap hybrid the game cannot encode. A compatible representation needs an explicit ruling, not just a different frame. |
| 1 | Booby Trap | The pinned R script is a placeholder. The similarly named Booby Trap E is a different card. |
Shadow Guardsmen and its Guard Token (rows 8109–8110) and Refracting Prism (row 8128: its copies with divided
stats, 1300/1400 in three as 433/467, the core rounding; the original leaves by MSG_REMOVE_CARDS) came after. **Stats that are not multiples of ten.** The packed
card row keeps ATK and DEF in tens, but only lists, decks and hands read it. On the field the label and the info panel
read the engine's exact numbers: the server's record (`0x3E9`–`0x3EB`) carries them as 32-bit values, the label
function `0x4FBAA0` hands them to the Flash field info unchanged, and nothing rounds them (the manga Ra's 7999 ATK
at 1 LP already shows so). A Token is never in a list, a deck or a hand, so `added-cards.py` packs its stats in tens,
rounded down (the Guard Token's 1/1 as 0/0), and the duel shows 1/1. Any other card with such a number still needs
its exact value in the card profile (as anime Wiraqocha Rasca's 1/1), which the add tool does not write.

## Add a batch

The data side doesn't grow with the batch: one group file, one command.

1. `task cards:find -- --find-file FILE`, FILE listing every candidate (a name, passcode or `cid:N` per line,
   `#` comments). It prints each verdict and the lines for the ones that fit, in order, each newer card with its own
   stand-in. Choose the order before adding: rows and stand-ins are permanent ([below](#rules-that-never-bend)).
2. Read the lines each "read first" note names, and drop the cards that need a mechanic the game never had.
3. Add the ones you keep with `task cards:add -- --add-file FILE --group GROUP --note "the batch, #issue"` (the same file, cut down;
   `--checked` when you read every noted script and kept the cards anyway), then `task check:added`.
4. Write the scenarios. They are independent of each other, so they can be written in parallel, one card each.
5. One live session for the whole batch: `give-cards` each card, then Edit Deck and a duel or two with
   `--duel-field` placing several of them at once (an NPC duel needs one client), `vclient.sh duel` naming them. A card
   with a stand-in goes there by its stand-in (the table's `stand_in`, the id the client knows), the others by `konami_id`.

A batch of about twenty cards of one era, mostly Synchro monsters, is about half a day to a day, almost all of it
scenarios. Simple cards (no effect, or one effect of a kind the game already has) are minutes each.

**The anime-only batches (#75)** are the 34 deck batches of `engine/added/anime-batches.tsv` (30-34: the cards ProjectIgnis
marks Video Game, the anime's cards with the Tag Force games' texts), about 30 cards each, too
many for a scenario per effect. They are tested in tiers instead, which the first four batches calibrated:

1. **Every card**, without writing anything: the smoke test (`task check:added`, `YO3_SMOKE=all`: each card on the field
   and its effects tried), the self-played duels with the added cards, and **the per-card fuzz** on the batch's rows
   (`YO3_FUZZ_ROWS=a-b YO3_FUZZ_DUELS=8 task check:fuzz`): each card in eight self-played duels, with the effects never
   activated, or never doing what they declare, listed. Fix every failing fuzz duel first: they are often the
   translator's bugs, not the batch's (batch 2's fuzz found three, two of them in `translate/`).
2. **Scenarios** (`crates/yo3-server/tests/anime_only_NN.rs`, `Scenario::start_anime_field`) for: the cards the fuzz
   flags, the cards `--find` noted (a script note, a case at ∞ in `infinite_lp.rs`), the Tokens, the deck's
   **signature cards** (the ones its duelist won or turned a duel with), and **a seeded random 30% of the rest**. The
   sample is what catches a card doing only part of its text, which no fuzz sees (batch 1: Limit Tribute; batch 3:
   Seven Kid Goats, fixed by an override). A scenario per fix, too.
3. **Rarities** in the table's `rarity` column, by the card's place in the anime: about 10% Ultra, 10% Super, 20% Rare,
   the rest Common.

Each batch is its own branch and commit (`feat(cards): anime-only batch N, …`), fast-forwarded into `main` when every
check above is green. `tools/engine/anime-batches.py --batch N` writes the batch's `--find-file`/`--add-file` list (its
Tokens first, each card once) and `--list` shows how far the batches are.

**Later staples (2026-12-13).** Generic cards printed after the cut come only by the owner's pick, card by card. The
first nine came from players' EDOPro decks: Called by the Grave, Drowning Mirror Force, Trap Trick, Where Arf Thou?, Ash
Blossom & Joyous Spring, Forbidden Droplet, Pot of Prosperity, Dimensional Barrier and Borreload Savage Dragon (rows
8129-8137, `tests/staples_1.rs`-`staples_3.rs`). Borreload's equip and negate need a Link Monster, so it plays as a 3000 ATK
Synchro with no usable effect.

**Cards imported decks asked for (2026-12-17).** Twelve more from the owner's own EDOPro decks (rows 8138-8149,
`tests/imported_decks.rs`): Peropero Cerperus, Galaxy Cyclone, Elder Entity Norden, PSY-Framelord Omega, Odd-Eyes
Meteorburst Dragon, Clear Wing Synchro Dragon, Burning Soul, Jar of Avarice, and the anime-only Magician's Library, Spell
Books from the Pot, Card of Compensation and Heaven's Lost Property. Odd-Eyes Meteorburst Dragon's summon from the Pendulum
Zone is never offered. To see what a folder of decks still lacks, through the importer itself, with why and how many decks
want each card:

```bash
YO3_DECKS=/path/to/decks YO3_DECKS_SHOWN=1 cargo nextest run -p yo3-server --test deck_folder_check --no-capture
```

`YO3_DECKS_SHOWN=1` leaves out the Xyz, Link and Pendulum Monsters the game can't show.

**More plays for the older decks (2026-12-17).** The owner's recorded duels showed decks with the newer archetype support
winning every finished duel against decks without it, so 44 generic cards came together (rows 8150-8193,
`tests/more_plays.rs`), each with its place in the banlist decided in the same change. Do the same for every later staple:
a strong card added without a row in `engine/added/banlist.tsv` is playable at three.
The second part (rows 8194-8212, `tests/more_plays_2.rs`) brought the other Magician Girls, Dinosaurs' and Insects' newer
cards and ten staples. Left out on purpose: Shaddoll Fusion (Fusion Materials from the Deck, generic), El Shaddoll Winda (one
Special Summon a turn for each player) and Predaplant Verte Anaconda (a Link Monster). `task check:balance` plays the official
decks against each other, to measure a banlist change instead of guessing it.

## How it reaches the game

1. **The server** adds the rows after the game's own (`yo3_data::added`: `CardDb::add`), so decks, trunks, trades,
   duels and the rules engine all know the cards, and serves the list at `/web/added-cards`.
2. **The launcher** fetches that list before the game is released, builds the game's card files with it from the
   player's own game (`yo3_data::added::extend_files`: every original row unchanged, the new rows after them, in every
   language the game has; an added card's text is its English text in each), and keeps them in `added-cards/<list>-<game archive>/`
   beside its profile with the cards' pictures (or the stand-in). A later start with the same list reuses the folder
   while every file built into it is still there at its full size (`complete` lists them), and builds it again if not.
   Each game's helper holds its folder (a lock on `<folder>.lock`) until the game ends: another server's Play, with
   another list, removes only folders no game holds, so games on different servers each keep their cards.
   Nothing in the game folder is written. A game opened directly (`yo3.exe`, "Open the game without the launcher") has
   no launcher before it starts: the connection DLL asks the helper as the game opens its first card file and waits
   while it signs in and builds the same folder (#133; [protocol](protocol.md), "Content for a game opened directly").
3. **The connection DLL** hands the game those files in place of its own when it loads its card data, and the
   pictures in place of `data/card/<id>_<art>.png` and `data/mini/` (`tools/mod/added-cards-logic.h`). The game's
   loader grows its arrays to fit, so the number of added cards has no fixed limit
   ([internals](client-internals.md#data-formats)).

So a new card needs a server update (its row and its script) to be played. Its picture's place in the picture list
comes with the next Desktop release; until then it shows the stand-in.

## Rules that never bend

- **Rows are permanent once released.** Decks, trunks and saves store a card's row. A row is never reused, reordered or removed: a
  card added by mistake stays (it can be left out of every pack and never given).
- **Stand-in ids are permanent** too: the game's pictures, regulations and logs name a card by its id. If a later
  update of the pinned data gives a real card a stand-in's id, `added-cards.py` refuses to build until that is sorted
  out; the added card keeps its id.
- **No hand-typed card data.** Everything comes from the pinned data and the player's game. `engine/added-cards.json`
  is generated: edit the group files in `engine/added/` and rebuild.
- **No Konami files or artwork in the repository.** Downloaded pictures come from ProjectIgnis on each player's PC; the
  only shipped pictures are the project's own (the stand-in, and the owner's artwork in `crates/yo3-launcher/assets/pics/`).
- **Each effect is tested.** A card goes in with a scenario per effect, as any card effect a player reports does.

## When something goes wrong

| Message or symptom | Cause and fix |
| --- | --- |
| `no game card has its type (0x…)` | An Xyz, Link or Pendulum card, or a kind the client never showed: it can't be added |
| `no card of that name, passcode or Konami id in the pinned data` | The spelling differs from the database's (`--find` ignores case only: try the passcode), or the card is newer than the pins: `engine/fetch.sh --update` |
| `Konami id N is beyond the client's 14 bits` | A newer card's line without its stand-in: take the line `--find` prints |
| `stand-in N is a card of the game` / `already a card's Konami id` | A stand-in must be an id no card has: take the one `--find` prints |
| `N is no anime card (ot 4, no alias)` / `registers no effect (a placeholder)` | An anime-only card must be the unofficial database's anime card itself, with a working script |
| A deck is refused with "… is one of the Legacy Episodes cards: this server has Legacy Episodes off" | It holds a card of a group that is off: take it out, or turn the group on (`legacy-episodes`) |
| The card is missing from one of Edit Deck's Search Key filters | Its genre bits are learned from the EDOPro categories (below, [what a card needs](#what-a-card-needs)): about half of the game's marks have such a rule, the others (Recover cards from Graveyard, Hand destruction...) are never set for an added card |
| `read first: Pendulum: ... lines N` (or Xyz, Link, the Extra Monster Zone) | Its script uses a mechanic the game never had: read the lines; drop the card, or add it with `--checked` when they are harmless |
| `nothing added: ...` | `task cards:add` writes all the cards or none: drop the ones that can't go in, or read their notes and add `--checked` |
| `no stand-in id is left` | Every id from 1 to 16383 is taken: no newer card can be added |
| `row N, the next is M` | Rows must follow the game's last row without a gap: use the row `--find` prints |
| `ATK … is beyond what the client can show` | Above 5100 or not in tens: the raw row cannot encode it, and the add tool does not emit an exact-stat profile override for added rows |
| The card is missing from Edit Deck | The launcher that started the game predates the server's list, or the game was opened without the launcher before its first PLAY: close it and PLAY from the launcher |
| "Artwork not found" in the game | Its picture isn't downloaded yet (Settings, Game, Card pictures), or the player has none in `pics`, or it isn't in the picture list yet: `task cards:add` runs `tools/engine/anime-pictures.py`, and the list reaches players with the next Desktop release |
| A spawned card isn't on the field in a scenario | `start_field` takes it from that player's deck or Extra Deck: put a copy there |
| `the engine has card 0, the client nothing` in a self-played duel | A Token the client has no card for ([what a card needs](#what-a-card-needs)): add the Token (`--find` names it, `token:PASSCODE`) |
| `its Token X (token:N) is no card the client has` | Add that Token in the same batch, or drop the card |
| `ERROR duel check` with an added card | The players' views and the engine differ after one of its effects: a scenario that plays that effect will name the step |
