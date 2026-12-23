# Setup

[Back to the guide](README.md)

## What you need

- **Blender 4.2 or newer** on your PATH (tested with 5.3).
- **Python 3.10 or newer**, with Pillow (`pip install pillow`).
- **The Rust toolchain** ([rustup.rs](https://rustup.rs)): the preview, the motion and Compare with game use the launcher's own
  renderer.
- **Task** ([taskfile.dev](https://taskfile.dev); on some systems the command is `go-task`): it runs every command here.
- **The game installed.** Its folder comes from `--game-dir`, `$YO3_GAME_DIR`, or the Wine default
  `~/.wine/drive_c/Program Files (x86)/Konami/Yu-Gi-Oh! ONLINE 3`.
- **The repository**, branch `main`. Run `engine/fetch.sh` once.

## Where files live

| What | Where | In git? |
| --- | --- | --- |
| A character's file (default) | `logs/models/characters/NAME/NAME.blend` (`task models:new`) | No: it holds the game's skeleton and reference meshes made from your install. **Keep your own backups** |
| A character's file kept elsewhere | Anywhere: every command takes its path (Dartz's lives in the owner's own folder, [Dartz](dartz.md#his-files)) | No |
| Exported pieces | `logs/models/character/NPC/PREFIX_KIND.glb` | No |
| Installed pieces | `crates/yo3-data/assets/parts/PREFIX_KIND.mdl` and `.png`; a character reworked from the game's: [`assets/konami-based/`](../../crates/yo3-data/assets/konami-based/README.md) | Yes: what the launcher ships |
| The figure line | `engine/added/npcs/` | Yes |
| Previews, comparisons | `logs/models/preview/`, `logs/models/match/NPC/match.png` | No |
| Scratch and study files | `logs/models/try/`, `logs/models/game/` | No |
| The tools | `tools/models/` | Yes |

Everything made from the game's files lands in `logs/models/` (ignored). Never commit it.

## Start a character's file

```bash
task models:new -- --npc Rafael                         # from the doll: a realistic body that passes every rule
task models:new -- --npc Dartz --from old/dartz.blend   # from an earlier model of yours, moved onto this file's rig
task models:new -- --npc Alister --game 5 --out logs/models/try/pegasus.blend   # from one of the game's 25 bodies
```

Each opens straight into the [game view](game-view.md) and already looks in Blender exactly as it will in the game. The file has
everything in place: the scene properties from the character's entry, the rig, the game's 53 animations and cut-in cameras,
the janken hands' visibility, the body's disk and cards, references (`REF_*`) and the texts `yo3_check.py`, `yo3_motion.py`,
`yo3_helpers.py`. [The character file](character-file.md) has the rules. `task models:new` refuses to replace an existing file
(`--force` does).

## Open a file

```bash
task models:open -- path/to/NAME.blend
```

The YO3 tab is in the 3D view's sidebar (N). The file keeps a loader (`yo3_game_view.py`): with Python scripts allowed
(Preferences > Save & Load > Auto Run Python Scripts) the panel comes back when the file opens; otherwise `task models:open`, or
Text editor > `yo3_game_view.py` > Run Script. An AI agent working in a Blender the owner has open drives it through the MCP
add-on instead: [for AI agents](agents.md#the-live-blender).

## Study the game's own characters

The game's 25 characters are the best guide to what works in this game: same skeleton, same cameras, same (no) lighting. Two ways
to open one:

```bash
task models:new -- --npc Alister --game 5 --out logs/models/try/pegasus.blend   # sorted into a character file: plays, paints, checks, compares
task models:game -- --body 5        # the raw model, every piece as the game names it; --body 0 is Yami Yugi, 0 to 24; or --npc NAME
```

The first is the one to work beside: Pegasus as a character file, his head joined into one rigged `face` with his weights, UVs and
picture, in the game view (switch Picker and Cut-in, play the sets, flip the faces, press Paint face). Every mesh in it carries the
mark `yo3_game`; a rule one of them breaks is only a warning, and the export installs nothing while any piece still carries it
([export](export.md#the-game-mesh-mark)). Both files hold the game's own meshes and pictures, so they stay on your machine
(`logs/` is ignored).

What to look at:

- **The head is several meshes**: `face` (the skin and painted features), `eyes` (the eyeballs behind the openings), `kuchi` (the
  mouth), `ha_upper`/`ha_lower` (teeth) and `hair`: [faces](faces.md#how-the-games-faces-are-built).
- **The paint**: the skin is one flat tone with a single hard shade, the nose a thin line, the mouth a short stroke; the hair
  carries ink outlines and hard highlight bands. None of it is lighting.
- **The hair**: a solid cap that hugs the skull, the face's open edge tucked under it: [heads and hair](heads-and-hair.md).
- **The proportions**: front and side (Numpad 1 and 3): eye height, the lower face's length, the jaw's taper, the cheekbones' width.
- **The hands and props**: the six janken hands and the cards show and hide as the game shows them while a set plays.

## Backups

The character file is the source of truth and lives outside git. Before any change you can't undo with Ctrl+Z (a script, a
re-export of the motion, a mesh swap), copy the file (`NAME-before-WHAT.blend`). Keep replaced pieces inside the file too, as a
mesh with a fake user named `dzbak …` (Dartz's prefix): they cost nothing in the game, are never exported, and make "put it
back" one click. Blender also keeps the previous save as `NAME.blend1`.
