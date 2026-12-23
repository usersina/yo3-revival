# A character, start to finish

[Back to the guide](README.md)

The order that worked, with the one thing to be sure of before each next step. The other pages explain the parts; this one says when to use them.
Written after Dartz and [the four references](pieces.md#the-four-references) (2026-12-23), from what cost time on them.

## Settle first, before any mesh

Each of these was settled late once, and cost a rework:

| Question | Why now |
| --- | --- |
| **Whose design is it?** A character built from code here is an original one, with a name, a shape and colours of its own. An existing character starts from a model file the owner brings | It decides everything below |
| **Where does every mesh and picture come from, and under which license?** Write it down on the first day, with the author's name and the link | Dartz's hair and clothes turned out to come from a CC BY model that asks for a credit: found only when his license was written, after he had shipped |
| **Which folder?** Our own work: `crates/yo3-data/assets/parts`. Reworked from the game's: [`assets/konami-based/NAME`](export.md#what-changes-in-the-repository), with a row in its README and a section in its LICENSE | Moving parts later touches the build, the tools and the bundles |
| **An opponent, or a reference to copy from?** | An opponent also needs a deck, lines and a slot ([custom NPCs](../custom-npcs.md#adding-a-character)); a reference must not reach the game at all |
| **Which body and height?** Women np003, men and children np005; 1.0 unless the body really differs ([the standard](standard.md)) | The weights and the cameras follow the body |

## The steps

| # | Do | Go on when |
| --- | --- | --- |
| 1 | Copy the nearest folder of `tools/models/figures/`, change `figure.json`, build it: `python3 tools/models/figure.py NAME OUT.blend` | it builds, still looking like the one you copied |
| 2 | **The shape, in flat colours**: change `shape.py` a piece at a time, looking all round and from 33 degrees | the outline alone says who it is, at 110 pixels wide |
| 3 | **The hardest poses, still in flat colours** ([the list](checking.md#the-hardest-poses-first)), then `task models:eyes` and `task models:sleeves` | no piece leaves another, both checks pass |
| 4 | **The paint**: `paint.py`, two hard tones, ink on real edges only | it reads at the size it is played |
| 5 | **The faces**: neutral, smile, angry, closed, at 128 pixels; the portrait with `portrait=close` | each expression is clear without its name |
| 6 | **A dozen sets**, one from each family: draw, summon, attack, effect, set, damage, shock, turn call | you have looked at every one, not only at the numbers |
| 7 | Its NPC file, then `python3 tools/models/character.py OUT.blend --dry-run`, then without it | no FAIL, and Compare with game matches |
| 8 | **The real game**: the picker, the talk, a duel, [a big hit taken](checking.md#seeing-a-character-hurt) | you have seen the hit, not only the idle |
| 9 | The tests, the docs, `CHANGELOG.md` ([delivery](export.md#delivery-checklist)) | all green |

Go back to the earliest step a fault belongs to. A shape fault found at step 6 is fixed at step 2 and walked through again; painting over it only hides it
from one side.

## Which tool answers which question

| You want to know | Run | Takes about |
| --- | --- | --- |
| What does this pose look like? | `blender --background FILE.blend --python tools/models/gameview.py -- --shots DIR --list damage_00b@36,summon_00c@50 --size 480x360` | a few seconds a shot |
| Does an eye or a lid leave the face? | `task models:eyes -- FILE.blend` | up to a minute |
| Does a sleeve collapse? | `task models:sleeves -- FILE.blend` | 15 seconds, a minute on a busy machine |
| Can you see through it? | `task models:seethrough -- FILE.blend` | a minute or two |
| Will the game show the same? | `task models:match -- FILE.blend` | a minute or two |
| Is it ready to install? | `python3 tools/models/character.py FILE.blend --dry-run` | a few minutes |

The last two need the character's NPC file (`engine/added/npcs/`), so a reference that is no opponent is compared in the [worktree of its own](checking.md#live-in-the-game)
it is tried in.

Put the shots in one sheet, three across: faults show by comparison. Two Blenders at once halve the wait; more make the machine slower for everyone.

## What passes every number and is still wrong

The checks measure what went wrong before. These were found by looking, on characters that had passed:

- a cuff open and hollow around the hand, when the hand turns (`damage_00b`);
- a lid pulled out into a spike, before `task models:eyes` measured it;
- a jacket coming through the collar when the neck bends;
- stripes that meet in teeth at the shoulder;
- an eyelid's edge as thick as the iris, only when the face turns three quarters ([why](faces.md#how-deep-the-eyeball-sits)): in the last frames of a hit, in the real game;
- a child cut off by a cut-in camera set for a grown man.

The numbers also have two sides: the shallower eye that fixed that edge made the women's eyeballs come through the skin. After changing a value every
character shares, rebuild and check **all** the references (`tools/models/figures/`), not only the one that showed the fault.

When you find one, fix it, then ask whether a check could have: the spikes and the cameras are measured now because of that.
