# Dartz: the worked example

[Back to the guide](README.md)

Dartz (slot 25, body 5, prefix `dz`, `scale=1.0`, `width=1.0`) is the first character made end to end in his own file. This page
is what was done, in order, with the numbers, so the next character can follow it or skip its dead ends.

## His files

All outside the repository, in the owner's Dartz folder:

| File | What |
| --- | --- |
| `dartz.blend` | **The character file**: the source of truth. Pieces `dartz_face` (face), `dartz_sf_hair`, `dartz_sf_outfit`, `dartz_head_jewelry` and `dartz_necklace` (accessories), `dartz_sf_disk`, the six janken hands |
| `dartz_face_paint.png` | The face's picture (also packed in the file) |
| `dartz-before-new-face.blend`, `dartz-before-eyes-ears-mouth.blend`, `dartz-before-head-cap.blend` | Copies before each step below |
| `dartz-head-work.blend` | The workbench: the designer's model aligned to the game, Pegasus's head pieces, the warp's stages (`dz2_*` mirrored, `dz3_*` warped) |
| `dartz-3d-example/` | A 3D model of Dartz the owner commissioned from a designer (glTF): the reference for the face's proportions. His height and build follow the game's characters ([the standard](standard.md)) |
| `references/` | Anime frames: `anime-face.webp`, `face.jpg`, `eyes-best-effort.png` |
| `dartz-face-pegasus-fit.png` | The fitted face against Pegasus's and the designer's, from five angles |

Inside `dartz.blend`, replaced pieces stay as backups with fake users: the earlier face mesh (`dzbak face mesh before new face`), its
pictures, and older `dzbak …` stages. Earlier iterations of the whole character are archived in
`logs/models/archive/dartz-history/` (2026-11-29 checkpoints: the source-mesh face with heterochromatic eyes, rebuilt forehead
jewellery and necklace, detailed clothes and boots, blue shoulder binding and waist sash). The hair as it was before its repaint
(2026-12-22) is `dzbak hair mesh before repaint` with its two materials, and the whole earlier file is
`dartz-before-hair-repaint.blend` beside `dartz.blend`; `dartz-before-size.blend` is the file before his size and the sides of his
face were fixed.

## How the face was made

