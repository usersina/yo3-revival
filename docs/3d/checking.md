# Checking

[Back to the guide](README.md)

Each layer catches what the others can't. Run them in this order; don't call a look done from one angle.

| Layer | Catches | How |
| --- | --- | --- |
| [Check](#check) | broken rules: collections, names, weights, wrists, arm line, hands, the face's kind | the panel's Check; the export runs it |
| [The part checks](#the-part-checks) | per exported piece: budgets, pictures, UVs, motion, the picker's frame | `task models:check -- PIECE.glb`; the export runs them |
| [The eyes in motion](#the-eyes-in-motion) | an eyeball held off its place, wandering, or coming through the skin | `task models:eyes -- FILE.blend` |
| [Compare with game](#compare-with-game) | Blender showing something the game won't (a tool bug, a view leak) | `task models:match -- FILE.blend` |
| [The see-through test](#the-see-through-test) | holes: the scene behind showing through the head or between pieces | `task models:seethrough` |
| [Clipping](#clipping) | hands and forearms going into the head or torso in the game's motion | `tools/models/clipping.blender.py` |
| [Sheets from every angle](#sheets-from-every-angle) | shapes, gaps, floating pieces seen from the side or below | headless renders |
| [Against the game's own](#against-the-games-own) | whether a quirk is ours or the game's | the same shots and numbers on the Pegasus sandbox |
| [Live](#live-in-the-game) | the real client | a dev server and the headless client |

## When something looks off

The method that worked on Dartz, after several rounds of fixing by eye that didn't (2026-12-22):

1. **Name the shot.** Find the set and frame of the screenshot and render that spot large, 900 pixels or more across the part.
   What is wrong at the picker's size is rarely what it first looks like.
2. **Find what is there.** Cast the camera's ray through the pixel: which mesh, which face, painted what. A "hole" may be a dark
   wall, a "shadow" a gap.
3. **Put the same number on Pegasus and Yami Yugi**: a distance, an angle, a thickness, a count, over **all 53 sets** and not at
   rest ([their files](setup.md#study-the-games-own-characters)). If they have it too, it is how the game draws: leave it. If not,
   their number is the target.
4. **Look for the cause in this order: joints and weights, then shape, then paint.** Paint only hides a rigging fault from one
   angle.
5. **Change one thing on a scratch copy**, measure all sets again, and look at the same shot, the other side, eyes closed. If it
   does something odd anywhere, drop it; don't fix the fix.
6. **Back up, apply, export, and look in the real game** before calling it done.

What each complaint turned out to be:

| It looked like | It was | Page |
| --- | --- | --- |
| A black slab beside the iris | The eye joints holding a mirrored left eye 1.3 units off | [Faces](faces.md#faces-that-move) |
| White on the cheek beside the eye | The eyeball's outer edge through the skin, in motion only | [below](#the-eyes-in-motion) |
| Skin-coloured blocks inside the eye | A ring of the eyeball mapped to the forehead, hidden on the game's own | [Faces](faces.md#how-the-games-faces-are-built) |
| A twisted sleeve | The elbow's weights blended over too long a stretch | [The character file](character-file.md) |
| A card drifting from the hand | A hand modelled sagging at the wrist | [The character file](character-file.md) |
| A hole in the hair | Background between a front lock and the forehead | [Heads and hair](heads-and-hair.md) |

## Check

The character file's rules (`tools/models/charspec.py`, run by `charfile.blender.py`): the panel's Check, the text `yo3_check.py`, or
`blender --background FILE.blend --python tools/models/charfile.blender.py`. It reads the design whatever view the file is in
(before 2026-11-30, a Check in the Picker view measured the rig at the game's height and failed the sleeves). Fix every FAIL; read
every WARN. A file whose `yo3_width` isn't 1.0 always warns ([why](limitations.md#quirks-to-know)).

## The part checks

`task models:check -- PIECE.glb [--donor N] [--scale 1.12] [--item]` (`tools/models/part_check.py`): one PASS, WARN or FAIL line per
rule, each with its fix. What Dartz's export showed, and what each means:

| Line | Level | Meaning |
| --- | --- | --- |
| `fit … cut off at the top of the picker` | FAIL | More than 5% above the picker's frame in the standing pose ([the limit](heads-and-hair.md#the-pickers-height-limit)) |
| `polygons N triangles; the game's biggest … has M` | WARN | Above the game's own budget for the kind. A rigged face with a skull cap runs higher; keep it near |
| `uvs … outside 0-1` | WARN | A game head's tiled UVs (Pegasus's own face does it); fine for a face started from one |
| `textures … 512x512 / 1024x1024` | WARN | Bigger than needed ([painting](painting.md#the-game-draws-without-lighting)) |
| `motion … joints have no keys … stay rigid` | WARN | Joints no set moves (the pupils; a hair rim); fine where nothing should move |
| `face … vertices follow the eye, lid, brow or jaw joints` | WARN | Expected for a rigged face; wrong for a painted one ([faces](faces.md#two-kinds-of-face)) |
| `animation a layer on the game's motion for the donor's bones …` | PASS | Your motion on the arms, head or hips: a change on the game's keys ([motion of your own](pieces.md#motion-of-your-own)) |
| `materials N materials` | WARN | Each material is a mesh and a picture the game loads |

## The eyes in motion

```bash
task models:eyes -- FILE.blend                          # measure; exit 1 on a FAIL
task models:eyes -- FILE.blend --fix REPAIRED.blend     # a repaired copy, measured again; FILE is never changed
```

`tools/models/eyes.blender.py` follows the eyeballs through all 53 sets, five frames each, against the head:

| Number | Limit | Yami Yugi | Pegasus | Dartz before | Dartz now |
| --- | --- | --- | --- | --- | --- |
| `twins`: the left eye's usual place against the right's, mirrored | 0.5 | 0.11 | one eye | **1.16** | 0.05 |
| `stray`: the most an eye leaves its usual place (right, left) | 0.9 | 0.78, 0.78 | 0.55 | 0.62, 0.42 | 0.40, 0.19 |
| `through`: sets where it shows through the skin (right, left) | 0 | 0, 0 | 0 | **32**, 0 | 0, 0 |

Run it as soon as a face is rigged, and always after mirroring one. `--fix` repairs the joints' offset, the stray and the points
coming through; look at the eyes close up afterwards. It works on the game's own files too (`task models:game`). A painted face has
nothing to measure.

## Compare with game

`task models:match -- FILE.blend` (and every export, and the panel's button) renders the picker and four cut-ins (draw, summon,
attack, damage) in Blender's game view and with the launcher's renderer from the exported pieces, side by side with the difference
(pink: differs), into `logs/models/match/NPC/match.png`. It fails above 1% of the figure (a right export stays near 0.1%). `--shots 46@0,summon_00c@0.5,43@102`
picks shots (a set's name or number, at a frame or a fraction of its length; `layers` adds a third and the middle of each set your
own motion changes, which the default shots include). Nothing is installed (the pieces are converted under scratch names).

- **Your own motion** ([layers](pieces.md#motion-of-your-own)) is compared too. Proved 2026-11-30 on the doll as Sartorius: the right
  arm raised 70 degrees and the hips 4 forward in `summon_00c`, a nod in every set, matched within 0.02 to 0.25% (the card on the disk
  aside: the game shows the summoned card's face, Blender the reference card's back).

- At `yo3_width` 1.0 Dartz matches within 0.00 to 0.21% over ten shots, the face included.
- At another width (he was at 0.95 until 2026-12-22) the disk and cuffs differ by a few pixels in some poses (up to about 10% of the figure in the picker): that is the
  known width difference, not a fault. Look at the sheet: the face must show no pink.
- **A difference in the face is a tool bug until proven otherwise.** Two were found this way: the left eye thrown off by the
  motion, and the view saved into the file ([fixed](limitations.md#tool-bugs-found-and-fixed)). When Blender shows something the
  game doesn't, the game (the launcher's renderer) is right.

## Clipping

How far the hands and forearms go into the head and torso, every set, every few frames, in the game view:

```bash
blender --background FILE.blend --python tools/models/clipping.blender.py -- [--step 3] [--min 0.8] [--json OUT.json]
```

One line per set with its deepest point, and a total. The doll (2026-11-30): 11 of 53 sets at 0.8 or more, the deepest 7.8
into the torso in the attacks' frame 6; a hand at the mouth or the forehead is the game's own gesture and measures as touching.
Look at the frame it names before changing anything: a forearm behind the disk is never seen.

## The see-through test

Hair with gaps, an open head, a hollow sleeve: the scene behind shows through in the cut-ins.

```bash
task models:seethrough -- FILE.blend                                   # the holes, boxed on a sheet
task models:seethrough -- FILE.blend --baseline OLD/report.json        # and fail on holes that are new or bigger
```

`tools/models/seethrough.py` renders **the game's own camera shots on magenta** (the picker and seven cut-ins; `--shots` picks
others), finds the magenta the figure encloses (open background always reaches the frame's edge; a hole doesn't), and casts the
camera's ray through each hole's middle in that shot's pose. It writes `logs/models/seethrough/NPC/seethrough.png` (each shot, its
holes boxed) and `report.json`, and prints each hole's size and how far its ray passes from the head's middle.

**Look at the sheet to judge a hole.** The distance doesn't decide it: on Dartz the holes through the hollow inside his hair (closed
by the skull cap) passed 3.6 to 12.6 units from the head's middle, and the ones left between a hanging lock and his neck 11 to 14. A
hole through the head is one to close ([heads and hair](heads-and-hair.md#close-the-head-as-the-game-does)); background between
pieces is hair or clothes design. The game's Pegasus shows none in his head.

**Keep a baseline.** Run it before changing a head, hair or clothes and keep the `report.json`; run it after with `--baseline`: a hole
that is new, or more than a quarter bigger, is boxed red and the command fails. Against his file from before the skull cap, today's
Dartz passes; the other way round it names the 14 holes the cap closed.

A faster first look from inside: rays from the head's middle in every direction (a few thousand), counting those that meet nothing.
A closed head lets them out only through the neck. It doesn't see the hollow between hair and skull, so finish with the shots.

## Sheets from every angle

Render the piece headless from the front, 35°, the side, from above and below, in the game's look (`gameview.look(scene)`, the rig at
its own size in its bind pose) and put them in one sheet. Add the reference (the designer's model, the game's original) as a second
row, or the reference in another colour on top. Useful extras:

- a bright background (magenta) to show gaps;
- the hair hidden, to see the head;
- the parts coloured by kind (eyeball green, lid wall red) to see what a dark area really is;
- close-ups of an eye or the mouth at the angles a cut-in uses.

## Against the game's own

Before fixing a quirk, run the same test on the [Pegasus sandbox](setup.md#study-the-games-own-characters): the same shots, the same
close-ups, the same numbers. If the original shows it (the dark inner corner of an eye from the side), it is how the game draws;
leave it. Numbers worth comparing: [the eyes'](#the-eyes-in-motion), a bent sleeve's thickness at the elbow (Pegasus 9.9 and 8.9,
Dartz 9.4 and 8.9), the card's distance from the fingers, holes per shot, triangles, the nose's lead.

## Live in the game

Rebuild, then a dev server and the headless client ([the designer's tools](../custom-npcs.md#the-designers-tools), "Live check"):

```bash
env -u YO3_VERSION cargo build --release -p yo3-server -p yo3-launcher -p yo3-engine && env -u YO3_VERSION tools/mod/build.sh
task dev:server
```

## The tools' own tests

- `tools/models/test_gameview_blender.py` (needs Blender; `tools/check.py` lists it under OTHER): a save in any view writes the
  design, the export and the check read it.
- `crates/yo3-data/tests/models.rs` (needs the game; part of `cargo nextest run --workspace`): among others, the motion binds a face
  joint the donor lacks where the rig has it.
- `tools/models/test_part_tools.py`, `test_blender_part.py`, `test_gltf_to_mdl.py` (hermetic, in CI).
