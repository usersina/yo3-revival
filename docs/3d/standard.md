# What a character must be

[Back to the guide](README.md)

The standard, set with the project's owner on finished characters seen in the game. **This page wins**: where another page of this
guide says something else, that page is stale, so correct it. A rule moves from "To settle" to "Settled" only when the owner decides it.

## Settled

| A character must | It must not | Since |
| --- | --- | --- |
| Stand as tall as the game's own men or women: `yo3_scale` 1.0 | Be scaled up to look imposing (Dartz stood at 1.12). In the picker, the talk and the cut-ins the cameras pull back with the height, so there it only shows as bulk: what makes a character look big on screen is its clothes' build | 2026-12-22 |
| Have its build in the mesh: `yo3_width` 1.0 | Be widened or narrowed by the figure | 2026-12-22 |
| Have clean edges round the face from every angle | Keep leftovers of removed pieces (ear cups), or hair points and stray highlights at the cheek | 2026-12-22 |
| Keep the hair the owner designed, repainted or adjusted | Get a replacement made from scratch | 2026-12-22 |
| Be judged beside Pegasus and Yami at one scale, turned round from every side, then in the real game | Be called done from Blender alone, or from an export forced past a FAIL | 2026-12-22 |
| Have shoulders, sleeves and cuffs near the game's build | Look bulky beside Pegasus | 2026-12-22 |
| Have its faults found and fixed by measuring Pegasus and Yami over their animations ([the method](checking.md#when-something-looks-off)) | Be fixed by eye, one screenshot at a time | 2026-12-22 |
| Have eyes that sit and move as theirs do (`task models:eyes` passes) | Show lid wall as a slab beside the iris, skin inside the eye, or eye white through the skin | 2026-12-22 |

A height other than 1.0 is for a body that really differs (a child, a small woman), agreed with the owner first.

## To settle

Done this way on Dartz on 2026-12-22, for the owner to confirm as the rule for every character:

| Question | Dartz before | Dartz now, the proposed rule |
| --- | --- | --- |
| What the clothes are drawn from | the designer's model alone | The anime's production sheet first, then official art, then a model |
| Legs showing through a long coat | 43 of 159 frames over 1% of the figure | Weights fitted over all the sets ([Dartz](dartz.md#rebuilt-against-the-production-sheet)); 7 frames, 2.1% at worst |
| The inside of an open coat | one flat grey | Two or three tones with folds, and the coat's edge colour |
| Clothes' paint | soft bakes, a pixel a unit on the sleeves | Two or three flat tones, fold wedges, ink lines; at least 4 pixels a unit everywhere |
| The forehead's paint | shadow in hard patches | The hair's own cast shadow, one hard edge |
| Expressions | a torn mouth | Each reads at a glance at 128 pixels; the mouth stays a mouth |
| Background between a front lock and the face | a hole when he turned | A two-sided inner layer in the inner hair colour ([heads and hair](heads-and-hair.md)) |
| A bent sleeve | pinched at the elbow | One ring at half and half, as Pegasus: as thick bent as his within half a unit |
| A drawn card | floated about 0.7 off the fingers | Touches them (0.13) |
| Hair above the picker's frame | 6% over, forced past the check | The export passes without `--force` |
