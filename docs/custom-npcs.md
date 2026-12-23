# Custom NPCs

Characters the game never had as Kaiba Corporation opponents (first **Dartz**, 2026-11-26), with their own decks for
both card modes, their own lines, and a body: a game NPC's, or one of our own figures (the clothes-store mannequin).
This guide covers adding one, the art it can have, and authoring a 3D body; the model format itself is in
[client internals](client-internals.md#3d-models-mdl).

**Contents**

- [How it works](#how-it-works)
- [How many](#how-many)
- [The characters](#the-characters)
- [Adding a character](#adding-a-character)
- [The game's own NPCs' anime decks](#the-games-own-npcs-anime-decks)
- [Lines](#lines)
- [Art](#art)
- [Bodies](#bodies)
- [Authoring a 3D body](#authoring-a-3d-body)
- [A model from Blender](#a-model-from-blender)
- [The designer's tools](#the-designers-tools)
- [Checking it](#checking-it)

## How it works

| Piece | Where | What |
| --- | --- | --- |
| The definition | `engine/added/npcs/custom/SLOT-NAME.json`, one file each (`engine/added/schemas/npc.schema.json`) | name, help text, tab, body, figure, ace and trump card, three levels' decks (printed and anime), lines |
| Carried to everyone | `engine/added-cards.json` (`tools/engine/added-cards.py` checks the NPC files against their schemas and copies them in) | the server reads it at start, and serves it to each launcher with the added cards |
| The roster | `yo3_server::add_custom_npcs` (`lib.rs`) | the levels' ids join the `0x2711` roster on their tab; their decks (each card by its English name) and bot style (`crates/yo3-server/src/npc_characters.json`) |
| The decks | `World::npc_deck` | the anime deck while an Episodes group or `anime-effects` is on and its cards are in play, else the printed one; cards out of play by their stand-ins, or the level's 2011 deck (`classic_deck`, [NPC decks](npc-decks.md#the-2011-decks)) |
| The game's files | `yo3_data::added::text_files`, `npc_files` (the launcher writes them with the added cards) | the UI texts (name, help, deck titles, lines), the body (`model/np025/`), the portrait (`npc/npcsel025.png`) and the faces (`face/np025f0-4.png`) |
| The duel's cut-ins | the connection DLL | the game's cut-in loads a body only for slots below 25 (`0x4E3C1D`), times its sounds from a 25-row table (`0x78BBF8`) and picks its background swf from a 26-entry table (`0x788C40`): raised to 100, the custom slots' timing rows their donor's and their background their own `cutin_bg` or the donor's (`model/npNNN/donor.txt`) |
| Serving them | the connection DLL (`tools/mod/card-profile.h`, `added-cards-logic.h` `yo3_added_npc_path`) | redirects the game's opens of `data/npc/npcsel025.png` and `data/face/np025f*.png`; gives the game's 25-entry model table room for 100 (`npc_models_install`, the read at `0x4E430F`) and points slots 25-99 at the launcher folder's bodies by their full path (the resource manager looks in the archives before opening anything, so a relative path never reaches the file hook) |

Kaiba Corporation's NPCs are the slots `k` = 0, 1, 2...: slot `k`'s three levels are NPC ids `120 + 3k` to `122 + 3k`.
The game has 25 (0-24, Yami Yugi to Kalin Kessler); custom ones take **slots 25-99**, 75 characters
([how many](#how-many)).

## How many

What bounds a custom slot `k` (its levels are ids `120 + 3k` to `122 + 3k`), from the client (2026-11-27), and what
the connection DLL does about it:

| What | Where | The game's bound | Now |
| --- | --- | --- | --- |
| Names and help, text `0x5208 + 2k` | `txttbl_*.bin` | free up to slot 99 (slot 25's are placeholders: "main NPC name" in J and K, empty elsewhere); slots 100-102 are other texts | **the limit: slot 99**. Past it, move the base at `0x51CC56` and `0x4BFE45` (`lea [r+r+imm32]`), or skip 100-102 (free again to 499) |
| Deck titles, text `0x5FB4 + 2·id` | lookups at `0x4BB299`, `0x4BFE05`, `0x5174A8` | free up to id 248 (slot 42), but for slot 25's (ids 195-197: the game's unlisted 26th NPC's) and 24896 (a placeholder in J and K); id 250's text is a player title | each lookup's `lea` is a call to the DLL's stub: the game's text below id 250, `200000 + 2·id` from there (`yo3_data::added::deck_title_text`) |
| The players' experience (`npcbin`) | `0x51C680` (`cmp esi,0x400` at `0x51C68F`, `esi = 4·(id − 1)`) | id 256 (slot 44); past it the stars and the record read 0 (no crash) | raised to id 512 (`NPC_MAX_ID`); the server sends 4096 bytes |
| Lines, text `50000 + 100·id + kind` (slot k's from `62000 + 300k`) | `txttbl_*.bin` | free above 69486, so every slot from 25 | |
| Bodies (`0x7F5B48`), cut-in timing (`0x78BBF8`), the cut-in's limit (`0x4E3C1D`), its background (`0x788C40`) | the connection DLL's own tables | 25 (the background table 26 entries) | `NPC_SLOTS` (100) in `tools/mod/card-profile.h`; the limit is a signed byte (127 without a stub) |
| Kaiba Corporation's list | `kaiba_main.swf`, a CLIK ScrollingList | 10 rows show; the mouse wheel scrolls it a row a tick (live: 17 rows on one tab). Its scrollbar was placed but hidden and unwired (now wired by our script), and the keyboard is off (`handleInput` returns false) | none: since v0.1.56 the movie's own scrollbar is wired to the list and shown past 10 rows, and each row's name is written again when the row's state frame changes (the frames' text fields are authored with "Npc Name", #135) (`tools/mod/flash/shared/npc-list.as`, included by `kaiba-tag` and `tag-team`, in the player's copy of `kaiba_main.swf`). ScrollBar leaves `pageScrollSize` undefined, and the list's wheel moves by delta × that, so the script sets it to 1 (left undefined, one wheel tick emptied the list) |
| The tabs | `0x4BFBA0` (tab > 2 refused: the tab indexes three vectors), the Flash's three | three; any character on any tab | |
| NPC ids | every `npc_id`, `npc_type`, `cpu_id`, `need_ex` read (`0x409020`) and `0x17AC`'s `cpu_id` | 32 bits | |

The server and the launcher take slots in `yo3_data::added::CUSTOM_NPC_SLOTS` (25-99): `Added::parse` refuses a slot
outside it, a slot two characters share, a body past 24, a character without three levels and a `cutin_bg` outside
1-10. No other per-slot bound was found: the duel start (`0x4BE390`), `Duel_createCutins` (`0x50F450`), the faces
(`0x4F8080`), the talk's gate (`0x4BDAB0`), the free NPCs (`0x79039C`: never a custom id, they need `premium`, which
every account has) and the NPC texts take any slot. Characters past slot 29 need a launcher and DLL of this version:
an older launcher refuses them when it writes the added files.

## The characters

34 so far. Dartz has a finished body of his own; the other 33 stand on the plain mannequin (`own:doll`) as placeholders; the avatar parts first picked for them are [below](#the-characters-bodies). Each has a portrait and faces rendered from it, three levels (titles easiest first), printed and anime
decks that pass the server's deck check in both modes (`tests/custom_npc.rs`), talk, chat lines and a bot style.
"Waiting" counts the later-batch anime-only cards their anime decks list (`anime_waiting`): each plays its stand-in
until the server has the card.

| Slot | Name | Tab | Decks | Waiting |
| --- | --- | --- | --- | --- |
| 25 | Dartz | Yu-Gi-Oh! | The Seal of Orichalcos / The Soldiers of Atlantis / The Great Leviathan Awakens |  |
| 26 | Rafael | Yu-Gi-Oh! | Guardians of the Gods / The Guardian Assault / The Ultimate Guardian |  |
| 27 | Valon | Yu-Gi-Oh! | The Armor of a Street Fighter / Knuckles and Armor / The Full Armor Duelist | 29 |
| 28 | Alister | Yu-Gi-Oh! | The Machines of the Sky / Tanks and Fortresses / The Air Fortress Ziggurat |  |
| 29 | Noah Kaiba | Yu-Gi-Oh! | The Virtual World / Noah's Phantom Army / Shinato, King of a Higher Plane |  |
| 30 | Ishizu Ishtar | Yu-Gi-Oh! | The Tablet's Secret / The Millennium Sphinx / The Forbidden One |  |
| 31 | Weevil Underwood | Yu-Gi-Oh! | The Insect Swarm / Lair of the Parasites / Perfectly Ultimate Great Moth | 2 |
| 32 | Rex Raptor | Yu-Gi-Oh! | Primal Instinct / Jurassic Rampage / The Tyranno Pride | 5 |
| 33 | Zigfried von Schroeder | Yu-Gi-Oh! | The Prince of the Nibelung / Wotan's Judgment / Valkyrie's Wrath |  |
| 34 | Odion | Yu-Gi-Oh! | The Tomb Keeper / The Sealed Soul / Embodiment of Apophis |  |
| 35 | Mako Tsunami | Yu-Gi-Oh! | The Rage of the Sea / Fishermen of the Deep / Legendary Ocean's Fury | 3 |
| 36 | Yubel | GX | The Gaze of the Spirit / Love Beyond Rebirth / The Ultimate Nightmare | 17 |
| 37 | Sartorius | GX | The First Card of Fortune / Reading the Arcana / The Destiny of the Light Ruler | 16 |
| 38 | Bastion Misawa | GX | Magnetic Attraction / Polarity of the Warriors / The Magna Warrior and the Water Dragon | 15 |
| 39 | Nightshroud | GX | A Spotlight in the Dark / Red-Eyes in the Night / The Darkness Takes the Stage | 16 |
| 40 | Tyranno Hassleberry | GX | Dino Rush / Jurassic Ambush / Rise of the Ultimate Tyranno | 13 |
| 41 | Axel Brodie | GX | Burning Streets / Volcanic Eruption / Doomfire of the Volcano King | 21 |
| 42 | Camula | GX | Bloodline of the Night / The Vampire Court / Genesis of the Vampire Queen | 13 |
| 43 | Lyman Banner | GX | The Alchemist's Laboratory / Transmutation of Gold / The Great Work of Amnael | 25 |
| 44 | Jim Crocodile Cook | GX | Fossil Dig Site / Fossil Fusion Awakened / The Skull Convoy Rolls Out | 13 |
| 45 | Blair Flannigan | GX | Love at First Sight / The Maidens' Charm / The Mystic Dragon's Promise | 15 |
| 46 | Z-one | 5D's | Echoes of Tomorrow / Sandaion's Standby / The Last of the Timelords | 12 |
| 47 | Rex Goodwin | 5D's | Spirits of the Bound Land / The Immortals Rise / The Wrath of Wiraqocha Rasca | 7 |
| 48 | Aporia | 5D's | Armies of the Meklords / Emperors of the Machine World / The Meklord Emperors ∞ | 17 |
| 49 | Primo | 5D's | Wisel's Vanguard / Carriers of the Meklord Army / Primo, Guardian of the Future | 18 |
| 50 | Antinomy | 5D's | Genus Trials / Technical Genus Strike / Halberd Cannon, the Final Genus |  |
| 51 | Misty Tredwell | 5D's | Cold Gaze of the Reptilianne / Sad Stories of the Serpent / The Gaze That Turns to Stone | 12 |
| 52 | Roman Goodwin | 5D's | Webs in the Dark / The Bound Deity Stirs / Roman Goodwin, the Weaver of Fate | 13 |
| 53 | Sherry LeBlanc | 5D's | The Garden of Fleur-de-lis / Thorns of the Noble Rose / Chevalier de Fleur, Knight of the Lily | 15 |
| 54 | Greiger | 5D's | Spirits in the Quake / The Earth Cries Out / Chacu Challhua, the Fury of Earth | 17 |
| 55 | Tetsu Trudge | 5D's | Sector Security Patrol / The Security Barricade / Gate Guardian, Sector Security's Pride | 18 |
| 56 | Anubis | Yu-Gi-Oh! | The Sleeping Pyramid / The Sphinxes' Oath / The Great Sphinx Rises |  |
| 57 | Aigami (Diva) | Yu-Gi-Oh! | The Cubic Seed / Rise of the Cubic Kings / The Dark Cubic Lord |  |
| 58 | Paradox | 5D's | The Malefic Awakening / Paradox Across Time / The Truth of Malefic |  |

Ishizu Ishtar, Sartorius and Z-one have the heroes' Heart of the Cards (`skills` in `npc_characters.json`): before each draw the bot
puts the card it needs most on top of their Deck. Measured in self-play before it was kept (24 duels each, the same
seeds): wins 13 to 16, 10 to 19 and 4 to 21.

The Dark Signers (Rex Goodwin, Roman Goodwin, Greiger, and Trudge's last level) play Dark Tuner Nightmare Hand and
Catastrogue: their effect Tributes the Dark Tuner and a lower non-Tuner to bring any Synchro Monster of the Levels'
difference (Underground Arachnid, Hundred Eyes Dragon, Dark Diviner, which with anime cards on are Dark Synchro Monsters,
and the printed Frozen Fitzgerald and Dark Highlander; `tests/dark_synchro.rs`). A true Dark Synchro Summon needs an
anime Dark Tuner (setcode 0x600, batches 32-34), whose Level minus the non-Tuner's is the Dark Synchro's: Roman's
Spider Cocoon (5) makes Dark Diviner with a Level 1, Greiger's Doom Submarine (9) Underground Arachnid with a Level 3,
Trudge's Chaos Rogue (8) Dark Diviner with a Level 4. Rex's Dark Goddess Witaka (3) takes a Synchro Monster's
Level for 1000 LP: at Hundred Eyes Dragon's 8 she makes Dark Diviner with a Level 4, or Underground Arachnid with Man-Eater Bug (2).

## The characters' bodies

Each character is `avatar:...` in its file's `figure`, picked from the game's avatar catalogue (the
files of `data/avatar/`: about 60 hairs, 30 faces, 50 men's and 35 women's clothes, 30 accessories and glasses) for the
character's anime look and height (a scale of about height in centimetres over 184, up to 1.3 where the camera still follows the head: [height](#a-body-of-avatar-parts)).
"Match" is how close it comes, 1 to 5: 5 would pass for the character, 3 is recognisable by hair colour, clothes and
build, 2 is a stand-in whose outfit or face the parts do not have. The last column is what a model of our own would add
([authoring](#authoring-a-3d-body)); the parts can't make Yubel's, Anubis' or Camula's non-human features at all.

| Slot | Name | Donor | Parts (`~` a colour) | Scale | Width | Skin | Match | A custom mesh would add |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 25 | Dartz | np005 | `own:dartz_hair` (Blender, [below](#a-model-from-blender)), `mf041`, `mb012`; since 2026-11 his [own parts](3d/dartz.md) | 1.0 | 1.0 |  | 4 | his long coat and Orichalcos pendant, a bare cape |
| 26 | Rafael | np005 | `mh031~e0c870`, `mf002`, `mb014` | 1.06 | 1.1 |  | 3 | his armoured coat and long hair; a broader chest |
| 27 | Valon | np005 | `mh040~c8a060`, `mf010`, `mb049` | 0.97 | 1.05 | 1 | 3 | his Dark God's armour, the head band |
| 28 | Alister | np005 | `mh041~202838`, `mf002`, `mb050` | 1.0 | 1 |  | 2 | his coat and goatee, a face of his own |
| 29 | Noah Kaiba | np005 | `mh080~1a2038`, `mf001`, `mb005` | 0.82 | 0.9 |  | 3 | a boy's proportions (the parts are an adult's: the scale only shrinks them) and Kaiba's long hair |
| 30 | Ishizu Ishtar | np003 | `fh001~181820`, `ff010`, `fb102` | 0.97 | 1 | 2 | 3 | her Egyptian robe, the Millennium Necklace, her long fringe |
| 31 | Weevil Underwood | np005 | `mh060~181818`, `mf000`, `mb043` | 0.82 | 1.05 |  | 3 | his antennae headband, round glasses and striped shirt |
| 32 | Rex Raptor | np005 | `mh030~c04820`, `mf020`, `mb004` | 0.9 | 1 |  | 3 | his dinosaur claw necklace, the dinosaur-eye face paint and jacket |
| 33 | Zigfried von Schroeder | np005 | `mh080~f0e0a0`, `mf001`, `mb052` | 1.06 | 0.95 |  | 4 | his sash and cape, a less feminine coat |
| 34 | Odion | np005 | `mf002`, `mb200` | 1.1 | 1.15 | 2 | 3 | the tomb guardian's robe and his shaved head with a headband |
| 35 | Mako Tsunami | np005 | `mh053~181820`, `mf030`, `mb201` | 1.0 | 1.25 | 2 | 3 | his sailor outfit, bandana and scarred face |
| 36 | Yubel | np003 | `fh001~e8a0c0`, `ff061`, `fb007`, `gl004` | 1.0 | 1 |  | 2 | everything: her horns, wings, mismatched eyes and monster forms (a full custom creature) |
| 37 | Sartorius | np005 | `mh080~e8e0f0`, `mf041`, `mb054` | 1.03 | 1 |  | 3 | his long white coat with the lilac sash, a thin face |
| 38 | Bastion Misawa | np005 | `mh040~282830`, `mf000`, `mb080` | 0.97 | 1 |  | 3 | the Obelisk Blue uniform in his own cut, glasses-less face |
| 39 | Nightshroud | np005 | `mh100`, `mf001`, `mb007` | 1.0 | 1 |  | 4 | his mask and flowing cloak (close already) |
| 40 | Tyranno Hassleberry | np005 | `mh033~383020`, `mf020`, `mb056` | 0.98 | 1.25 | 2 | 4 | the Ra Yellow jacket, a dinosaur tail, his army look |
| 41 | Axel Brodie | np005 | `mh085`, `mf011`, `mb011` | 1.0 | 1.1 |  | 3 | his jacket, the fire motif |
| 42 | Camula | np003 | `fh001~181420`, `ff050`, `fb201` | 1.0 | 1 | 1 | 4 | her fangs and bat-wing cape, a gown cut |
| 43 | Lyman Banner | np005 | `mh061~604030`, `mf000`, `mb032`, `gl003` | 0.95 | 1.2 |  | 3 | his round build, his jacket and a chemist's coat in his cut |
| 44 | Jim Crocodile Cook | np005 | `mh203`, `mf010`, `mb031`, `ma005` | 1.0 | 1.15 | 2 | 4 | his crocodile-hide hat and a coat |
| 45 | Blair Flannigan | np003 | `fh300~e08850`, `ff010`, `fb008` | 0.82 | 1 |  | 5 | nothing: the match is close |
| 46 | Z-one | np005 | `mh080~d8d8f0`, `mf001`, `mb090` | 1.0 | 1 |  | 3 | his white-and-gold suit with the Z mark and tall swept hair |
| 47 | Rex Goodwin | np005 | `mh081~d0d0d8`, `mf002`, `mb015` | 1.0 | 1.1 |  | 3 | his long coat with the large collar and long hair |
| 48 | Aporia | np005 | `mh062~403830`, `mf000`, `mb057` | 0.98 | 1 |  | 2 | his Sparks-era suit and a face of his own |
| 49 | Primo | np005 | `mh063~909098`, `mf001`, `mb053` | 1.0 | 1 |  | 2 | his suit and hair, a face of his own |
| 50 | Antinomy | np005 | `mh060~50382a`, `mf000`, `mb009`, `gl009` | 0.97 | 1 |  | 2 | his suit, goggles and a face of his own |
| 51 | Misty Tredwell | np003 | `fh001~f0e090`, `ff000`, `fb031` | 1.0 | 1 |  | 3 | her long coat and stare (a face with gleaming eyes) |
| 52 | Roman Goodwin | np005 | `mh063~c8c8d0`, `mf000`, `mb026` | 0.98 | 1 |  | 3 | his coat and long hair |
| 53 | Sherry LeBlanc | np003 | `fh301~e8d070`, `ff010`, `fb035` | 0.9 | 1 |  | 4 | her gown and hat |
| 54 | Greiger | np005 | `mh084~181818`, `mf002`, `mb002`, `gl001` | 1.08 | 1.2 |  | 3 | his bulk (the parts reach 1.4 wide) and a bald head |
| 55 | Tetsu Trudge | np005 | `mh060~181818`, `mf000`, `mb028` | 0.92 | 1.3 |  | 4 | his Security cap and moustache |
| 56 | Anubis | np005 | `mh207`, `mf002`, `mb007` | 0.98 | 1.1 | 2 | 2 | his jackal head, bandaged arms and the Pyramid of Light's armour |
| 57 | Aigami (Diva) | np005 | `mh082~181020`, `mf002`, `mb025` | 0.98 | 1 |  | 3 | his hooded coat of Cubes |
| 58 | Paradox | np005 | `mh053~2a2a3a`, `mf002`, `mb204` | 1.02 | 1 |  | 2 | his long coat, hair and the face of a man from the future |

Contact sheets: the whole roster in the picker's pose from `tools/models/figure-sheet.py OUT.png --cols 9 --npcs
engine/added-cards.json`, the picker itself live (below). Checked live on a scratch server and the headless client
(2026-11-28, np005 and np003 donors): the picker for all 34 (every body, hair, cloak and the heights), the talk scene,
the janken with the rendered face and the duel's cut-ins ("Start Duel", draw, summon) for Blair Flannigan (the small
woman), Dartz (then the tallest) and Nightshroud (cloaked). Heights of 1.06 to 1.12 for Dartz, Rafael, Zigfried, Odion and Greiger and the camera that follows them: 2026-11-28 (below); Dartz is back at 1.0 since 2026-12-22, the game's own height.

## Adding a character

Each character is one file in `engine/added/npcs/custom/`, named by its slot and name (`25-dartz.json`).
`tools/engine/npcs.py new 59 "Some Name"` starts one (`task npcs -- new 59 "Some Name"`); its first line names the schema
(`engine/added/schemas/npc.schema.json`), so an editor that reads `$schema` (VS Code, JetBrains, Zed) completes the fields,
shows what each means and marks a mistake as you type. `task npcs -- check` checks every file, and
`tools/engine/added-cards.py` refuses to run on one that fails.

```json
{
  "$schema": "../../schemas/npc.schema.json",
  "slot": 25,
  "name": "Dartz",
  "help": "The ancient king of Atlantis …",
  "series": 0,
  "body": 5,
  "figure": "mannequin",
  "ace": "Orichalcos Shunoros",
  "trump": "The Seal of Orichalcos",
  "levels": [
    {"title": "The Seal of Orichalcos", "deck": ["Giant Soldier of Stone", "…40 names"], "anime_deck": ["…40 names"]},
    {"title": "The Soldiers of Atlantis", "deck": ["…"], "anime_deck": ["…"]},
    {"title": "The Great Leviathan Awakens", "deck": ["…"], "anime_deck": ["…"]}
  ],
  "lines": {"0": "So you have come.\nThen let the Orichalcos judge you.", "1": "My turn.\nI draw.", "…": "…"}
}
```

| Field | Meaning |
| --- | --- |
| `slot` | 25-99, one per character |
| `name`, `help` | Kaiba Corporation's list and info panel (text ids `0x5208 + 2·slot` and `+1`). Keep the help in the character's world (no "anime cards") |
| `series` | the tab: 0 Yu-Gi-Oh!, 1 GX, 2 5D's |
| `body` | the game NPC (0-24) whose skeleton and 53 animations it moves with |
| `figure` | `"mannequin"` for our clothes-store mannequin on that skeleton; `"avatar:mh001+mh0100,mf001,mb001+mb0010"` for the game's own player avatar parts on it ([avatar parts](#a-body-of-avatar-parts)); absent: the game NPC's own body and skins |
| `ace`, `trump` | its ace monster and trump card by card name (each in one of its decks): the client plays the ace's own summon and attack cut-ins and the trump card's own activation for them |
| `cutin_bg` | the duel cut-in's background, `data/gfx/cutin_bg_npc01.swf` to `10` (optional; absent: the body's) |
| `levels[].anime_waiting` | anime-only cards of a later batch the anime deck wants (optional): `[{"card": "…", "instead": "…"}]`, each in place of one copy of `instead` (in `anime_deck`, or `anime_extra` for an Extra Deck card) until the server has the card, then swapped in by itself (`AddedNpcLevel::anime_cards`) |
| `levels` | three, easiest first: a deck `title` (text `0x5FB4 + 2·id`, from id 250 `200000 + 2·id`), the printed `deck` (and optional `extra`), and an `anime_deck` (and `anime_extra`) played while an Episodes group or `anime-effects` is on; 40-60 cards, each by its exact English name as the server knows it (the game's cards and the added ones) |
| `lines` | what they say, by line number (below) |

Then run `python3 tools/engine/added-cards.py` (writes `added-cards.json`), add the character's bot style to
`crates/yo3-server/src/npc_characters.json` (aggression, caution, whether it sees your hand, skills, brain and game plan) and its chat lines to
`crates/yo3-server/src/npc_lines.txt` (what the server says for it in the duel's chat window: greet, turn, ace, direct,
hurt, win, lose; `banter.rs`'s test requires them for every character), and check it ([below](#checking-it)). A name with no card is logged at the server's start
("custom NPC …: no card named …") and left out of the deck: `tests/custom_npc.rs` checks every deck has its 40.

## The game's own NPCs' anime decks

The game's 25 NPCs keep their printed decks: the client's presets, Konami's, which the deck recipes players win give. With
an Episodes group or `anime-effects` on, a level can play an anime deck of ours instead, from its file in `engine/added/npcs/game/`
(`01-seto-kaiba.json`, `engine/added/schemas/game-npc.schema.json`), which also names its ace and trump card:

```json
{"$schema": "../../schemas/game-npc.schema.json", "slot": 1, "name": "Seto Kaiba",
 "ace": "Blue-Eyes White Dragon", "trump": "Crush Card Virus", "levels": [
  {"anime_deck": ["Blue-Eyes White Dragon", "..."], "anime_extra": ["..."], "anime_waiting": []}, {...}, {...}]}
```

`slot` is the game NPC's (0-24, its levels the ids `120 + 3 * slot` on), `name` only for reading the file, and each of the
three levels names its cards as a custom character's anime deck does (`anime_waiting` included). A level with no
`anime_deck` plays its preset in both modes. The deck keeps the preset's id, so its recipe stays the preset's.
`tests/custom_npc.rs` checks every such deck with anime cards on, and `task check:npcs` plays them (anime cards on).

Every NPC deck keeps to Revival Season, the login banlist ([the three levels](npc-decks.md#the-three-levels)). The
server doesn't check an NPC's deck when a duel starts; the deck tests do (`every_npc_deck_respects_the_banlist_in_both_modes`),
with its size, its Extra Deck and that the engine has each card.

## Lines

Each NPC has a block of 300 UI texts at `62000 + 300·slot` (Pegasus's "My turn now!" is 63501). The game's own NPCs use
three sections of a hundred, one per level (0-99, 100-199, 200-260); within a section (what each line is for, read from
the game's own NPCs' texts, e.g. Seto Kaiba's at 62300):

| Lines | When |
| --- | --- |
| 0 | the duel's opening (`@@s` is the player's name) |
| 1-12 | the duel's moments: 1 the draw, 2 a summon, 3-5 attacks, 6 an effect, 7 a Spell, 9 a trap sprung, 10 a set monster, 12 the end of the turn |
| 13-21 | reactions: 13-16 taking damage, 17 the ace monster's call, 18-19 surprise, 20 taunting, 21 not done yet |
| 24 | the ace monster (`@@m` its name) |
| 25-28 | Kaiba Corporation's talk the first time; 30-31 coming back; 35 after the player won; 36 a refusal ("Who the hell are you?") |
| 37-38 | winning; 42-48 the end of a won duel; 52-54 a draw; 62-68 losing; 72-79 the prize; 82-86 asking the player's name |

A section's empty lines say nothing. The talk needs at least its lines (25-28): with an empty block the talk opens and
closes on nothing. Dartz's are in `engine/added/npcs/custom/25-dartz.json` as a model.

## Art

Without art of its own, a character shows its body's pictures: a game NPC's portrait and faces, the mannequin's (its
bust, generated by `yo3_data::doll`), or, for a body of avatar parts, the figure itself rendered by `yo3_data::render`
(a front view, orthographic, textured, 2x supersampled for the portrait and 3x for the faces, with a dark outline along the
silhouette and where one part lies over another, found from the depth and the mesh of each pixel: `outline_mask` in
`render.rs`). The pose is the picker's set 46 with the arms from the avatar master's idle animation
(`mmasterIdle.mdl`, `fmasterIdle.mdl`; the donors' own pose holds a fist at the hip or a disk's arm up, which a bust
shows), and the cards and janken hands are left out; the disk's tip can show at the picture's right edge, as in the game's own. The portrait is the head and chest on transparency, the
faces the head and shoulders on a dusk gradient; `portrait=close` frames both as the game's own characters are
([measured](3d/donors-and-figures.md#portraits-and-duel-faces)). Its five faces are the same figure with another face part: a man's
`mf0GN` has the eye style G and the mouth N, so smile is `mf0G2` (an open smile), angry `mf031`, shocked `mf022` and eyes
closed `mf052`. A woman's `ff` faces have one mouth, so hers change the eyes (`ff041`, `ff060`, `ff020`, `ff050`; none
has closed eyes, so the fifth is the nearest) and the mouth is posed: the lip joints of animation set 46 are moved
(`express` in `figure.rs`: the corners up for happy and down for angry and hurt, the jaw open for shocked). The game's
women's mouths are drawn very small, so the change shows mainly when it opens; the figure keeps its own eye colour in
all five (a face part's own eyes are another colour). **A face of our own** (`own:NAME_face`, a part named `face` or ending `_face`)
is not swapped for the game's: its duel faces wear its expression textures (`NAME_face_smile.png`, `_angry`, `_shocked`, `_closed`:
the same mesh and UVs, so its eyes and mouth still move in the cut-ins; `figure::own_expression`) and, for an expression with no
texture or with `faces=pose` in the figure line, have its face joints posed by the same `express` as the women's. Art the owner
draws replaces them, under the same names:

| File | Size | What |
| --- | --- | --- |
| `npcsel0SS.png` (SS the slot) | 512×512 PNG with transparency | Kaiba Corporation's portrait: a bust, the character in the lower two thirds, cut at the chest |
| `np0SSf0.png`-`f4.png` | 128×128 PNG | duel faces: 0 neutral, 1 a confident smile, 2 angry, 3 shocked or hurt (taking damage), 4 eyes closed (smug or laughing); tight head-and-shoulders crops on a gradient, the same framing in all five |
| the body's skins | as the body's (a game body's `np0050.png` is a 256×256 atlas) | only for a game body (no `figure`): repainted in place, each region kept where it is |

The faces show at the janken and beside the LP (loaded at the duel's start; without them the game shows Yami Yugi's);
the portrait on Kaiba Corporation's info panel.

## Bodies

A body is a `.mdl` model ([format](client-internals.md#3d-models-mdl)) the talk scene, the picker and the duel's
cut-ins show and animate. The game's 25 bodies are Konami's, so a body of ours is **built on the player's machine** by
the launcher from their own game files: our shapes (committed code or files) on a game body's skeleton and animations.

- **A game body** (`"body": 5`, no `figure`): the launcher copies `np005.mdl` into the character's own folder
  (`model/np025/np025.mdl`) with the skins it names (`np0050.png`...), which it loads from its own folder by name.
- **The mannequin** (`"figure": "mannequin"`): `yo3_data::doll::mannequin` keeps the body's skeleton, its 53 animations,
  the duel disk and cards, drops its face, hair, eyes and mouth, and replaces its body mesh with ours: an egg head, a
  sculpted chest and shoulder line, waist and hips, tapered limbs, ball joints at the shoulders, elbows, hips and knees,
  paddle hands and feet, each part rigidly on one joint. Its colour is painted: each corner's UV is its smooth normal
  seen from the front, on a lit ivory sphere (`mannequin.png`, a "matcap"), as the game's bodies carry their shading in
  their skins.

## A body of avatar parts

A player's avatar is the game's own parts on one skeleton (`data/avatar/`: `mh` hair, `mf` face, `mb` body and clothes, `ma`
and `gl` accessories and glasses, `dd` duel disks; `f` for the women's), skinned to joints with the names and the
172-unit bind pose every NPC body shares ([client internals](client-internals.md#avatar-parts)). So a figure can be
"these parts on NPC body 5": `yo3_data::figure` keeps the donor's skeleton, 53 animations, duel disk and cards, drops its
head and body, and wears the parts' meshes (`avatar:PART[+TEXTURE],...`). A part is a file name of `data/avatar/` without
its extension, a texture another PNG there replacing the one its material names (the client picks colour variants
itself; an NPC's model names its textures). The head joint parts call `face` is the bodies' `neck_face`; joints a part
carries and the donor lacks (collar `eri_`, skirt `skirt_`, cape `mant_`) come from the part's skeleton, and take their
motion from the avatar master's `mmaster_a.mdl` (`motion=a`, or `b`, or `none`): its 53 sets are the NPC bodies' in the
same order, with every joint animated; where the master holds a cape, skirt, collar or hair joint still, a baked
follow-through moves it (`motion=bake` for it everywhere, below). Built on the player's machine from their own files, like the mannequin.
A player can wear new parts of the same kind as items: see [avatar items](avatar-items.md) (a character's coat and hair as player items
are the same tables, one category at a time).

**Build, colour and sex of a figure.** Items after the parts, all optional:

| Item | Meaning |
| --- | --- |
| `scale=0.9` | the height as a multiple of the donor's 172 units, 0.6 to 1.3 (below; above 1 the cameras follow); every mesh corner, joint frame, inverse bind matrix and position key is scaled about the feet, so animations, disk and cards follow |
| `width=1.2` | on top of that, the width and depth (x and z), 0.7 to 1.4: a broad man or a slight one. Exact for the bind pose; a limb bent by an animation shears a little |
| `head=1.3` | the head's size against the body's, 0.8 to 1.6: a child's proportions on the adult donor (`scale=0.78,head=1.3`, Noah and Weevil). Each vertex moves away from the head joint's bind position by its weight on the head joints (the face, hair, hat and eyes grow together and still turn with the head; the neck blends). The expression joints and the camera keep their places, so past about 1.5 the mouth sits low on a big face |
| `faces=pose` | an own face's duel faces pose its face joints even where the part has expression textures |
| `portrait=close` | the portrait and duel faces framed as the game's own: three quarters to the left, filling the picture, on its red-to-orange background (without it: from the front, further off, on blue) |
| `motion=a` `b` `bake` `none` | which keys the joints a figure adds (cape, skirt, collar, hair) take: the master's file `a` or `b` with the baked follow-through filling the sets where the master holds a joint still (default `a`), `bake` for the baked keys in every set, `none` for no keys at all |
| `disk=dd004+dd0043` | a duel disk in place of the donor's own: a `dd` part of the game's (or `own:NAME`) with an optional texture (`dd0043` is the black one). The donor's disk frame (`duel_disc_DA_obj`, its numbered twin, `duel_disc1`, `disk`) goes, the part's `duel_disc...` frame takes its place under the donor's name, its children take the donor's names where the donor keyed them (the cards' visibility) and the avatar master's keys otherwise (the arcs); the joints `disc_root`, `disc_arc_01`... are shared, with the same bind. Tested on all 25 donors with three kinds of disk part (`dd004` arc, `dd007` with a field hand of cards, `dd010` prefixed arcs): the donors' own disk goes whatever its shape, including the GX donors' arc disks (np009-np016), np014's `ddisk`, np017/np022/np024's `disk` frames and np018's single mesh. The donors' loose disk pieces go too (np010, np012, np014 and np016 keep their `opt09_tefuda_DD`/`opt10_tefuda_DD` hands of cards beside the disk frame, np019 a mesh weighted to `disc_root`: `is_loose_disk_piece`), so the part's own are the only ones, and a part frame the donor does not name (`duel_disc_DA_obj_opt09_tefuda_DD`) takes the master's key of its plain name. The field hand `opt08_tefuda_FD`, which the master does not key, is hidden by a key. Live: see [Motion and donors](#motion-and-donors) |
| `PART~RRGGBB` | the part's main texture turned towards that colour, the way the client does hair: Avatar Settings' Hair Colour sends an RGB (`HairColorChange` `0x42B6E0`, to `AvatarViewer` `0x4DEB20`, which hands it to the avatar's scene node) that multiplies the texture, and every hair texture is one orange picture. `tint` in `figure.rs` takes each saturated pixel as the colour scaled by its lightness against the picture's own (shadows darker, strokes of light lifted towards white), which keeps the style's cel shading and, unlike a plain multiply of the orange, reaches blondes, whites and blues; white and grey pixels stay. Good for hair; on a multicoloured body texture it is unreliable (a dark purple cloak came out green), so clothes use the game's own variants |
| `hands=own:doll` `hands=mb101` `hands=own` | the janken hands: the donor's six (`opt11_goo_L` to `opt16_par_R`: fist, scissors and open, which the animations show and hide by frame name, with the donor's cuffs painted on) go, and a part's `hands` frame takes their place, PART being a game part or `own:NAME`, with an optional texture (`hands=mb101` the bare hands of a game outfit). `hands=own` drops the donor's and keeps none (a part that brings its hands in its own meshes). The cards in hand stay the donor's, placed for hands of the game's size |
| `skin=N` | the skin tone, 0 to 2 (the digit that ends `mf0000`, `ff0000`...: 0 the default, 1 pale, 2 tan) on every part that names a skin texture |
| `eyes=me0300` | the eyes' texture (`me0000`-`me0300`, `me0601`: dark, pale, white, brown, green; `fe0000`, `fe0100`, `fe0600` for women) |

Parts' materials are renamed with their model (`bodyMaterial_mb001`): the parts and some donors all call theirs
`bodyMaterial`, a mesh finds its material by name, and a shared name put the donor's own skin on the body (found when
the women's bodies came out in the wrong clothes). A part that weights a joint no skeleton has (mb031's glove,
`R_hand_rim`) moves with the joint its name extends (`R_hand`).

**Women.** The women's parts (`fh` hair, `ff` faces, `fb` clothes, `fa` accessories) share the bind pose, so they go on
any donor; the game's women are np003 (Mai), np019 (Akiza) and np023 (the girl with glasses), and the character's `body`
names the one whose cut-in motions it takes (ours use np003).

**Donors.** Any of the game's 25 bodies carries a figure (`figure::compose` finds the skeleton as the top-level frame
with the hips joint `under` in it, and drops every head and body mesh of the donor, whatever it is called, keeping its
hands, cards and disk). What a donor brings is its stance, its cut-in motions, its picker and cut-in camera and its
proportions (the parts' meshes are skinned to the donor's joints, so a shorter skeleton gives a shorter figure):

| Donor | Skeleton | Build and stance | Suits |
| --- | --- | --- | --- |
| np000-np008, np019, np023, np024 | `body_sk`, head joint `neck_face` | the standard 172 units; np005 upright, a fist at the hip; np003 a woman's | most men (np005), women (np003) |
| np009-np016 (GX: Jaden, Chazz, Syrus, Alexis, Bastion, Zane...) | `jyudai02_sk`, `thunder_blk01_sk`..., head joint `face`, their own camera, GX disk | standard height; np013 and np016 bind their right-side joints turned half a circle (the part then wears the donor's inverse bind matrices there: [internals](client-internals.md#avatar-parts)), np010 and np014 have skirt joints | a character with another stance or disk (np009 raises the disk, np013 and np015 stand with the hands down) |
| np017 (Yusei), np022 (Crow), np018 | `body_sk` | standard; np017 and np022 pose the head tilted, np018 has low hips | Duel-Disk-forward stances; avoid for anyone who must stand straight |
| np020, np021 (Lua and Luna) | `sk`, head joint `face`, hips at 90 units | a child's joints, but the adult parts keep their size (a part's vertices are placed from the donor's joint, not scaled to it), so the shoulders hunch, the arms fold into the torso and the head sits on a short neck: it renders as a distorted adult, not a child | not for adult parts: build a child on np005 with `scale=0.78,head=1.3` |

The head joint is `neck_face` in np000-np008 and `face` in the GX bodies and the twins, and the parts use both (the faces
weight `neck_face`, the hair `face`), so each weight takes the name the donor has: a weight on a joint the donor lacks
tore the neck up the picker's picture when first tried (live, 2026-11-28). A part's skirt, collar and cape joints that the
donor lacks come from the part's skeleton; the donor's props (disk, cards, janken hands) stay and a prop weighted to a joint
its own skeleton has no frame for (np016's `disc_rim02`) is left as the game has it.

**Height.** Kaiba Corporation's picker, the talk scene and the cut-ins are not fixed cameras: each animation set has its own
camera keys (position, target and field of view, `AnimationItem::Camera`), and the picker and the talk play set 46
(`posture_00`), whose keys sit at (58, 136, -185) looking at (0, 132, -18) for a standard body, a child's lower and farther.
`compose` takes every set's position and target keys out from the feet by the figure's scale when it is above 1, so a
tall figure's head stays in the frame as a standard one's does (`scale_cameras`). A smaller figure
keeps the picker's and the talk's camera and stands lower, as a smaller person would; its cut-ins' cameras come down to aim at the same place on
its body (`lower_cameras`, 2026-12-23: before, a child's damage sets showed only its hair). Live (2026-11-28, scratch server, headless client): Dartz at 1.12 with his head
in the picker and in the talk, Rafael and Zigfried at 1.06 with their spiky and long hair, Odion at 1.1; before, the
limit was 1.04 (1.0 with spiky hair) and at 1.05 the head was cut off. The limit now is 1.3 (`MAX_SCALE`) and 0.6 the other
way, where the held card still meets the disk. Tools: `tools/models/figure-sheet.py` (a labelled contact sheet of figures
rendered with `yo3_data::render` in the picker's pose; `--npcs engine/added-cards.json` is the whole roster; `--window
X,Y,H` a close-up), `cargo run -p yo3-data --example figure_portraits` (the portrait and five faces of each), and `cargo
run -p yo3-data --example figure_sheet`.

### The doll

Every character stands, for now, on **the doll** (`own:doll`, `crates/yo3-data/assets/parts/doll.mdl` and its pictures
`doll.png`, `doll_1.png` to `doll_3.png`): a sexless mannequin of our own in place of the mixed game parts, which looked
uneven next to the game's own NPCs. `tools/models/doll.blender.py` builds it reproducibly in Blender with MakeHuman's MPFB
extension (CC0 human models; the script's docstring has the steps).

What makes it read like the game's own characters, found by comparing it with the default avatar (`mb001`, `mf000`,
`mh000`) in the same cut-ins (2026-11-29):

- **The paint is the shading.** The client draws with lighting off, so a realistic mesh shows no form of its own. The
  game paints two hard-edged skin tones, lit (248,202,167) and shade (195,150,117), in shapes an artist placed where the
  cut-in camera sees them (under the jaw, down the neck, the arms' undersides), and near-black line work. The first doll
  was 95% one pale tone in the cut-ins and read as a paper cutout. Now one key light from the front, the viewer's left and
  above is baked with its shadows and cut hard into two tones with the same contrast, in a mannequin's white-grey (lit
  238,238,234; shade 186,188,194), with dark-grey lines in the deep creases (smoothed ambient occlusion). In the game's skin
  tones it looked like a bald, naked person, which the owner found creepy (2026-11-29).
- **The arms on the skeleton.** MakeHuman's arms hung 3.5 units below and 4 in front of the game's arm joints, so the
  elbow joint sat on the arm's top surface (each bend pinched it) and the hands missed the cards in hand. The build moves
  each slice of the arm onto np005's arm line (139.8 high, 1.5 deep), the move fading in over the whole shoulder and
  upper chest: blended over a narrow band at the armpit, it left a step on the shoulder's top and a dent down the side
  that a swung arm showed. The shoulders are weighted as the game weights its own T-shirt (`mb001`): along the top the
  shoulder joint and `L_shoulder_exp` (a joint the animations move to keep the shoulder's shape) out to about 18 units,
  the arm's joint past that, and under the arm the chest's side on the spine. Automatic weights gave the arm's joint the
  shoulder from 12 units out and weight down the side, so the sleeve twisted at the armpit when the arm was raised.
- **Hands at the game's size and plainness.** The janken hands (`hands=own:doll`) are the doll's own: the fist and the
  scissors posed with MPFB's finger bones (each joint bent about its own X axis, the thumb across the fingers), the open
  hand the T-pose's, cut straight at the wrist, scaled to the game's (15 long, 10 across against MakeHuman's 19 by 13),
  reduced to about 420 triangles (the game's 300-450), each weighted whole to `L_hand`/`R_hand` under a `hands` frame with
  the game's names (`gltf-to-mdl.py` files meshes named `opt11_goo_L`... there). Each gesture is painted from its own
  shape, in its own picture. Hands of the game's own looked pasted on (another paint, Pegasus's frilly cuff at the wrist).
- **Hands shaped as the game's.** The cards in hand (`opt01`/`opt07_tefuda`) are the donor's, placed for its own hands'
  shapes, so ours must lie where the game's do. Overlaid on np005's hands (2026-11-29) MakeHuman's open hand drooped its
  fingers about 30 degrees, spread them and yawed 15 degrees off the arm, and every card the game puts at its fingers
  floated above ours. The build now turns the hand along the arm (the wrist to the middle knuckle on the arm's line) and
  holds the open hand straight, the fingers together and flat, the scissors' two fingers likewise; the fist matched.
- **Light baked standing, not in the T-pose.** Baked in the T-pose, the arms' undersides were shade, and a cut-in that
  swings an arm forward turned that shade to the camera, a dark wedge at the shoulder. The light is baked with the arms
  lowered 45 degrees (an A-pose, clear of the chest: lowered further, the arm pressed on the chest read as a crease), the
  creases in the T-pose.
- **The shirt.** For fun, it wears the shirt of the model on our "Artwork not found" card picture: a blue T-shirt printed
  KAIBA KORPORATION / MISSING ART DEPARTMENT, in the same two-tone paint. `tools/models/doll-shirt.py` draws the print
  (Pillow, the Noto Sans fonts) at the build's start. The bake first records each texel's place on the body (position and
  normal, through an emission of the geometry's own), then paints the T-shirt's region (to the hips, short sleeves, a
  round neck) and lays the print on the chest's front. The body's picture is 1024 so that the small line stays legible.
  Baked so, the shirt ran down to the crotch and read as a leotard; `tools/models/doll-shirt-fit.blender.py` (2026-11-30)
  fits it on the committed picture: it ends straight across the hips (105 high) and its sleeves straight at 26 out, the doll's
  own two tones below and beyond, lit or shade as the shirt was there.
- **Joints tried and set aside (2026-11-30).** The arms flatten into ribbons where the game turns them furthest (98 degrees at
  the shoulder, 134 at the elbow), the armpit opens, and the janken hands' straight cut shows when the wrist bends. A
  mannequin of rigid pieces with ball joints fixed the arms in every set, but cutting the decimated body into closed pieces
  (the thighs touch and share faces) was more work than it was worth; the smooth body stays. Better weights at the shoulder
  and elbow are the cheaper way ([the backlog](https://github.com/usersina/yo3-revival/issues/138)).

```text
blender --background --python tools/models/doll.blender.py -- --out logs/models/doll
task models:convert -- logs/models/doll/doll.glb --name doll
```

The launcher's folder of added files is keyed on the own parts' bytes as well as the figure lines
(`figure::own_parts_fingerprint`), so a release that changes the doll reaches players whose figures' lines did not
change. Live (2026-11-29, scratch server, headless client): Dartz in the picker with Pegasus's pose (a fist on the chest,
a fist at the side) in white-grey with hard shade, and in a duel's cut-ins the scissors raised and pointed, the shade
under the jaw and down the neck, and the card held at the fingertips.

### Baked follow-through

`yo3_data::bake` gives the cape, skirt, collar and hair joints a figure adds (`mant*`, `skirt*`, `eri_*`, `hair*`, not a
chain's `...root`) motion in every cut-in. The game keys every joint of every animation set and simulates nothing, and the
master's keys move a cape in a few sets only. For each set and each such joint (parents first) the bake takes the pivot's world
position from the body's own keys (forward kinematics at the set's rate, 30 a second), its acceleration (second difference,
smoothed over three frames), and turns the push `hang direction x (-acceleration / g)` into a target angle, soft-limited at 0.75
rad (`tanh`) and never past 0.83. A damped angular spring follows it (semi-implicit Euler, six substeps a frame; cape 1.7 Hz,
skirt 2.6, hair 2.4, collar 4, damping 0.3-0.55), and the result is written as one rotation key per frame, turned about the world
axis in the parent's frame. A chain's links feed each other: a link's pivot moves with the one above it, so the tip lags. It is
deterministic (no randomness, fixed steps). Gravity itself is the rest pose: a body that stands still or moves steadily
moves nothing, so the picker's idle (set 46, the posture loop) stays still and **loops** exactly; a set whose body ends
where it began (the other loops) is run four cycles and recorded on the last, so its first and last keys agree.
`Swing::Fill` (the default) bakes only joints whose rotation keys the master leaves still, `motion=bake` replaces the master's
keys too, `motion=none` bakes nothing. Limits: collisions only move a link's two samples (below), so the cloth between links can still pass through the body; a body at rest gets no ambient sway; a chain's hang direction is its children's mean offset
(down for a leaf whose parent is not a chain link). Checked: `models.rs` `a_capes_swing_is_baked_into_every_set_and_the_pickers_loops`
(52 of 53 sets move the cape, none past the clamp, set 46 loops) and live, below.

**Collisions.** After the spring, each link's hanging part is kept out of capsules on the body (`bake::CAPSULES`, from the donor's own
joints in every frame of the set: the thighs `L_leg_01`-`02` (radius 8) and shins `02`-`foot_01` (6), the hips between the two thigh
joints (9.5), the torso `under`-`upper_02` (11.5) and `upper_02`-`neck` (12.5), the upper arms (5.5) and forearms (4.5), scaled by the hips'
height against 113.8; a capsule is skipped for a donor without the joints). A link has two sample points on it, halfway to its
children's mean position and at it (so a multi-child link is judged where its children sit on average). A sample closer to a
capsule's axis than the radius plus 1.5 units of cloth, **but never further in than the bind pose has it** (so the rest pose, the
picker's idle and a skirt whose joints start inside the hips are untouched), is moved radially out to that distance, up to three
passes over the capsules; the link is turned to point at the result by the shortest turn from its rest direction, never past
`COLLIDE_MAX` (1.125 rad, 1.5 times the spring's own 0.75 limit), and its rotation key written from that. It is a function of the
frame alone, so the keys are the same every time, a loop still closes (the closing key copies the first) and a chain's lower links
feel the parent's corrected key. `YO3_NO_COLLISION=1` in the launcher's environment leaves it out (the before pictures);
`bake::swing_with(..., collide)` and `bake::collision_report` (how many samples are in a capsule beyond their bind reach, and the
deepest) are what the tests use. Measured on Dartz's cape, hair and the robe skirt in all 53 sets (`motion=bake`): 38,108 of
2,084,720 samples inside a capsule without collisions, 1,456 with them (deepest 13.1 units against 7.7: the remainder is mostly hair
at the head joint, where a link's pivot is inside the neck capsule and only the tip can move); the worst cut-ins before were
`f_invoke_10b` (13.5 units at frame 71), `summon_20c` (10.2, frame 19) and `summon_30c`. Test:
`models.rs` `collisions_keep_a_cape_and_a_robe_out_of_the_legs_hips_and_torso`. Look: `part_preview --views body --sets summon_30c --at 0.17 --yaw 90`
renders the whole figure in a set's pose (no cut-in camera), with and without `YO3_NO_COLLISION=1`: in `summon_30c` the robe's
hem no longer lets the legs through, and the cape's lower links stand off the hips.

### A skirt and a collar

`tools/models/robe-skirt.blender.py` models a long robe from the hips to the shins (y 113 to 36), double-walled, flaring from
12.5 to 30 units half width: its vertices are weighted by their angle round the body to the two nearest of the master's six
skirt anchors (`skirt_L1_01`/`02` at 48 degrees from the front, `L2` at 85, `skirt_L3_01` at 141 and the right side's: R3 is
`skirt_R3`) and down each chain by height, and the part below a chain's last joint (y 78) swings about it, so a long robe
sways more than the game's short skirts. `tools/models/high-collar.blender.py` models a stand-up collar (an open ring from the
neck's base, y 140, to the jaw, y 151) weighted from `neck` at the bottom to `eri_L` (the figure's left) and `eri_R` at the top.
Both build with `tools/models/build-parts.sh` and are committed as `own:robe_skirt` and `own:high_collar`
(`avatar:mh001,mf001,mb001,own:robe_skirt,own:high_collar`); the converter's bone check accepted the joints, the figure
builder added them from the parts' skeletons under `group1` and `upper_02`, and `an_own_skirt_and_collar_bring_their_joints_and_swing_in_the_cut_ins`
checks the frames, parents and keys in all 53 sets. Limits: the robe is a single-colour painted shell (the legs inside stay
visible through its hem if the body's trousers are lighter), the collar has no left rim joint of its own (the rig lacks `eri_Lrim`), and
a donor with its own skirt joints (np010, np014) keeps its own keys for them.

### Motion and donors

Live checks (2026-11-28, scratch server on 17543/18180, headless client on `:78`, `--duel-lp 1000`, going second after a won janken):
- **Cape bake.** Dartz (np005, `own:dartz_cape`, default `motion=a`): in "My turn. I draw." the cape streams behind the raised arm and
  trails left in the draw's first frames, in "I set a monster." it hangs wide behind the turning body, his hair swings with it.
- **Disk on GX donors.** Rafael on np009 with `disk=dd007` (red and white) and Valon on np016 with `disk=dd004+dd0043`: the
  picker shows the swapped disk on the raised arm; Valon's cut-ins ("My draw!", "Suit up!" with the card to the disk, "Heh heh.") show
  the black arc disk, the card held to it, the field and the hand of cards.
- **Children.** Noah (`scale=0.78,head=1.3`) and Weevil (`scale=0.8,head=1.25`) in the picker: a big head over a small body, hair
  and face grown together.
- **A GX donor's face.** The first live cut-in of Valon on np016 had no eyes and the mouth in the wrong place: the GX bodies lay
  their face joints out another way (np016: the mouth under `twist`, lips and eyes at other places and turned frames of
  their own) and key them in every set, and a part's face weighted to those joints came out buried. `figure::compose` now takes
  the face-detail branches (eyes, pupils, lips, mouth, brows, eyelids, jaw) out of a donor whose head joint is `face` and adds the
  parts' own from their skeleton with the master's keys (`remove_face_detail`); after it the eyes and mouth show in every cut-in
  (np016 live, and the contact sheet for np009/np010/np012). np005 and the other `neck_face` donors keep their joints.
- **Not done live:** the women's five faces (checked as pictures: `figure_faces` example, `a_womans_five_faces_differ...`),
  the robe skirt and collar in a cut-in (checked as pictures with `figure-sheet.py` and the model test), a duel with
  one of each of the 25 donors (the model checks run every donor).

**Women's expressions.** The game's women's faces have one small mouth and one pair of eyes, so the five duel faces (neutral,
happy, angry, hurt, eyes shut) were nearly alike. The women's figures pose more joints per face now: the lip corners and
middles, the jaw (`ago`), the brow (`mayu_inner` at the nose, `mayu_outer` at the temple: inner down and outer up for angry, the
reverse for hurt) and the upper eyelid (`mabuta_upper`: down for happy squint, nearly shut for the eyes-shut face), and the face
part's eye style changes as before (`expression_faces`). The 128 px faces are under 3 px a unit, so the moves are large (a lip
corner 3 units for happy). `cargo run -p yo3-data --example figure_faces -- OUT.png --px 256 SPEC...` draws them large;
`figure::face_picture` is the one-face renderer the launcher's faces use. Limits: the hurt face drops the jaw a little and the
chin outline moves with it; the eye colour of a one-eyed accessory (Yubel's patch) stays the figure's.

**Faces of our own (2026-11-28).** `tools/models/sample-face.blender.py` builds `own:sample_face` (a head shell with eyes, brows and
mouth painted, weighted region by region to `L_eye`/`R_eye`, `mabuta_upper`/`mabuta_lower`, `mayu_inner`/`mayu_outer`, the lip
joints and `ago`) with its four expression textures, and `sample-glasses.blender.py` `own:sample_glasses` (an accessory on
`neck_face`). The rig had the left eye, pupil and upper lid at the head joint (np005's own face weights none of them): `export-rig.py`
now takes their bind positions from the avatar faces (`face_positions`, the left eye the mirror of the donor's right), so a face
weighted to them turns about the right pivot. The joints the game moves, per set, are counted by
`cargo run -p yo3-data --example face_keys -- data/model/np005.mdl`: the eyes turn (rotation keys) in 33 of the 53 sets, the upper
lid in 7 (the damage, shock and posture loops, 42 to 48), the lower lid in 3, the lips in 4 (damage and shock), the jaw and brows in
shock only; all other face-detail joints are keyed but held. Live (scratch server on 17443/18080, headless client on `:78`, a duel
against a character wearing it): the picker and the talk scene show the face and its round glasses; the janken and the duel's five faces
are the textures (`np025f0`-`f4`) and in the draw, summon and attack cut-ins the eyes turn with the head; Rafael and Valon wore the same face with a 512 and a
1024 texture and no expression textures: posed duel faces, and Valon's cut-ins (draw, summon, attack) played without a crash or a fallback texture; Rafael wore the game's glasses `gl002` and Dartz the own ones. The lids and lips move under two units
and are hard to catch in a screenshot: the keys, the weights and the preview's cut-in renders are the evidence.

## Authoring a 3D body

A body is the game's `.mdl` ([format](client-internals.md#3d-models-mdl)). Ours keep a game body's skeleton and
animations (the "donor") and bring their own meshes, because the 53 animations the game plays by index are the hard
part and the donor's are on every player's machine. `crates/yo3-data/src/doll.rs` is the worked example (the
mannequin); `tools/re/yo3mdl.py` reads and writes the same format in Python, to look at a body.

**Required**

- **A weighted joint named `under`** (the hips). The game classifies a body by which of `under`, `disc_root`, `neck`,
  `neck_face`, `hair_root` carry weights; with none, it drops every animation. Keep the donor's joint names for
  everything you weight: names only have to match between frames, weights and animation tracks.
- **The donor's animation sets, in its order.** The game plays them by index: 46 (`posture_00`, looping) in the picker
  and the talk, 0-52 in the duel's cut-ins (draw, summon, attack, effects, set, damage, the turn call). A body with
  fewer leaves the pose unchanged where a set is missing (untested in a duel: a cut-in waits for its animation's end).
- **The bind pose**: a T-pose about 172 units tall, feet at y 0, the face towards −z, +x the character's left, scale 1.
  Model each part where the donor's joint is; the joint positions of np005 (from its inverse bind matrices):

  | Joint | Position (x, y, z) |
  | --- | --- |
  | `neck_face` | 0, 153.1, −0.4 |
  | `neck` | 0, 146.4, 0.9 |
  | `upper_02` (chest) | 0, 126.3, −4.7 |
  | `upper_01`, `under` | 0, 113.8, −4.3 |
  | `L_arm_01` (shoulder) | 12.4, 141.3, 2.1 |
  | `L_arm_02` (elbow) | 37.5, 141.3, 2.1 |
  | `L_hand` | 64.5, 141.3, 2.1 |
  | `L_leg_01` (hip) | 7.4, 100.3, −3.7 |
  | `L_leg_03` (knee) | 7.4, 56.5, −2.2 |
  | `L_foot_01` (ankle), `L_foot_02` (toes) | 7.4, 12.4, 3.5; 7.4, 3.1, −7.9 |

  The right side's `R_` joints mirror x. Another donor has its own positions: read them from its weights' matrices.
- **Faces**: each face owns its corners (3-7, unshared), written **clockwise seen from outside** (the loader reverses
  them; a closed mesh's faces in file order have a negative signed volume). u16 corners, faces and weights per joint;
  at most 255 ids per run.
- **UVs** per corner, v from the top.
- **Weights**: per joint, its corners and a weight each, with the donor's inverse bind matrix for that joint; a corner's
  weights sum to 1 (a rigid part: 1 on one joint).
- **A material the mesh names, defined before the frames** (keep the donor's `body_Material`, its texture
  `.\<name>.png`). Lighting is off for NPCs: **paint the shading into the texture**. The mannequin's trick: each
  corner's UV is its smooth normal seen from the front, on a picture of a lit sphere (a matcap). PNG, a power of two up
  to 256.
- **Replace** the donor's `bodyShape` with the new mesh, drop the meshes the figure doesn't have (`faceShape`,
  `hairShape`, `eyesShape`, `ha_upperShape`, `ha_lowerShape`, `kuchiShape`, `millenniumeyeShape`), and keep the rest:
  the duel disk (on `disc_root`), the hand of cards (`opt01`, `opt07` on `R_hand`), the single card, the janken hands
  (shown and hidden by the animations' visibility keys).

**Optional**: the `01` frame rate (30 by default), `0C` identity frames, `lambert1`, normals (never used), camera tracks
(the cut-ins' camera moves with the donor's; without, a fixed view), extra meshes.

**A new figure in the launcher**: add it to `doll.rs` (its parts, its picture) and a name for `figure` in
`yo3_data::added::npc_files`; `tests/models.rs` builds it on the donor and checks its 53 animations survive and every
corner is weighted. **A model from Blender**: [below](#a-model-from-blender).

**Still to settle in the game**: a body with fewer than 53 animations in a duel (does the cut-in end?), textures larger
than 256 or not a power of two, a mesh with no visibility track (shown by default?).

## A model from Blender

A designer delivers a `.glb`; `tools/models/gltf-to-mdl.py` turns it into a part file the figure spec names. Proven end to
end with Dartz's long turquoise hair (2026-11-28): modelled by script in Blender 5.3 on the reference rig, converted,
worn by `avatar:own:dartz_hair,mf041,mb012,...`, seen live in the picker, the talk, the janken face and the duel's cut-ins (the hair follows the head and the chest in the draw and summon; at scale 1.04 its crown touches the picker's top edge, so Dartz stands at 1.0).

**1. The reference rig.** `blender --background --python tools/models/export-rig.py -- --out DIR [--donor 5]` reads the
player's own game files and writes `rig-np005.blend` and `rig-np005.glb` into DIR (`task models:rig -- --out DIR`): one
armature of 100 joints: the donor's 75 (bones named as the game's joints, parented as its frames, each bone's head at the
joint's bind position, which is the inverse of its inverse bind matrix) and the avatar master's that the donor lacks: the
cape `mant_root`, `mantC_1`, `mantC_2`, `mantL_01`-`03`, `mantR_01`-`03` (under `upper_02`), the collar `eri_L`, `eri_R`,
`eri_Rrim`, the skirt `skirt_L1_01`... under `group1`, and `hair4`. A joint some avatar part weights has its bind position
from that part's inverse bind matrix; the others take their parent's plus their frame's own offset when the frame has no
rotation (the hair joints no mesh weights: `hair03`, `hair_L01`...). A wireframe `REF_head` the size of the avatar head and a
`REF_ground` plane come too. It is **generated, not committed**: the skeleton is Konami's data. Give the designer the two
files (or the command). Bones are oriented along their children, whatever the game's joint orientation is: only the heads
matter. (`--donor N` makes the other donors' rigs, below; a joint the part names that a donor lacks is added from the part, see 5.)

**2. Axes.** The game is y-up with the figure facing -z and +x its left; the glTF exporter's y-up has it facing +z with +x
still its left; Blender (z-up, the front view looking along +y) has it facing -y, +x its left. So:

| Space | Figure faces | Up | +x | Conversion from the game's (x, y, z) |
| --- | --- | --- | --- | --- |
| the game | -z | y | its left | (x, y, z) |
| glTF | +z | y | its left | (x, y, -z): one mirror |
| Blender | -y | z | its left | (x, z, y): swap y and z, no signs |

Model in Blender's front view with the figure's left at +x and everything follows. The mirror reverses handedness, so a
glTF triangle counter-clockwise seen from outside keeps its corner order and becomes the game's clockwise-from-outside
(a closed mesh's signed volume is negative, as the loader wants); the converter does nothing more.

**3. What to model.** One or more meshes, **parented to the armature** (Armature modifier), in the rig's bind pose:
- **vertex groups named for the donor's joints** (`neck_face` the head, `neck`, `upper_02` the chest, `upper_01`, `under`
  the hips, `L_arm_01`/`L_arm_02`/`L_hand`, `R_...`, `L_leg_01`/`03`, `L_foot_01`..., the cape's `mant_` joints when the
  donor lacks them are not available yet, below). Each vertex needs weights summing to 1 (the converter keeps the four
  largest and normalises). A rigid piece is one group at 1.
- a UV map (`UVMap`), v from the top as glTF writes it;
- one material whose name starts with the game's kind (`hair...`, `body...`, `accessory...`: the loader picks the kind by
  the prefix) and a **Principled BSDF whose Base Color is an image**: PNG, a power of two, 256 each way by default and up to 1024 (512 and 1024 were
  proven live on a face in the picker, talk, janken face and cut-ins, 2026-11-28; the client filters a face down by 3 or more at 1024x768, so
  a stripe pattern of one texel came out grey at both and the extra size shows nothing there). **The game's
  lighting is off for NPCs**, so paint the shading into the image (Dartz's: three tones, strand lines, one highlight band,
  darker tips). Alpha below 0.5 is cut out;
- faces: the game culls back faces, so a single-sided shell like the hair needs its normals outward; at most 65,535
  triangle corners per mesh (unshared: three per triangle), so about 21,000 triangles.
- Do not rename or move the rig's bones; keep everything else (REF objects) out of the export (they are named `REF_*` and
  skipped, as is any mesh without a skin).

**4. Export.** glTF 2.0, `.glb`, +Y up, **Skinning on**, **Selected objects only** (the armature and your meshes),
images as PNG (Auto), no animation needed. `export_scene.gltf(export_format='GLB', export_yup=True, export_skins=True,
use_selection=True, export_image_format='AUTO')`.

**5. Convert.** `python3 tools/models/gltf-to-mdl.py dartz-cape.glb --name dartz_cape --rig rig-np005.glb` (or `task models:convert
-- ...`; the output folder defaults to `crates/yo3-data/assets/parts`) writes `dartz_cape.mdl` (a part file in the format of
`data/avatar/*.mdl`: a frame holding the meshes, their weights by joint name, the material) and `dartz_cape.png`, and reads
back with `tools/re/yo3mdl.py`. Two more things are in it:
- **the part's skeleton**: a `body_sk` frame holding the chain from the root (`sk`) down to every joint the meshes weight
  (a frame per joint, no rotation, the translation from its parent's bind position). `figure::compose` adds a joint the
  donor lacks from it, under its parent, and gives it the avatar master's keys (`motion=a`, the default: the master's 53
  sets are the donor's in order, with every joint keyed); a joint the donor has is the donor's, with the donor's keys.
- **the bone check**: every weighted joint must be a bone of the rig, or a [new bone of yours](#bones-and-animation-of-your-own) (`--rig FILE`, `$YO3_RIG`, or the generated
  `logs/models/rig/rig-np005.glb` (`task models:rig`) when it exists; `--no-rig-check` skips it) and within 0.75 units of its place,
  or the conversion stops: `a vertex group named 'hair_L2' is not a joint of the rig; did you mean 'hair_L12' or ...`. Bones
  must not be moved or renamed.

The pair goes in `crates/yo3-data/assets/parts/` and is **found by `yo3-data`'s `build.rs`**, which writes the table of own
parts from the folder: no code is edited per part (`NAME.mdl` and its textures `NAME.png`, `NAME_1.png`...). The file is
ours (the designer's mesh and texture): it is committed. `tools/models/build-parts.sh` (`task models:parts`) rebuilds the two
parts we ship from their Blender scripts (`dartz-hair.blender.py`, `dartz-cape.blender.py`, which share `blender_part.py`:
the rig, a mesh from game-axes vertices, the weight chains, the painted texture, the export) with the rig made from your game
files; the committed files come out byte for byte. Tests: `tools/models/test_gltf_to_mdl.py` (a skinned box built by hand:
axes, winding, weights, texture limits, the skeleton chain, the bone check) and `yo3-data` `models.rs`.

**6. Wear it.** `avatar:own:dartz_hair,own:dartz_cape,mf041,mb012,disk=dd004+dd0043,scale=1.0,width=0.95` in the character's `figure`: `own:NAME` is a part
like the game's (`mh081`...), and the figure builder gives it the donor's own inverse bind matrices for the joints it
weights (the stand-ins the converter wrote are translations; the donor's bind orientations are not Blender's), renames
its material with the part's name and names its texture beside the model.

**Why a part file, not a runtime glTF read.** The converter's output is exactly the game's own part format, so
`figure::compose`'s whole path (grafting, materials, joints the donor lacks, scale, portraits, the renderer) works on it
unchanged, the launcher needs no glTF reader, and the delivery is reviewable as a small binary plus a PNG. A designer
changing a mesh reruns one command. The alternative, reading `.glb` in the launcher, would add a parser and a dependency to
the shipped program for no gain.

**Capes, collars, skirts: joints of our own.** Dartz's cape (`dartz-cape.blender.py`) is a two-sided cloak behind the figure
weighted to the master's cape joints: the top edge on `mant_root`, the middle strip down `mantC_1`/`mantC_2`, each side down
its `mantL_01`-`03` / `mantR_01`-`03` chain, flaring to the hem, violet folds and a gold border painted in the picture.
np005 has none of these joints, so the part's skeleton adds them and the master's keys move them. The master keys the cape in
few sets (the summon sets 30-32, the monster set, the invokes and a few attacks have 12 to 81 rotation keys; the
rest hold it at rest), and the game simulates nothing: it only plays keys. So `figure::compose` bakes the missing motion
([Baked follow-through](#baked-follow-through)). A skirt (`skirt_*`, under `group1`) and a collar (`eri_*`) work the
same way: `robe-skirt.blender.py` and `high-collar.blender.py` are the worked examples ([skirt and collar](#a-skirt-and-a-collar)). Live (2026-11-28): the picker and the talk showed the cape behind
Dartz (purple, gold hem); in the cut-ins it trailed behind the arm in "Take this!" and showed in the monster set and summon.

**Hair that swings.** Dartz's hair is weighted to the hair joints the game itself keys: the crown and the fringe rigid on
`neck_face`; the back blended down `hair02`, `hair03` and `hair4` (a chain falling down the back of the head); each side lock
down its side's `hair_L11`/`hair_L12`/`hair_L1rim` (`hair_R...`). The game's own hair parts weight only `hair_root`, `hair01`
(and `hair02` for `mh080`); the donors and the avatar master key many more hair joints (the donor np005's `hair0*`, `hair_L*`,
`hair_R*` carry 20 to 77 rotation keys in the draw, summon, attack, set and invoke sets; the master's `hair01`, `hair_L01` and
`hair_R01` 19 to 46 in the draw, set and shock sets), so any mesh weighted to them moves with the head and the arm in the
cut-ins: live, the hair streamed to the side in the janken pose and "Take this!". The weights are all there is: the motion is
the joints' own (the donor's keys, or the master's for a joint the donor lacks: `figure::compose` adds a missing joint from
the part and lends it the master's track). The hair is as long as the weights let it: a lock weighted to the last joint of a
chain swings about that joint's bind position.

### Bones and animation of your own

A part may bring bones the donor and the avatar master do not have (wings, a tail, a mechanical arm) and key them. In Blender, add
bones as **children of rig bones** (or of earlier new ones), weight meshes to them, and key actions on the armature. Converted
(`tools/models/gltf-to-mdl.py`):

- **Bones.** A weighted joint that is not a bone of the rig is a new bone when its glTF parent chain reaches a rig bone through new
  bones only (`new_bones`): its name is letters, digits and `_` (at most 31, starting with a letter, not `neutral_bone`), and it is
  not at a rig bone's place under a near name (that is a renamed rig bone: refused with both names). Rig bones that moved
  (0.75 units) or are renamed are still refused. A new bone's frame goes into the part's `body_sk` chain like the cape's, and
  `figure::compose` adds it under its parent (`ensure`) with the donor's rest pose for everything above it. Its inverse bind matrix is the
  converter's stand-in, a translation by minus its position, which is exact for a bone bound with no turn (the figure's joints are
  bound with no rotation: the stand-in is only wrong for a rig bone, where the donor's own is worn instead).
- **Actions.** Each glTF animation becomes an animation of the part's file named as the action (`all`, a set's name or its number), with
  `Top::Fps(30)` before it. A set is chosen by `yo3_data::rigs::is_for`: the set's name or its stem (the name without its last letter:
  the 25 donors name the same 53 sets in the same order with stems that are the same and distinct, but some end with another letter:
  `posture_00a` or `posture_00b`), its number among the donor's 53 (0 to 52), or a stem prefix ending in `*` (`summon_*`, `summon_0*`).
  `all` is the loop. Frame N of the Blender timeline is frame N of the game (Blender 5.3's exporter writes a key at frame N as N/30
  seconds; the scene must be at 30 fps: the check warns for keys between frames).
- **Which joints.** Tracks are written for every joint an action keys, except in the game's own motion (actions `NN name`, which the
  export leaves out anyway). One rotation key a frame (`rotate = bind-relative turn in the world's axes at bind`: for bone `j` with
  parent `p`, rest rotations `L0` and `Rb` (the parent's world rest rotation) and a sampled local rotation `L(t)`, the key is
  `Rb (L(t) L0^-1) Rb^-1`, mirrored for the game's -z and stored inverted as the game's keys are), and, when the bone's location moves,
  a position key a frame (the part's own offset plus the delta, in the game's axes) and beside it the delta alone in the world's
  axes (track kind 3, `rigs::POSITION_CHANGE`, our own part files only). A joint that no action moves gets no track. Scale keys are
  not read.
- **In the figure: layers.** `rigs::layer` (called from `figure::compose`) puts every action on top of the motion under it, as
  Blender's Combine blending does in the game view: first on the donor's own joints, after the master's keys are lent and before the
  baked follow-through (which then swings from the changed body); then on the swinging joints and the parts' new bones, after it (on
  top of their swing, or from rest). In each set a joint takes `all`, **looped** (one key a frame at the action's phase
  `first + (frame - 1) mod (last - first)`, so a 30-frame loop with keys 1 to 31 repeats and closes in the picker's 91-frame idle; 90
  is a multiple of 30, 18, 45), then the action named for the set on top (of several parts' copies of one action, the last). A layer
  key `d` (the turn above) and position change `v` turn the game's local matrix `L` (row vectors) into `B^-1 d B L` with `v B(parent)`
  added to its position, `B` the joint's inverse bind as the designer's rig binds it (`render::rig_inverse_binds`, completed by
  `render::complete_inverse_binds`): exactly Blender's `S' = S'(parent) S(parent)^-1 T(v) S d` for skinning matrices `S`, proved on a
  joint bound turned (`a_layer_on_a_game_joint_moves_it_as_blender_combines_it_over_the_game_keys`). Every frame of the set gets a key;
  the figure gets only the game's kinds of track. `figure::compose_with` leaves the layers out (`Layers::None`, `Layers::Body`) for
  `examples/figure_motion.rs`, which gives Blender the motion under them. `motion=none` does not stop a part's keys. A player item
  drops the animations (`install.py`: `drop_animations`).
- **Tools.** The check's *bones* line accepts them and lists them; its *animation* rule lists each action (the set, the frames, the joints),
  warns for a name that is none of the 53 sets (with the nearest), keys between frames and a loop that does not divide the idle's 90 frames,
  and names the layers on the donor's own bones; *motion* leaves new bones to it. `blender_part.add_bones` and `blender_part.action` build bones and actions from a
  script; `export-part.py` exports with `export_animations=True, export_animation_mode='ACTIONS'`, the rig given animation data (the exporter
  skips a rig without it) and the game's motion filtered out.

Worked example: `tools/models/angel-wings.blender.py` (`own:angel_wings`, committed, 25 KB): two wings of six rigid feathers on `_01`
and six on `_02` each, bones `wing_L_01`, `wing_L_02` (and `R`) from `upper_02`; an `all` flap of 30 frames and a `summon_00c` that
opens them on top of the flap (since 2026-11-30: layers stack; it replaced the flap before). Tests: `test_gltf_to_mdl.py` (a new bone
accepted, hung from nothing / badly named / renamed refused, an action's keys in the game's axes and at 30 a second, a still action
leaves nothing, a donor-bone action written as a layer and the game's own motion never), `test_part_tools.py` (the check's lines, the set names by
stem and `*`, a loop that does not fit the idle, `drop_animations`), `rigs.rs` unit tests and `models.rs`
`an_own_part_with_new_bones_and_actions_flaps_in_every_set_and_spreads_in_the_summon` (frames, parents, the flap in all 53 sets,
the summon's keys to its end, the idle's loop closing). Looked at: the preview sheet and GIFs on np005, np003, np009 and np016. Live (2026-11-28, scratch server on 27443/28080, headless client `:79`, Dartz wearing the cape, the robe skirt and `own:angel_wings`, going second): the picker, the talk and the janken face show the wings behind his shoulders, and in "I set a monster." the wings spread behind him. The first wings had an `accessory...` material and showed over his chest in the cut-ins (the game draws that kind over what is in front of it); with `body...` they sit behind him as in the preview. Collisions were seen only in the renderer's pictures (`part_preview --views body`, with and without `YO3_NO_COLLISION=1`: `summon_30c` and `f_invoke_10b`), not live.

### Which rig: any donor

`task models:rig -- --out DIR --donor N` and `task models:starter -- --donor N` (`tools/models/export-rig.py`, `make-starter.py`)
make the rig and starter file of any of the 25 bodies: `rig-npNNN.blend/.glb` and `yo3-starter-npNNN.blend`. The skeleton is
found as the top frame with `under` below it (`skeleton_root`: `body_sk`, or the GX bodies' `jyudai02_sk`, `yohan01_sk`...), each
joint's bind position as for np005, plus the master's joints the donor lacks. For a donor whose head joint is `face`, the master's
`neck_face` is not added as a second head and the joints that hang under it hang under `face` (`head_alias`). The starter's picker camera
is the donor's own set 46 first keys, and `REF_body`/`REF_face` are its own meshes in the bind pose (the body: every mesh weighted to
more than the head and the props; the head: those weighted to the head joints and hair). `modelkit.find_rig(arg, donor)`, `part_check
--donor N` (its rig, camera and the set names and motion of its own file), `preview --donor N` (default the NPC's body) and `install
--donor N` follow. Rigs have 93 to 143 bones; per donor facts and the stances are in the
[3D guide](3d/donors-and-figures.md#which-donor). Tested live and in the sheets on np003 (a woman), np009 and np016 (GX): the starters
open with each body in the picker camera, the wings' check passes on each and the figure builds and animates there.

**What a designer cannot do yet**: animate the donor's own bones (the donor's keys move them); scale keys; use more than one texture size above 256; a disk
with joints and meshes of its own that the arc animations key (an own disk may rename its frame, but the arcs' joints and
their keys are the master's: `disc_arc_01`-`03`, `disc_arc_exp`, `disk_arc_piv`); several textures per glb are written as
`NAME_k.png`.

## The designer's tools

The loop from Blender to the game, without the game running until the last step. Needs: **Blender 4.2 or newer** on the PATH
(tested on 5.3), **Python 3.10+** with Pillow (`pip install pillow`, for the sheet), the **Rust toolchain** (the preview
renders with `yo3-data`'s own software renderer: `cargo run -p yo3-data --example part_preview`) and **the game installed**
(its folder from `--game-dir`, `$YO3_GAME_DIR` or the Wine default: the rig, the reference body and every figure are built
from the player's own files, so none of them is in git; they go to `logs/models/`).

| Step | Command | What it does |
| --- | --- | --- |
| 1 Start | `task models:starter` | `logs/models/starter/yo3-starter-np005.blend` and the rig `logs/models/rig/rig-np005.glb`: the 100-joint armature; `REF_body` and `REF_face` (the game's `mb001` and `mf001` in the bind pose, locked, wire, for scale), `REF_head`, `REF_ground`, height marks (neck 153, crown 171, height 172); **`REF_picker_camera`**, the scene's camera at 1024x768 with the real picker's position, target and 24.6 degree field of view (Numpad 0: the passepartout is the frame; the head must fit); collections `hair`, `outfit`, `cape`, `accessory`, `disk`; materials `hair_main`, `body_main`, `body_cape`, `accessory_main`, `ddisk_main` each with a 256x256 image wired into Base Color; a `README_YO3` text and `export_part.py` |
| 2 Export | `task models:export -- FILE.blend --collection hair --out hair.glb` | the rig and the collection's meshes as a `.glb` (skinning, PNG images, +Y up, no REF_*); in Blender, Text > `export_part.py` > Run Script does it beside the file. It stops with a plain message for a mesh with no Armature modifier, vertex groups, UVs or image material |
| 3 Check | `task models:check -- hair.glb [--scale 1.1] [--kind hair] [--item] [--standalone]` | one PASS, WARN or FAIL line per rule, each with how to fix it (below); exit 1 on a FAIL |
| 4 Look | `task models:preview -- hair.glb --npc Dartz` | the sheet below, in about eight seconds |
| 5 Install | `task models:install -- hair.glb --npc Dartz` / `--item hair --item-name "..."` | the part into `assets/parts`, the figure or item pointing at it, `added-cards.json` made again |

**The check** (`tools/models/part_check.py`; the converter's own refusals stay): *structure* (a skinned mesh, REF_* skipped);
*bones* (every weighted vertex group is a bone of the rig and has not moved; Blender's exporter calls a vertex whose groups
match no bone `neutral_bone`, which the check explains); *weights* (at most 4 a vertex, sums within 5%, none missing); *textures*
(PNG, a power of two up to 1024, above 256 warns, one per material); *materials* (the game picks the kind by the name's prefix `hair`, `body`,
`accessory`, `ddisk`, `flesh`, `eye`, `glass`; more than two materials warn); *polygons* (the format's 21,845 triangles a mesh is a
FAIL; above the largest of the game's own parts of that kind warns: hair 276-3,113, clothes 4,982-7,843, accessories 32-1,520,
disks 941-1,287, faces 598-1,042, measured on the retail files); *fit* (every vertex through the picker's camera at `--scale`,
the camera scaled out with a figure above 1.0 as `figure::scale_cameras` does: hair or an accessory cut off at the top FAILs,
within 2% of the edge warns; a figure taller than 250 units or lower than -30 FAILs as out of scale); *winding* (a closed
mesh with a positive game-axes volume, or a shell with under 30% of its faces away from its middle, is inside out: the game
culls back faces); *uvs* (outside 0-1 warns: the game's addressing past the edge is untested); *under* (a part is worn on a donor
that brings `under`; `--standalone` insists on one of the five classification joints); *motion* (each weighted joint's keys, counted
in the game's files: the donor's 53 sets or the avatar master's, and the joints that no set keys, which stay rigid); *item*
(`--item`: hair must be light and neutral because the client multiplies it by the player's Hair Colour; accessories' textures
are 8x8 to 32x32 in the game). The fit's 4:3 view is an assumption (the client's camera takes the render target's size, 1024x768
when there is none); the real picker framing was confirmed live for Dartz only.

**The preview** (`tools/models/preview.py`): converts the file to a scratch part named `pv_STEM` (so one of ours with the same
name is not shown instead), puts it on a figure and renders: the picker (set 46 through its own camera, the scaled one for a tall
figure), a front, left and back turnaround (`--tpose` for the T-pose), cut-in poses (`--sets draw_00c,summon_00c,...` by name or
number of the donor's 53 sets, at `--at 0.5` of their length through their own cameras, with disk and cards), the portrait and the
five duel faces the launcher makes, `anim_NAME.gif` per `--anim` set (default `summon_00c`, `attack_00d`; `--no-anim`) and the
check's WARN and FAIL lines. Output `logs/models/preview/STEM/` (`sheet.png`, `check.txt`, `img/`, the GIFs; `--out DIR`). The figure
is `--npc NAME` (its current figure, the part swapped for the one of its kind, or added: `--slot hair|outfit|cape|accessory|disk`
says which, `--mode add` keeps the old), `--figure avatar:...` (with `--donor N`) or a plain man on np005; `--scale` and `--tint
RRGGBB` apply to it. `--item` adds the item rules. Set names are listed by `part_preview` when one is wrong.

**The install** (`tools/models/install.py`): `--npc NAME` writes `assets/parts/PARTNAME.mdl` and its PNGs (`--name`, else the
file's name), changes the `figure` line in that character's file under `engine/added/npcs/custom/` and runs `tools/engine/added-cards.py`;
installing the same name again only refreshes the files. `--item hair|clothes|disk --item-name "..."` converts the part with the
head joint written as `face` (the game's own hair and glasses weight it so; a disk gets its `duel_disc_NAME` frame) and adds an
`avatar_items` entry with `from_model: "own:PARTNAME"` (`yo3_data::added` then builds the item's files from our own part instead
of a game part's): the next free id, the **highest** free style of the category and sex (character sets take the lowest, so theirs
never move), the text after the last, `--sub 1` for every player, `--kind 2` women's. Hair, clothes and disks only (the categories
the DLL's tables take: [avatar items](avatar-items.md#which-categories-need-what)).

**Live check**: the parts are compiled into `yo3-data`, so rebuild, then use a scratch server:

```bash
env -u YO3_VERSION cargo build --release -p yo3-server -p yo3-launcher -p yo3-engine && env -u YO3_VERSION tools/mod/build.sh
task dev:server                          # ports free of a live server; prints the client exports (eval them)
export YO3_INSTANCE=c                    # the private display :79 and prefix, never the user's :77
tools/client/vclient.sh xvfb && tools/client/vclient.sh prefix
tools/client/vclient.sh start && tools/client/vclient.sh login 0
# an NPC: Kaiba Corporation (765,275), click through the greeting to the list, pick the character, `vclient.sh shot picker`
# an item: Avatar Settings, the category's list; `task dev:server:stop` afterwards
```

## Checking it

- `cargo nextest run -p yo3-server --test custom_npc` (roster, tab, every character's decks known and legal in both
  modes, a bot style each), `task check:npcs` (`tests/custom_npc_selfplay.rs`: each level's deck in duels the bot plays
  on both sides against a hero of its series, anime cards off and on, and with both Boosters groups off too (the decks with the
  game's own cards standing in, #146; a retired level is skipped), under the duel check; a report of results, stalls
  and the bosses summoned), `-p yo3-data --test models`
  (every game model round-trips; the mannequin builds and keeps its 53 animations).
- Live, with a scratch server (`task dev:server`, `scratch-server.py admin set anime-cards on|off`, which sets the anime switches together) and the headless
  client: Kaiba Corporation (765, 275), click through the greeting to the list, select the character (its portrait and
  body on the right, its help on the left), select again for the talk (its lines, its body), then Yes, Select Deck's
  OK and the janken: its face, its lines in the duel. Switching the card switches needs a new Play (a game showing the other
  card versions is refused).
