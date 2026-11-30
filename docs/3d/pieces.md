# Pieces and motion of your own

[Back to the guide](README.md)

## Recipes by kind of piece

Every worked example is a Blender script in `tools/models/` that builds the piece from code: read them for the weighting.

| Piece | Weight to | Notes | Example |
| --- | --- | --- | --- |
| **Hair that swings** | crown and fringe on `neck_face`; the back down `hair02`, `hair03`, `hair4`; side locks down `hair_L11`, `hair_L12`, `hair_L1rim` (and `hair_R…`) | A lock swings about the last joint it is weighted to. Separate locks leave the head open: [close it](heads-and-hair.md#close-the-head-as-the-game-does). Mind [the picker's height](heads-and-hair.md#the-pickers-height-limit) | `dartz-hair.blender.py` |
| **Cape** | top edge `mant_root`; the middle down `mantC_1`, `mantC_2`; each side down `mantL_01`–`03` and `mantR_01`–`03` | Two-sided cloth. Swing is baked in every cut-in, and the baked links are pushed out of simple capsules on the legs, hips, torso and arms; the cloth between the links is not collided, so keep the model clear of the body at rest | `dartz-cape.blender.py` |
| **Long robe, skirt** | the six skirt anchors `skirt_L1_01`/`02`, `skirt_L2…`, `skirt_L3_01` and the right side's, by angle round the body, then down each chain by height | Swings below the hips and is pushed out of the legs and hips. The legs inside stay visible if the trousers are lighter than the robe | `robe-skirt.blender.py` |
| **High collar** | from `neck` at the base to `eri_L` (figure's left) and `eri_R` at the top | The rig has no left rim joint | `high-collar.blender.py` |
| **Outfit (body clothes)** | [the body's table](character-file.md#the-body-is-weighted-as-the-game-weights-its-own) | One mesh: jacket, trousers and boots together, like the game's `mb…` parts. **No hands**: the sleeves end closed at the wrists | — |
| **Face** | painted on: all on `neck_face`; eyes and lids modelled: the face joints, marked `yo3_face` = `rigged` | A whole head, one mesh. Up to four more pictures for the duel faces | [Faces](faces.md); `sample-face.blender.py` (rigged) |
| **Accessory, glasses** | `neck_face` (masks, glasses, hair ornaments) or a body joint | Small. Name the material `accessory…` or `glass…`. A figure wears any number. Seat it on the surface ([pieces worn on the head](heads-and-hair.md#pieces-worn-on-the-head)) | `sample-glasses.blender.py` |
| **Duel disk** | the disk joints `disc_root` and the arc joints | The converter gives it a `duel_disc_NAME` frame. The arcs keep the game's motion: a disk can't add moving parts of its own | — |

The shared helper `blender_part.py` builds a mesh from game coordinates, weights chains and paints a picture. `build-parts.sh`
(`task models:parts`) rebuilds the committed examples.

## Bones and animation of your own

A piece can bring bones the game doesn't have, and move them: wings, a tail, a mechanical arm, a disk's moving piece, a hanging
charm. Add the bones in Blender, key them in actions, and export; the check, the preview and the game do the rest.

**1. Add bones.** In Edit mode on `rig`, add bones and **parent each one to a rig bone** (or another new bone of yours): wings from
`upper_02`, a tail from `under`. Names the rig doesn't use, letters, digits and `_` (`wing_L_01`; at most 31). Don't start a name
with `mant`, `skirt`, `eri_` or `hair` unless you want the baked swing on it. The rig's own bones still may not be moved or renamed;
the check says so, and says if a new bone sits where a rig bone does under a near name (a renamed bone).

**2. Key them in actions.** The scene runs at **30 frames a second**: one Blender frame is one game frame, and frame 1 is the first.
One action per animation set you want to change, named for the set:

- the set's name without its last letter, `summon_00`, or with it, `summon_00c`, or its **number** 0 to 52 (`3`);
- or a prefix with a `*`: `summon_*` is every summon set (3 to 14), `attack_*` the attacks;
- or `all`: a **loop** that plays over every set (the picker's idle included), repeated to the set's length. A named action replaces
  `all` for the joints it keys, in its own set.

Key in **bone-local rotation** (any mode); location keys of a new bone work too; **scale keys are ignored**. Keys on the donor's own
bones (arms, head) are left out, as the game's keys move those; keys on the cape, skirt, collar and hair joints replace the game's
and the baked swing in that set. Export with Animation on, actions mode.

The game's own motion lives in the character file as actions named `NN name` (`46 posture_00a`, marked `yo3_motion`); they travel
with an export and the part check lists them as warnings it ignores ("not the name or number of one of the 53 sets", "move the rig
bones … left out"). That is expected.

**Which set is which.** The 53 sets, by number, with np005's length in frames (the picker and the talk play 46; the others are the
cut-ins):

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

(Which of the three variants of a set a cut-in plays is the game's choice. Use `all` for what should always move, a named action
for a moment.)

**Make the `all` loop fit the idle.** The idle is 91 frames, 90 between its first and last key, and it loops: a loop of **30
frames** (keys at 1 to 31, the last pose the first) repeats three times and closes; 18, 45 and 90 do too. The check warns otherwise.

**3. Check and look.** `task models:check -- wings.glb` lists each action (its set, frames, joints) and warns for a misnamed set, keys
between frames, a loop that doesn't fit the idle, and keys on bones the game moves. `task models:preview -- wings.glb --npc Dartz
--slot accessory --mode add --anim summon_00c,posture_00a` shows the picker, the poses and GIFs.

**A worked example: `tools/models/angel-wings.blender.py`** (`task models:parts` builds it into `own:angel_wings`): four new bones,
`wing_L_01`/`wing_R_01` from `upper_02` and `_02` from them, a fan of rigid feathers on each; an `all` 30-frame flap and a
`summon_00c` that opens the wings. The helpers `add_bones` and `action` in `blender_part.py` do steps 1 and 2.

**Name the material `body…`, not `accessory…`, for wings and other pieces that sit behind the body**: live, wings with an
`accessory…` material showed over the chest in the cut-ins.

**Limits.** Keys are rotation (and location) of your own bones and of the cape, skirt, collar and hair joints. A player item keeps no
animation. The disk's arcs stay the game's. A bone's motion is the same whoever wears the part.
