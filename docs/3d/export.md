# Export and delivery

[Back to the guide](README.md)

## One command

```bash
task models:character -- FILE.blend            # the panel's Export to game saves first, then runs this
task models:character -- FILE.blend --dry-run  # stops before installing: the checks only
task models:character -- FILE.blend --force    # installs despite a part's FAIL, to look at it live (not for a release)
```

`tools/models/character.py` never changes the design. Its steps:

1. **Check the file** ([check](checking.md#check)): any FAIL stops here, with the fix to make in Blender.
2. **Export** each non-empty part collection to `logs/models/character/NPC/PREFIX_KIND.glb`, and the face's expression pictures beside
   it. The file is read as designed, whatever view it was saved in.
3. **Check each piece** ([the part checks](checking.md#the-part-checks)): any FAIL stops before anything is installed.
4. **Install** each as `own:PREFIX_KIND` (the accessory `PREFIX_acc`) into `crates/yo3-data/assets/parts`, and write the figure line in
   `engine/added/npcs/`: the pieces, `hands=own:PREFIX_hands`, and the scene's `yo3_scale` and `yo3_width`.
5. **Preview** (`logs/models/preview/`): the sheet and the draw, summon, attack and damage cut-ins as GIFs.
6. **Compare with game** ([checking](checking.md#compare-with-game)).

Read the whole output, not its tail: the FAIL that stops an export can sit above a long run of routine warnings. Save it to a file
(`> export.log 2>&1`) and look for `FAIL` and the `character:` lines.

## The game-mesh mark

A file started from one of the game's bodies (`task models:new -- --game N`) marks each of its meshes with the object property
`yo3_game`. While any piece in a part collection carries it, the export installs nothing and names the pieces ("these pieces are the
game's own"). Preview, Check and Compare with game work as they are. When a piece has been made the character's own, the owner
removes the mark (Object Properties > Custom Properties); Dartz's face lost it once it was reshaped and repainted (2026-11-30).

## Reference files

A file whose scene has the property `yo3_reference` (the doll's own, `logs/models/characters/Doll/doll.blend`) is for looking and
checking: the game view, Check, Compare with game and the export's checks all work, but `task models:character` installs nothing
from it. The doll's part is made by `tools/models/doll.blender.py` and `doll-shirt-fit.blender.py`.

## What changes in the repository

| Changed | By |
| --- | --- |
| `crates/yo3-data/assets/parts/PREFIX_*.mdl`, `.png` | step 4: the pieces the launcher ships. A character whose pieces are in [`assets/konami-based/NAME/`](../../crates/yo3-data/assets/konami-based/README.md) (reworked from the game's: Dartz) is written back there; for a new one, move its files there after the first install |
| `engine/added/npcs/` | step 4: the character's figure line |
| generated files `install.py` regenerates | step 4 |

Nothing else: the character file and every intermediate stay in `logs/` or wherever the file lives.

## Then

1. **Look at it live** ([checking: live](checking.md#live-in-the-game)).
2. **Commit** on a feature branch, conventional style (`feat(npc): Dartz's own face, hair and clothes`), with `cargo nextest run
   --workspace` and `cargo clippy --workspace --all-targets` clean, and fast-forward `main` when the live check passes
   (`AGENTS.md`, rule 5). **Ask before pushing.**
3. **For players**: a line in `CHANGELOG.md`'s Unreleased section, in players' words.

## Delivery checklist

For a character:

1. [ ] One `.blend` started with `task models:new`, following [the character file](character-file.md): Check shows no FAIL; each
   WARN explained or accepted.
2. [ ] Looked at in the [game view](game-view.md): the Picker, and the draw, summon, attack and damage sets through their cut-in
   cameras with each of the five faces: arms raised, cuffs closed, the hands out of the cuffs' middle, the coat's panels, the eyes
   whole in every frame, worn pieces on the head.
3. [ ] Compare with game: the face shows no pink; attach `logs/models/match/NAME/match.png`.
4. [ ] The see-through test: no hole through the head ([checking](checking.md#the-see-through-test)).
5. [ ] Compared with the game's own where something looked odd ([checking](checking.md#against-the-games-own)).
6. [ ] No piece still marked `yo3_game`; `yo3_scale` and `yo3_width` 1.0 ([the standard](standard.md)).
7. [ ] Where the model and pictures come from, written down.

For each piece made alone (a player item):

1. [ ] A `.blend` made from the starter file, and its exported `.glb`.
2. [ ] `task models:check` shows no FAIL. Each WARN is explained or accepted.
3. [ ] `task models:preview` sheet looked at: the picker, the turnaround, the four cut-ins and the faces.
4. [ ] Pictures painted for no lighting, 256×256 (512 if drawn large), named by kind. Item hair painted near white.
5. [ ] If the piece moves: the actions (`all`, and the sets they are for), the new bones' names, and the check's *animation* lines.
6. [ ] For a face: the expression pictures (or a note that the joints should pose it).
7. [ ] For a character, the figure line you propose (parts, height, width, head, disk, donor). For an item, its category, name,
   men's or women's, and whether it is sold or given.
8. [ ] Optional: the portrait and the five faces as drawings ([portraits](donors-and-figures.md#portraits-and-duel-faces)).
