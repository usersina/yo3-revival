# The character file

[Back to the guide](README.md)

A character is **one Blender file**, and that file is the source of truth. It holds every piece the game asks for, each in its
place and named as the rules below say, and it says which character it is. One command makes the character from it
(`task models:character -- FILE.blend`, [export](export.md)); it never changes the design. The same rules run inside Blender
(the panel's Check, or Text editor > `yo3_check.py` > Run Script; `tools/models/charspec.py` holds them). Each rule exists because
breaking it broke a character in the game.

[Setup](setup.md#start-a-characters-file) starts the file. Work in it, and only there: replace the doll piece by piece (the
outfit over its body, the hands over its hands), paint, play the sets, run the check. Never move, rename or apply transforms to
`rig`; never delete the `REF_*` objects (they are never exported).

## What the file holds

- the scene properties (below), filled in from the character's entry;
- `rig`, the donor's skeleton, with the game's **53 animation sets as actions**, each set's cut-in camera, and which janken hand
  the game shows in each frame ([game view: motion](game-view.md#see-it-move));
- **the body's duel disk and cards** as references (`REF_*`, `yo3_prop`): the game puts them in every figure's hands, so the
  game view shows them; the disk steps aside when the file has a disk of its own;
- the game's body, face and six hands as references (`REF_body`, `REF_face`, `REF_opt11_goo_L`…), and height marks (neck 153,
  crown 171, full height 172);
- the texts `yo3_check.py` (the rules), `yo3_motion.py` (plays a set), `yo3_helpers.py` and the loader `yo3_game_view.py`.

## Say which character it is

Scene > Custom Properties:

| Property | Required | What it is |
| --- | --- | --- |
| `yo3_npc` | yes | The character's name in `engine/added/npcs/`: `Dartz` |
| `yo3_prefix` | yes | The pieces' names: `dz` makes `own:dz_hair`, `own:dz_outfit`… Lowercase letters, digits and `_`, at most 9 |
| `yo3_donor` | yes | The game body it stands on ([which donor](donors-and-figures.md#which-donor)); the starter sets it |
| `yo3_scale` | no | Height against the donor, 0.6 to 1.3. Use 1.0, the game's height ([the standard](standard.md)). Absent: the character keeps its current height |
| `yo3_width` | no | Build, 0.7 to 1.4. Keep 1.0 and model the build in the mesh ([why](limitations.md#quirks-to-know)) |

## One collection per kind of piece

The game puts a character together from separate pieces it knows by kind, so each piece goes in the collection of its kind.
Nothing else may sit in a part collection; references are named `REF_*`.

| Collection | Holds | Becomes | Material names start |
| --- | --- | --- | --- |
| `face` | the head's skin and its eye and mouth pieces: **one mesh** | `own:PREFIX_face` | `flesh` or `eye` |
| `hair` | the hair | `own:PREFIX_hair` | `hair` |
| `outfit` | the body and its clothes, **without hands** | `own:PREFIX_outfit` | `body` |
| `cape` | a cape (optional) | `own:PREFIX_cape` | `body` |
| `accessory` | jewellery, glasses, ornaments (optional, any number) | `own:PREFIX_acc` | `accessory` or `glass` |
| `disk` | the duel disk (optional) | `own:PREFIX_disk` | `ddisk` |
| `hands` | **the six janken hands** | `own:PREFIX_hands` | `body` or `flesh` |

Every mesh needs: an Armature modifier on `rig`, vertex groups named for its bones (at most 4 a vertex, summing to 1), a UV map,
and its picture in an **Image Texture wired to Principled BSDF > Base Color**. That is the one picture the exporter writes: a look
wired to Emission (common in unlit review scenes) exports as nothing. Add `ALPHA_` before a material's name for blending; keep one
or two materials per piece.

## The body ends at the wrists

The game's bodies have no hands. **Its hands are six separate meshes** the animations show and hide frame by frame (a fist,
scissors, an open hand, each side), and the cards in hand are placed for them. A body with hands of its own shows two pairs.

- End both sleeves at the wrist: `REF_wrist_L` and `REF_wrist_R`, x = ±64.5. Nothing of the outfit above the hips may reach more
  than 2 units further (a bare forearm may overlap the hand's base, which begins at 63.8: the doll's ends at 66).
- **Close each sleeve's end** when it is wider than the hand's base (7 units either way): model the cuff's end face, or its
  inside, in the cloth's colours. An open wide end shows the sleeve's hollow inside around the hand.
- **Keep the arms on the game's arm line**: every slice of the arm, from the shoulder out to the cuff, centred 139.8 high and 1.5
  deep, as `REF_body`'s and the janken hands are. The check fails a 4-unit slice more than 1.5 off. A forearm that sagged 4 units
  brought the cuff round the hand off-centre.

## The body is weighted as the game weights its own

The game moves an arm by its shoulder, upper arm and forearm joints, and keeps the shoulder's shape with a joint of its own
(`shoulder_exp`). Weights automatic tools give put the shoulder's top on the neck and the cuff on the hand: a raised arm then
stretched into a tube and the cuff twisted with every gesture.

| Region (the left side; the right mirrors it on `R_`) | Joints |
| --- | --- |
| Chest's middle (\|x\| under 11) | `upper_01`, `upper_02` only: never an arm or shoulder joint |
| Shoulder, from the neck out to about 18 units | blends `upper_02` → `L_shoulder` → `L_arm_01`, as Mai's and Pegasus' do: half `upper_02` at 8 units, nearly all `L_shoulder` at 12.5, half `L_arm_01` at 15.5, all of it from 18.5. Under the arm the chest's side stays on `upper_02` to 12.5 (the tables: `tools/models/doll-base.blender.py`) |
| Upper arm, to the elbow (37.5) | `L_arm_01`, then one ring at half `L_arm_01` and half `L_arm_02` at the elbow, as the game's Pegasus. Keep ink lines off the inside of the elbow: they meet when it bends |
| Forearm and cuff, to the wrist | `L_arm_02` alone. **Nothing on `L_hand`** |
| Above the shoulders (collar, neck) | `neck`, `neck_face`. **No `neck` or head weight past 16 units out** |
| Hips, legs, feet | `under`, `L_leg_01` (thigh), `L_leg_03` (shin), `L_foot_01` |
| A coat's tails, a robe | the skirt chains: [recipes](pieces.md#recipes-by-kind-of-piece) |
| Head pieces | `neck_face` (on a donor whose head joint is `face`, that one), and the face joints for a rigged face ([faces](faces.md#faces-that-move)) |

## The six janken hands

In the `hands` collection, six meshes named exactly as the game names them:

| Mesh | Shape | Side |
| --- | --- | --- |
| `opt11_goo_L`, `opt12_goo_R` | fist | left, right |
| `opt13_choki_L`, `opt14_choki_R` | scissors: two fingers **together**, the thumb out beside them | left, right |
| `opt15_par_L`, `opt16_par_R` | open hand: straight, fingers together and flat, the thumb a little out | left, right |

- Model each over the game's own (`REF_opt11_goo_L`…), at the wrist. Same place, same size (about 15 long and 10 across), same
  pose: the cards are placed for those shapes.
- **The scissors hand holds the cards**: a drawn or played card lies under its two straight fingers, on the palm's side. Check it with
  `REF_opt01_tefuda_omote` shown: the card touches the fingers from below and nothing cuts it. A hand that sags at the wrist leaves
  the card floating over the back of the fingers (Dartz's did, by about 3 units at the fingertips).
- **The mannequin's hands already do all this** (2026-12-23): start from them and only paint. A file begun before then: replace its six
  hands with the mannequin's, or run `tools/models/doll-base.blender.py`, which bends the old ones under the card and weights its arms.
- Each is rigid: one vertex group, `L_hand` (or `R_hand`), weight 1 everywhere.
- Paint them in the face's skin, with the face's two tones (the face must match them, not the other way round:
  [painting](painting.md#skin)). About 300 to 450 triangles each.

## Modelling rules

**Pose and axes.** Model on the rig in its **bind pose**: a T-pose 172 units tall, feet on the ground. In Blender's front view the
figure faces you, and **+x is the figure's left** (Dartz's gold left eye is at +x).

**Weights.** Vertex groups named for the rig's bones; each vertex's weights sum to 1 (the converter keeps the 4 largest); a rigid
piece is one group at 1.

**Faces and polygons.**

- The game hides back faces: normals must point outwards (Overlays > Face Orientation shows blue outside). A one-sided shell, like
  hair, needs its outside facing out. A surface seen from both sides needs two layers.
- Keep near the game's own budgets, in triangles (the check warns above them):

  | Kind | Triangles |
  | --- | --- |
  | Hair | 300–3,100 |
  | Clothes | 5,000–7,800 |
  | Accessories | up to 1,500 |
  | Disks | about 1,000–1,300 |
  | Faces | 600–1,050 (a rigged face with its eyeballs, mouth piece and a skull cap runs higher: Dartz's is 1,558) |

  The format's hard limit is about 21,000 triangles a mesh.

**Height and the camera.** The picker's camera frames a 172-unit figure and follows a taller one (`scale` above 1, up to 1.3). The
tallest point still has to fit: [the picker's height limit](heads-and-hair.md#the-pickers-height-limit). Spiky hair and hats are
the usual culprits.

**Pictures.** [Painting](painting.md): PNG, a power of two each way, 256×256 to use, no lighting.

## Helpers for a model made elsewhere

A model brought in from elsewhere usually breaks several rules at once. `yo3_helpers.py` in the file (or
`tools/models/helpers.blender.py` headless) has one step for each, to run **by choice**. Each changes your file: look at the
result, keep it or undo it, and save. They are a start, not a finish.

| Step | What it does |
| --- | --- |
| `wire` | puts a material's Emission picture on Base Color |
| `armline` | moves each slice of the arms onto the arm line, faded in over the shoulder; the disk and cape move with it |
| `wrists` | cuts the outfit's arms with a straight plane at the wrists, deletes what is beyond and closes each sleeve's end in one colour of its cloth |
| `arms` | weights the shoulders and arms by the table above |
| `face` | puts the whole face on `neck_face` (for a face whose eyes are painted on) |
| `hands` | puts six game-shaped hands (the doll's) in the `hands` collection, painted in the face's two skin tones |

```bash
blender --background dartz.blend --python tools/models/helpers.blender.py -- --do wire,armline,wrists,arms,face,hands --save
```

## Before you start a character

- Say where the model and every picture come from, with any attribution written down.
- Agree the character's name, prefix and donor with whoever adds it to `engine/added/npcs/`.
