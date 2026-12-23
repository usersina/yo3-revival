# Checking

[Back to the guide](README.md)

Each layer catches what the others can't. Run them in this order; don't call a look done from one angle.

| Layer | Catches | How |
| --- | --- | --- |
| [Check](#check) | broken rules: collections, names, weights, wrists, arm line, hands, the face's kind | the panel's Check; the export runs it |
| [The part checks](#the-part-checks) | per exported piece: budgets, pictures, UVs, motion, the picker's frame | `task models:check -- PIECE.glb`; the export runs them |
| [The eyes in motion](#the-eyes-in-motion) | an eyeball held off its place, wandering, or coming through the skin | `task models:eyes -- FILE.blend` |
| [The sleeves in motion](#the-sleeves-in-motion) | a shoulder or elbow that collapses, a forearm that flares | `task models:sleeves -- FILE.blend` |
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
| A twisted sleeve | The elbow's weights blended over too long a stretch | [The sleeves in motion](#the-sleeves-in-motion) |
| A sleeve that flares below the elbow | The sleeve thinner at the elbow than on both sides of it | [The sleeves in motion](#the-sleeves-in-motion) |
| A dark gap in a sleeve or a cuff | Cloth that ends just short of the next piece, or whose turned-over side the game doesn't draw | [Clothes](pieces.md#clothes-that-hold-in-motion) |
| A card drifting from the hand | A hand modelled sagging at the wrist | [The character file](character-file.md) |
| A thick black edge on the eye, worst on the far one in a turned face | The eyeball too deep in the head: the lid's wall seen from the side | [Faces](faces.md#how-deep-the-eyeball-sits) |
| A hole in the hair | Background between a front lock and the forehead | [Heads and hair](heads-and-hair.md) |

## Check

The character file's rules (`tools/models/charspec.py`, run by `charfile.blender.py`): the panel's Check, the text `yo3_check.py`, or
`blender --background FILE.blend --python tools/models/charfile.blender.py`. It reads the design whatever view the file is in
(before 2026-11-30, a Check in the Picker view measured the rig at the game's height and failed the sleeves). Fix every FAIL; read
every WARN. A file whose `yo3_width` isn't 1.0 always warns ([why](limitations.md#quirks-to-know)).

## The hardest poses first

A few poses show most of the faults. Render them on the rough, unpainted model and again after each change of shape or weights:

| Set and frame | What it strains |
| --- | --- |
| `attack_20d`, frame 22 | the arm straight up: the right shoulder at its narrowest, on Pegasus too |
| `summon_20c`, frame 12 | turned away with an arm back: the left shoulder at its narrowest on Pegasus, the hair beside the face |
| `damage_02b`, frame 64 | bent over when hurt: Dartz's left shoulder at its narrowest |
| `h_invoke_10c`, frame 56 | an arm held out with a card: the elbow, the open cuff, the card in the hand |
| `turncall_01_b`, frame 10 | the arms hanging, far from the T-pose: Dartz's first shoulders collapsed here |

```bash
task models:match -- FILE.blend --shots attack_20d@22,summon_20c@12,damage_02b@64,h_invoke_10c@56,turncall_01_b@10
```

They come first, not instead: the checks over all 53 sets still decide.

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
| `spikes`: the most an edge of the face's skin stretches (the neck left out) | 2.4 | not measured | 1.64 | not measured | 1.77 |

`spikes` is from 2026-12-23: the upper lids of two finished faces shot out of their heads in most sets, and the other numbers all passed. They hung on
`mabuta_upper`, which the women's animations hold 17 units from its rest. Mai's own face reads 2.22 (a blink), those lids 11.49. Mai also reads one
set of `through` on each eye: that limit is stricter than the game.

Run it as soon as a face is rigged, and always after mirroring one. `--fix` repairs the joints' offset, the stray and the points
coming through; look at the eyes close up afterwards. It works on the game's own files too (`task models:game`). A painted face has
no eyeballs to measure; its skin is still checked for `spikes`.

## The sleeves in motion

```bash
task models:sleeves -- FILE.blend       # about 15 seconds; exit 1 on a FAIL
```

`tools/models/sleeves.blender.py` cuts each arm across at the same places in all 53 sets, six frames each, and says how much of its
thickness at rest the narrowest cut keeps (left, right):

| Place | Limit | Pegasus | Yami Yugi | Dartz before | Dartz now |
| --- | --- | --- | --- | --- | --- |
| `shoulder`: just past the joint | 75% | 80, 80 | 95, 96 | **69, 69** | 86, 81 |
| `upper`: along the upper arm | 90% | 97, 94 | 99, 99 | 96, 95 | 97, 95 |
| `elbow`: right after the joint | 75% | 100, 99 | 85, 76 | 99, 98 | 97, 97 |
| `forearm` | 84% | 98, 99 | 98, 85 | 98, 98 | 100, 100 |
| `waist`: thinner at the elbow, at rest, than on both sides | 6% | none, 2 | none | **8, 9** | none |

The joint itself isn't judged: the game's own pinch there to a third. What reads as warped is a sleeve still pinched after the joint, or
one that is thin at the elbow and thick on both sides, which looks like a flare once the arm bends. Works on the game's own files too.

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
- The card on the disk alone can pass the 1.0% limit in `summon_00c` (the reference `bram`: 1.10%, all of it the card, on 2026-12-23). When the sheet's pink is
  only that card, the file matches.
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
Look at the frame it names before changing anything: a forearm behind the disk is never seen. Hats, veils, collars and other open sheets
read as deep hits up to the tool's own 8-unit reach (44 of 53 sets for a veiled hat; the worst of them, looked at, were fists held to the face):
the number only says where to look.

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

**Is the character in what you started?** Two places, and both must have it:

- the 3D parts are compiled into the **launcher**: `grep -ac PREFIX_outfit target/release/yo3-launcher` counts its part names (0: not built in; the
  server's program never has them);
- the list of opponents is read when the server **starts**, from `engine/added-cards.json` of the folder it is started in. A server started from
  another checkout shows that checkout's opponents, whatever its program holds.

So try a character that isn't in the game yet in a worktree of its own, built and started there, and never commit from it.

### Seeing a character hurt

The hurt scene depends on how much they lose and how often they have lost it ([the moments](pieces.md#bones-and-animation-of-your-own)):
under 1,000 only their line shows; 2,000 or more plays `damage_01` the first time, then every 4th; damage to 0 always plays. So record
**the first big hit**. On Dartz (2026-12-23) a direct attack for 3,000 played it and the second one didn't; four burn spells of 500
to 1,000 played none, though by that rule the first 1,000 should have (not explained). The portrait beside the LP stayed neutral.

A setup that shows two of the three poses in one short duel (Odo Pell, 2026-12-23): a Blue-Eyes on your field, Raigeki, Heavy Storm and Monster Reborn
in your hand, and few LP, so the first hit is big and the next one ends it.

```bash
task dev:server -- -- --duel-lp 3500 --duel-time 0,0 \
  --duel-field 0:mzone:4007,0:hand:4343,0:hand:4891,0:hand:4842
```

1. On the map: Kaiba Corporation (765,275), wait about 15 seconds, then exactly two clicks through the talk. The list shows ten rows, 40 pixels apart
   from y=150; the added characters are at its end (scroll with the arrow at 636,524).
2. **Go second** (512,382): no attack is allowed on turn 1. Wait until your cards are dealt and it is Turn 2, close to a minute; a click before that is lost.
3. Raigeki clears their monsters. BP (645,240), click the dragon, then **Yes** (557,362) to "Attack your opponent directly?". `damage_01` comes about
   6 seconds later and lasts 3.
4. End the turn. Any later damage that takes them to 0 plays `damage_02`: 900 from a battle did.

Screenshots miss it. Record the client's own display and take the frames out afterwards (`:80` and the window's corner are the example's; use yours):

```bash
ffmpeg -f x11grab -framerate 8 -video_size 1024x768 -i :80.0+128,141 -t 60 hit.mkv
ffmpeg -i hit.mkv -vf fps=8,scale=480:360 frames/%04d.png
```

The cut-in's frames are the ones with a blue background in both top corners. Put a dozen on one sheet and look at the **last** ones too: the arm comes
down and the face turns to three quarters, which no other moment shows so large. That is where Odo's eyelids turned out to be drawn far too thick
([deep eyes](faces.md#how-deep-the-eyeball-sits)).

If an attack does nothing, read the duel log before blaming the click: the opponent may have played Waboku. If clicks go nowhere, the screen may be waiting
for a target: a right click cancels.

## The tools' own tests

- `tools/models/test_gameview_blender.py` (needs Blender; `tools/check.py` lists it under OTHER): a save in any view writes the
  design, the export and the check read it.
- `crates/yo3-data/tests/models.rs` (needs the game; part of `cargo nextest run --workspace`): among others, the motion binds a face
  joint the donor lacks where the rig has it.
- `tools/models/test_part_tools.py`, `test_blender_part.py`, `test_gltf_to_mdl.py` (hermetic, in CI).