**What failed first.** Rounds of hand-built heads (rings of vertices, triangulated fills) stayed rough and quirky at angles; a
human base mesh (MPFB) fitted to the designer's face looked like realistic CG under anime paint. The owner's verdict: Pegasus's
game head is closer to Dartz than any of them. ([Tried and dropped](limitations.md#tried-and-dropped).)

**What worked**, in the [Pegasus sandbox](setup.md#study-the-games-own-characters) and the workbench file:

1. **The reference, aligned.** The designer's model was fitted to Dartz's figure (scale and position from the whole body, median
   error 1.9), split into its pieces (face mask, temples, eyes, nose, hair…) and its transforms baked so its points are in the game's
   coordinates.
2. **Pegasus's head, made symmetrical.** His face mirrored from his right side to his left, replacing the Millennium Eye with his
   normal eye; the eyeball mirrored with it; the mouth piece kept (its lopsided half mirrored too).
3. **One warp onto the designer's proportions.** Landmarks on both: each eye's inner and outer corner, top and bottom; the nose tip;
   the chin; the slit's mouth corners; the outline at five heights. The targets took the designer's width and height and kept
   Pegasus's depth where it carries his look (the eyeballs behind the lids, the nose wedge). Then a thin-plate warp (φ = r) through 44
   control points, with the hairline held still and the neck moved down 2.3 with the chin. Result: the mouth and chin about 2 lower,
   the cheeks and jaw about 1 wider each side, the eyes larger and slanted; the eye openings trace the designer's almond.
4. **Measured.** Mean distance to the designer's surface 0.32 (the cheeks 0.5 fuller, which the owner had asked for); no triangle
   turned over (worst normal 0.80 of its original); area stretch 0.92 to 1.63 for nine triangles in ten.
5. **Rigged from Pegasus's own weights.** The joined, rigged face from the sandbox, mirrored the same way with `L_`/`R_` swapped, and
   the same warp applied: identical to the approved mesh, every vertex weighted, weights summing to 1. Marked `yo3_face` = `rigged`.
   Its eyes turn, its lids blink and its mouth reacts in the damage and shock sets.

## The paint

- **Palette** from his hands and the earlier, approved face: lit (236, 204, 170), shade (190, 158, 120)
  ([painting](painting.md#skin)).
- **Pegasus's layout repainted, not remapped**: every colour the face uses moved to Dartz's tones, unused areas cleared
  ([painting](painting.md#the-faces-layout)).
- **His eyes**: right teal, left gold, as the anime has them. The left eyeball got its own copy of the iris area. Both irises are
  drawn new in face space, about a third tucked under the upper lid with white below and the highlights on the same side
  ([faces](faces.md#eyes)).

## The owner's corrections, and what they took

| Asked | Done |
| --- | --- |
| Irises more like the anime: not the full iris, up so white shows | Opening traced onto the picture; irises drawn larger and higher in face space |
| Ears hidden by his hair | Folded flat and painted the hair's inner colour, then deleted with their cups under the head's cap |
| A closed, serene mouth | The slit's lower edge onto its upper edge (lip weight ≥ 0.45 only, sparing the mouth piece) |
| The scene showing through above the forehead and at the temples | A skull cap from the face's rim, inflated to the inside of the hair ([heads and hair](heads-and-hair.md#close-the-head-as-the-game-does)) |
| The circlet floating in front of the forehead | Jewel and links moved straight back onto the skin (2.8 to 3.5), the band onto the skull |
| The space between eye and socket from the side | Compared with Pegasus: the same; left as the game draws it |
| The hair, first of the layers after the face | A hair made from scratch was turned down; his own was kept and repainted in flat cel tones with ink lines, a big left strand mirrored from the right one, and the tail weighted half to `hair03`, half to `upper_02` so it lifts less (over 30° in 19 of 265 sampled poses, 52 before) |
| "Bigger" than the other characters | He was 12% over the skeleton all men share (Pegasus reached his chin): `scale` 1.12 to 1.0, `width` 0.95 to 1.0. On screen he still looks as big, as the cameras had followed his height: the rest is his build (below) |
| Steps at the sides of the face, at eye height | Six triangles left of the ear cups (faces 119, 210, 402, 448, 482, 556) given the inner hair colour; two hair points (243, 421) moved 1.0 in behind the cheek, two hair faces (668, 669) off the pale highlight |

Every step was checked the same way: renders from five or six angles, then the game's camera shots (on magenta for holes), then
Compare with game.

## Motion

Dartz's motion was made again after [the left-eye fix](limitations.md#tool-bugs-found-and-fixed): his mirrored left eye is weighted to
`L_eye`, which body 5 never binds, and Blender had thrown it 17 units off. Afterwards Blender and the launcher's renderer agree within
0.00 to 0.21% over ten shots at width 1.0, the jaw and brows of `shock_00b` included.

## Numbers today

| | |
| --- | --- |
| Face | 1,558 triangles (eyeballs, mouth piece and skull cap included), 854 vertices, rigged, expressions posed |
| Check | the file and the parts: 0 FAIL, exported without `--force` (the hair is 1% over the picker's edge, a warning) |
| Compare with game | 0.00 to 0.10% of the figure differs over the picker and four cut-ins |
| See-through | no hole through the head in eight game shots; what remains is background between locks and neck |

## Rebuilt against the production sheet

Until 2026-12-22 the coat closed round the legs, the sleeves had one texture pixel a unit and the expressions tore the mouth. All of it
was redone against the anime's production line art (full figure and expression sheet) and the official card-game portraits:

- **Coat**: a new sheet, 32 by 9, that opens at the hips and sweeps back in pointed tails, as drawn, with a grey lining in three tones
  and a blue edge. The front panel's emblem is paint, not pieces: pieces sank into the cloth when it bent.
- **Weights of the coat and the panel**: fitted, not painted by hand. The skirt joints get only the player avatar's keys and the baked
  swing, so nothing made them follow *his* legs. For 7 moments of each of the 53 sets, the cloth was pushed out of the legs with its
  lengths kept, and each point's weights (at most four joints, legs included) solved to land there. Leg showing through, by the game's
  cameras: from 43 of 159 frames over 1% of the figure (before the slimmer build) to 7, 2.1% at worst (`draw_00c`).
- **Build**: shoulders 23.5 to about 18 a side, right cuff to 0.6, left cuff 0.85 (the disk's bracelet needs it), thighs 0.74 under the coat.
- **Paint**: one even layout (4.6 pixels a unit) in place of 300 scraps, then two or three flat tones a material, fold wedges and ink lines.
  White `f1f2f0`, shade `c2c7d0`; trim `6d8dc9`; cuffs `cdd6f0`; boots `5475ae`.
- **Face**: the front skin has an area of its own on the picture (before, each triangle pointed at a flat patch, so a shadow could only
  follow triangles). The forehead's shadow is the hair's own, cast from the upper left; the nose has one crisp wedge.
- **Expressions**: poses, by a table for our own faces (`OWN_MOUTH` in `figure.rs`). The table for the women's faces moves the lips up to
  3 units, on a mouth 4 wide. The smile is a smirk, higher on his left.
- **Hair**: the crown lowered by 4.5 units (everything above y 162.5 to 0.68), which fits the picker's frame and the drawings. **The
  lopsided top and the small tuft at the crown are his**: both are on the production sheet. Leave them.

## Still open

- A thigh still meets the front panel in the deepest lunge (`draw_00c`), for part of the move.
- A thin dark line at the disk's bracelet, inside the left cuff.

The rest is in the [backlog](https://github.com/usersina/yo3-revival/issues/138) ("3D characters: the full rigging system").
