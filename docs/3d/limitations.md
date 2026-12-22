# Limits, quirks and decisions

[Back to the guide](README.md)

## What isn't possible yet

Tell the developer before planning around any of these:

- **Moving the face joints.** Their pivots are the game's; a face whose eyes sit elsewhere turns them about an off-centre pivot
  ([faces](faces.md#faces-that-move)).
- **Scale keys, and animation on a player item.** Your motion is rotation and location keys, layered on the game's
  ([motion of your own](pieces.md#motion-of-your-own)).
- **New animation sets.** The game plays its 53 sets by number; a layer changes them, it can't add a 54th.
- **Cloth between the links.** Collisions keep each baked link out of the body's capsules; the cloth between two links, and anything
  that isn't a link, can still pass through.
- **Disks with moving parts of their own that the disk's arcs key.** A new bone on a disk part can move with your action; the arcs'
  own bones keep the game's keys.
- **Textures above 1024.** 512 and 1024 work but add nothing at the game's resolution.
- **Per-pair items.** A front hair can't have its own version for each back hair, and an eyes item and a mouth item worn together
  show the mouth item's face.

## Quirks to know

Accepted, because the game does the same or the cost of a fix is worse:

| Quirk | Why it stays |
| --- | --- |
| A `yo3_width` other than 1.0 moves a disk or a cuff by a few pixels in Blender's view | The game widens the skeleton before posing it, Blender the posed figure. The check warns; model the build in the mesh and keep 1.0. |
| From the side, an eye's inner corner shows a thin dark line | The game's Pegasus shows the same: it is the dark planes inside the lid. A slab as wide as the iris is a fault ([the eyes in motion](checking.md#the-eyes-in-motion)) |
| Eyes slide a little in the cut-ins | The eye joints turn them about the game's pivots; Yami Yugi's leave their usual place by 0.8 at most, Pegasus's by 0.6 |
| Background between hanging hair locks and the cheek, neck or shoulder | Hair design: separate locks. The head itself is closed ([heads and hair](heads-and-hair.md#close-the-head-as-the-game-does)) |
| The part check warns about UVs past 0–1 on a face started from a game head | The game's own face uses them |
| After a change to the body's motion, the cape and hair swing in Blender as before until the next export and `task models:motion` | Blender's swing is made from the figure installed for the character; the game bakes it from the changed motion ([pieces](pieces.md#motion-of-your-own)) |
| A rigged face runs above the game's triangle budget | Eyeballs, mouth piece and a skull cap; keep it near (Dartz 1,558) |

## Tried and dropped

So nobody has to try them again:

| Approach | What happened |
| --- | --- |
| Hand-built heads (rings of vertices, triangulated fills, procedural scripts) | Rough, quirky at angles, "bulky but famished"; many rounds never got there. A game head reshaped to the character did in one |
| A human base mesh (MPFB/MakeHuman) fitted to the designer's face | Realistic topology under anime paint looked like cheap CG, not like the game |
| Image-to-3D generators | Kept off by the owner's choice |
| The designer's 3D model as the head | It has no skull under its hair, and its pieces overlap the face's edges; it was the reference for the face's proportions instead |
| Remapping each face triangle to one flat colour | Lost the ink lines, which come from triangles straddling a swatch's edge; the colours were repainted in place instead |
| Recolouring the game's iris | Its drawn iris sits low in the opening; Dartz's irises were drawn new, up under the lid |
| Bringing the eyeballs forward to hide the inner-corner wedge | Parts poked through the skin beside the nose; the cause was the eye joints' hold ([the eyes in motion](checking.md#the-eyes-in-motion)) |
| Pale lid walls, or the eyeball bent up to the lid's rim (2026-12-22) | Lavender lids when the eyes close and a slab across the iris; a jagged lid line |
| Pushing an eyeball's edge straight back out of the skin | It came out at the temple, where the head curves away; it goes toward the inside of the head |
| An inner hair curtain behind the locks | Changed nothing as built then (the gaps were in front of it). A two-sided sheet from the lock to the side of the head does close the ones beside the face ([heads and hair](heads-and-hair.md)) |
| A skull the size of a head under the hair | Closed the head seen from inside, not the gaps seen from the cameras; inflating it to the hair did |
| Building Blender's motion from the exported pieces (`--parts-dir`) | Worked, but the root cause was a missing bind; fixed in the library instead |
| Hair made from scratch for Dartz (2026-12-22) | Lacked too much beside his own hair, which was repainted instead |

## Tool bugs found and fixed

| Date, commit | Bug | Fix |
| --- | --- | --- |
| 2026-11-30, `366ae23` | Blender's motion threw a face weighted to `L_eye` 17 units off the head on body 5 (Pegasus's body weights only `R_eye`), while the game drew it right | `render::rig_inverse_binds`: a joint neither the figure nor the donor weights is bound where the rig has it (an `L_` joint at the mirror of its `R_` twin, a face joint where the avatar faces bind it). Test in `crates/yo3-data/tests/models.rs` |
| 2026-11-30, motion layers | A rig that had never played an action exported none (Blender's glTF exporter skips a rig without animation data), and every export sampled the game's 53 sets into the glTF for nothing | `export-part.py` gives the rig animation data and exports the file's own actions only (the exporter's action filter); a new bone's actions in a fresh file now reach the game. Test `test_gameview_blender.py` `Layers` |
| 2026-11-30, `character.py` | The export reused expression pictures an earlier file had left in `logs/models/character/.summary/images`, so Dartz's install stopped on the old face's 1024 pictures his rigged face no longer has | The summary folder is emptied before each run |
| 2026-11-30, `28249d7` | Saving in the Picker or Cut-in view wrote the view into the file: the export made Dartz twice as tall, left out the janken hands the view hid, and a smile shown dropped the neutral picture | `gameview.designed()` and save handlers: every save, the check and the export read the design. Test `tools/models/test_gameview_blender.py` |
