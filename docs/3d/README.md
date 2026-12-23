# 3D characters: the guide

Everything about making the game's 3D characters and wearable pieces: how the game builds a figure, the one Blender file a
character lives in, faces, hair, paint, motion, checking and export. It is for the artist and for anyone (person or AI agent)
working on a character, and it is the base for any 3D work in this project. **Dartz is the worked example throughout**:
[how his face was made](dartz.md), what worked, what didn't and what was decided.

*Yu-Gi-Oh! ONLINE 3* is a retired Konami PC game this project brings back on a private server. The project adds anime and movie
characters as opponents at Kaiba Corporation (Dartz, Rafael, Valon, the Dark Signers, Paradox…: `engine/added/npcs/`,
slots 25 to 58). The game shows each in the opponent picker, the talk scene and the duel cut-ins, plus a portrait and five duel
faces. Anything made for a character can also become an item players wear.

## Start here

1. **Set up once** ([setup](setup.md)): Blender, Python with Pillow, Rust, Task, the game installed, this repository on `main`
   with `engine/fetch.sh` run once.
2. **Look at a real character first**: the game's own Pegasus, sorted into a character file, in the game view
   ([setup: study the game's own](setup.md#study-the-games-own-characters)). Every rule here is measured on the game's own
   figures; when in doubt, **the game's own characters are the baseline**.
3. **Start the character's file** (`task models:new -- --npc NAME`): [the character file](character-file.md).
4. **Work in Blender, in the game view** ([game view](game-view.md)): the shape first, then how it moves, then the paint
   ([the three layers](#the-three-layers)). Check until no FAIL; look at the Picker and the cut-ins.
5. **Prove it, then export**: the eyes in motion, the see-through test, Compare with game, then `task models:character`
   ([checking](checking.md), [export](export.md)).
6. **Something looks off?** Measure it on the game's own characters before touching it:
   [the method](checking.md#when-something-looks-off).

## The pages

| Page | What it covers |
| --- | --- |
| [A character, start to finish](workflow.md) | **The order of work**: what to settle first, the steps and when to go on, which tool answers which question |
| [What a character must be](standard.md) | **The standard, and it wins over every other page**: what is settled, what is still to settle |
| [Setup](setup.md) | Tools, the game install, where files live, opening a file (game view, live Blender for agents), backups, studying the game's own characters |
| [How the game builds a character](game-model.md) | Donors, parts, the figure line, the skeleton and its 53 animation sets, skinning and bind matrices, the face joints, cameras, no lighting |
| [The character file](character-file.md) | The one `.blend` per character: properties, collections, mesh rules, the body and the six janken hands, weights, modelling rules, helpers for imported models |
| [The game view](game-view.md) | The YO3 panel: Model, Picker, Cut-in, faces, Paint face, Check, Compare with game, Export; motion; saving in any view |
| [Faces](faces.md) | How the game's faces are built (planes, eye openings, eyeballs, the mouth slit), painted and rigged faces, the face joints, expressions, eyes, mouth, ears, and the method that made Dartz's face |
| [Heads and hair](heads-and-hair.md) | Closing the head under the hair as the game does, the see-through test, hair that swings, the picker's height limit, pieces worn on the head |
| [Painting](painting.md) | Unlit paint, skin tones, picture sizes, the face's swatch layout, Paint face, expression pictures, keeping pictures in the file |
| [Pieces and motion of your own](pieces.md) | Recipes by kind of piece (hair, cape, robe, collar, outfit, face, accessory, disk), your own motion layered on the game's, new bones and their animation |
| [Donors, figures, items](donors-and-figures.md) | Which donor, the figure line's options, player items and character sets, portraits and duel faces |
| [Checking](checking.md) | Every layer of proof: Check, the part checks, Compare with game, the see-through test, multi-angle sheets, against the game's own, live |
| [Export and delivery](export.md) | `task models:character`, what it installs and changes, the game-mesh mark, the live check, commits, the delivery checklist |
| [Limits, quirks and decisions](limitations.md) | What isn't possible, known quirks to accept, approaches tried and dropped, tool bugs found and fixed |
| [Dartz: the worked example](dartz.md) | His files, the face from the game's Pegasus, eyes, mouth, ears, head, circlet, motion, numbers (what is still open: the v0.2.0 plan, #111) |
| [For AI agents](agents.md) | Driving Blender live and headless, scratch copies and backups, proving with renders and numbers, the owner's working rules |

## The three layers

A character is made in three layers, in this order. Agree on each before the next: reworking a shape after it is weighted and
painted costs both again.

| Layer | What it is | In this project |
| --- | --- | --- |
| **Mesh** (the shape) | The surface: a few hundred flat triangles per piece, like a paper sculpture | Low-poly planes, as the game's own ([faces](faces.md#how-the-games-faces-are-built)) |
| **Rig** (how it moves) | The game's fixed skeleton and its 53 animations; *weighting* says which joints carry each point | You never move the skeleton; you weight to it ([game model](game-model.md)), and change its motion with layers of your own ([motion](pieces.md#motion-of-your-own)) |
| **Paint** (the colour) | One small picture per material wrapped on by the UV map | No lighting in the game: all shading is painted ([painting](painting.md)) |

## Principles learned the hard way

- **The game's own characters are the baseline.** Measure against them (Pegasus, Yami Yugi: [setup](setup.md#study-the-games-own-characters)).
  If the original shows a quirk (Pegasus's eye from the side), it is how the game draws; don't force a fix that warps something else.
- **Measure in motion, and fix the cause.** Most of what looked like bad modelling on Dartz was the rig: an eye the joints held 1.3
  units off, an elbow that pinched, a hand that sagged from its card. None of it shows in the rest pose, and painting over it made
  it worse each time ([the method](checking.md#when-something-looks-off)).
- **Blender is the source of truth, and the game view must match the game.** `task models:match` proves it shot by shot; when it
  doesn't match, the tool is wrong, not your eyes ([two tool bugs found that way](limitations.md#tool-bugs-found-and-fixed)).
- **Start from what works.** A game head reshaped to the character beat every hand-built or generated head ([Dartz](dartz.md#how-the-face-was-made)).
- **Prove with pictures and numbers**: renders from many angles, the game's own cameras, a magenta background for holes, distances
  to the reference, triangle counts. Don't call a look done from one angle.
- **Small, reversible steps, with backups**: a copy of the file before each change; keep the old pieces in the file as backups
  (`dzbak …`) until the new ones are approved.

## Before the next character

What Dartz taught that saves the most time on the others (2026-12-23), in the order you meet it. [The whole route](workflow.md) puts it in steps:

1. **Start from the shared base.** 33 characters still stand on the placeholder mannequin (`own:doll`). Its arms and hands are now on the game's
   line, clothes are cut from it with its weights, and heads come from code. Four characters were made whole that way, one for each kind of body, as
   [references to copy from](pieces.md#the-four-references); they aren't opponents in the game.
2. **Design for the three-quarter view.** The game's duel faces and most of its portraits are turned about a third to the side. From
   there Dartz's missing nose, his eye set too far back and the hole in his hair showed; from the front they didn't. Look from 33
   degrees, both sides, from the first rough shape.
3. **Judge the face at the size it is played.** About 110 pixels wide in a duel: the eyes, the brows, the hair's outline and one shadow
   carry the character, finer detail is lost. Look at the [duel faces](donors-and-figures.md#portraits-and-duel-faces) before
   painting details.
4. **Run the hardest poses on the rough model**, before any paint: [the list](checking.md#the-hardest-poses-first). A shape changed
   after painting is painted twice.
5. **Use the same duel for every live check**: [the recipe](checking.md#seeing-a-character-hurt).
6. **Look at a dozen sets, not four.** Two finished characters had passed every number when the lids' spikes, the hollow cuffs and the jacket through the collar turned
   up, each in sets nobody had looked at. Take one frame from each family: draw, summon, attack, effect, set, damage, shock, turn call.

## Glossary

| Word | Meaning |
| --- | --- |
| Donor | One of the game's 25 NPC bodies a character stands on: its skeleton, animations, cameras |
| Part, piece | A mesh the game wears by kind: face, hair, outfit, cape, accessory, disk, hands. Ours are `own:NAME` |
| Figure, figure line | The text in `engine/added/npcs/` listing what a character wears plus height, build and disk |
| Rig | The armature `rig` in the character file: the donor's skeleton, never moved or renamed |
| Weights | Vertex groups named for the rig's joints: how much each joint carries each point |
| Bind pose, inverse bind | The skeleton at rest; a part stores, per joint, the matrix that undoes the joint's rest place |
| Face joints | The eye, pupil, lid, brow, lip and jaw joints the game animates in its cut-ins |
| Game view | The YO3 panel in Blender: the file seen exactly as the game shows it |
| Layer | An action of yours on the rig, named for a set or `all`: a change put on top of the game's motion, in Blender and in the game |
| Compare with game | `task models:match`: Blender's game view and the launcher's renderer side by side |
| See-through test | The game's camera shots on magenta, counting magenta enclosed by the figure ([checking](checking.md#the-see-through-test)) |
| `yo3_game` | The mark on a piece taken from the game's own files; the export installs nothing while one carries it |

Developer references for what this guide leaves out: [Custom NPCs](../custom-npcs.md) (bodies, avatar parts, the doll, the
designer's tools), [Avatar items](../avatar-items.md), [Client internals](../client-internals.md#3d-models-mdl) (the model format).
