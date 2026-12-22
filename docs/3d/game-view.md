# The game view

[Back to the guide](README.md)

All the work happens in Blender, looking at the character exactly as the game will show it. Open the file with
`task models:open -- FILE.blend` ([setup](setup.md#open-a-file)); the **YO3** tab in the 3D view's sidebar (N) has everything.
The code is `tools/models/gameview.py`.

| In the panel | What it shows or does |
| --- | --- |
| **Model** | the bind pose at the rig's own size, with the references (`REF_*`): for modelling |
| **Picker** | animation set 46 through its own camera, at the character's height and build: what the NPC picker and the talk show |
| **Cut-in**, Set, Frame | any of the 53 sets at any frame through its cut-in camera; Space plays it, with the hands switching as in the game |
| **Motion**: Edit this set, Edit every set, Done | pose the rig on top of the game's motion in the set shown (or in every set: the loop `all`) and key it: your own motion, a layer on the game's ([motion of your own](pieces.md#motion-of-your-own)) |
| **Face** | neutral, smile, angry, shocked, closed: the duel faces, on the model (a picture each; a rigged face with no picture for one is posed in the duel faces, not here) |
| **Paint face** (brush) | the chosen face picture flat in an image editor beside the 3D view, with the mesh's UV lines over it, in paint mode. Every stroke shows on the model as the game draws it |
| **Check** | the character file's rules (the same as the export's) |
| **Compare with game** | the picker and four cut-ins rendered here and by the launcher's renderer, side by side with the difference (image `YO3 match`) |
| **Export to game** | saves (painted pictures included) and runs `task models:character`: check, export, install, preview, comparison |

What the game view does is what the game does: no lighting, each picture as painted (the one wired to Base Color, filtered as the
client filters it), back faces dropped, the figure `yo3_scale` tall and `yo3_scale × yo3_width` across, the cameras taken out as
far for a figure taller than 1.0. In the game views Blender's helpers (bones, cameras, empties) are hidden.

## Nothing in the panel changes the design

The views only change view settings: the rig's object scale, the cameras' parent, which actions play (the set's, under your layers
for it), which hands show, which face picture the material shows. **Save in any view**: every save writes the file as designed (the Model view's size, the bind
pose, the neutral face picture, every janken hand on) and gives you back the view you were in. Check and the export read the
design the same way, even from a file saved in a game view before this existed.

That is `gameview.designed()`, and the save handlers that wrap every save in it (`tools/models/test_gameview_blender.py` tests
it). It exists because the view leaked into files (2026-11-30): a save in the Picker view wrote the game's height into the rig and
the export made Dartz twice as tall; the janken hands the Picker hides couldn't be selected, so the export left them out; a smile
shown on the face dropped the neutral picture from the file. A face repainted into a new picture went out
with its old one (2026-12-22): now the picture shown is the neutral one unless it is one of the four expressions. Any script of yours that measures or exports should run inside
`with gameview.designed():` too.

## See it move

The file carries the game's motion, made from your own game files: **every one of the donor's 53 animation sets as an action on
`rig`**, **each set's cut-in camera**, and **which janken hand the game shows in each frame**. It is the same motion the game plays,
cape, skirt and hair swing included. The Picker and Cut-in views play it with **your own motion layered on it**: your action for the
set and your loop `all` ([motion of your own](pieces.md#motion-of-your-own)).

- In the panel: Cut-in, pick the Set, scrub or play.
- Or Text editor, `yo3_motion.py` (the game's motion alone, without your layers): set `SET` to a set's name or number (`summon_00c`, `attack_00d`, `damage_00b`, `46` for the
  picker) and Run Script; `SET = ""` puts the rig back in its bind pose.
- Look through `REF_cutin_camera` (Numpad 0): the frame is the cut-in's.

**Make the motion again** after the figure changes (a cape or long hair of the character's own), or for a file made before a fix
to the motion tool:

```bash
task models:motion -- FILE.blend                # the default figure: the doll with a cape, robe skirt, collar and long hair, so every chain moves
task models:motion -- FILE.blend --npc NAME     # the character's own figure from engine/added/npcs/
```

The file is saved in place (Blender keeps the previous one as `.blend1`). Dartz's was made again on 2026-11-30 after
[the left-eye fix](limitations.md#tool-bugs-found-and-fixed).

What to look for in motion, because the check can't see it:

- arms raised and crossed: the shoulder keeps its shape, the sleeve doesn't twist or stretch;
- the hands come out of the middle of the cuffs, in every set;
- the coat's front and back panels: a panel weighted to the thighs stretches in a wide stance (hang it from `under` and the skirt chains);
- cape, hair and skirt clear the body;
- the face whole in every close cut-in: the eyes in their sockets, the lids blinking in the damage and shock sets, nothing of the
  head's inside showing ([the see-through test](checking.md#the-see-through-test));
- worn pieces (a circlet, glasses) staying on the head.

## Compare with game

The guarantee that what you see is what the game shows: [checking](checking.md#compare-with-game).
