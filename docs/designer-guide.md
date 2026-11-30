# Designer's guide: 3D characters and avatar items

This guide is for the artist who makes the game's 3D characters and wearable items look like the anime. It covers what
you can make, the tools, the rules your files must follow, and what to deliver. You don't need to read code. The
developer references it links to hold the details.

**Start here**

1. **Set up once** ([Setting up](#setting-up)): Blender, Python with Pillow, Rust, Task, the game installed, this
   repository on `main` with `engine/fetch.sh` run once.
2. **Look at a real character first.** The game's own Pegasus, sorted into a character file, in the game view:

   ```bash
   task models:new -- --npc Alister --game 5 --out logs/models/try/pegasus.blend
   task models:open -- logs/models/try/pegasus.blend
   ```

   Switch between Picker and Cut-in, play the sets, flip the faces, press Paint face to see how a face picture is laid out.
   It is a sandbox: the game's meshes in it are never installed.
3. **Start your character:** `task models:new -- --npc NAME` (from the doll; or `--from your.blend`, or `--game N` to build
   over a game body). It opens with every rule passing ([Start a character](#start-a-character)).
4. **Work only in Blender, in the YO3 panel** ([The game view](#the-game-view-work-in-blender-see-the-game)): model each
   piece in its collection, paint the face with Paint face, look at it in Picker and Cut-in, press Check until no FAIL.
5. **Compare with game, then Export to game**, and send what the [delivery checklist](#delivery-checklist) asks for.

The rest of this guide is the detail behind those steps.

**Contents**

- [Designer's guide: 3D characters and avatar items](#designers-guide-3d-characters-and-avatar-items)
  - [What you are making](#what-you-are-making)
  - [How the game builds a character](#how-the-game-builds-a-character)
  - [Setting up](#setting-up)
  - [The character file](#the-character-file): start a character, the rules, how to build a face, see it move, study the game's own, make it
  - [The loop: from Blender to the game](#the-loop-from-blender-to-the-game)
  - [Modelling rules](#modelling-rules)
  - [Recipes by kind of piece](#recipes-by-kind-of-piece)
  - [Bones and animation of your own](#bones-and-animation-of-your-own)
  - [Which donor](#which-donor)
  - [Faces that move](#faces-that-move)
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
- **The repository**, branch `main`. Run `engine/fetch.sh` once.

Everything generated from the game's files lands in `logs/models/`, which git ignores. Never commit it.

## The character file

A character is **one Blender file**, and that file is the source of truth. It holds every piece the game asks for, each in
its place and named as the rules below say, and it says which character it is. One command makes the character from it:

```bash
task models:character -- dartz.blend
```

That command **never changes your design**. It checks the file, exports each piece as it is, checks each piece again,
installs them and renders the preview sheet. A file that breaks a rule stops it, with the fix to make in Blender. Run
the same check inside Blender at any time: Text editor, `yo3_check.py`, Run Script. Its lines are the command's.

Follow every rule here and a character works whatever the model: sculpted, bought, converted or built by script. Each
rule exists because breaking it broke a character in the game.

### The game view: work in Blender, see the game

All the work happens in Blender, looking at the character exactly as the game will show it. Open the file with:

```bash
task models:open -- logs/models/characters/Dartz/dartz.blend
```

The **YO3** tab in the 3D view's sidebar (N) has everything:

| In the panel | What it shows or does |
| --- | --- |
| **Model** | the bind pose at the rig's own size, with the references (`REF_*`): for modelling |
| **Picker** | animation set 46 through its own camera, at the character's height and build: what the NPC picker and the talk show |
| **Cut-in**, Set, Frame | any of the 53 sets at any frame through its cut-in camera; Space plays it, with the hands switching as in the game |
| **Face** | neutral, smile, angry, shocked, closed: the duel faces, on the model |
| **Paint face** (brush) | the chosen face picture flat in an image editor beside the 3D view, with the mesh's UV lines over it, in paint mode. Paint in 2D or on the model; every stroke shows on the model as the game draws it |
| **Check** | the character file's rules (the same as the export's) |
| **Compare with game** | proof: the picker and four cut-ins rendered here and by the launcher's renderer from the exported parts, side by side with the difference (image `YO3 match`) |
| **Export to game** | saves (painted pictures included) and runs `task models:character`: check, export, install, preview and the comparison |

What the game view does is what the game does: no lighting, each picture as painted (the one wired to Base Color, filtered
as the client filters it), back faces dropped, the figure `yo3_scale` tall and `yo3_scale × yo3_width` across, and the
picker's and cut-ins' cameras taken out as far for a figure taller than 1.0. In the game views Blender's helpers (bones,
cameras, empties) are hidden: the 3D view shows the game's frame and nothing else. Nothing in the panel changes the design.
Save in any view: the file is written as designed (the Model view's size, bind pose, neutral face and every janken hand), and
the view you were in stays on screen. Check and the export read the design the same way, even from a file saved in a game
view before this (one saved in the Picker view had made Dartz twice as tall in the game, 2026-11-30).

**The comparison is the guarantee.** `task models:match -- FILE.blend` (and every export) renders the same shots both ways
and fails when more than 2% of the figure differs. Dartz's file matches to within 0.4% (edge smoothing) at width 1.0. One
thing can't be previewed exactly: a `yo3_width` other than 1.0 (the game widens the skeleton before posing it, Blender the
posed figure), which moves a disk or a cuff by a few pixels in some poses. The check warns about it: model the build in the
mesh and keep the width at 1.0.

The file keeps a loader for the panel (`yo3_game_view.py`): with Python scripts allowed (Preferences > Save & Load > Auto
Run Python Scripts) the panel comes back when the file opens; otherwise `task models:open`, or Text editor >
`yo3_game_view.py` > Run Script.

### Start a character

One command makes the character's file, ready to model in:

```bash
task models:new -- --npc Rafael                      # starts from the doll
task models:new -- --npc Dartz --from old/dartz.blend   # starts from an earlier model of yours
task models:new -- --npc Alister --game 5 --out logs/models/try/pegasus.blend   # starts from the game's own Pegasus
```

Any of the three opens straight into the [game view](#the-game-view-work-in-blender-see-the-game) and already looks in
Blender exactly as it will in the game: `task models:match` proves each (the doll as Sartorius, the game's Pegasus as Alister
and body 3 as Ishizu Ishtar: every shot within 1.2%, 2026-11-29).

**Starting from one of the game's 25 characters** (`--game N`, the body's number) is the quickest way to see how a real
character is built and to start your own from it: every mesh lands in the collection of its kind (the head's meshes joined
into one rigged `face`, the hair in `hair`, the body in `outfit`, the six janken hands in `hands`, the disk in `disk`), the
materials named for their kind, and it plays, paints, checks and compares like any character file. Those meshes are
Konami's: each carries the object property `yo3_game`, a rule one of them breaks is only a warning ("the game's own mesh"),
and **the export installs nothing until every one is replaced by your own** (`task models:character` names the ones left).
`--game` sets the file's body: the character's `body` in engine/added/npcs.json must be the same for the export and the
comparison. `--out` writes the file anywhere (a scratch place to try things) instead of `logs/models/characters/NAME/`.

Every file also carries **the body's duel disk and cards** as references (`REF_*`, `yo3_prop`): the game puts them in every
figure's hands, so the game view shows them, switching as the sets do; the disk (with the cards it holds) steps aside when the
file has a disk of its own, as the game takes it away. `task models:open` adds them to a file made before they came with it.

It writes `logs/models/characters/NAME/NAME.blend`, a copy of the starter for the character's body with everything in
place:

- the scene properties filled in from the character's entry (name, prefix, body, height, build);
- **the doll** in `outfit` and its six janken hands in `hands` (or, with `--from`, your earlier model's pieces, materials,
  pictures and expression pictures, moved onto this file's rig). It passes every rule from the start;
- the game's 53 animations, cut-in cameras and the hands' visibility ([see it move](#see-it-move));
- the game's body, face and six hands as references (`REF_*`; the hands follow the hand bones as the rig moves);
- the 3D views set as the game draws: flat, textured, no lighting;
- the texts `yo3_check.py` (the rules), `yo3_motion.py` (plays a set) and `yo3_helpers.py`.

**Work in that file**, and only there: replace the doll piece by piece (model the outfit over its body, the hands over its
hands), paint, play the sets, run the check. Never move, rename or apply transforms to `rig`, never delete the `REF_*`
objects (they are never exported). When it's ready, `task models:character -- logs/models/characters/NAME/NAME.blend`
puts it in the game.

The file holds the game's skeleton and reference meshes, made from your game install, so it stays out of git (`logs/` is
ignored): **keep your own backups** of it. What goes into the repository is what `task models:character` makes from it.
`task models:new` refuses to replace an existing file (`--force` does).

### Say which character it is

Scene > Custom Properties:

| Property | Required | What it is |
| --- | --- | --- |
| `yo3_npc` | yes | The character's name in `engine/added/npcs.json`: `Dartz` |
| `yo3_prefix` | yes | The pieces' names: `dz` makes `own:dz_hair`, `own:dz_outfit`... Lowercase letters, digits and `_`, at most 9 |
| `yo3_donor` | yes | The game body it stands on: the starter sets it. [Which donor](#which-donor) |
| `yo3_scale` | no | Height against the donor, 0.6 to 1.3. Absent: the character keeps its current height |
| `yo3_width` | no | Build, 0.7 to 1.4. Absent: kept |

### One collection per kind of piece

The game puts a character together from separate pieces it knows by kind, so each piece goes in the collection of its
kind. Nothing else may sit in a part collection; references are named `REF_*`.

| Collection | Holds | Becomes | Material names start |
| --- | --- | --- | --- |
| `face` | the head's skin: one mesh | `own:PREFIX_face` | `flesh` or `eye` |
| `hair` | the hair | `own:PREFIX_hair` | `hair` |
| `outfit` | the body and its clothes, **without hands** | `own:PREFIX_outfit` | `body` |
| `cape` | a cape (optional) | `own:PREFIX_cape` | `body` |
| `accessory` | jewellery, glasses, ornaments (optional, any number) | `own:PREFIX_acc` | `accessory` or `glass` |
| `disk` | the duel disk (optional) | `own:PREFIX_disk` | `ddisk` |
| `hands` | **the six janken hands**, below | `own:PREFIX_hands` | `body` or `flesh` |

Every mesh: an Armature modifier on `rig`, vertex groups named for its bones (at most 4 a vertex, summing to 1), a UV
map, and its picture in an **Image Texture wired to Principled BSDF > Base Color**. That is the one picture the exporter
writes: a look wired to Emission (common in unlit review scenes) exports as nothing.

### The body ends at the wrists

The game's bodies have no hands. **Its hands are six separate meshes** the animations show and hide frame by frame (a
fist, scissors, an open hand, each side), and the cards in hand are placed for them. A body with hands of its own shows
two pairs.

- End both sleeves at the wrist: `REF_wrist_L` and `REF_wrist_R`, x = ±64.5. Nothing of the outfit above the hips may
  reach more than 2 units further (a bare forearm may overlap the hand's base, which begins at 63.8: the doll's ends at 66).
- **Close each sleeve's end** when it is wider than the hand's base (7 units either way): model the cuff's end face, or
  its inside, in the cloth's colours. An open wide end shows the sleeve's hollow inside around the hand. A bare wrist's
  ring is covered by the hand. A wide cuff is fine; the hand comes out of its middle.
- **Keep the arms on the game's arm line**: every slice of the arm, from the shoulder out to the cuff, centred 139.8 high and
  1.5 deep, as `REF_body`'s and the janken hands are. The check measures each 4-unit slice and fails one more than 1.5
  off. A forearm that sagged 4 units brought the cuff round the hand off-centre, the hand poking out of its rim.

### The body is weighted as the game weights its own

The game moves an arm by its shoulder, upper arm and forearm joints, and keeps the shoulder's shape with a joint of its
own (`shoulder_exp`). Weights automatic tools give, or a model brings from elsewhere, put the shoulder's top on the neck
and the cuff on the hand: a raised arm then stretched into a tube and the cuff twisted with every gesture.

| Region (the left side; the right mirrors it on `R_`) | Joints |
| --- | --- |
| Chest's middle (\|x\| under 11) | `upper_01`, `upper_02` only: never an arm or shoulder joint |
| Shoulder, from the neck out to about 18 units | blends `upper_02` → `L_shoulder` + `L_shoulder_exp` → `L_arm_01` (the game's T-shirt: at 10 units mostly `L_shoulder`, at 13 mostly `L_shoulder_exp`, from 19 on `L_arm_01`). Under the arm the chest's side stays on `upper_02` |
| Upper arm, to the elbow (37.5) | `L_arm_01`, blending into `L_arm_02` over the elbow's 4 units each side |
| Forearm and cuff, to the wrist | `L_arm_02` alone. **Nothing on `L_hand`** |
| Above the shoulders (collar, neck) | `neck`, `neck_face`. **No `neck` or head weight past 16 units out** |
| Hips, legs, feet | `under`, `L_leg_01` (thigh), `L_leg_03` (shin), `L_foot_01` |
| A coat's tails, a robe | the skirt chains: [recipes](#recipes-by-kind-of-piece) |

### The six janken hands

In the `hands` collection, six meshes named exactly as the game names them:

| Mesh | Shape | Side |
| --- | --- | --- |
| `opt11_goo_L`, `opt12_goo_R` | fist | left, right |
| `opt13_choki_L`, `opt14_choki_R` | scissors (two fingers in a V) | left, right |
| `opt15_par_L`, `opt16_par_R` | open hand: straight, fingers together and flat | left, right |

- Model each over the game's own: `REF_opt11_goo_L`... in the starter, at the wrist. Same place, same size (about 15 long
  and 10 across), same pose: the cards are placed for those shapes.
- Each is rigid: one vertex group, `L_hand` (or `R_hand`), weight 1 everywhere.
- Paint them in the face's skin, with the face's two tones. About 300 to 450 triangles each.

### The face

The game turns the eyes and blinks the lids in its cut-ins. **A face with its eyes and mouth painted on the skin** (the
anime look) must move with the head alone, all on `neck_face`; weighted to the eye or lid joints, the painted eyes are
dragged into slits. Its expressions come from pictures:

- Pack up to four expression pictures in the file, painted on the face's UVs at its size, as images named `face_smile`,
  `face_angry`, `face_shocked` and `face_closed` (a prefix before `face_` is allowed). The command writes them beside
  the face. A missing one shows the neutral face in its duel faces.
- A face whose eyes and lids are **modelled as pieces of their own**, as the game's are, may use the face joints
  ([Faces that move](#faces-that-move)): mark it with the object property `yo3_face` = `rigged`.

### Textures

The game draws characters **without lighting**: paint the shading in (two hard tones, lines), on Base Color, PNG, a
power of two, 256 (512 for a piece drawn large, 1024 at most). [Modelling rules](#modelling-rules) has the rest.

### See it move

The starter carries the game's motion, made from your own game files: **every one of the donor's 53 animation sets as an
action on `rig`** (the draws, summons, attacks, damage reactions, the picker's standing loop), **each set's cut-in camera**,
and **which janken hand the game shows in each frame**. It is the same motion the game plays, swinging cape, skirt and hair
included, posed to within a thousandth of a unit of the game's own skinning.

- Text editor, `yo3_motion.py`: set `SET` to a set's name or number (`summon_00c`, `attack_00d`, `damage_00b`, `46` for the
  picker) and Run Script. The rig plays it from frame 0, and only the hand shape the game shows at each frame is visible.
- Look through `REF_cutin_camera` (Numpad 0): the frame is the cut-in's. Scrub the timeline.
- `SET = ""` puts the rig back in its bind pose for modelling.
- A file made before this, or one for a character with a cape or long hair of its own:
  `task models:motion -- FILE.blend --npc NAME` adds the character's own motion (its figure at the rig's size).

What to look for in motion, because the check can't see it:

- arms raised and crossed: the shoulder keeps its shape, the sleeve doesn't twist or stretch;
- the hands come out of the middle of the cuffs, in every set;
- the coat's front and back panels: a panel weighted to the thighs stretches in a wide stance. Hang it from `under` and the
  skirt chains;
- cape, hair and skirt clear the body;
- the face whole in every close cut-in.

### How to build a face

The game's faces are simple but **sculpted**: few polygons in flat, angular planes, with the anime look painted on top.
Measured on Yami Yugi's and Pegasus's own heads (`task models:game`):

| | Yami Yugi | Pegasus | What to aim for |
| --- | --- | --- | --- |
| Triangles (face mesh) | 858 | 774 | 600 to 1,000: planes, not a smooth sculpt |
| Nose tip, ahead of the eyes | 2.0 | 1.6 | 1.5 to 2: a sharp wedge (the check warns under 1.3) |
| Front to back (nose to the back of the head) | 17.7 | 17.3 | about 17 |
| Ears, a jaw that turns a corner under them | yes | yes | yes |
| Eyes | openings in the face, a separate `eyes` mesh behind | same | painted on (`neck_face` only) or openings with eye pieces (`yo3_face = rigged`) |

- **Model the big planes, paint the rest.** Nose wedge, brow, cheekbone, jaw corner, chin, ears: modelled, angular. Lips, eyelids,
  wrinkles, cheek folds: not modelled at all (a realistic sculpt reads as clay under anime paint).
- **The profile carries the depth.** A nose that stands out, a chin forward, a jaw corner, an ear, and a skin plane from the nose
  back to the ear. In profile the game's characters show that plane with an ink line along the jaw; long hair must hang
  *behind* it, not over it.
- **Paint flat**: one skin tone, one hard shade (under the jaw, down one side), ink lines along the jaw and nose, the nose a thin
  line, the mouth a short stroke.
- **Put every hard paint edge on a mesh edge, and shape it in the mesh.** The game paints in flat tones, so its hard edges
  (the shade under the jaw, a nose's shaded side) sit on edge loops of the mesh, and the mesh decides their shape. Dartz's
  jaw shade showed notched corners because the edge loop between the face's front and the polygons under the jaw zig-zagged;
  moving that loop's vertices onto one smooth line fixed it with no repainting (2026-11-29). When an edge of the paint looks
  wrong, look at the loop under it before touching the picture.
- **Fix depth freely, width and height carefully.** Pushing a painted face's nose forward or its cheeks back moves vertices
  along the line the front camera looks down: the front and the paint stay exactly as they are. Narrowing or lengthening
  moves the painted features and shade planes too: do that with the paint, not under it.

### Study the game's own characters

The game's 25 characters are the best guide to what works in this game: same skeleton, same cameras, same lighting (none).
Open any of them in Blender, textured and weighted as the game has them, moving with the game's animations:

```bash
task models:game -- --body 5        # Pegasus (Dartz's body); --body 0 Yami Yugi, ... 0 to 24; or --npc NAME for a character's body
```

It writes `logs/models/game/npNNN.blend` from your game install. It holds Konami's meshes and pictures, so **it stays on your
machine**: never commit or share it, and copy nothing out of it into your own pieces. Study it, then make your own. In the
collection `game`, each piece is named as the game names it. Play a set with `yo3_motion.py` (any body's set names work:
`summon_00`). What to look at:

- **The head is several meshes**: `face` (the skin and painted features), `eyes`, `kuchi` (the mouth), `ha_upper`/`ha_lower`
  (teeth) and `hair`. The game's face joints move the eyes and mouth pieces, not painted skin: that is why a face of
  yours whose eyes are painted on must stay on `neck_face` alone.
- **The paint**: open the `face` and `hair` materials' pictures. The skin is one flat tone with a single hard shade (under
  the jaw, down one side), the nose a thin line, the mouth a short stroke. The hair carries black ink outlines, dark strokes
  and hard highlight bands. None of it is lighting: it is all in the picture.
- **The proportions**: compare its head with yours from the front and the side (Numpad 1 and 3): eye height, the lower
  face's length, the jaw's taper, how wide the face is at the cheekbones.
- **The hands and props**: the six janken hands and the cards show and hide as the game shows them while a set plays.

Don't reshape a painted face to fix its proportions: moving vertices under the paint drags the painted features and shade
planes with them (a narrowed cheek turned a shade plane into a dark band). Fix the proportions in the picture and the
silhouette together, or model the face with its features as pieces, the way the game's are.

### Testing it

1. In the [game view](#the-game-view-work-in-blender-see-the-game): Check until it shows no FAIL, then look at the Picker
   and the Cut-in sets you care about, with each face.
2. Compare with game (`task models:match -- FILE.blend`): the same shots by the game's renderer, and the difference.
3. Export to game (`task models:character -- FILE.blend`): installed, the preview sheet and GIFs in `logs/models/preview/`,
   and the comparison again. `--dry-run` stops before installing.
4. A developer checks it live in the game ([below](#the-loop-from-blender-to-the-game)).

### Helpers for a model made elsewhere

A model brought in from elsewhere usually breaks several rules at once. `yo3_helpers.py` in the starter (or
`tools/models/helpers.blender.py` headless) has one step for each, to run **by choice**. Each changes your file; look at the
result, keep it or undo it, and save. They are a start, not a finish: the check and your eye decide.

| Step | What it does |
| --- | --- |
| `wire` | puts a material's Emission picture on Base Color |
| `armline` | moves each slice of the arms onto the arm line, faded in over the shoulder; the disk and cape move with it |
| `wrists` | cuts the outfit's arms with a straight plane at the wrists, deletes what is beyond and closes each sleeve's end in one colour of its cloth (repaint it as you like) |
| `arms` | weights the shoulders and arms by the table above, replacing what the model had there |
| `face` | puts the whole face on `neck_face` |
| `hands` | puts six game-shaped hands (the doll's, ours) in the `hands` collection, painted in the face's two skin tones: reshape and repaint them for the character |

```bash
blender --background dartz.blend --python tools/models/helpers.blender.py -- --do wire,armline,wrists,arms,face,hands --save
```

### Before you start a character

- The model and every picture must be **yours, or under a licence that allows this use**, with its attribution written
  down. Never the game's: the `REF_*` objects are references only.
- Tell the developer the character's name and donor; they give you the starter or you make it from the game.

## The loop: from Blender to the game

A whole character is [one command](#the-character-file). These five are the same steps one piece at a time, for a player
item or a single piece. Only the last step touches the game itself.

| Step | Command | What it does |
| --- | --- | --- |
| 1. Start | `task models:starter` (`-- --donor N` for another body: [which donor](#which-donor)) | Writes `logs/models/starter/yo3-starter-np005.blend` (`-np016` for donor 16), the file to model in |
| 2. Export | `task models:export -- FILE.blend --collection hair --out hair.glb` | Exports one collection (`hair`, `outfit`, `cape`, `accessory`, `disk`) with the rig |
| 3. Check | `task models:check -- hair.glb [--donor N] [--scale 1.1] [--item]` | One PASS, WARN or FAIL line per rule, each with how to fix it |
| 4. Look | `task models:preview -- hair.glb --npc Dartz` | One picture sheet, in about 8 seconds, without the game running |
| 5. Install | `task models:install -- hair.glb --npc Dartz`, or `--item hair --item-name "Dartz's Hair"` | Puts the piece on the character, or makes it a player item. A face goes in as `--name NAME_face --slot face`; its expression textures beside the `.glb` come with it |

**The starter file** (step 1) holds:

- the **rig**: 100 bones (the other donors': 93 to 143) named like the game's joints, including the cape, skirt, collar and hair chains and the **face-detail
  joints** (eyes, lids, brows, lips, jaw), each at the place the game's own faces bind it ([Faces that move](#faces-that-move));
- `REF_body` and `REF_face`: the game's own body and face in the bind pose, locked, for scale (the donor's own, for a donor other than 5);
- height marks: neck 153, crown 171, full height 172;
- `REF_picker_camera`: the picker's real camera. Press Numpad 0: what fits the frame fits the game;
- the collections `face`, `hair`, `outfit`, `cape`, `accessory`, `disk` and `hands`;
- `REF_opt11_goo_L` to `REF_opt16_par_R` (the game's six janken hands) and `REF_wrist_L`/`R` (where the hands begin);
- the scene properties `yo3_npc`, `yo3_prefix` and `yo3_donor` ([the character file](#the-character-file));
- the game's motion: the 53 animation sets as actions, `REF_cutin_camera`, the hands' visibility ([see it move](#see-it-move));
- materials wired to 256×256 images;
- a `README_YO3` text, `yo3_check.py` (the character file's check), `yo3_motion.py` (plays a set), `yo3_helpers.py` ([helpers](#helpers-for-a-model-made-elsewhere))
  and an `export_part.py` script you can run from Blender's Text editor instead of step 2.

**The check** (step 3) tests:

- bones: every weighted vertex group is a bone of the rig, or a bone of your own hanging from one;
- animation: your actions' names, frames and joints (below);
- weights: at most 4 a vertex, summing to 1;
- textures: PNG, a power of two, 1024 at most (above 256 warns);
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

- `--slot hair|outfit|cape|accessory|disk|face` says which piece yours replaces; `--mode add` keeps the old one too (a second accessory or glasses). A face shows with its expression textures when they sit beside the `.glb`.
- `--figure "avatar:..."` previews on any figure, and `--donor N` on any body (`--npc` takes the character's own).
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
- Don't move or rename the rig's bones. The converter refuses a bone that moved more than 0.75 units, and names the bone you
  probably meant. Bones of your own are allowed: [below](#bones-and-animation-of-your-own).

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
  The default avatar's skin is two hard tones, lit (248,202,167) and shade (195,150,117), with the shade placed where the
  cut-in camera sees it (under the jaw, down the neck, the arms' undersides): a realistic model with a soft, mostly lit
  bake read as a flat cutout until it was painted that way ([the doll](custom-npcs.md#the-doll)).
- PNG, a power of two each way, **256×256 is the size to use**, one per material. 512 and 1024 are accepted (see below) and warn.
- Accessories in the game are tiny: 8×8 to 32×32.
- **Bigger than 256.** The game loads 512×512 and 1024×1024 textures on an NPC's parts (checked live, 2026-11-28, on a face
  and its expression variants: the picker, the talk scene, the janken face and the duel's cut-ins, no crash, no fallback, the
  UVs unchanged). There is nothing to gain at the game's 1024×768: the client filters a face's texture down by 3 or more to
  one (a stripe pattern one texel wide came out a flat grey at 512 and 1024 alike), so a 1024 face shows the detail a 256
  one does, at 16 times the memory. Use 512 only for a part drawn large. 2048 and up are untested and refused.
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
| **Cape** | top edge `mant_root`; the middle down `mantC_1`, `mantC_2`; each side down `mantL_01`–`03` and `mantR_01`–`03` | Two-sided cloth. Swing is baked in every cut-in, and the baked links are pushed out of simple capsules on the legs, hips, torso and arms, so the cape clears the body in motion; the cloth between the links is not collided, so keep the model clear of the body at rest | `dartz-cape.blender.py` |
| **Long robe, skirt** | the six skirt anchors `skirt_L1_01`/`02`, `skirt_L2…`, `skirt_L3_01` and the right side's, by angle round the body, then down each chain by height | Swings below the hips and is pushed out of the legs and hips when it swings in. The legs inside stay visible if the trousers are lighter than the robe | `robe-skirt.blender.py` |
| **High collar** | from `neck` at the base to `eri_L` (figure's left) and `eri_R` at the top | The rig has no left rim joint | `high-collar.blender.py` |
| **Outfit (body clothes)** | [the body's table](#the-body-is-weighted-as-the-game-weights-its-own) | One mesh: jacket, trousers and boots together, like the game's `mb…` parts. **No hands**: the sleeves end closed at the wrists | — |
| **Face** | Eyes and mouth painted on: all on `neck_face` ([the face](#the-face)). Eyes and lids modelled as pieces: the face-detail joints ([the table](#faces-that-move)), marked `yo3_face` = `rigged` | A whole head. Up to four more pictures for the duel faces, packed as `face_smile`, `face_angry`, `face_shocked`, `face_closed` | `sample-face.blender.py` (a rigged one) |
| **Accessory, glasses** | `neck_face` (masks, glasses, hair ornaments) or a body joint | Small. A player item's accessory texture is 8×8 to 32×32. Name the material `accessory…` or `glass…`. A figure wears any number of them (`own:NAME`, or the game's `ma…`, `fa…`, `gl…`) | `sample-glasses.blender.py` |
| **Duel disk** | the disk joints `disc_root` and the arc joints | The converter gives it a `duel_disc_NAME` frame. The arcs keep the game's motion: a disk can't add moving parts of its own | — |

The shared helper `blender_part.py` builds a mesh from game coordinates, weights chains and paints a texture.
`build-parts.sh` (`task models:parts`) rebuilds the committed examples.

## Bones and animation of your own

A piece can bring bones the game doesn't have, and move them: wings, a tail, a mechanical arm, a disk's moving piece, a
hanging charm. You add the bones in Blender, key them in actions, and export. The check, the preview and the game do the rest.

**1. Add bones.** In the starter file, in Edit mode on `rig`, add bones and **parent each one to a rig bone** (or to
another new bone of yours): wings from `upper_02`, a tail from `under`. Give them names the rig doesn't use, of letters,
digits and `_` (`wing_L_01`; at most 31). Don't start a name with `mant`, `skirt`, `eri_` or `hair` unless you want the
baked swing on it. Weight your mesh to them like to any bone (a rigid piece is one group at 1). The rig's own bones still
may not be moved or renamed; the check says so if you do, and says if a new bone sits where a rig bone does under a
near name (a renamed bone) or hangs from nothing the game has.

**2. Key them in actions.** The scene runs at **30 frames a second**: one Blender frame is one game frame, and frame 1 is the
first. Make one action per animation set you want to change, and name it for the set:

- the set's name without its last letter, `summon_00`, or with it, `summon_00c`, or its **number** 0 to 52 (`3`): the donors
  end some names with another letter (`posture_00a`, `posture_00b`), so any of these finds the set on every donor;
- or a prefix with a `*`: `summon_*` is every summon set (3 to 14), `summon_0*` the first three, `attack_*` the attacks;
- or `all`: a **loop** that plays over every set (the picker's idle included), repeated to the set's length.
  A named action replaces `all` for the joints it keys, in its own set.

Key the bones in **bone-local rotation** (the pose bone's rotation, any mode): the converter reads each bone's turn from its
bind pose, expressed in the axes the figure was bound in, so a wing key is the same on every donor. Location keys of a new bone work
too (a piece that slides); **scale keys are ignored**. Keys on the donor's own bones (the arms, the head) are left out, as the
game's keys move those; keys on the cape, skirt, collar and hair joints (`mant*`, `skirt*`, `eri_*`, `hair*`) replace the game's and the baked
swing in that set. A bone with no key in an action keeps the game's motion for it, or the baked swing, or rests on its parent.
Export with Animation on, actions mode (the `export_part.py` text does).

**Which set is which.** The 53 sets, by number, with np005's length in frames (the picker and the talk play 46; the others are the cut-ins):

| Numbers | Set | Frames |
| --- | --- | --- |
| 0-2 | `draw_00`-`02` (drawing a card) | 64 |
| 3-5, 6-8, 9-11, 12-14 | `summon_00`-`02`, `10`-`12`, `20`-`22`, `30`-`32` | 108, 101, 79, 121 |
| 15-17, 18-20, 21-23 | `attack_00`-`02`, `10`-`12`, `20`-`22` | 71, 73, 151 |
| 24-26, 27-29 | `h_invoke_00`-`02`, `10`-`12` | 57, 111 |
| 30-32, 33-35 | `f_invoke_00`-`02`, `10`-`12` | 77, 137 |
| 36-38, 39-41 | `m_set_00`-`02`, `set_00`-`02` | 50, 42 |
| 42, 43, 44, 45 | `damage_00`, `01`, `02`, `shock_00` | 72, 107, 71, 41 |
| **46-48** | `posture_00`-`02`: **the idle** (46: the picker and the talk) | **91** |
| 49-52 | `turncall_00`, `turncall_loop_00`, `turncall_01`, `turncall_loop_01` | 71, 121, 71, 121 |

(Which of the three variants of a set a cut-in plays is the game's choice and isn't mapped here. Use `all` for what should always move, a named action for a moment.)

**Make the `all` loop fit the idle.** The idle is 91 frames, 90 between its first and last key, and it loops: a loop
of **30 frames** (key frames 1 to 31, the last pose the first) repeats three times and closes. 18, 45 and 90 do too. The
check warns when your loop isn't a divisor of 90: the figure would jump when the idle starts again.

**3. Check and look.** `task models:check -- wings.glb` lists each action (for the set it is for, the frames, the joints it
moves) and warns for a name that is none of the sets (`sumon_00c`: did you mean `summon_00c`), keys between frames (the scene wasn't at 30
fps), a loop that doesn't fit the idle, and keys on bones that the game moves. `task models:preview -- wings.glb --npc Dartz --slot
accessory --mode add --anim summon_00c,posture_00a` shows the picker, the poses and the GIFs: the idle flaps, the summon opens
the wings.

**A worked example: `tools/models/angel-wings.blender.py`** (`task models:parts` builds it into `own:angel_wings`). Four new
bones, `wing_L_01` and `wing_R_01` from `upper_02`, `wing_L_02` and `wing_R_02` from them, and a fan of rigid feathers on each (inner
feathers on `_01`, outer on `_02`, so a wing bends at the elbow). Two actions: `all`, a 30-frame flap (the shoulder 18 degrees, the
outer wing lagging a quarter beat), and `summon_00c`, the wings opening wide and forward by frame 28, holding, closing by 108. Wear
it as an accessory next to the rest of a figure: `avatar:own:dartz_hair,mf041,mb012,own:angel_wings`. The helpers `add_bones` and
`action` in `blender_part.py` do what steps 1 and 2 do by hand.

**Name the material `body…`, not `accessory…`, for wings and other pieces that sit behind the body.** Live, the first wings (an
`accessory…` material) showed over the chest in the cut-ins; see the check's *materials* line for the kind it guessed, and say
`--slot accessory --mode add` to the preview and install whatever it says.

**Limits.** Keys are rotation (and location) of your own bones and of the cape, skirt, collar and hair joints. A player item
(`--item`) keeps no animation: its file is the game's own kind of part, so the keys are left out. The disk's arcs stay the
game's. A bone's motion is the same whoever wears the part: it doesn't react to the figure's height except by scaling with it.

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

## Faces that move

This is for a face whose eyes and lids are **modelled as pieces of their own** (`yo3_face` = `rigged`). A face with its
eyes painted on the skin moves with the head alone ([the face](#the-face)): these joints drag paint into slits.

A face of your own isn't a still mask. The game animates the head's **face-detail joints** in its 53 cut-in sets, and a face
weighted to them moves with no work from you: the eyes turn, the lids blink, the lips speak. The rig (`task models:rig`, and the starter
file) has them all. They are pivots, not the features themselves, so look at where each sits before you weight (the bone is
drawn at the pivot; for an eyelid it is **inside the head**, at eye height, and turning it sweeps the lid's vertices down).

| Joint | Moves | Where the bone is | Moves in (of 53 sets) |
| --- | --- | --- | --- |
| `neck_face` | The whole head (the skull, the back, everything not below) | The head's pivot, y 153 | all |
| `L_eye`, `R_eye` | The eyeball's region: it turns a little, the painted iris shifts | The eye, x ±2, y 158 | 33 |
| `L_pupil`, `R_pupil` | Nothing in any set (still, under the eye) | Under the eye | none |
| `mabuta_upper` | The upper lid: the blink. Weight the band above the eye | Head centre at eye height (0, 158, −0.5), so a lid at the front swings about it | 7: damage, shock and the three posture loops (sets 42 to 48; 46 is the picker's idle) |
| `mabuta_lower` | The lower lid | Behind the eye (0, 159, −5.4) | 3 |
| `mayu_inner`, `mayu_outer` | The brow, by the nose and at the temple. Still in the cut-ins; the portrait and the duel faces move them when a face has no expression textures | Inside the head at y 160 and 161 | 1: shock |
| `lip_up_cent_s`, `lip_low_cent_s` | The middle of the upper and lower lip | The mouth, y 152 to 153, z −10 | 4: damage and shock (sets 42 to 45) |
| `lip_up_mid_L_s`, `lip_low_mid_L_s`, `lip_end_L_s` (and `_R_`) | The lips by 0.8 units from the middle and the mouth's corners (1.6) | The mouth | 4 |
| `ago` | The jaw: the chin and the lower lip's base | (0, 156, 1), under the mouth joints | 1: shock |
| `matuge`, `mejiri`, `mabuta_lower_exp` | Lashes, the eye's outer corner: moved with the lids in a few sets | At the lids | 1 to 3 |

The lids, lips, jaw and brows move only in the damage and shock reactions and the posture loops; the eyes turn in most of the
other cut-ins (draws, summons, attacks). The motions are small, the game's own faces' too: a lid or a lip corner moves under
two units, an eye turns a few degrees. Live (2026-11-28) the eyes of a face of ours turn and shift in the draw, summon and attack
cut-ins; the blink and the lips are in the damage and shock sets, checked as keys and in the preview's renders. Weight each region **smoothly** (a falloff of a unit or two) so the surface stretches instead of tearing. A
vertex needs only the joints that move it, summing to 1: eyelid vertices `mabuta_upper` 1.0 in the middle of the lid, fading to
`neck_face` at its edges. `sample-face.blender.py` is the worked example: one head shell, a texture per expression, and the
weights of every region of the table. Its `task models:check` line "motion" lists the joints that move.

**Expressions.** The duel's five faces (see [portraits](#portraits-and-duel-faces)) show a face of your own as itself, never swapped
for one of the game's. There are two ways to give it expressions, and you can mix them:

1. **Textures.** Paint up to four more pictures on the same UVs, the same size as the face's, named after the part:
   `dartz_face_smile.png`, `dartz_face_angry.png`, `dartz_face_shocked.png`, `dartz_face_closed.png`. Put them beside the
   `.glb`; `task models:install` and the converter take them. The mesh and weights are the face's, so it still blinks and
   speaks in the cut-ins. A missing one is posed instead.
2. **Poses.** With no texture for an expression (or with `faces=pose` in the figure line) the face's joints are posed: the
   lip corners up for the smile and down for angry and hurt, the jaw open for shocked, the brows slanted for angry, the upper lid
   down for the closed face. Weight the regions as above and this works with no extra art, as it does for the game's women.

Painting the expressions is the better-looking way for the portrait; the joints are the way the cut-ins move. Both need the
regions weighted.

## A character's figure line

`engine/added/npcs.json` holds each character's `figure` (one line) and `body` (the donor). `task models:install` edits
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
| `scale=1.12` | Height, as a multiple of 172 units: 0.6 to 1.3. The cameras follow above 1 |
| `width=0.95` | Build (width and depth): 0.7 to 1.4 |
| `head=1.3` | The head against the body, 0.8 to 1.6. With `scale=0.78,head=1.3` an adult body reads as a child (Noah, Weevil) |
| `disk=dd004+dd0043` | The duel disk: a game disk part with its texture, or `own:NAME` |
| `hands=own:doll` | The janken hands (fist, scissors, open): a part's six `opt1N_goo/choki/par_L/R` meshes in place of the donor's, which carry the donor's cuffs. `hands=mb101` takes a game part's bare hands. Every character now stands on [the doll](custom-npcs.md#the-doll) with its own hands |
| `skin=0\|1\|2` | Skin tone: default, pale, tan |
| `eyes=me0300` | The eyes' texture |
| `faces=pose` | An own face's duel faces pose its joints even where it has expression textures |
| `motion=a\|b\|bake\|none` | Cape, skirt, collar and hair motion: the game's keys plus the baked swing where the game has none (`a`, the default), the baked swing everywhere (`bake`), or none |
| `set=dartz` | A whole character set of player items ([below](#player-items-and-character-sets)) |

**Donors** (`"body": N`) set the stance, the cut-in motions, the camera and the proportions: [which donor](#which-donor) has the table, and
`task models:starter -- --donor N` the Blender file for any of them.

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
"Dartz Clothes"…) and the NPC's figure (`avatar:set=dartz`), accessory and glasses included. Details: [character sets](avatar-items.md#character-sets).

## Portraits and duel faces

Without art of their own, the portrait and faces are rendered from the 3D figure, with outlines and the arms relaxed. A game
face is swapped for its smiling, angry, shocked and closed siblings; **a face of yours keeps itself** and wears its expression
textures, or has its joints posed ([Faces that move](#faces-that-move)).
**Hand-drawn art replaces them** under the same file names, NN being the character's slot:

| File | Size | What |
| --- | --- | --- |
| `npcsel0NN.png` | 512×512, transparent | The picker's portrait: a bust in the lower two thirds, cut at the chest |
| `np0NNf0.png` to `f4.png` | 128×128 | The duel faces: 0 neutral, 1 confident smile, 2 angry, 3 shocked or hurt, 4 eyes closed (smug or laughing). Same tight head-and-shoulders framing in all five, on a gradient |

Run `cargo run -p yo3-data --example figure_portraits` to render the current ones for comparison. Details:
[Art](custom-npcs.md#art).

## What isn't possible yet

Tell us before planning around any of these:

- **Animating the donor's own bones.** The arms, head and legs move as the game's 53 sets say. Your actions move your new bones and
  the cape, skirt, collar and hair joints.
- **Scale keys, and animation on a player item.**
- **Cloth between the links.** Collisions keep each baked link out of the body's capsules; the cloth between two links, and
  anything that isn't a link, can still pass through.
- **Disks with moving parts of their own that the disk's arcs key.** A new bone on a disk part can move with your action; the arcs' own bones keep the game's keys.
- **Textures above 1024.** 512 and 1024 work but add nothing at the game's resolution.
- **Per-pair items.** A front hair can't have its own version for each back hair, and an eyes item and a mouth item worn
  together show the mouth item's face.

## Delivery checklist

For a character:

1. [ ] One `.blend` started with `task models:new`, following [the character file](#the-character-file): Check in the YO3
   panel shows no FAIL; each WARN explained or accepted.
2. [ ] Looked at in the [game view](#the-game-view-work-in-blender-see-the-game): the Picker, and the draw, summon, attack and
   damage sets played through their cut-in camera with each of the five faces: arms raised, cuffs closed, the hands out of
   the cuffs' middle, the coat's panels, the eyes whole in every frame.
3. [ ] Compare with game passes (`task models:match`): attach its sheet, `logs/models/match/NAME/match.png`.
4. [ ] No mesh of the game's left in it (`task models:character` names any `yo3_game` piece); width 1.0 unless agreed.
5. [ ] The model's origin and licence, with its attribution.

For each piece made alone (a player item):

1. [ ] A `.blend` made from the starter file, and its exported `.glb`.
2. [ ] `task models:check` shows no FAIL. Each WARN is explained or accepted.
3. [ ] `task models:preview` sheet attached, looked at: the picker, the turnaround, the four cut-ins and the faces.
4. [ ] Textures painted for no lighting, 256×256 (512 if drawn large), named by kind. Item hair painted near white.
5. [ ] All original work: no game textures or meshes copied.
6. [ ] If the piece moves: the actions (`all`, and the sets they are for), the new bones' names, and the check's *animation* lines.
7. [ ] For a face: the five expression textures (or a note that the joints should pose it).
8. [ ] For a character, the figure line you propose (parts, height, width, head, disk, donor). For an item, its
   category, name, men's or women's, and whether it is sold or given.
9. [ ] Optional: the portrait and the five faces as drawings, at the sizes above.

The developer references, for anything this guide leaves out:

- [Custom NPCs](custom-npcs.md): bodies, avatar parts, a model from Blender, the designer's tools.
- [Avatar items](avatar-items.md): categories, room, character sets, items from Blender.
- [Client internals](client-internals.md#3d-models-mdl): the model format.
