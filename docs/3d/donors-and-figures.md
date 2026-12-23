# Donors, figures, items

[Back to the guide](README.md)

## Which donor

The **donor** is one of the game's 25 bodies. It lends its skeleton, its 53 animations (the stance, the walk of the arm to the
disk, the cards), its picker camera, its duel disk and its proportions; its head and clothes are replaced by your parts. The
parts are skinned to the donor's own bones, so **start from the donor's starter file**: `task models:starter -- --donor 16` writes
`yo3-starter-np016.blend` with that body's bones (the bind positions, the face and hair joints it has, the avatar master's cape, skirt and
collar joints it lacks), its own body and head as the reference, and its own picker camera. `task models:check -- hair.glb --donor 16`,
`task models:preview -- ... --donor 16` (or `--npc NAME`, which uses the character's body) and `task models:install` follow it.
Tested on donors 3, 9 and 16: the wings' check is 12 pass, the wings flap and spread on each.

| Donor | Rig bones (+ the master's) | Head joint | Hair joints it has | Cape, skirt, collar joints it has | Picker camera (x, y, z) | Stance, and what suits |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 80 + 20 | `neck_face` | 2 | cape 9, collar 3 | 54, 138, -277 | far camera, a hand on the hip: a small-looking figure in the picker |
| 1 | 77 + 18 | `neck_face` | 2 | skirt 10, collar 3 | 37, 134, -204 | leaning, a close camera |
| 2 | 64 + 29 | `neck_face` | 2 | collar 3 | 44, 133, -236 | a hand on the hip |
| 3 | 73 + 20 | `neck_face` | 11 | collar 3 | 53, 137, -228 | **a woman**: a fist at the chest; the women's cut-in motions; many hair joints |
| 4 | 65 + 32 | `neck_face` | 7 | collar 3 | 55, 134, -181 | an arm bent at the hip, close camera |
| 5 | 75 + 25 | `neck_face` | 16 | none | 58, 136, -185 | **the standard man**: upright, a fist at the hip; the starter's default; the most hair joints (with 23) |
| 6 | 73 + 23 | `neck_face` | 11 | none | 39, 118, -223 | composed, arms near the body, a lower camera |
| 7 | 73 + 28 | `neck_face` | 2 | cape 9 | 60, 138, -212 | a hand on the hip, the arm out |
| 8 | 80 + 20 | `neck_face` | 2 | cape 9, collar 3 | 54, 138, -277 | arms low, far camera |
| 9 | 93 + 35 | `face` | 5 | collar 3 | 54, 138, -236 | a GX body: an arm bent across the chest |
| 10 | 86 + 24 | `face` | 4 | skirt 12, collar 3 | 44, 137, -230 | arms down |
| 11 | 65 + 30 | `face` | 4 | collar 2 | 47, 125, -226 | arms down, a lower camera |
| 12 | 79 + 34 | `face` | 4 | collar 2 | 66, 130, -275 | a small, far figure |
| 13 | 92 + 23 | `face` | 3 | skirt 12, collar 2 | 40, 136, -207 | wide stance, a hand on the hip; binds its right side mirrored |
| 14 | 110 + 33 | `face` | 4 | skirt 12, collar 6 | 36, 128, -192 | a close camera, a hand on the hip; the most joints of any donor |
| 15 | 65 + 36 | `face` | 4 | skirt 2 | 41, 137, -218 | arms at the sides |
| 16 | 71 + 35 | `face` | 1 | collar 2 | 57, 138, -226 | an arm out to the side holding the disk; binds its right side mirrored |
| 17 | 67 + 34 | `face` | 2 | collar 3 | 44, 133, -239 | arms at the sides, the head tilted |
| 18 | 99 + 31 | `face` | 8 | cape 1, collar 8 | 33, 123, -206 | low hips (104), a close camera, one arm bent |
| 19 | 87 + 24 | `face` | 8 | collar 2 | 48, 125, -231 | **a woman**, hands at her sides |
| 20 | 58 + 45 | `face` | 1 | none | 66, 129, -346 | **a child** (the twins): hips at 90. Not for adult parts: use `head=` on 5 |
| 21 | 59 + 45 | `face` | 2 | none | 66, 129, -346 | **a child** (the twins): hips at 90. Not for adult parts: use `head=` on 5 |
| 22 | 64 + 31 | `face` | 2 | collar 5 | 51, 137, -261 | a hand on the hip, the head tilted |
| 23 | 75 + 30 | `face` | 16 | none | 60, 139, -206 | **a woman**, a fist at her chest |
| 24 | 68 + 34 | `neck_face` | 1 | none | 60, 138, -201 | a hand on the hip, a close camera |

How to choose: **the stance first** (what the arms do in every cut-in; compare the pictures with
`task models:preview -- PART.glb --donor N`), then **the camera** (a donor with a far camera frames a tall figure more loosely, a
close one cuts a tall head off sooner: the `fit` check uses the donor's own camera), then **the joints** (a donor with hair, cape,
skirt or collar joints of its own has the game's keys for them; the others have the avatar master's keys and the baked swing; np005 has no
cape, skirt or collar joints, so its parts for them are all new ones).
Men's and women's parts both fit every donor; a woman's cut-in motions come from 3, 19 or 23. On a donor whose head joint is `face` (the table)
the rig has `face`, not `neck_face`: weight head pieces to `face`. (The figure builder renames a weight to the head joint the donor has, which is how
the game's own parts go on either kind.) That donor's own face layout is replaced in a figure by the parts' face joints, so don't weight to its
`lip_`, `mayu` or eye joints. Facts measured on the game's files (2026-11-28).

## The figure line

`engine/added/npcs/` holds each character's `figure` (one line) and `body` (the donor). `task models:install` edits
the line for you, but you can write it by hand:

```text
avatar:PART,PART,…,OPTION=…,…
```

**Parts.** A game part (`mh081`, `mf041`, `mb012`, `gl002`), optionally with a texture (`mb012+mb0121`) or a tint (`mh081~b8b0cc`),
or one of yours (`own:dartz_hair`). A figure wears one hair, one face and one outfit, and **any number of accessories and
glasses** (`gl002,ma205,own:sample_glasses`). A face of yours is the part named `face` or ending `_face` (`own:dartz_face`).

**Finding the game's parts by name.** `python3 tools/re/avatar-catalogue.py` lists every avatar item of the game with the
name players see in Avatar Settings and its files (`--grep "dark signer"`, `--category 6` for clothes, `--tsv`). For example
"Security Uniform" is `mb028`, "Academy: Yellow" is `mb008+mb0081`, "Dark Signer" eyes are `mf060` (with a mouth: `mf061`,
`mf062`), the women's "Dark Signer" outfit is `fb035`, "Yliaster" is `gl302`, "Vampire" is `fb201`, "Western" is `mb031`,
"Anubis" is `mh207`, and the GX disks are `dd004+dd0044` (red) to `dd0046` (yellow). Several characters already wear these;
check the list before modelling something the game has.

| Option | Meaning |
| --- | --- |
| `scale=1.0` | Height, as a multiple of 172 units: 0.6 to 1.3. Keep 1.0 ([the standard](standard.md)); the cameras follow above 1 |
| `width=1.0` | Build (width and depth): 0.7 to 1.4. Keep 1.0 for a character with its own meshes |
| `head=1.3` | The head against the body, 0.8 to 1.6. With `scale=0.78,head=1.3` an adult body reads as a child (Noah, Weevil) |
| `disk=dd004+dd0043` | The duel disk: a game disk part with its texture, or `own:NAME` |
| `hands=own:doll` | The janken hands (fist, scissors, open): a part's six `opt1N_goo/choki/par_L/R` meshes in place of the donor's, which carry the donor's cuffs. `hands=mb101` takes a game part's bare hands. Every character now stands on [the doll](../custom-npcs.md#the-doll) with its own hands |
| `skin=0\|1\|2` | Skin tone: default, pale, tan |
| `eyes=me0300` | The eyes' texture |
| `faces=pose` | An own face's duel faces pose its joints even where it has expression textures |
| `portrait=close` | [Portrait and duel faces](#portraits-and-duel-faces) framed as the game's own |
| `motion=a\|b\|bake\|none` | Cape, skirt, collar and hair motion: the game's keys plus the baked swing where the game has none (`a`, the default), the baked swing everywhere (`bake`), or none |
| `set=dartz` | A whole character set of player items ([below](#player-items-and-character-sets)) |

**Donors** (`"body": N`) set the stance, the cut-in motions, the camera and the proportions: [which donor](#which-donor) has the table, and
`task models:starter -- --donor N` (or `task models:new -- --npc NAME`) the Blender file for any of them.

## Player items and character sets

Any piece can become a player item: listed in Avatar Settings, worn, saved, shown in cut-ins, and sold in the shop or
given to everyone. Run `task models:install -- PART.glb --item hair|clothes|disk --item-name "..."` (`--kind 2` for
women's, `--sub 1` to give it to everyone instead of selling it for 100 BP).

Room for new items in each category (men's / women's):

| Category | New items |
| --- | --- |
| Front hair | 65 / 64 |
| Back hair | 32 / 33 |
| Eyes | 39 / 40 |
| Mouth | 21 / 22 |
| Face accessory | 32 / 32 |
| Glasses | 32 / 33 |
| Clothes | 64 / 64 |
| Duel disks | 148, shared |

A server holds about 250 new items in all.

Rules that only apply to items:

- **Hair colour is a multiply.** The player's Hair Colour setting multiplies the texture, so **paint item hair near
  white** with its shading in grey. A dark texture always shows nearly black.
- **Skin is a multiply too.** A face texture comes in three skin tones (`NAME0.png`, `NAME1.png`, `NAME2.png`), and it
  also colours the body's skin.
- **Back hair, eyes and mouth items are whole meshes.** A back-hair item is a complete hair (front and back) worn with
  any front choice. An eyes or mouth item is a complete face worn with any other choice.
- **Name the texture the mesh really uses.** A model naming a missing texture stalls the game's loading screen. The tools
  keep the names right if you use them.

**Character sets** (`character_sets` in `engine/added/avatar-items.json`) describe a character's whole look once: face,
hair, back hair, eyes, mouth, accessory, glasses, clothes, disk. The same entry becomes player items ("Dartz Hair",
"Dartz Clothes"…) and the NPC's figure (`avatar:set=dartz`), accessory and glasses included. Details: [character sets](../avatar-items.md#character-sets).

## Portraits and duel faces

Without art of their own, the portrait and faces are rendered from the 3D figure, with outlines and the arms relaxed. A game
face is swapped for its smiling, angry, shocked and closed siblings; **a face of yours keeps itself** and wears its expression
textures, or has its joints posed ([faces](faces.md#expressions)).
**Hand-drawn art replaces them** under the same file names, NN being the character's slot:

| File | Size | What |
| --- | --- | --- |
| `npcsel0NN.png` | 512×512, transparent | Kaiba Corporation's portrait: a bust, cut at the chest. The screen's script can load it, but the 3D model stands there; not seen shown live (2026-12-23) |
| `np0NNf0.png` to `f4.png` | 128×128 | The duel faces: 0 neutral, 1 confident smile, 2 angry, 3 shocked or hurt, 4 eyes closed (smug or laughing). Same tight head-and-shoulders framing in all five, on a gradient |

**Put `portrait=close` in the figure line** for a finished character: it frames the rendered pictures as the game frames its own
(twelve of its faces and eight of its portraits read against a ruler, 2026-12-23; asked for by the owner; Dartz has it, the
placeholders not yet):

| | The game's own | Without it | `portrait=close` (Dartz) |
| --- | --- | --- | --- |
| Angle | three quarters to the picture's left, towards the player (Jack's and Kaiba's portraits nearly front) | from the front | turned 33 degrees the same way |
| Duel face: height of the eyes, of 128 px | 52 to 66 | 62 | 62 |
| Duel face: height of the chin | 95 to 115 | 86 | 107 |
| Duel face: the hair | cut off at the top | all of it, with room round it | cut off at the top |
| Duel face: background | wine red to orange | dusk blue | wine red to orange |
| Portrait: rows drawn, of 512 | 47 to 431, cut flat at the chest or waist | 84 to the bottom | 47 to 431 |
| Portrait: height of the eyes | 128 to 238 | 192 | 175 |

The numbers are `CLOSE_FACE` and `CLOSE_PORTRAIT` in `crates/yo3-data/src/figure.rs`; the window was set on Dartz's
head and fits the women's base as it is. A tall hat makes the portrait's window grow until it fits (`close_portrait`: a straw hat's crown was cut
flat); hair that only touches the edge keeps the usual one, and the duel faces always cut the top. A child's
bigger head gets the same (measured in the pose the portrait shows: a man's file rests 10 units lower than he stands).

Run `cargo run -p yo3-data --example figure_portraits` to render the current ones for comparison. Details:
[Art](../custom-npcs.md#art).
