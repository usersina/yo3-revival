# Dartz: the worked example

[Back to the guide](README.md)

Dartz (slot 25, body 5, prefix `dz`, `scale=1.12`, `width=0.95`) is the first character made end to end in his own file. This page
is what was done, in order, with the numbers, so the next character can follow it or skip its dead ends.

## His files

All outside the repository, in the owner's Dartz folder:

| File | What |
| --- | --- |
| `dartz.blend` | **The character file**: the source of truth. Pieces `dartz_face` (face), `dartz_sf_hair`, `dartz_sf_outfit`, `dartz_head_jewelry` and `dartz_necklace` (accessories), `dartz_sf_disk`, the six janken hands |
| `dartz_face_paint.png` | The face's picture (also packed in the file) |
| `dartz-before-new-face.blend`, `dartz-before-eyes-ears-mouth.blend`, `dartz-before-head-cap.blend` | Copies before each step below |
| `dartz-head-work.blend` | The workbench: the designer's model aligned to the game, Pegasus's head pieces, the warp's stages (`dz2_*` mirrored, `dz3_*` warped) |
| `dartz-3d-example/` | A 3D model of Dartz the owner commissioned from a designer (glTF): the reference for proportions |
| `references/` | Anime frames: `anime-face.webp`, `face.jpg`, `eyes-best-effort.png` |
| `dartz-face-pegasus-fit.png` | The fitted face against Pegasus's and the designer's, from five angles |

Inside `dartz.blend`, replaced pieces stay as backups with fake users: the earlier face mesh (`dzbak face mesh before new face`), its
pictures, and older `dzbak …` stages. Earlier iterations of the whole character are archived in
`logs/models/archive/dartz-history/` (2026-11-29 checkpoints: the source-mesh face with heterochromatic eyes, rebuilt forehead
jewellery and necklace, detailed clothes and boots, blue shoulder binding and waist sash).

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
| Check | 0 FAIL, 1 WARN (width 0.95) |
| Compare with game | the face identical; the disk and cuffs differ by the width-0.95 offset (picker about 10%) |
| See-through | no hole through the head in eight game shots; what remains is background between locks and neck |

## Still open

- **The hair doesn't export yet**: its top spikes are 6% above the picker's frame in the standing pose; the limit is 5%. The owner
  keeps them, to judge in the game first ([the limit](heads-and-hair.md#the-pickers-height-limit)). His figure line still wears the
  doll until the export goes through.
- **`yo3_width` 0.95 or 1.0**, with the build modelled in the mesh ([quirks](limitations.md#quirks-to-know)).
- **The gaps between his hair locks and his neck**: hair design, if ever wanted.
- **The live check** in the game, once installed.
