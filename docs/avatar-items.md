# Avatar items

Player customization items the game never had: men's hair and duel disks work today, other categories need the tables
below extended the same way. The client binary is the spec; everything here was read from `yo3.exe` (addresses are the
preferred image base's) and checked live under Wine (2026-11-28, scratch server, headless client `:79`).

**Contents**

- [What works](#what-works)
- [The categories](#the-categories)
- [The tables a new item touches](#the-tables-a-new-item-touches)
- [Adding an item](#adding-an-item)
- [Duel disks](#duel-disks)
- [Which categories need what](#which-categories-need-what)
- [Motion sets, female items, the file lookup](#motion-sets-female-items-the-file-lookup)
- [Does a new mesh need Blender?](#does-a-new-mesh-need-blender)
- [Risks and the next steps](#risks-and-the-next-steps)

## What works

| Item | Id | Catalogue | Files (made by the launcher) |
| --- | --- | --- | --- |
| "Azure Spiky Hair" (men's hair) | 50 | kind 1, category 1, sub 1 (every player owns it), style 21 | `mh900.mdl` (a copy of `mh030`'s mesh naming the new texture), `mh9000.png` (`mh0300.png` with its hue turned 180 degrees) |
| "Amber Duel Disk" | 51 | kind 1, category 8, sub 0 (on sale for 100 BP), style 108 | `dd900.mdl` (a copy of `dd001`), `dd9000.png` (`dd0010.png`, hue +180) |

Both are in `engine/added/avatar-items.json`. Live: each shows by name in Avatar Settings' list (Hair Style (Front), Duel
Disk), can be picked and shows on the 3D avatar (the hair with a light Hair Colour, since the colour multiplies the
texture: the default black hides the recolour), Confirm saves it (`avatar1` slot 1 holds id 50), it is still worn after a
restart of server and client, the duel's player portrait shows the azure hair, and an NPC duel loads with both worn (no
stall). The shop (Purchase Avatar Items, third tab) lists "Amber Duel Disk" first at 100 BP and its preview avatar wears the new
hair and disk (it is `sub` 0; the existing code sells the catalogue's sub 0 rows). Not seen: the 3D cut-in with the new
hair (the NPC duel's first turn went to Seto Kaiba in every run), buying the disk, a female avatar.

## The categories

`yo3pbininfo.bin` rows `{id, sub, kind, a, b}`: kind 1 men's, 2 women's; `a` the category. The Avatar Settings list names
(live, English) and the catalogue's names agree:

| `a` | Settings list | Male ids | Style window (code) | Style records |
| --- | --- | --- | --- | --- |
| 1 | Hair Style (Front) | 0-31 | men's 0-32, women's 33-63 (`0x468B00`) | `0x78C360` + `(colour + 4 * style) * 8` (men's) |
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
2. **The name text**: the row's `b`, a UI text id. `26900-26999` are free in all seven languages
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
8. **Category-specific**: the disk table has to be copied and its reader's bound raised (below); other categories'
   windows and tables are in [Which categories need what](#which-categories-need-what).

The DLL's guards: every site's bytes are compared first and the game is left alone when any differs; an id whose
`0x78D2E8` entry is not `{0, -1}`, or a style some id already maps to, is skipped and logged; a missing file skips the
item. Log lines start `avatar items:` (the session log, `[YO3 MOD]`), plus `avatar item file asked:` for the first 24
opens under `/avatar/` once an item is in, which is what showed the missing-texture stall.

## Adding an item

1. A line in `engine/added/avatar-items.json` (`yo3_data::added::AddedAvatarItem`): `id` (a free catalogue row: `kind == 0` in the
   game's catalogue and an unused `0x78D2E8` entry; the server refuses a row that is not free at start, the DLL logs a skip),
   `name`, `text_id` (26900-26999, unique), `category` (1 or 8), `kind` (1 men's; 2 women's for disks), `style`, `sub`,
   `model` and `texture` (new file stems of at most 16 letters, digits, `-` and `_`), `from_model` and `from_texture` (the
   game's part to copy), `hue` (-180 to 180).
   - Men's hair: style 21 is the only men's hair style no game item uses (the leftover `mh087`): one new hair per server
     until the tables are extended.
   - Disks: style 108 to 127.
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

## Which categories need what

| Category | New style room today | To get more |
| --- | --- | --- |
| Men's hair (1) | 1 style (21) | Relocate the record table (3 reads: `0x4DE2B0`, `0x4DF686`, `0x4E37AB`, base `0x78C360`), raise the window (`0x468B00`, and any other copy: grep `0x20` compares) |
| Women's hair (1, 33-63) | none: all 31 styles used | The same, for the table the women's reads (`0x78C580`'s sites) |
| Clothes (6) | none: styles 0-108 all used | Relocate `0x78CC20` (5 reads: `0x4DDFC7`, `0x4DDFCE`, `0x4DF2FC`, `0x4E37F5`, texture `0x4DF3CB`), widen the two windows (`0x468AE0` and the reader `0x4DF2C0`), copy the model/texture tables as now |
| Hair back (7) | none | Window `0x468B20` (men's 0-3, women's 4-6) and its table |
| Eyes (4), mouth (5) | none | Windows `0x468B40`, `0x468B60`, face tables |
| Facial accessories (2, 9) | none | Their own checks (`0x4DBBC0`, `0x4DBC00`) |
| Duel disks (8) | 20 styles | Raise `LAST` and the table copy |

Each is the same recipe as the disk: copy the table, patch its reads (each guarded), raise the bound or window. The window
functions are two or three compares of immediates; the reader of the avatar (`0x4DBDE0`) rejects the whole avatar when one
part fails, which makes the client reset it to the defaults and save them (seen once: an avatar whose hair style the DLL
no longer supplied came back as the default avatar and was saved).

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

## Risks and the next steps

- **One hair style per server today.** The men's hair table has one free style. A set of character items (Dartz's coat,
  hair and disk as player items) needs the table relocation per category first: clothes (the coat) is the least work
  after disks (one relocated table, two windows), and nothing is free there.
- **Every window and bound is a code immediate**; missing one makes the reader reject the avatar and the client resets it.
  Extend one category at a time with a live Avatar Settings and a duel check each, and keep the DLL's guards (all sites
  or none).
- **Colours.** Hair is tinted by Hair Colour (a multiply); a recoloured hair only shows on a light tint. A new hair
  should be painted for a white tint, or given an accent texture.
- **Item ids.** 323 free catalogue rows below `0x4FA` (and 4096 pbin bits): ample for a few hundred items; shared by both
  sexes and all categories.
- **A model naming a missing texture stalls the loading screen** (see 6): the launcher test above and the DLL's open log
  guard it. A converter must write the texture name it ships.
- Next, in order: (1) the table relocation for clothes and the hair window; (2) the glTF converter (done: `tools/models/gltf-to-mdl.py`); (3) a `dd` disk on a
  custom NPC body (done: `disk=` in a figure); (4) the avatar items of a character as one JSON entry (hair, clothes, disk, accessories, name).
