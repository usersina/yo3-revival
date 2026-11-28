# Designer's guide: 3D characters and avatar items

This guide is for the artist who makes the game's 3D characters and wearable items look like the anime. It covers what
you can make, the tools, the rules your files must follow, and what to deliver. You don't need to read code. The
developer references it links to hold the details.

**Contents**

- [Designer's guide: 3D characters and avatar items](#designers-guide-3d-characters-and-avatar-items)
  - [What you are making](#what-you-are-making)
  - [How the game builds a character](#how-the-game-builds-a-character)
  - [Setting up](#setting-up)
  - [The loop: from Blender to the game](#the-loop-from-blender-to-the-game)
  - [Modelling rules](#modelling-rules)
  - [Recipes by kind of piece](#recipes-by-kind-of-piece)
  - [A character's figure line](#a-characters-figure-line)
  - [Player items and character sets](#player-items-and-character-sets)
  - [Portraits and duel faces](#portraits-and-duel-faces)
  - [What isn't possible yet](#what-isnt-possible-yet)
  - [Delivery checklist](#delivery-checklist)

## What you are making

*Yu-Gi-Oh! ONLINE 3* is a retired Konami PC game that this project brings back on a private server. The project adds 34
anime and movie characters as opponents at Kaiba Corporation (Dartz, Rafael, Valon, Yubel, the Dark Signers, Paradox…:
the list is `engine/added/npcs.json`, slots 25 to 58). The game shows each in three places:

1. **the opponent picker**: the head and chest through a fixed camera, the standing pose looping;
2. **the talk scene**: the same body, larger;
3. **the duel cut-ins**: short animated shots when the character draws, summons, attacks, takes damage or ends the turn.

Each also has a **portrait** and five **duel faces** (2D pictures).

Today each body is assembled from the game's own player avatar parts plus a few pieces of ours. They are recognisable
but not anime-accurate. Your job is to make them accurate: hair, faces, outfits, capes, robes, duel disks and builds.

Anything you make can also become an **item players wear** (a hair, an outfit, a disk), bought in the game's shop or
given to everyone. The same file serves both.

The per-character review (what is wrong with each body today and what it must have) is a separate brief that comes
with this guide.

## How the game builds a character

You don't make a whole game model. The game's models carry a skeleton and **53 animations** the game plays by number,
and making those is out of scope. Instead:

- A character stands on a **donor**: one of the game's 25 NPC bodies. It lends its skeleton, its 53 animations, its
  cameras and its stance. Most men use body 5 and most women body 3.
- The donor's own head and clothes are removed and the character **wears parts**:
  - the game's avatar parts (hair `mh…`/`fh…`, faces `mf…`/`ff…`, clothes `mb…`/`fb…`, accessories, glasses, disks);
  - **your parts**, made in Blender, which we call own parts (`own:NAME`).
- Parts are **skinned** to the donor's joints by name, so they move with the animations. Hair, capes, skirts and collars
  have extra joint chains. Their motion comes from the game's player animations, and a **baked follow-through** adds
  swing in every cut-in.
- A text line in `engine/added/npcs.json`, the **figure**, lists what the character wears plus height, build, colours
  and duel disk. For example:

  ```text
  avatar:own:dartz_hair,own:dartz_cape,mf041,mb012,disk=dd004+dd0043,scale=1.12,width=0.95
  ```

- The player's launcher builds the final model on their machine from their own game files. That is why no game file is
  ever in the repository, and why **everything you deliver must be your own original work**.

## Setting up

You need:

- **Blender 4.2 or newer** on your PATH (tested with 5.3).
- **Python 3.10 or newer**, with Pillow (`pip install pillow`).
- **The Rust toolchain** ([rustup.rs](https://rustup.rs)). The preview renders with the project's own renderer.
- **Task** ([taskfile.dev](https://taskfile.dev); on some systems the command is `go-task`): it runs the commands below.
- **The game installed.** Its folder comes from `--game-dir`, `$YO3_GAME_DIR`, or the Wine default
  `~/.wine/drive_c/Program Files (x86)/Konami/Yu-Gi-Oh! ONLINE 3`.
- **The repository**, branch `feat/npc-3d` until this work is merged into `main`. Run `engine/fetch.sh` once.

Everything generated from the game's files lands in `logs/models/`, which git ignores. Never commit it.

## The loop: from Blender to the game

Five commands. Only the last step touches the game itself.

| Step | Command | What it does |
| --- | --- | --- |
| 1. Start | `task models:starter` | Writes `logs/models/starter/yo3-starter-np005.blend`, the file to model in |
| 2. Export | `task models:export -- FILE.blend --collection hair --out hair.glb` | Exports one collection (`hair`, `outfit`, `cape`, `accessory`, `disk`) with the rig |
| 3. Check | `task models:check -- hair.glb [--scale 1.1] [--item]` | One PASS, WARN or FAIL line per rule, each with how to fix it |
| 4. Look | `task models:preview -- hair.glb --npc Dartz` | One picture sheet, in about 8 seconds, without the game running |
| 5. Install | `task models:install -- hair.glb --npc Dartz`, or `--item hair --item-name "Dartz's Hair"` | Puts the piece on the character, or makes it a player item |

**The starter file** (step 1) holds:

- the **rig**: 100 bones named like the game's joints, including the cape, skirt, collar and hair chains;
- `REF_body` and `REF_face`: the game's own body and face in the bind pose, locked, for scale;
- height marks: neck 153, crown 171, full height 172;
- `REF_picker_camera`: the picker's real camera. Press Numpad 0: what fits the frame fits the game;
- the collections `hair`, `outfit`, `cape`, `accessory` and `disk`;
- materials wired to 256×256 images;
- a `README_YO3` text, and an `export_part.py` script you can run from Blender's Text editor instead of step 2.

**The check** (step 3) tests:

- bones, and every weighted vertex group against the rig;
- weights: at most 4 a vertex, summing to 1;
- textures: PNG, a power of two, 256 at most;
- material name prefixes;
- polygons against the game's own parts of that kind;
- fit in the picker at the given height;
- faces pointing inwards;
- UVs;
- joints that never move.

Fix every FAIL. Read every WARN.

**The preview sheet** (step 4) shows your piece on the character:

- the picker through its real camera;
- front, left and back views;
- four duel cut-in poses (draw, summon, attack, damage);
- the portrait and five faces;
- animated GIFs of two cut-ins;
- the check's warnings.

It goes in `logs/models/preview/NAME/`.

Options:

- `--slot hair|outfit|cape|accessory|disk` says which piece yours replaces; `--mode add` keeps the old one too.
- `--figure "avatar:..."` previews on any figure.
- `--scale` and `--tint RRGGBB` change the height and the hair colour.
- `--sets` picks other cut-ins.

**See it in the real game** (optional, after step 5): rebuild, then start a test server and the headless client.

```bash
env -u YO3_VERSION cargo build --release -p yo3-server -p yo3-launcher -p yo3-engine && env -u YO3_VERSION tools/mod/build.sh
task dev:server
```

Then follow the "Live check" recipe in [the designer's tools](custom-npcs.md#the-designers-tools). A developer usually
does this step.

## Modelling rules

**Pose and axes.**

- Model on the rig in its **bind pose**: a T-pose 172 units tall, feet on the ground.
- In Blender's front view the figure faces you, and **+x is the figure's left**.
- Don't move or rename bones. The converter refuses a bone that moved more than 0.75 units, and names the bone you
  probably meant.

**Weights.**

- Vertex groups are named for the rig's bones.
- Each vertex's weights sum to 1. The converter keeps the 4 largest.
- A rigid piece is one group at 1.
- Head pieces go on `neck_face`.
- Body pieces go on `under` (hips), `upper_01`, `upper_02` (chest), `neck`, `L_arm_01`/`02`, `L_hand`,
  `L_leg_01`/`03`, `L_foot_01`, and the `R_` mirrors.

**Textures: the most important rule.**

- **The game draws characters without lighting.** All the shading you want seen must be **painted into the texture**:
  cel tones, line strokes, highlights. A plain colour looks flat in the game.
- PNG, a power of two each way, **256×256 at most**, one per material.
- Accessories in the game are tiny: 8×8 to 32×32.
- Alpha below 0.5 is cut out.

**Materials.** Name each by its kind, because the game picks the kind from the name's start:

- `hair…`;
- `body…` for clothes and skin;
- `accessory…`;
- `ddisk…` for a duel disk;
- `eye…`, `flesh…` or `glass…` for those parts.

Add `ALPHA_` in front for blending. Keep one or two materials per piece.

**Faces and polygons.**

- The game hides back faces: normals must point outwards. Overlays > Face Orientation should show blue outside.
- A one-sided shell, like hair, needs its outside facing out.
- Keep near the game's own budgets, in triangles:

  | Kind | Triangles |
  | --- | --- |
  | Hair | 300–3,100 |
  | Clothes | 5,000–7,800 |
  | Accessories | up to 1,500 |
  | Disks | about 1,000–1,300 |
  | Faces | 600–1,050 |

  The format's hard limit is about 21,000 triangles a mesh.

**Height and the camera.**

- The picker's camera frames a 172-unit figure, and it follows a taller figure (`scale=` above 1, up to 1.3).
- The tallest point still has to fit. The check's *fit* line says where your piece sits in the frame.
- Spiky hair and hats are the usual culprits.

## Recipes by kind of piece

Every worked example is a Blender script in `tools/models/`, which builds the piece from code. Read them for the
weighting.

| Piece | Weight to | Notes | Example |
| --- | --- | --- | --- |
| **Hair that swings** | crown and fringe on `neck_face`; the back down `hair02`, `hair03`, `hair4`; side locks down `hair_L11`, `hair_L12`, `hair_L1rim` (and `hair_R…`) | The game keys those joints, so the hair moves with the head. A lock swings about the last joint it is weighted to. For a player item, paint it near **white** (see [items](#player-items-and-character-sets)) | `dartz-hair.blender.py` |
| **Cape** | top edge `mant_root`; the middle down `mantC_1`, `mantC_2`; each side down `mantL_01`–`03` and `mantR_01`–`03` | Two-sided cloth. Swing is baked in every cut-in, but nothing collides, so the cape can pass through the body; keep it away from the arms | `dartz-cape.blender.py` |
| **Long robe, skirt** | the six skirt anchors `skirt_L1_01`/`02`, `skirt_L2…`, `skirt_L3_01` and the right side's, by angle round the body, then down each chain by height | Swings below the hips. The legs inside stay visible if the trousers are lighter than the robe | `robe-skirt.blender.py` |
| **High collar** | from `neck` at the base to `eri_L` (figure's left) and `eri_R` at the top | The rig has no left rim joint | `high-collar.blender.py` |
| **Outfit (body clothes)** | the body joints above | Replaces the game's clothes part. One mesh: jacket, trousers and boots together, like the game's `mb…` parts | — |
| **Face** | `neck_face` | A whole face with its eyes and mouth. The duel faces use five expressions (see [portraits](#portraits-and-duel-faces)); design for them | — |
| **Accessory** | `neck_face` (masks, glasses) or a body joint | Small. A player item's accessory texture is 8×8 to 32×32 | — |
| **Duel disk** | the disk joints `disc_root` and the arc joints | The converter gives it a `duel_disc_NAME` frame. The arcs keep the game's motion: a disk can't add moving parts of its own | — |

The shared helper `blender_part.py` builds a mesh from game coordinates, weights chains and paints a texture.
`build-parts.sh` (`task models:parts`) rebuilds the committed examples.

## A character's figure line

`engine/added/npcs.json` holds each character's `figure` (one line) and `body` (the donor). `task models:install` edits
the line for you, but you can write it by hand:

```text
avatar:PART,PART,…,OPTION=…,…
```

**Parts.** A game part (`mh081`, `mf041`, `mb012`), optionally with a texture (`mb012+mb0121`) or a tint (`mh081~b8b0cc`),
or one of yours (`own:dartz_hair`).

| Option | Meaning |
| --- | --- |
| `scale=1.12` | Height, as a multiple of 172 units: 0.6 to 1.3. The cameras follow above 1 |
| `width=0.95` | Build (width and depth): 0.7 to 1.4 |
| `head=1.3` | The head against the body, 0.8 to 1.6. With `scale=0.78,head=1.3` an adult body reads as a child (Noah, Weevil) |
| `disk=dd004+dd0043` | The duel disk: a game disk part with its texture, or `own:NAME` |
| `skin=0\|1\|2` | Skin tone: default, pale, tan |
| `eyes=me0300` | The eyes' texture |
| `motion=a\|b\|bake\|none` | Cape, skirt, collar and hair motion: the game's keys plus the baked swing where the game has none (`a`, the default), the baked swing everywhere (`bake`), or none |
| `set=dartz` | A whole character set of player items ([below](#player-items-and-character-sets)) |

**Donors** (`"body": N`) set the stance, the cut-in motions and the proportions:

| Donor | What it brings |
| --- | --- |
| 5 | Standard upright man. Use it for most men |
| 3 | A woman |
| 9–16 (the GX bodies) | Other stances and their own disks |
| 17 and 22 | Tilt the head |
| 20 and 21 (the children) | **Don't use them for adult parts.** Use `head=` on body 5 instead |

The full table is in [Bodies: donors](custom-npcs.md#a-body-of-avatar-parts).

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
"Dartz Clothes"…) and the NPC's figure (`avatar:set=dartz`). Details: [character sets](avatar-items.md#character-sets).

## Portraits and duel faces

Without art of their own, the portrait and faces are rendered from the 3D figure, with outlines and the arms relaxed.
**Hand-drawn art replaces them** under the same file names, NN being the character's slot:

| File | Size | What |
| --- | --- | --- |
| `npcsel0NN.png` | 512×512, transparent | The picker's portrait: a bust in the lower two thirds, cut at the chest |
| `np0NNf0.png` to `f4.png` | 128×128 | The duel faces: 0 neutral, 1 confident smile, 2 angry, 3 shocked or hurt, 4 eyes closed (smug or laughing). Same tight head-and-shoulders framing in all five, on a gradient |

Run `cargo run -p yo3-data --example figure_portraits` to render the current ones for comparison. Details:
[Art](custom-npcs.md#art).

## What isn't possible yet

Tell us before planning around any of these:

- **Animations of your own.** The motion is the game's 53 sets plus the baked swing. Hand-keyed animation isn't supported.
- **New bones.** Weight only to the rig's bones.
- **Other donors' rigs.** The rig is body 5's. Other donors' face and hair joints differ, and their skirt joints keep the
  donor's own keys.
- **Collisions.** A cape or robe can pass through the body.
- **Textures above 256.**
- **Disks with moving parts of their own.**
- **Per-pair items.** A front hair can't have its own version for each back hair, and an eyes item and a mouth item worn
  together show the mouth item's face.
- **Accessories and glasses in an NPC figure.** They work as player items but aren't parts of a figure.

## Delivery checklist

For each piece:

1. [ ] A `.blend` made from the starter file, and its exported `.glb`.
2. [ ] `task models:check` shows no FAIL. Each WARN is explained or accepted.
3. [ ] `task models:preview` sheet attached, looked at: the picker, the turnaround, the four cut-ins and the faces.
4. [ ] Textures painted for no lighting, 256×256 at most, named by kind. Item hair painted near white.
5. [ ] All original work: no game textures or meshes copied.
6. [ ] For a character, the figure line you propose (parts, height, width, head, disk, donor). For an item, its
   category, name, men's or women's, and whether it is sold or given.
7. [ ] Optional: the portrait and the five faces as drawings, at the sizes above.

The developer references, for anything this guide leaves out:

- [Custom NPCs](custom-npcs.md): bodies, avatar parts, a model from Blender, the designer's tools.
- [Avatar items](avatar-items.md): categories, room, character sets, items from Blender.
- [Client internals](client-internals.md#3d-models-mdl): the model format.
