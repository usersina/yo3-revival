# How the game builds a character

[Back to the guide](README.md)

You don't make a whole game model. The game's models carry a skeleton and **53 animations** the game plays by number; you don't
make those, but you can change them with [motion of your own](pieces.md#motion-of-your-own), layered on the game's. A character is
assembled from pieces on one of the game's bodies.

## Donors and parts

- A character stands on a **donor**: one of the game's 25 NPC bodies. It lends its skeleton, its 53 animations, its cameras and
  its stance. Most men use body 5 (Pegasus's), most women body 3. [Which donor](donors-and-figures.md#which-donor).
- The donor's own head and clothes are removed, and the character **wears parts**:
  - the game's avatar parts (hair `mh…`/`fh…`, faces `mf…`/`ff…`, clothes `mb…`/`fb…`, accessories, glasses, disks);
  - **parts of ours**, made in Blender: `own:NAME`, installed in `crates/yo3-data/assets/parts` (reworked from the game's: `assets/konami-based/`).
- Parts are **skinned to the donor's joints by name**, so they move with the animations. Hair, capes, skirts and collars have extra
  joint chains; their motion comes from the game's player animations (the *avatar master*), and a **baked follow-through** adds
  swing in every cut-in.
- A text line in the character's file under `engine/added/npcs/custom/`, the **figure**, lists what the character wears plus height, build and duel disk:

  ```text
  avatar:own:dz_outfit,own:dz_face,own:dz_hair,own:dz_acc,disk=own:dz_disk,hands=own:dz_hands,scale=1.0,width=1.0
  ```

  [The figure line](donors-and-figures.md#the-figure-line) has every option. `task models:character` writes it for you.
- The player's launcher builds the final model on their machine from their own game files and our parts. That is why no game
  file is ever in the repository.

## The skeleton you weight to

The character file's `rig` is the donor's skeleton (`tools/models/export-rig.py` builds it), at the place each joint is bound:

- a joint the donor's own body weights sits where the donor binds it;
- a left joint the donor lacks sits at the **mirror of its right twin** (Pegasus's body weights `R_eye` but not `L_eye`: his
  left eye is the Millennium Eye);
- the face joints no donor mesh weights sit where the game's avatar faces (`mf001`, `ff000`) bind them;
- the avatar master's chains (cape `mant_*`, skirt `skirt_*`, collar `eri_*`, extra hair joints) are added where the donor lacks them.

**Never move, rename or apply transforms to `rig`.** The converter refuses a bone moved more than 0.75 units. Bones of your own
are allowed: [pieces](pieces.md#bones-and-animation-of-your-own).

## How a part is skinned

A part stores, for each joint it is weighted to, an **inverse bind matrix**: the matrix that undoes the joint's rest place. A part
exported from Blender binds each joint as a pure translation at the rig's place. Each frame, the game multiplies a joint's posed
matrix by that inverse bind and moves the part's points with it.

For the **face joints** (eyes, pupils, lids, brows, lips, jaw) of a figure wearing a face of its own, the game uses **the part's
own face joints and the avatar master's keys for them**, not the donor's (`figure.rs`, `remove_face_detail`): the game's bodies
lay their faces out differently from the avatar parts. A face weighted to the face joints therefore moves the same way on any
donor. [Faces](faces.md#faces-that-move) has the joints and what they do.

The motion you see in Blender is made by the same code (`crates/yo3-data/examples/figure_motion.rs`, `task models:motion`): each
set's skinning matrices, frame by frame, turned into keys on `rig`. Every joint needs a bind there too: before 2026-11-30 a joint
neither the figure nor the donor weighted (np005's `L_eye`) had none, and Blender threw a face weighted to it 17 units off its
head while the game drew it right ([the fix](limitations.md#tool-bugs-found-and-fixed)).

## Drawing, cameras and size

- **No lighting.** Each picture is drawn as painted (the one wired to Base Color, filtered as the client filters it). All shading
  is painted: [painting](painting.md).
- **Back faces are dropped.** Normals must point outwards; a surface seen from both sides needs two layers.
- **The picker** shows animation set 46 (the standing loop) through the donor's picker camera: head and chest. The talk scene
  uses the same body, larger. **The cut-ins** each have their own camera, keyed per set.
- **Height and build**: the figure is `scale` × 172 units tall and `scale × width` across and through. Above `scale` 1.0 the
  picker's and cut-ins' cameras are taken out as far, so the frame follows a tall figure: **a piece that pokes out of the frame
  pokes out at any height above 1.0** (only its own height matters: [the picker's limit](heads-and-hair.md#the-pickers-height-limit)).
  The game widens the skeleton before posing it; Blender's game view widens the posed figure, so a `width` other than 1.0 moves a
  disk or a cuff by a few pixels in some poses ([quirks](limitations.md#quirks-to-know)).

## What the game is, for checking

The launcher's renderer (`crates/yo3-data/src/render.rs`, `figure.rs`) builds and draws figures exactly as the game does; the
preview, the portraits and duel faces and **Compare with game** all use it. When Blender's game view and that renderer agree
within a few pixels, the game shows what Blender shows ([checking](checking.md#compare-with-game)).
