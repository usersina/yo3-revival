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

## Clothes that hold in motion

Learned rebuilding Dartz's clothes (2026-12-23). A coat that looks clean at rest fails in the cut-ins, always in one of these ways:

- **The sleeve** narrows steadily from shoulder to cuff, with no waist at the elbow. One ring sits on the elbow (x 37.2) at half
  `arm_01` and half `arm_02`; the ring before it (33.6) is all upper arm, the ring after it (39.7) all forearm. Check it with
  [the sleeves in motion](checking.md#the-sleeves-in-motion).
- **One piece runs well inside the next**: the sleeve 3 units into the cuff, and into the shoulder piece. Edges that only meet at rest
  open in motion.
- **A shoulder piece follows the sleeve under it**, not a rule: its rim's weights were solved over all the sets so that the arm neither
  comes through nor leaves a gap.
- **Cloth seen from behind needs its own faces, with their own points.** The game doesn't draw a face turned away, so a lining that
  turns over in a raised arm is a hole. A reversed copy that shares its points is silently deleted by Blender.
- **A cord or a chain** lying on the cloth takes its weights from the nearest point of that cloth, or it sinks in when he bends.
- **Weld what touches** (same place, same weights) before the export: the wrist check reads an unwelded rim as open.
- **Paint**: flat tones, fold wedges, ink on real edges only. An ink line across a joint folds into a knot when it bends.

## Clothes from code

`tools/models/garment.py` builds clothes as clean pieces, `garment.blender.py` moves them in and out of Blender, and `clothpaint.py`
paints them (it needs pycairo).

1. **Cut** what follows the body from the mannequin, so the piece starts with its weights:
   `blender --background DOLL.blend --python tools/models/garment.blender.py -- --cut OUT.npz bodice:430:.45:0:14.2:103:146.6`
   (name, triangles, how far out, then the planes in x and z). `x0 = 0` cuts one half, for use inside `mirrored()`.
2. **Build** the rest with `Garment`: `grid` for skirts, belts, bands and drapes (rows of points, `closed=True` for a tube), `plate`
   for flat ornaments, `cap` to close an end, `lined=` for cloth seen from both sides. `inside` turns every face outward.
3. **Put** the pieces and their picture into a character's file with `--put`.
4. **Look in flat colours first**, all round and in the game's poses, and paint only once the shape is agreed.

### The four references

Four whole characters made this way are in `tools/models/figures/`, one for each kind of body. They are original people, there to copy from: none is an
opponent in the game.

| Folder | Body | What it shows |
| --- | --- | --- |
| `linden` | a woman (np003) | a long dress, puffed sleeves, a straw hat with a veil, a braid |
| `juno` | a woman (np003) | trousers, a short jacket, a fleece collar, short layered hair, goggles, a rope belt |
| `bram` | a man (np005) | a belted coat to the thigh, a turned-up collar, sea boots, a beard and moustache, a knit cap |
| `odo` | a child (np005 at 0.78) | a bigger head on a small body, a loose jumper, shorts and bare knees, a scarf, a kite on the back |

Each folder is a character's source: `figure.json` (its body, what is cut from the mannequin, which piece goes where), `shape.py` and `paint.py`. Its file is
built from them, the same every time: `python3 tools/models/figure.py bram OUT.blend`. Start from a copy of the nearest one. `figurekit.py` has what they
share: bands that follow the body, cuffs, wrists, blades of hair, a child's head. For the game, a character also needs
[its file](../custom-npcs.md) under the same name; then `python3 tools/models/character.py OUT.blend` checks, exports and installs it.

### What they taught

- Long hanging pieces on the women's hair joints (`hair_L02`, `hair_Lrim`) are thrown about in the big moves. A piece that should
  lie still takes the weights of the chest under it, blended into `neck_face` at the top.
- Where a bare arm meets a sleeveless top, draw the arm in a little under the cloth, or it breaks through when the arm rises.
- **Give every open cuff a skin wrist**: a tube from inside the cuff (`L_arm_02`) to the hand (`L_hand`), its weights shared out along it. Without it
  the hand floats beside a hollow cuff when it turns, worst in `damage_00b`. The game's own bodies have one.
- Cloth hidden under a collar takes the collar's weights, or it comes through when the neck bends.
- A ring seen from the front needs its inner wall to face the middle; a lens or gem that meets the rim needs no inner wall at all.
- End a cut sleeve inside its cuff: past x 63.5 its open end counts as an open wrist, and the file's check stops there.
- A coat or jumper to the thigh hangs from the hips and shares each leg's swing, more towards the hem and blended across the middle. Measure it from the
  coat and the body together: the seat stands out further than the coat's back.
- **A child** is a figure at `scale` 0.78 with the head made 1.24 times bigger in the mesh (`bigger_head`), clothes cut a little loose, and a long hem over
  shorts to shorten the legs. The cut-ins' cameras come down to it.
- Stripes can't cross the shoulder: the body's run flat and the sleeve's run round, and they meet in teeth. Leave the yoke plain.
- A hood needs its `inside` point to follow the head's height; one fixed point turns some of its faces the wrong way.

## Motion of your own

Any set's motion can be changed in Blender: an arm raised higher in a summon, a tilt of the head in the idle, the hips forward in an
attack, a nod in every set. **Every action of yours is a layer on top of the game's motion**: the game's keys stay as they are and
your change goes on them, in Blender as in the game.

1. Open the file (`task models:open -- FILE.blend`), choose **Picker** or **Cut-in** and the set, and go to the frame.
2. In the panel's *Motion* box: **Edit this set** (an action named for the set, `summon_00c`) or **Edit every set** (the loop `all`).
   The rig goes into Pose mode, its bones drawn as thin sticks over the figure.
3. Select a bone, turn it (R) or move it (G, the hips `under`), and key it (I). What you see is what you keyed: Blender keeps the game's
   action under yours and stores in yours only the change from the game's pose (Combine blending).
4. **Done** puts the game view back. **Compare with game** now also shoots each set you changed (`layers` in its shots) and proves the
   game shows the same.

How the layers add up, in Blender and in the game:

| Where | Your keys |
| --- | --- |
| The donor's own bones (arms, legs, head, hips) | on top of the game's keys in that set |
| Cape, skirt, collar and hair joints | on top of their swing; the swing itself is baked from the body's motion with your layers on it |
| Your own new bones (wings, a tail) | from their rest pose: the motion is yours alone |
| A set with both `all` and its own action | `all` (as a loop) first, the set's action on top |

- Rotation and location keys; **scale keys are ignored**. Key each bone in its own rotation (quaternion: the starter's bones are).
- **One action per set.** `summon_00c` and `summon_*` both for the same set: the game view plays the most specific, the game takes
  each bone from the last; keep one.
- **The swing in Blender follows your layers after an export**: the cape and hair in Blender's sets come from the figure installed for
  the character. After changing the body's motion, Export to game, then make the motion again (`task models:motion -- FILE.blend --npc
  NAME`) and the cape swings in Blender as in the game. Until then Compare with game may show the cape differing in the sets you changed.
- **What travels**: only your actions. The game's motion in the file (its actions `NN name`) is never exported; the player's launcher
  builds it from their own game files and puts your change on it (`yo3_data::rigs::layer`).
- A player item keeps no animation.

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
- or `all`: a **loop** that plays over every set (the picker's idle included), repeated to the set's length, its first key at the
  set's frame 1. A named action goes on top of `all` in its own set.

Key in **bone-local rotation** (any mode); location keys of a new bone work too; **scale keys are ignored**. A new bone's keys are its
motion from its rest pose; keys on the donor's own bones and on the cape, skirt, collar and hair joints are layers on the game's
([motion of your own](#motion-of-your-own)). Export with Animation on, actions mode (the export does).

The game's own motion lives in the character file as actions named `NN name` (`46 posture_00a`, marked `yo3_motion`); the export
leaves it out.

**Which set is which, and when the game plays it** (mapped from the client 2026-11-30: [client internals](../client-internals.md#which-motion-a-cut-in-plays)).
Each moment picks a motion; its **variant** (the set's last digit, `_00`, `_01`, `_02`) is how the duel stands for that duelist: `_00`
when the two duelists' LP are within 3,000, `_01` when 3,000 or more ahead, `_02` when 3,000 or more behind. Frames are np005's.

| Numbers | Set | Plays when | Frames |
| --- | --- | --- | --- |
| 0-2 | `draw_00`-`02` | the duelist's draw | 64 |
| 3-5 | `summon_00`-`02` | a Normal or Tribute Summon | 108 |
| 6-8 | `summon_10`-`12` | a Special Summon (an Extra Deck monster's arrival too) | 101 |
| 9-11 | `summon_20`-`22` | a Flip Summon | 79 |
| 12-14 | `summon_30`-`32` | **the ace monster's** summon (the duelist's configured ace) | 121 |
| 15-17 | `attack_00`-`02` | an attack on a monster | 71 |
| 18-20 | `attack_10`-`12` | a direct attack | 73 |
| 21-23 | `attack_20`-`22` | **the finishing blow** (the damage covers the defender's LP) or the ace monster attacking | 151 |
| 24-26 | `h_invoke_00`-`02` | a Spell or Trap activated from the hand | 57 |
| 27-29 | `h_invoke_10`-`12` | **the trump card** activated from the hand | 111 |
| 30-32 | `f_invoke_00`-`02` | a Spell or Trap activated on the field (a Set card turned up) | 77 |
| 33-35 | `f_invoke_10`-`12` | the trump card activated on the field | 137 |
| 36-38 | `m_set_00`-`02` | a monster Set | 50 |
| 39-41 | `set_00`-`02` | a Spell or Trap Set | 42 |
| 42, 43, 44 | `damage_00`, `01`, `02` | taking 1,000-1,999 damage, 2,000 or more, damage to 0 (under 1,000: the line only) | 72, 107, 71 |
| 45 | `shock_00` | the "surprise" reaction | 41 |
| **46-48** | `posture_00`-`02`: **the idle** (46: the picker and the talk) | standing | **91** |
| 49-52 | `turncall_00`, `turncall_loop_00`, `turncall_01`, `turncall_loop_01` | the turn call | 71, 121, 71, 121 |

No body cut-in: a Synchro Summon (it has its own animation), a monster's effect, the end of the turn. And not every time: the
first time each moment comes it plays, then the finishing blow, damage to 0 and the surprise every time, the ace summon, a direct
attack and the trump card every 2nd time, a summon, an attack on a monster, an activation and 2,000+ damage every 4th, a draw, a
Set and 1,000+ damage every 8th (the player's option for fewer cut-ins makes all but the first group every 8th).

So a character's own moment is a layer on the right set: Dartz's pose for his ace is `summon_3*` (`summon_30`-`32`, every standing),
his Seal of Orichalcos is `h_invoke_1*` or `f_invoke_1*`. The ace and the trump card are the client's per-duelist settings
(`ace_monster`, `trump_card`): the server sends every NPC's, ours and the game's, from `engine/added/npcs/` (`ace`, `trump`),
so Dartz's Orichalcos Shunoros and his Seal play those sets.

**Make the `all` loop fit the idle.** The idle is 91 frames, 90 between its first and last key, and it loops: a loop of **30
frames** (keys at 1 to 31, the last pose the first) repeats three times and closes; 18, 45 and 90 do too. The check warns otherwise.

**3. Check and look.** `task models:check -- wings.glb` lists each action (its set, frames, joints) and the layers on the donor's own
bones, and warns for a misnamed set, keys between frames and a loop that doesn't fit the idle. `task models:preview -- wings.glb --npc Dartz
--slot accessory --mode add --anim summon_00c,posture_00a` shows the picker, the poses and GIFs.

**A worked example: `tools/models/angel-wings.blender.py`** (`task models:parts` builds it into `own:angel_wings`): four new bones,
`wing_L_01`/`wing_R_01` from `upper_02` and `_02` from them, a fan of rigid feathers on each; an `all` 30-frame flap and a
`summon_00c` that opens the wings on top of the flap. The helpers `add_bones` and `action` in `blender_part.py` do steps 1 and 2.

**Name the material `body…`, not `accessory…`, for wings and other pieces that sit behind the body**: live, wings with an
`accessory…` material showed over the chest in the cut-ins.

**Limits.** Keys are rotation and location. A player item keeps no animation. A bone's motion is the same whoever wears the part.
