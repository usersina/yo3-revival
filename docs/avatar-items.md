# Avatar items

Player customization items the game never had: every category of Avatar Settings that is a list of parts works today (hair front and
back, eyes, mouth, both facial accessories, clothes, duel disks), for men and women ([room per category](#room-per-category), [the designer's
guide](#a-designers-guide)).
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
- [A designer's guide](#a-designers-guide)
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

The third round (2026-11-28, client `:80`): men's and women's **hair back** (a whole-hair mesh), **eyes** (a recoloured face, skin and all), **mouth**,
**facial accessory 1** (a face mask; a women's whisker paint), **glasses** and **disks 200 and 255** were listed, worn, saved and still worn after a relog,
and the cut-ins showed them (the men's with the whole-hair back, the green shades, the grin and disk 255; the men's with the green face and the mask; the
women's with the purple face, the whiskers, the glasses and the long back hair).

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

1. A line in `engine/added/avatar-items.json` (`yo3_data::added::AddedAvatarItem`; the file names its schema,
   `engine/added/schemas/avatar-items.schema.json`, so an editor completes and checks it): `id` (a free catalogue row: `kind == 0` in the
   game's catalogue and an unused `0x78D2E8` entry; the server refuses a row that is not free at start, the DLL logs a skip),
   `name`, `text_id` (26700-26999, unique), `category` (1 hair front, 2 and 9 facial accessories 1 and 2, 4 eyes, 5 mouth, 6 clothes, 7 hair back, 8 duel disk), `kind` (1 men's, 2 women's), `style`, `sub`,
   `model` and `texture` (new file stems of at most 16 letters, digits, `-` and `_`), `from_model` and `from_texture` (the
   game's part to copy), `hue` (-180 to 180).
   - Hair front: men's style 21 (the one style of the game's own window no item uses, the leftover `mh087`) or 64-127, women's 128-191.
   - Clothes: men's 109-172, women's 173-236. Hair back: men's 7-38, women's 39-71. Eyes: men's 17-55, women's 56-95. Mouth: men's 5-25, women's 26-47.
     Accessory 1: men's 55-86, women's 87-118. Glasses: men's 119-150, women's 151-183. (Eyes and mouth: `texture` and `from_texture` without the skin tone's digit.)
   - Disks: style 108 to 255 (either sex's catalogue row: the style is shared).
2. `python3 tools/engine/added-cards.py` writes `engine/added-cards.json` (the server serves it to launchers; `--check`
   in CI).
3. Restart the server; the launcher builds the files into its `added-cards/<list>-<game archive>/avatar/` folder (the list's hash includes the item
   list), the DLL reads `avatar/items.txt` there.
4. Check: Avatar Settings, the list of the category; `yo3-server` logs nothing, the session log has `avatar items:` lines.

Tests: `yo3-data` `added::tests::avatar_*` (checks, catalogue rows, recolour, files), `tools/mod/avatar-items-test.c`
(manifest parsing), `added-cards-test.c` (`yo3_added_catalogue_path`); `tools/mod/test-dll.sh` runs them under Wine.

## Duel disks

- The disk on an avatar is category 8, 53 catalogue ids per sex (all but the first on sale), styles 0-52, rows of
  `0x78CF88` (`dd001`-`dd010` and `dd101`, `dd104` with their colour textures `dd0010`... in `data/avatar`; each model also names
  `card_side.png`, `0000.png` and `4006.png`, which the launcher copies beside the new model). The table's next rows (53-107) are other categories' files. The preview and the
  cut-in read it at six places (`0x4DE589`, `0x4DE590`, `0x4DF8CD`, `0x4E3814`, texture `0x4DE6AC`, `0x4DF8FF`) and the
  reader `0x4DF8B0` refuses a style above `0x34`. A new disk is therefore a copy of the table with rows 108-255 and that
  bound replaced by a cave comparing with 255: done and live (disks 200 and 255 worn, in the cut-in).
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
(26700-26999) and the catalogue 323 free rows (shared by every category and both sexes), so about 250 new items per server (a face item takes three of the textures).

| Category | New items | How |
| --- | --- | --- |
| Hair front, men's (1) | 65: style 21 and 64-127 | The (front, back) row tables below |
| Hair front, women's (1) | 64: styles 128-191 | The same |
| Hair back (7), men's / women's | 32 (7-38) / 33 (39-71) | A back style is a column of every front's rows: **a new back hair is a whole-hair mesh worn with any front style** |
| Eyes (4), men's / women's | 39 (17-55) / 40 (56-95) | A face model is one per (eyes, mouth) pair: **a new eyes style is one face mesh worn with any mouth** |
| Mouth (5), men's / women's | 21 (5-25) / 22 (26-47) | **A new mouth is one face mesh worn with any eyes** (a mouth after an eyes style: the cell they share takes the mouth) |
| Facial accessory 1 (2), men's / women's | 32 (55-86) / 32 (87-118) | One table of 184 styles, the two slot rules replaced |
| Facial accessory 2 = glasses (9), men's / women's | 32 (119-150) / 33 (151-183) | The same table |
| Clothes, men's (6) | 64: styles 109-172 | `0x78CC20` copied to 237 rows (`0x4DDFC4`, `0x4DDFCB`, `0x4DF2F9`, `0x4E37F2` and the texture half `0x4DF3C8`) |
| Clothes, women's (6) | 64: styles 173-236 | The same table |
| Duel disks (8) | 148: styles 108-255 | The disk table copied to 256 rows; the reader's `cmp ebx,0x34; ja` (an 8-bit immediate, 127 at most) became a `jmp` to a cave that compares with 255 |

**Hair rows.** A front hair's records are one per (front style, back style): men's `back + 4 * front` from `0x78C360` (style 0's four rows are four
meshes, `mh060a/b/c`-like variants with the back hair in them, one texture), women's `back + 3 * front` (back 4-6) from `0x78C580`. The code computes
the row in two or three instructions at six places (`0x4DE2AD`, `0x4DF683`, `0x4E37A8` men's, `0x4DE2B9`, `0x4DF68F`, `0x4E37C1` women's), each
becoming a `call` to a stub that asks the DLL's own tables (192 fronts by 72 backs, `front * 72 + back`) for the row's address. The game's rows are
copied in; any back style a game front has no mesh for shows the front's default-back row. There is **no separate back-hair model** in the game.

**Face rows.** The same shape: the row of an (eyes, mouth) pair is `mouth + 3 * eyes` from `0x78C780` (men's: eyes 0-8, mouth 0-2) or `mouth + 2 * eyes`
from `0x78CAF8` (women's: eyes 9-16, mouth 3-4), computed by the helper `0x4DBC50` (replaced whole), by two inline copies in `0x4DC270` and by the
setter `0x4DF400`. The row's texture index plus the **skin colour** is the face texture (and the body's skin), so a face item brings three textures in
a row of the table (skin tones 0-2). DLL tables: 96 eyes by 48 mouths.

**Accessories.** Both slots read one table, `0x78D130` (six places), by style; the rule functions `0x4DBBC0` (slot 1) and `0x4DBC00` (slot 2) say which
style fits which slot and sex (glasses 0-13 for both sexes, men's slot 1 14-36 but 27, 28, 34, women's 41-50 but 44, 48, slot 2 also men's 27, 28, 34, 37-40
and women's 44, 48, 51-54): both are replaced by `yo3_avi_window` with the same rules plus the new ranges.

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
  beside the game's for the build, so a figure's hair is the same file the player wears. The set's accessory (category 2) and glasses (9) become parts like the hair (`ma60+ma600,gl61+gl610`: `a_character_sets_accessory_and_glasses_are_worn_by_its_figure`), so the NPC wears what the player does. The set's disk becomes `disk=MODEL+TEXTURE`, which swaps the donor's disk meshes. `figure.rs` itself is unchanged.
- The set's Dartz is recolours (hue turns of the game's `mh040`, `mb012` and `dd004`); a made-for-the-purpose mesh would replace a part's
  `from_model`/`from_texture` the way `figure::OWN` parts do. Tests: `a_character_set_is_checked_and_written_out_as_a_figure`,
  `a_figure_wears_a_character_set_in_the_new_items_own_files` (needs the game), `tools/engine/test_added_cards.py`'s `AvatarSets`.

## A designer's guide

What a designer delivers for each category, and how a line of `engine/added/avatar-items.json` (or a part of a character set) names it. A game part
is copied and turned in hue (`from_model`/`from_texture`/`hue`); a made part is the same line with its own files in the game's folders' place.

| Category | Mesh to deliver | Texture | Naming (`model`, `texture`: up to 16 letters, digits, `-`, `_`) |
| --- | --- | --- | --- |
| Hair front (1) | A hair mesh on the avatar's skeleton (`hair_root`; see below), one for all back styles | 256x256 painted for a white hair colour | `mh1056`/`mh10560` (the generated stems: the part's first two letters, 1000 + the id) |
| Hair back (7) | A **whole** hair mesh (front and back in one): it replaces the front choice | the same | the same |
| Eyes (4) | A **face** mesh with the eyes (`mf050` is a face with eyes 5), one for every mouth | Three PNGs `TEXTURE0.png` to `TEXTURE2.png`, the three skin tones of the face **and the body skin** (the face texture is the avatar's skin) | `texture` is the stem without the tone digit (`mf105t`: `mf105t0.png`...); `from_texture` likewise (`mf050` for `mf0500.png`) |
| Mouth (5) | A face mesh with the mouth, one for every eyes | Three skin tones as above | as eyes |
| Facial accessory 1 (2) | A small mesh at the face (a mask, face paint, a hat: the game's `ma204`, `ma207`, `fa201`) | 8x8 to 32x32 | |
| Facial accessory 2 (9) | Glasses (`gl002`, `fa200`) | | |
| Clothes (6) | A body mesh (`mb001`, `fb001`: jacket, trousers, boots in one) | 256x256 | |
| Duel disk (8) | A disk (`dd001`), with `card_side.png` and the files it names | 256x256 | |

- **Hair colour is a multiply.** The avatar's hair colour multiplies the texture, so paint hair for **white**: a dark texture shows as black under the
  default colour, and a hue-turned grey stays grey. The skin is a multiply too (the face texture keeps the tones the game's three skin textures have).
- **Rows share one mesh.** A back hair, eyes or mouth item is worn with every front style and mouth (an eyes item and a mouth item worn together show the
  mouth's mesh, which takes the cell they share), so design them as complete heads (a hair that includes its front, a face that includes its eyes and mouth).
  The game's own rows pair a front with each of the back styles it fits.
- **Textures a model names are loaded beside it** and a missing one stalls the loading screen for ever: the launcher renames the source texture in the copy
  and copies any other the model names. Name the texture the mesh really uses.
- **Skeleton.** The avatar parts are skinned to the master's skeleton (`mmaster.mdl`, 125 joints, 172-unit bind pose; a part calls the head joint `face`).
  `tools/models/gltf-to-mdl.py` converts a glTF made on that armature (see [client internals](client-internals.md#3d-models-mdl)).
- **Set it in a character set.** Slots `hair`, `hairback`, `eyes`, `mouth`, `accessory`, `glasses`, `clothes`, `disk` (see [character sets](#character-sets)).

## Which categories need what

Every category of Avatar Settings that lists parts is extended. What is left:

| Not done | Why |
| --- | --- |
| New combinations per front (a front hair that fits a new back style, a face per mouth) | The game pairs meshes per row; the new back, eyes and mouth items are one mesh for the whole row/column (above). A per-pair table in the manifest would give each pair its own |
| A hair back on an NPC's figure | `figure.rs` takes a hair and a face; a set's back hair is worn as the figure's hair when the set has no front hair, its eyes or mouth item as the figure's face. A set's accessory and glasses items are worn by its figure as parts (`ma…`/`gl…` models, `figure::compose` needs nothing more) |
| Disks past 255, a style above the id table's | The cave compares with 255; the id table itself is 8 bytes an id and not the limit |

The reader of the avatar (`0x4DBDE0`) rejects the whole avatar when one part fails, which makes the client reset it to the defaults and save them (seen
once: an avatar whose hair style the DLL no longer supplied came back as the default avatar and was saved).

## Motion sets, female items, the file lookup

- **Motion sets.** Avatar Settings' Animation button lists Type A, Type B, Type C and Customize ("Set Animations of
  Duelist cut-in sequences"); `avatar1` entries 17-40 are the 24 per-sequence picks (17-35 copied by `0x4DBDE0`; [all slots](client-internals.md#avatar-parts)). The cut-in (`CutinForNPC`, `0x4E3040`)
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
- Next: made-for-the-purpose meshes for the sets, and per-pair rows (a front's own variant for a new back style). Done elsewhere: the glTF converter
  (`tools/models/gltf-to-mdl.py`) and a `dd` disk on a custom NPC body (`disk=` in a figure).
