# Heads and hair

[Back to the guide](README.md)

## Close the head as the game does

A game face is open on top: it ends at the hairline in one open rim. **The game's hair is a solid cap that hugs the skull**, the
face's rim tucked under its edge, so there is no space between hair and head and nothing to see through. Measured on Pegasus:
rays from the middle of his head escape only downward, through the neck into the body; above that every ray meets face or hair,
hair first in 61% of directions, and his figure shows no see-through hole in any of the game's camera shots.

Hair made as separate locks with space under them (Dartz's) doesn't close the head: a view ray enters through one gap between
locks, crosses the hollow between hair and skull, and leaves through another. In the cut-ins that shows the scene behind at the
corners of the forehead and the temples.

**The fix, the game's way: a skull cap that fills the hollow up to the inside of the hair.**

- Build it from the face's open rim (the boundary loop that runs over the forehead): rings from the rim towards a crown above and
  behind, closed at the crown.
- Push each ring out to **just inside the hair** (0.35 units under the hair's inner surface along the ray from the head's middle).
  Where a ray goes through a gap in the hair, take the neighbours' distance. Smooth it, never past the hair.
- Weight it to `neck_face` (the first ring copies the rim's weights).
- Paint the first band above the forehead in the skin's shade tone (the forehead running up into the hair's shadow) and the rest
  in the hair's inner colour, so any gap between locks shows hair.
- A first, smaller cap (an ellipsoid skull under the hair) closed the head seen from inside but left the forehead corners open in
  the cut-ins; inflating it to the hair closed them (2026-11-30).

Ears the hair should hide go with it: delete the ears and their cups and let the cap cover the place.

**What stays open is hair design.** After the cap, every see-through spot left on Dartz is background *between a hanging lock and
the cheek, neck or shoulder*: the rays pass 7.5 to 14 units from the head's middle, outside the skull. Pegasus has none because his
hair is a helmet down to the shoulders.

**Close the ones beside the face with an inner layer.** Background between a front lock and the forehead or cheek reads as a hole when
he turns (the owner's screenshot, 2026-12-22). Dartz has one two-sided sheet per side, 48 faces in the inner hair colour, from the
back of the lock to the side of the head and from the hairline down to the chin. Keep its top and outer edge under the hair, or dark
tips poke out: render the head from the side as well as the front. An earlier curtain (2026-11-30) changed nothing in the shots
measured then and was dropped. The gaps lower down, between a lock and the neck or shoulder, are left as hair design.

[The see-through test](checking.md#the-see-through-test) finds and measures all of this.

## Hair that swings

| Weight to | Notes |
| --- | --- |
| crown and fringe on `neck_face`; the back down `hair02`, `hair03`, `hair4`; side locks down `hair_L11`, `hair_L12`, `hair_L1rim` (and `hair_R…`) | The game keys those joints, so the hair moves with the head. A lock swings about the last joint it is weighted to. Body 5 has the most hair joints (16, with 23) |

Worked example: `tools/models/dartz-hair.blender.py`. For a player item, paint hair near **white** ([items](donors-and-figures.md#player-items-and-character-sets)).
The hair's material needs two sides only where both are seen: the game drops back faces.

## The picker's height limit

The picker shows the head and chest; the tallest point must stay in the frame. The check's `fit` line projects the piece through
the picker's camera in the standing pose (set 46) and **fails hair, outfits and accessories more than 5% above the top edge**, and
warns from 2% inside the edge.

- **Height doesn't help.** Above `scale` 1.0 the picker camera pulls back with the figure, so a piece's place in the frame depends
  on its own shape, not the figure's height (only a figure below 1.0 sits lower).
- **Spiky hair and hats are the usual culprits.** Dartz's top spikes rise 6% above the frame in the standing pose (−3.6% at rest):
  about 1 unit off their tips passes (still a warning at the edge), about 5 to 6 units fits fully. In the game they were cut off in the
  picker and in the talk, so his crown came down by 4.5 units (2026-12-22, [Dartz](dartz.md#rebuilt-against-the-production-sheet)).

## Pieces worn on the head

A circlet, glasses or a hat sits **on** the surface. When the head under it changes (a new face), seat it again:

- move rigid parts (a jewel, each chain link) straight back along the view (+y) until they rest just on the skin (0.06), so their
  front view stays where it was;
- move a band that wraps the head in towards the head's axis onto the skull, staying 0.1 out;
- check from the side: a gap shows there first.

Dartz's circlet was made for his earlier, fuller face and floated 2 to 3.5 units in front of the new forehead until it was seated
this way. Weight such pieces to `neck_face` (masks, glasses, hair ornaments) and name the material `accessory…` or `glass…`.
