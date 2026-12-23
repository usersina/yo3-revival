# Faces

[Back to the guide](README.md)

The face is the hardest piece and the one players look at. This page is how the game's own faces are built, the two kinds of face
this project can make, the joints that move them, and the method that made Dartz's face, with what failed before it.

## How the game's faces are built

Measured on Yami Yugi's and Pegasus's own heads ([setup: study the game's own](setup.md#study-the-games-own-characters)):

| | Yami Yugi | Pegasus | What to aim for |
| --- | --- | --- | --- |
| Triangles (face mesh) | 858 | 774 | 600 to 1,000: planes, not a smooth sculpt |
| Nose tip, ahead of the eyes | 2.0 | 1.6 | 1.5 to 2: a sharp wedge (the check warns under 1.3) |
| Front to back (nose to the back of the head) | 17.7 | 17.3 | about 17 |
| Ears, a jaw that turns a corner under them | yes | yes | yes, unless the hair hides them ([ears](#ears)) |
| Eyes | openings in the face, a separate eyeball behind | same | painted on, or openings with eyeballs |

- **Few polygons in flat, angular planes**, the anime look painted on top. Nose wedge, brow, cheekbone, jaw corner, chin: modelled.
  Lips, eyelids, wrinkles, cheek folds: not modelled (a realistic sculpt reads as clay under anime paint).
- **The eyes are holes.** Each eye is an almond **opening** in the skin whose rim folds back about 1 unit into a short **lid wall**;
  behind it sits the **eyeball**: a shallow dome, larger than the opening, its UVs laid out radially over an iris picture. Only the
  part of the eyeball framed by the opening shows. The thick dark outline round the eye is skin planes painted dark, not geometry.
  Paint the lid walls near-black, as the game does. If a slab of wall
  shows beside the iris, measure where the **eye joints** hold the eyeball in the sets against where it was modelled (next
  section, "A mirrored eye"); don't repaint the wall or bend the eyeball. Around each eyeball is a half ring the game maps to the
  forehead and hides behind the lids: with a wider opening it shows as skin inside the eye, so give it the eye white's shade.
- **The mouth is a slit** in the skin with a separate mouth piece (`kuchi`, with teeth) behind it; the lip joints open the slit.
- **The head is open on top.** The face ends at the hairline in one open rim, tucked under the hair, which is a solid cap
  ([heads and hair](heads-and-hair.md)).
- **The paint is swatches.** The face's picture is mostly flat colour areas (light skin, shade, line colour) plus a few drawn bits
  (the ear, a nose shading wedge, the iris); each triangle is laid over the swatch it should show, and ink lines come from triangles
  that straddle a swatch's dark border. UVs run past 0–1 onto repeats of the picture ([painting](painting.md#the-faces-layout)).

## Two kinds of face

| | Painted face | Rigged face |
| --- | --- | --- |
| Eyes and mouth | painted on the skin | modelled: openings, eyeballs, mouth piece (as the game's) |
| Weights | the whole face on `neck_face` | the face joints ([below](#faces-that-move)), the rest on `neck_face` |
| Mark | none | object property `yo3_face` = `rigged` |
| Expressions | pictures (`face_smile`…) | pictures, or the joints posed when a picture is missing |
| Example | Dartz's earlier face (2026-11-29) | Dartz's face now ([Dartz](dartz.md)), `sample-face.blender.py` |

A painted face weighted to the eye or lid joints has its painted eyes dragged into slits (live, 2026-11-29): keep it on
`neck_face` alone (the `face` helper does it). The check says which kind it sees (`PASS face: dartz_face: rigged (its eyes and lids
move); expressions smile posed…`).

## Faces that move

The game animates the head's **face-detail joints** in its cut-ins, and a face weighted to them moves with no work from you: the
eyes turn, the lids blink, the lips speak. They are pivots, not the features themselves; look at where each sits before you weight.
**The pivots are the game's and stay where they are**: a face whose eyes sit somewhere else turns them about a pivot off their
centre (Dartz's eyes are about 1 unit lower and further out than Pegasus's), so share their weight with `neck_face` (below).

| Joint | Moves | Where the bone is | Moves in (of 53 sets) |
| --- | --- | --- | --- |
| `neck_face` | The whole head | The head's pivot, y 153 | all |
| `L_eye`, `R_eye` | The eyeball's region: it turns a little | The eye, x ±2, y 158 | 33 |
| `L_pupil`, `R_pupil` | Nothing in any set (still) | Under the eye | none |
| `mabuta_upper` | The upper lid: the blink | Head centre at eye height (0, 158, −0.5) | 7: damage, shock, the posture loops (42 to 48; 46 is the picker's idle) |
| `mabuta_lower` | The lower lid | Behind the eye (0, 159, −5.4) | 3 |
| `mayu_inner`, `mayu_outer` | The brow | Inside the head at y 160 and 161 | 1: shock |
| `lip_up_cent_s`, `lip_low_cent_s` | The middle of the upper and lower lip | The mouth, y 152 to 153, z −10 | 4: damage and shock (42 to 45) |
| `lip_up_mid_L_s`, `lip_low_mid_L_s`, `lip_end_L_s` (and `_R_`) | The lips 0.8 units out and the corners (1.6) | The mouth | 4 |
| `ago` | The jaw | (0, 156, 1), under the mouth joints | 1: shock |
| `matuge`, `mejiri`, `mabuta_lower_exp` | Lashes, the eye's outer corner | At the lids | 1 to 3 |

**A mirrored eye needs its own measuring.** Body 5 weights only `R_eye`, and the sets hold `L_eye`/`L_pupil` 1.2 to the side and
0.9 too deep for an eye mirrored from the right. Over all sets, against the head, the game's own eyes average within 0.06 of where
they are modelled, stray at most 0.6 (Pegasus) to 0.8 (Yami Yugi), and never show through the skin.
[`task models:eyes`](checking.md#the-eyes-in-motion) measures this, and `--fix` repairs it: the usual pose's offset taken out of the
points, the joint's weight shared with `neck_face` until the stray fits.

The motions are small, the game's own faces' too: a lid or a lip corner moves under two units, an eye turns a few degrees. Weight
each region **smoothly** (a falloff of a unit or two) so the surface stretches instead of tearing; a vertex needs only the joints
that move it, summing to 1.

**The easiest correct weights are a game face's own.** Dartz's face kept Pegasus's weights vertex for vertex: his mesh was
mirrored left to right and every vertex on the new side took its twin's weights with `L_` and `R_` swapped
([Dartz](dartz.md#how-the-face-was-made)).

## Expressions

The duel's five faces (neutral, smile, angry, shocked, closed; [portraits](donors-and-figures.md#portraits-and-duel-faces)) show a
face of your own as itself. Two ways to give it expressions, mixable:

1. **Pictures.** Paint up to four more pictures on the same UVs, the same size, packed in the file as images named `face_smile`,
   `face_angry`, `face_shocked`, `face_closed` (a prefix before `face_` is allowed). The export writes them beside the face. The
   mesh and weights are the face's, so it still blinks and speaks in the cut-ins.
2. **Poses.** With no picture for an expression (or `faces=pose` in the figure line) a rigged face's joints are posed: lip corners
   up for the smile and down for angry and hurt, the jaw open for shocked, the brows slanted for angry, the upper lid down for
   closed. Dartz uses poses for all four. A face of ours has its own table of moves (`OWN_MOUTH` in `figure.rs`), under one unit for the
   lips: the women's table, up to three units, tears a man's 4-unit mouth.

## Building a face: the method that works

What made Dartz's face, after hand-built heads failed ([Dartz](dartz.md#how-the-face-was-made) has the numbers):

1. **Agree the reference.** Anime frames for the look, and a 3D model of the character if there is one, aligned to the game's
   figure (Dartz's designer model was fitted to his body by scale and position).
2. **Start from the game head closest to the character** (Pegasus for Dartz) in the [Pegasus sandbox](setup.md#study-the-games-own-characters):
   its planes, nose wedge, mouth slit and eye construction are already the game's.
3. **Make it the character's**: mirror the good half if the original is lopsided (Pegasus's Millennium Eye side), keep both
   eyeballs as the normal eye.
4. **Fit it to the reference's proportions with one smooth warp**: landmarks on both (each eye's inner and outer corner, top and
   bottom, the nose tip, the chin, the mouth's corners, the face's outline at a few heights), a thin-plate warp (φ = r) from one to
   the other, the hairline held still and the neck moved with the chin. The face, its eyeballs and its mouth piece move together,
   so nothing separates. Keep the original's depths where they carry the look (the nose wedge, the eyeballs' depth behind the lids).
5. **Measure it**: mean distance to the reference's surface (Dartz: 0.32), no triangle turned over (each triangle's normal against
   its original), area stretch (Dartz: 0.9 to 1.6×), and the eye openings' outlines against the reference's.
6. **Rig it, then measure the eyes in motion** ([`task models:eyes`](checking.md#the-eyes-in-motion)), before painting them.
7. **Look at it from every angle** beside the game original and the reference, then in the game view's Picker and cut-ins.

Landmarks that worked: an eye opening is where a ray from the front hits the eyeball before the skin; take its inner and outer
ends and its top and bottom at the middle. Take the mouth's corners from the slit in the skin, not the mouth piece (wider). Take
outline points from the face's own surface at the same relative heights on both, ignoring side pieces (ears, temples) that would
pull the outline sideways.

## A head from code

For a character with no game face near it, `tools/models/animehead.py` builds a stylised head from a table of outlines: real eye openings with lid
walls, eyeballs behind them, a mouth that opens, and the weights. [The four references](pieces.md#the-four-references)
have theirs from it. `Head(rows, eye, nose, ...)`: the outline at each height, the left eye's opening, how far the nose stands out (1.5 to 2.4).

- **Hang the lids on `matuge` and `mejiri`, never on `mabuta_upper`**: the women's bodies fling it ([the spikes check](checking.md#the-eyes-in-motion)).
- **On the men's body (np005) pass `still=True`**: the game never binds its left eye's joints, and they hold an eyeball 12 units up, on the forehead. The
  eyes then follow the head alone; they turn so little in the sets that it doesn't show.
- **Closed eyes are a picture**, not a pose: skin over the eyeball and the lid's wall, and one lash line across both. The `smile` and `angry` pictures
  carry the brows and a bigger mouth; at 128 pixels a pose alone doesn't read.
- **Leave the teeth out of the mouth behind the lips**: they show as white specks along a closed mouth.

### How deep the eyeball sits

`Head`'s `socket` is how far behind the skin the eyeball lies. The lid's wall fills that distance and is painted near-black, so from the front it is a
fine line and from three quarters it is a slab as wide as the socket is deep. All four references had 0.9 at first: every check passed, the portraits
looked right, and the far eye of a turned face was half black (seen on Odo at the end of `damage_01`, in the real game, 2026-12-23).

| The eyes | `socket` | Why not less |
| --- | --- | --- |
| Still (`still=True`, np005) | 0.5 | nothing moves, so nothing can come through; 0.3 looked no better |
| Moving (np003) | 0.7 | at 0.5 the turning eyeball came through the skin in one or two sets (`task models:eyes`, `through`) |

These are the defaults now. To see what a dark area really is, paint the lid's cell of the face's picture red on a copy of the file and render the same frame:
red where the black was means the wall, so the depth is wrong and not the paint.

## Eyes

- **The opening's shape is the character's**: Dartz's is a slanted almond, flat underneath, rising to a sharp outer corner. The
  warp set it from the reference; compare the outline from the front against the reference's.
- **Draw the iris where it shows.** The opening frames only a band of the eyeball's picture (the lower part of Pegasus's drawn
  iris). Trace the opening from the front onto the picture (a ray per point, its UV where it hits the eyeball) to know where that
  band is, then draw the iris in the face's own coordinates: for Dartz a large iris whose **top third is tucked under the upper
  lid**, a strip of **white below**, a soft shadow under the lid, the highlight on the **same screen side on both eyes**.
- **Two eye colours need two spots on the picture.** A mirrored eyeball shares its twin's UVs; give one eye its own copy of the
  iris area in free space and move its UVs there (Dartz: right eye teal, left gold, as the anime has them).
- **From the side, a thin dark line inside the lid is right**: those are the lid's walls, and the game's Pegasus shows them. A slab
  as wide as the iris is not: the eye joints are holding the eyeball off its place ([below the joints](#faces-that-move)). Moving the
  eyeball forward, bending it up to the rim and painting the walls pale were all tried on Dartz and each broke another angle.

## Mouth

A **closed mouth at rest** (Dartz's serene look): move each vertex of the slit's lower edge onto its upper-edge partner, so the
slit is a line and the teeth behind can't show. The lip joints still pull the lips apart in the damage and shock sets. Pick the
slit's vertices by their lip weight (0.45 or more): the mouth piece's own edge carries 0.2 lip weights and would be dragged onto
the lips too.

## Ears

A character whose hair covers the ears (Dartz) should not show them: from the front the ear cups appeared as skin bumps beside the
eyes. Fold them flat against the head and paint them the hair's inner colour, or (better, as Dartz's) **delete the ears and their
cups and let the head's cap cover the place** ([heads and hair](heads-and-hair.md#close-the-head-as-the-game-does)).

## Painting a face

[Painting](painting.md) has the pictures. On a face in particular:

- **Paint flat**: one skin tone, one hard shade (under the jaw, down one side), ink lines along the jaw and nose, the nose a thin
  line, the mouth a short stroke.
- **The profile carries the depth**: a nose that stands out, a chin forward, a jaw corner, a skin plane from the nose back to the
  ear with an ink line along the jaw; long hair hangs *behind* that plane.
- **Put every hard paint edge on a mesh edge, and shape it in the mesh.** Dartz's earlier face showed notched corners on the jaw
  shade because the edge loop under it zig-zagged; moving that loop's vertices onto one smooth line fixed it with no repainting.
- **Fix depth freely, width and height carefully.** Pushing a nose forward or cheeks back moves vertices along the line the front
  camera looks down: the paint seen from the front stays. Narrowing or lengthening a painted face drags its painted features and
  shade planes with it (a narrowed cheek turned a shade plane into a dark band): change proportions with the paint, or model the
  features as pieces, as the game does.
