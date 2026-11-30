# Painting

[Back to the guide](README.md)

## The game draws without lighting

**The most important rule.** The game draws characters without lighting: all the shading you want seen must be **painted into the
picture**: cel tones, line strokes, highlights. A plain colour looks flat in the game. A realistic model with a soft, mostly lit
bake read as a flat cutout until it was painted with two hard tones ([the doll](../custom-npcs.md#the-doll)).

- One picture per material, wired to Principled BSDF > Base Color (Emission exports as nothing).
- PNG, a power of two each way. **256×256 is the size to use.** 512 and 1024 load (checked live on a face and its expression
  pictures, 2026-11-28) but add nothing at the game's 1024×768: the client filters a face's picture down by 3 or more (a one-texel
  stripe pattern came out flat grey at 512 and 1024 alike), at 4 to 16 times the memory. Use 512 only for a piece drawn large.
  2048 and up are untested and refused. Accessories in the game are tiny: 8×8 to 32×32.
- Alpha below 0.5 is cut out.

## Skin

Two hard tones, lit and shade, with the shade where the cameras see it (under the jaw, down the neck, the arms' undersides).

| | Lit | Shade |
| --- | --- | --- |
| The default avatar | (248, 202, 167) | (195, 150, 117) |
| Dartz (tan) | (236, 204, 170) | (190, 158, 120) |

**Match the hands.** The janken hands are the character's skin too; a face that doesn't match them shows it in every cut-in.
Dartz's tones were taken from his hands (lit about (232, 200, 168)) and his earlier, approved face, checked against the anime
frames (main tan about (198, 172, 136), lit about (244, 216, 170)).

## The face's layout

A face started from a game head keeps that head's layout ([faces](faces.md#how-the-games-faces-are-built)): mostly flat swatches
(light skin, shade, line colour), a few drawn bits (the ear, a nose shading wedge, the iris), every triangle laid over the swatch it
shows, and ink lines where triangles straddle a swatch's dark border. Most of a game head's picture belongs to its body and is
unused by the face. UVs run past 0–1 onto repeats of the picture: the game's own Pegasus face does it, so the client handles it
(the check still warns).

**Repaint it, don't remap it.** Reassigning each triangle to one flat swatch loses the lines (most triangles straddle an edge).
What worked for Dartz: keep the layout and **move every colour the face uses to the character's palette** (skin tones along the
lit-to-shade line, so shading and lines keep their shapes), draw the character's own irises, and clear everything the face doesn't
use to the lit skin tone (so filtering at a seam never brings in another colour). A small flat block of another tone in free space
gives new geometry somewhere to point (Dartz's skull cap uses a shade block and the hair-coloured old ear area).

Before painting, **draw the layout over the picture** (each triangle's UV outline, coloured by part, wrapped to 0–1) to see which
parts use which areas: the session that made Dartz's picture started there.

## Paint face

The panel's brush button opens the chosen face picture flat in an image editor beside the 3D view, with the mesh's UV lines over
it, in paint mode. Paint in 2D or on the model; every stroke shows on the model as the game draws it. Export to game packs painted
pictures into the file before saving.

## Keep pictures in the file

Blender saves only data something uses. A picture nothing uses (an expression picture while another is shown, a replaced face
picture) is left out of the next save unless it has a **fake user**. The game view's Face switch now gives every picture it takes
off a fake user, and saves put the neutral picture back on before writing ([game view](game-view.md#nothing-in-the-panel-changes-the-design)).
Do the same by hand for pictures you keep as backups, and rename them so they can't be taken for an expression picture
(`dzbak dartz_face-smile.png`: a name matching `face_smile` is used as one).

## Expression pictures

Up to four more pictures on the face's UVs, the same size: `face_smile`, `face_angry`, `face_shocked`, `face_closed` (a prefix before
`face_` is allowed). A rigged face may leave any out; its joints are posed for it ([faces](faces.md#expressions)).

## Pictures for player items

Hair and skin of a player item are multiplied by the player's settings: paint item hair **near white** with its shading in grey; a
face picture comes in three skin tones (`NAME0.png`, `NAME1.png`, `NAME2.png`). [Items](donors-and-figures.md#player-items-and-character-sets).
