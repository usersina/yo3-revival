# Avatar items

Player customization items the game never had: men's and women's hair (front), clothes and duel disks work today; hair
back, eyes, mouth and the facial accessories need more than a table copy ([which categories need what](#which-categories-need-what)).
The client binary is the spec; everything here was read from `yo3.exe` (addresses are the preferred image base's) and
checked live under Wine (2026-11-28, scratch server, headless clients `:79` and `:80`).

**Contents**

- [What works](#what-works)
- [The categories](#the-categories)
- [The tables a new item touches](#the-tables-a-new-item-touches)
- [Adding an item](#adding-an-item)
- [Duel disks](#duel-disks)
- [Room per category](#room-per-category)
- [Character sets](#character-sets)
- [Which categories need what](#which-categories-need-what)
- [Motion sets, female items, the file lookup](#motion-sets-female-items-the-file-lookup)
- [Does a new mesh need Blender?](#does-a-new-mesh-need-blender) ([items from Blender](#items-from-blender))
- [Risks and the next steps](#risks-and-the-next-steps)

## What works

| Item | Id | Catalogue | Files (made by the launcher) |
| --- | --- | --- | --- |
| "Azure Spiky Hair" (men's hair) | 50 | kind 1, category 1, sub 1 (every player owns it), style 21 | `mh900.mdl` (a copy of `mh030`'s mesh naming the new texture), `mh9000.png` (`mh0300.png` with its hue turned 180 degrees) |
| "Amber Duel Disk" | 51 | kind 1, category 8, sub 0 (on sale for 100 BP), style 108 | `dd900.mdl` (a copy of `dd001`), `dd9000.png` (`dd0010.png`, hue +180) |
| The "Dartz" set: hair, clothes, duel disk | 56-58 | kind 1, categories 1, 6, 8, sub 0 | recolours of `mh040`, `mb012`, `dd004` ([character sets](#character-sets)) |

Both of the first two are in `engine/added/avatar-items.json`. Live: each shows by name in Avatar Settings' list (Hair Style (Front), Duel
Disk), can be picked and shows on the 3D avatar (the hair with a light Hair Colour, since the colour multiplies the
texture: the default black hides the recolour), Confirm saves it (`avatar1` slot 1 holds id 50), it is still worn after a
restart of server and client, the duel's player portrait shows the azure hair, and an NPC duel loads with both worn (no
stall). The shop (Purchase Avatar Items, third tab) lists "Amber Duel Disk" first at 100 BP and its preview avatar wears the new
hair and disk (it is `sub` 0; the existing code sells the catalogue's sub 0 rows); buying it works (the Purchase dialog shows 100 BP
and 5900 BP after, then "You have acquired Amber Duel Disk").

The second round (2026-11-28, headless client `:80`, a scratch server with test items): a new **men's hair** in style 64 (past the
game's window), a new **women's hair** in 128, a new **men's coat** in style 109 and a new **women's outfit** in 173 are listed by
name, worn on the 3D avatar, saved and still worn after a relog; a female avatar's duel **cut-in** (the go-second NPC duel, a
summon) shows the new women's hair, the new outfit and the disk. See [room per category](#room-per-category).

## The categories

`yo3pbininfo.bin` rows `{id, sub, kind, a, b}`: kind 1 men's, 2 women's; `a` the category. The Avatar Settings list names
(live, English) and the catalogue's names agree:

| `a` | Settings list | Male ids | Style window (code) | Style records |
| --- | --- | --- | --- | --- |
| 1 | Hair Style (Front) | 0-31 | men's 0-32, women's 33-63 (`0x468B00`) | men's `0x78C360` + `(back + 4 * style) * 8`, women's `0x78C580` + `(back + 3 * style) * 8` (`back` is the hair back style: men's 0-3, women's 4-6) |
| 2 | Facial Accessory 1 | 32-47 | own checks (`0x4DBBC0`, `0x4DBC00`) | accessories' tables |
| 3 | (unlabelled: Default, Small; probably a colour-only slot) | 48-49 | none: style -1 | none |
| 4 | Eyes | 64-79 | men's 0-8, women's 9-16 (`0x468B40`) | face tables |
| 5 | Mouth | 96-98 | men's 0-2, women's 3-4 (`0x468B60`) | face tables |
| 6 | Clothes | 112-175 | men's 0-60, women's 61-108 (`0x468AE0`, and `0x4DF2DB` in the reader `0x4DF2C0`) | `0x78CC20` + `style * 8` (109 rows) |
| 7 | Hair Style (Back) | 144-147 | men's 0-3, women's 4-6 (`0x468B20`) | the second part of the hair tables |
| 8 | **Duel Disk** | 176-228 (53) | none (`+0x34` is stored unchecked) | `0x78CF88` + `style * 8` (rows 0-52 are the 53 disks; the table has 108 rows) |
| 9 | Facial Accessory 2 | 80-95 | own checks | accessories' tables |

(Category 2's and 9's rows are the accessories and glasses; the names in the table are the Avatar Settings buttons.) The
shop sorts an item into one of four tabs by its category (`0x7A83B0`, read by `0x496A50`) and by the catalogue row's
kind. Sub 2 is the default part, 1 a part every player owns, 0 a part to buy (the existing `avatar_items_for_sale`).

## The tables a new item touches

1. **The catalogue** (`data/extra/yo3pbininfo.bin`): the row of the item. A free row has kind 0; there are 323 below the
   client's bound `0x4FA`. The launcher writes a copy with the new rows; the connection DLL's open hook serves it for the
   game's open of that name (the same `createAndOpenFile` `0x5505E0` redirect as the card files and the text tables, so
   an archive-held name can be replaced: the "archives win" rule is about the resource manager's own lookups).
2. **The name text**: the row's `b`, a UI text id. `26700-26999` are free in all seven languages (26367-26999 are unused in every table)
   (`yo3_data::added::AVATAR_TEXTS`); `text_files` adds them.
3. **The id's style** (`0x78D2E8`, `{category, style}`, 8 bytes per id below `0x4FA`): `0x427AA0` reads the style, the
   reader `0x4DBDE0` and the writer `0x46C750` check it against the category's window. A free id holds `{0, -1}`.
   The table is in `.rdata`: the DLL makes it writable.
4. **The style's records**: `{model index, texture index}` (8 bytes), by the tables above; `.rdata` too.
5. **The file names**: one pointer table is both the precache list and the index of the avatar files: 283 models from
   `0x7F5BD0` and 435 textures from `0x7F6040` (index 0 is the empty name). Models are read at 8 sites
   (`0x4DDE3F`, `0x4DDFDE`, `0x4DE2D0`, `0x4DE5A3`, `0x4DEA08`, `0x4DFF32`, `0x4E3239`, `0x4E35F8`), textures at 4
   (`0x4DFDE4`, `0x4DFE62`, `0x4E3694`, `0x4E3870`); the tables are in `.data` among other data and cannot grow, so the
   DLL gives those 12 reads a table of its own (the game's entries, then the items': room for 64). An item's entries are
   the full paths of its files in the launcher's folder.
6. **The model names its texture**: `.\mh0300.png` inside the copied `.mdl`. The game loads a model's textures beside it and
   **retries a missing one for ever**: an item whose model named a file the folder lacked showed in Avatar Settings (which
   overrides the texture) and left the duel's loading screen black. The launcher renames the source texture to the new
   one in the copy (`Model` parse and encode, byte-identical elsewhere) and copies any other texture the model names.
7. **Ownership**: the 4096-bit `pbin` blob; sub 1 and 2 rows are every player's (`World::free_items`, computed from the
   catalogue the server extends: `GameData::add_avatar_items`), sub 0 rows are sold in the shop. Nothing on the wire
   changed: `avatar1` carries the id in its category's slot, `pbin` the ownership bit.
8. **Category-specific**: the disk table has to be copied and its reader's bound raised ([duel disks](#duel-disks)); hair and clothes
   have their tables copied (the sites below) and their windows replaced ([room per category](#room-per-category)).

The DLL's guards: every site's bytes are compared first and the game is left alone when any differs; an id whose
`0x78D2E8` entry is not `{0, -1}`, or a style some id already maps to, is skipped and logged; a missing file skips the
item. Log lines start `avatar items:` (the session log, `[YO3 MOD]`), plus `avatar item file asked:` for the first 24
opens under `/avatar/` once an item is in, which is what showed the missing-texture stall.

## Adding an item

1. A line in `engine/added/avatar-items.json` (`yo3_data::added::AddedAvatarItem`): `id` (a free catalogue row: `kind == 0` in the
   game's catalogue and an unused `0x78D2E8` entry; the server refuses a row that is not free at start, the DLL logs a skip),
   `name`, `text_id` (26700-26999, unique), `category` (1 hair front, 6 clothes, 8 duel disk), `kind` (1 men's, 2 women's), `style`, `sub`,
   `model` and `texture` (new file stems of at most 16 letters, digits, `-` and `_`), `from_model` and `from_texture` (the
   game's part to copy), `hue` (-180 to 180).
   - Hair front: men's style 21 (the one style of the game's own window no item uses, the leftover `mh087`) or 64-127, women's 128-191.
   - Clothes: men's 109-172, women's 173-236.
   - Disks: style 108 to 127 (either sex's catalogue row: the style is shared).
2. `python3 tools/engine/added-cards.py` writes `engine/added-cards.json` (the server serves it to launchers; `--check`
   in CI).
3. Restart the server; the launcher builds the files into its `added-cards/<hash>/avatar/` folder (hash includes the item
   list), the DLL reads `avatar/items.txt` there.
4. Check: Avatar Settings, the list of the category; `yo3-server` logs nothing, the session log has `avatar items:` lines.

Tests: `yo3-data` `added::tests::avatar_*` (checks, catalogue rows, recolour, files), `tools/mod/avatar-items-test.c`
(manifest parsing), `added-cards-test.c` (`yo3_added_catalogue_path`); `tools/mod/test-dll.sh` runs them under Wine.

## Duel disks

- The disk on an avatar is category 8, 53 catalogue ids per sex (all but the first on sale), styles 0-52, rows of
  `0x78CF88` (`dd001`-`dd010` and `dd101`, `dd104` with their colour textures `dd0010`... in `data/avatar`; each model also names
  `card_side.png`, `0000.png` and `4006.png`, which the launcher copies beside the new model). The table's next rows (53-107) are other categories' files. The preview and the
  cut-in read it at six places (`0x4DE589`, `0x4DE590`, `0x4DF8CD`, `0x4E3814`, texture `0x4DE6AC`, `0x4DF8FF`) and the
  reader `0x4DF8B0` refuses a style above `0x34`. A new disk is therefore a copy of the table with rows 108-127 and that
  bound raised to 127: done and live.
- Colours are separate catalogue rows with their own texture of the same mesh (`dd002` has four, `dd008` and `dd009` seven):
  a recolour is a new row and a PNG, no Blender.
- **Inside NPC bodies** the disk is part of the body model (`np005`: under `duel_disk_DA_sk` on `L_arm_02`, riding
  `disc_root`; cards `opt01`/`opt07` skinned to `R_hand`, see [client internals](client-internals.md#3d-models-mdl)). A
  custom NPC takes the donor's disk and cards (`yo3_data::figure`). A different disk on an NPC body is the same
  composition with a `dd` part's meshes in place of the donor's: built (`disk=dd004+dd0043` in a figure, 2026-11-28; see
  [custom NPCs](custom-npcs.md#a-body-of-avatar-parts)): `dd001` and `mmaster` both carry `duel_disk_DA_sk` and
  `disc_root`, the names the NPC bodies' disks use, with the same bind pose; seen live on Dartz (a black arc disk).
- **Other disks** (Dartz's Orichalcos disk, Paradox's, a Dark Signer's, Duel Academia, the 5D's D-Wheel-less disks) are new
  meshes unless a recolour reads as one; the Dark Signer, Duel Academia and 5D's disks need modelling. Textures are
  unlit: shading is painted in (see below).

## Room per category

Every figure below is what the connection DLL's tables and the checks take today (`avatar-items-logic.h`, `yo3_data::added`'s
`NEW_*` ranges). The model and texture tables hold 256 new files each (one model and one texture per item), the text ids 300 names
(26700-26999) and the catalogue 323 free rows (shared by every category and both sexes), so about 250 new items per server.

| Category | New items | How |
| --- | --- | --- |
| Hair front, men's (1) | 65: style 21 and 64-127 | Both of the game's hair tables copied into DLL arrays of 192 styles (men's `back + 4 * style` from `0x78C360`: `0x4DE2B0`, `0x4DF686`, `0x4E37AB`; women's `back + 3 * style` from `0x78C580`: `0x4DE2BE`, `0x4DF694`, `0x4E37C6`), the three reads of each repointed, all or none |
| Hair front, women's (1) | 64: styles 128-191 | The same tables |
| Clothes, men's (6) | 64: styles 109-172 | `0x78CC20` copied to 237 rows (`0x4DDFC4`, `0x4DDFCB`, `0x4DF2F9`, `0x4E37F2` and the texture half `0x4DF3C8`) |
| Clothes, women's (6) | 64: styles 173-236 | The same table |
| Duel disks (8) | 20: styles 108-127 | The disk table copied to 128 rows; the reader's bound is an 8-bit immediate (`cmp ebx,0x34`), so 127 is the most it holds |

**The style windows.** The avatar's reader `0x4DBDE0` (a saved avatar arriving) and writer `0x46C750` (Confirm) test each part's style
with five small functions (clothes `0x468AE0`, hair front `0x468B00`, hair back `0x468B20`, eyes `0x468B40`, mouth `0x468B60`: the style in
`eax`, the sex on the stack, a range for men and one for women). A style outside them makes the reader reject the whole avatar, and the
client resets it to the default one and saves that. The DLL jumps the clothes' and hair front's first five bytes to a naked stub that
calls `yo3_avi_window`: the game's own range or the sex's new range. **The setters have the same windows inline** (a vtable slot each:
hair `0x4DF630`, its front half `0x4DF760`, clothes `0x4DF2C0`): the client applies a *loaded* avatar through them, so a new women's
hair stayed bald after a relog until their compares' jumps were made unconditional (`jbe` to `jmp`, `ja` to two nops; the reader's and
writer's windows stay the checks). Picking in Avatar Settings goes through the by-id setter `0x4DF100`, which writes the style fields
without a check, which is why a new disk or hair worked in a session before it survived a relog.

Live (see [what works](#what-works)): style 64 (men's hair), 109 (men's coat), 128 (women's hair), 173 (women's outfit). A capacity run
(a scratch server with 212 test items: 64 men's hairs, 64 men's coats, 32 women's hairs, 32 women's outfits, 20 disks, all of them
accepted by the DLL, none skipped) listed them all in Avatar Settings (the lists scroll), wore the last men's hair (style 127) and the last
coat (172), saved, relogged with both still worn, and the men's duel cut-in showed them. The ends of the women's ranges (191, 236) are
checked by the DLL's arithmetic test only.

## Character sets

`engine/added/avatar-items.json` may carry `character_sets`: one entry for a character's look, which gives both **player items** and a
figure an **NPC** wears whole.

```json
{"name": "dartz", "title": "Dartz", "kind": 1, "face": "mf041",
 "parts": [{"slot": "hair",    "id": 56, "from_model": "mh040", "from_texture": "mh0400", "hue": 160},
           {"slot": "clothes", "id": 57, "from_model": "mb012", "from_texture": "mb0120", "hue": -40},
           {"slot": "disk",    "id": 58, "from_model": "dd004", "from_texture": "dd0040", "hue": -120}]}
```

- `tools/engine/added-cards.py` expands each part into an avatar item ("Dartz Hair", "Dartz Clothes", "Dartz Duel Disk": the name is
  `title` and the slot, or `name`; `sub` 0 by default, 1 every player owns it; the next free text from 26700 and the next free style of the
  category and sex; model and texture stems from the part and the id, `mh1056`/`mh10560`) and writes them into `avatar_items`, plus the set
  itself (`name`, `title`, `kind`, `items`: the ids, `face`, `skin`, `eyes`) as `character_sets`. A part may give `style`, `text_id`,
  `model` and `texture` itself. `id` is a free catalogue row (the server refuses a taken one at start; 323 are free).
- A player finds the pieces in Avatar Settings (hair front, clothes, duel disk) and, with `sub` 0, in the shop.
- An NPC's figure names the set: `"figure": "avatar:set=dartz,scale=0.95"`. `yo3_data::added::expand_sets` writes the entry out as the
  face (`face`, else `mf001`, a women's set `ff000`), the hair and clothes as `MODEL+TEXTURE` of the new items, `skin=` and `eyes=`, and
  other entries stay (a figure can add a part or override the scale). `npc_files` serves the items' files (made as the player's are)
  beside the game's for the build, so a figure's hair is the same file the player wears. The set's disk becomes `disk=MODEL+TEXTURE`, which swaps the donor's disk meshes. `figure.rs` itself is unchanged.
- The set's Dartz is recolours (hue turns of the game's `mh040`, `mb012` and `dd004`); a made-for-the-purpose mesh would replace a part's
  `from_model`/`from_texture` the way `figure::OWN` parts do. Tests: `a_character_set_is_checked_and_written_out_as_a_figure`,
  `a_figure_wears_a_character_set_in_the_new_items_own_files` (needs the game), `tools/engine/test_added_cards.py`'s `AvatarSets`.

## Which categories need what

| Category | State | What it would take |
| --- | --- | --- |
| Hair front, clothes, disks (1, 6, 8) | Done: [room per category](#room-per-category) | |
| Hair back (7) | Not done | Its window `0x468B20` is a stub like the others and its table `0x78C858` (7 rows: men's 0-3, women's 4-6) copies the same way (`0x4DF9AE`, `0x4DF9B5`, `0x4E359C`, and the `0x78C85C` reads of `0x4DC294`/`0x4DC2AC`/`0x4DC2C7`), but **the front hair's rows are one per (front, back) pair** (`back + 4 * style`: style 0's four rows are four different models, `mh060a/b/c`-style variants) with the stride in the code (`lea ebp,[ecx+eax*4]`, women's `lea; add`). A new back style needs a wider stride at six sites, which for women's `ecx+eax*2+eax` is not a one-byte patch (a code cave), and a row for every front hair (the front's default-back row copied) |
| Eyes (4), mouth (5) | Not done | Windows `0x468B40`, `0x468B60` and inline ones in the setters (the mouth setter `0x4DF5C0`: `param < 3` / `param - 3 < 2`); the eye texture is chosen by index arithmetic (`lea eax,[ebp+0x78]`, `0x4DFAFB`: the style plus `0x78` into the texture table) so a style is a slot of the (copied) texture table, not a record |
| Facial accessories (2, 9) | Not done | Two rule functions with exceptions and a swap between the slots (`0x4DBBC0`: men's 14-36 minus 27, 28, 34, women's 41-50 minus 44, 48; `0x4DBC00`), the styles' tables at `0x78C780` (111 rows) and `0x78CAF8` (37), the setter `0x4DFBB0` and `0x78D130` (the by-style file index), each read at several sites |
| Duel disks beyond 127 | Not done | The reader's `cmp ebx,0x34` is an 8-bit immediate: past 127 needs a code cave |

Each is the same recipe as the disk: copy the table, patch its reads (each guarded), replace the window (and the setter's inline one). The
reader of the avatar (`0x4DBDE0`) rejects the whole avatar when one part fails, which makes the client reset it to the defaults and save
them (seen once: an avatar whose hair style the DLL no longer supplied came back as the default avatar and was saved).

## Motion sets, female items, the file lookup

- **Motion sets.** Avatar Settings' Animation button lists Type A, Type B, Type C and Customize ("Set Animations of
  Duelist cut-in sequences"); `avatar1` entries 17-40 are the 24 per-sequence picks. The cut-in (`CutinForNPC`, `0x4E3040`)
  loads all three companion files by the avatar's sex: `mmaster_a.mdl` from table index 4 + sex (`0x4E31AE`), `mmaster_b.mdl`
  from 6 + sex, and `mmaster_e.mdl` from 10 + sex (`0x4E3239`), each with its 53 sets in the NPC bodies' order and every
  joint animated. So a player's motion is chosen by Type/Customize per sequence; a set plays alone (sets are complete
  animations of the same joints: nothing in the loader blends two). Which of A/B/C is which file is inferred from the order
  of the loads, not observed.
- **Female items.** The same path: a catalogue row of kind 2, the same tables with the women's windows (women's hair
  33-63 and clothes 61-108 are full; disks are shared by style, so a women's disk is a kind 2 row, `kind: 2` in the JSON,
  only the catalogue differs). Not run live.
- **An extra catalogue/table file.** Yes: the DLL's open hook redirects any named file to the launcher's folder when the
  file is there (`data/extra/yo3pbininfo.bin` now, like `data/text/txttbl_E.bin`, `data/bin#/CARD_*`, the regulations and
  the NPC files). Name text rides the existing text-table copy.

## Does a new mesh need Blender?

Not for recolours, re-skins (a new texture on a game mesh: any image editor, or the launcher's hue turn), new combinations
of game parts, or table-only items (the disks and hair above). Blender (or any modelling tool) is needed for **new
geometry**, and then it is the artist's tool only: the game has no importer and the repo has no exporter yet. What the
converter from a modelling tool (glTF is the practical format) to the game's `.mdl` has to produce, from `tools/re/yo3mdl.py`
and `yo3_data::mdl` (which write it and round-trip every game file byte for byte):

1. A skeleton of the **master's 125 joints with its names and 172-unit bind pose** (`mmaster.mdl`), as frames; a part
   calls the head joint `face`, the bodies `neck_face`. Cape `mant_`, collar `eri_` and skirt `skirt_` joints exist only
   on parts and take their motion from the `_a`/`_b`/`_e` sets.
2. One mesh per material, **unshared corners** (every face owns its corners; faces of 3-7 corners), UVs from the top,
   per-joint weights as the file's run-coded entries with each joint's 64-byte inverse bind matrix. In Blender: model on
   the master armature's rest pose, weight by Data Transfer from the nearest game body, check no vertex is left on a joint
   that is not a frame (the coat's skirt weights on missing joints tore the tails once: the vertex stays where the weight
   puts it). Weights beyond the file's capacity are not limited by the format but the original parts use few per vertex.
3. Materials named by the game's prefixes (`flesh`, `hair`, `eye`, `body`, `ddisk`, `accessory`, `glass`; `ALPHA_`/`ADD_`
   blend) and textures by file name beside the model: 256x256 PNG for body, hair and face, 8x8 to 32x32 for accessories.
   **Lighting is off: the shading is painted into the texture** (see the shaded hair above), so a Blender bake of the
   look, flat shaded, is the texture.
4. No animation in the part (the master carries them); the five joint names `under`, `disc_root`, `neck`, `neck_face`,
   `hair_root` must have weights somewhere for the body type to classify (an avatar part inherits it from the avatar).

Do not start before the converter exists: a Python script `glTF -> yo3_data::mdl::Model` is the one missing tool; the
format work is done.

### Items from Blender

The converter exists now ([a model from Blender](custom-npcs.md#a-model-from-blender), [the designer's tools](custom-npcs.md#the-designers-tools)).
An `avatar_items` entry may name one of our own parts as its source: `"from_model": "own:NAME", "from_texture": "NAME", "hue": 0` makes
the item's model a copy of `assets/parts/NAME.mdl` naming the item's own texture, and its texture `NAME.png` (`yo3_data::added`,
`an_item_made_in_blender_takes_its_own_part_for_its_source_and_needs_no_game_part`). `task models:install -- PART.glb --item hair
--item-name "..."` does the whole step: the head joint of a hair is written as `face` (the game's `mh*` and `gl*` weight `face`, the
rig's name is `neck_face`), a disk gets a `duel_disc_NAME` frame, the id is the next one, the style the highest free of the category
and sex (character sets take the lowest, so their numbers never move) and the name text the one after the last. Rules for the
file: hair painted near white (the client multiplies it by Hair Colour: the check warns), 256x256 at most (accessories 8x8 to
32x32 in the game), weights on the rig's bones only. `task models:check -- PART.glb --item` and `task models:preview -- PART.glb
--item` run the item's rules; the preview wears the part on a figure, not on the player's avatar.

## Risks and the next steps

- **Every window and bound is a code immediate or a stub**; missing one makes the reader reject the avatar and the client resets it. Extend
  one category at a time with a live Avatar Settings, a relog and a duel check each, and keep the DLL's guards (all sites or none).
- **Colours.** Hair is tinted by Hair Colour (a multiply): a recoloured hair only shows on a light tint (the women's default orange shows a
  hue-turned `fh001` as orange). A new hair should be painted for a white tint, or given an accent texture. A gender switch in Avatar Settings
  keeps the men's hair back style (0), which no women's hair row has: pick the back hair again (the game's own quirk).
- **Item ids.** 323 free catalogue rows below `0x4FA` (and 4096 pbin bits), 300 name texts and 256 model/texture slots: about 250 new items
  per server, shared by both sexes and all categories.
- **A model naming a missing texture stalls the loading screen** (see 6): the launcher test above and the DLL's open log
  guard it. A converter must write the texture name it ships.
- Next: (1) hair back and the accessories (the table above); (2) made-for-the-purpose meshes for the sets. Done elsewhere: the glTF converter
  (`tools/models/gltf-to-mdl.py`) and a `dd` disk on a custom NPC body (`disk=` in a figure).
