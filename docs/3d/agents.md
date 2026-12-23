# For AI agents

[Back to the guide](README.md)

How an agent works on a character in this project, learned on Dartz. Everything else in this guide applies too.

## The owner's working rules

- **Agree one layer before the next**: the mesh first (with renders the owner approves), then rigging, then paint. Don't rig or
  paint a shape the owner hasn't agreed.
- **[The standard](standard.md) is what counts.** The other pages can be stale: never defend a result with them. When the owner decides
  something, write it there and correct the pages that say otherwise, in the same change.
- **The game's own characters are the baseline.** Look at how the original does something before inventing a way; if a fix warps
  or does something odd, drop it and say so.
- **Don't force it.** A quirk the game's own characters share is accepted.
- **Show, don't describe**: sheets from several angles, before and after, beside the reference; then the game's own cameras.
- **Everything in a character's file is the owner's to edit**: work on it; keep backups before each step.
- **Ask before pushing**; commit per the repository's rules (feature branch, checks green, fast-forward `main`).

## The live Blender

The owner may have Blender open with the MCP add-on ("MCP for Blender", listening on `127.0.0.1:9876`). When it is connected:

- **Look before acting**: what file is open (`get_scene_info`), and whether it has unsaved work. Opening another file discards
  unsaved changes.
- **Open a file there** with `bpy.ops.wm.open_mainfile(...)`; the add-on's server survives the load. Then start the game view
  in that session: `sys.path.insert(0, 'tools/models'); import gameview; gameview.main()`, then set `scene.yo3_view`.
- **Edit the file that is open there, not underneath it**: if the owner's Blender has the file open, change it in that session and
  save there. Editing the file on disk while it is open loses one side's changes.
- **Measure in the design, not the view**: wrap scripts in `with gameview.designed():` (the rig at its own size, bind pose, neutral
  face); saves already are.
- `look` shows the 3D view; `get_addon_status` reports the add-on's version (a protocol warning still works; updating the add-on is
  an install and needs the owner's yes).

## Headless work

- **Prototype on a scratch copy** (`blender --background COPY.blend --python script.py -- …`, saved with `save_as_mainfile(copy=True)`)
  and render it before touching the real file. Apply the proven steps to the real file afterwards.
- **Copy the file** before each change to it, and keep replaced pieces in it as `dzbak …` with fake users.
- `BVHTree.FromObject` gives evaluated (posed) geometry in world space unless the view is neutral; use it inside `designed()`, or build
  trees from mesh data and matrices.
- Render in the game's look with `gameview.look(scene)`; the rig's object scale may hold the view's height in a file saved before
  2026-11-30: set it to 1 for bind-pose renders.
- **Render in two Blenders at once, not eight**: split the shot list in halves. Each command should end within a minute or two; a longer one goes in the background
  with its output in a file.
- **Read Blender's output, not its exit status**: it ends with 0 after a Python error. Look for `Traceback` and `Error`.
- **A character that isn't in the game** is tried in a worktree of its own (`git worktree add --detach DIR main`): its parts and NPC file go there, and the
  branch you will merge never sees them. Give that worktree a build of its own, and check that the character is in it before starting a client.
- Long jobs (the full test suite, the motion's Rust build) share Cargo's build lock: run them in the background and expect them to
  wait for each other.

## Proving it

- **Take the target number from Pegasus and Yami Yugi first**, over all 53 sets ([the method](checking.md#when-something-looks-off)).
  An owner's "still broken" twice about one spot means the cause is elsewhere: stop adjusting and measure.
- A test that finds a fault must also pass the game's own characters and the fixed file, or it isn't measuring the fault.
- Numbers beside pictures: distances to the reference, triangles turned over, hole counts, a comparison's percentages.
- When Blender and the game disagree, find out which is wrong before fixing the model ([checking](checking.md#compare-with-game)).
- Report what you didn't check, and what you found that you couldn't fix.
- **Say where a model comes from only after looking** (the file's own tags and credits), not from memory: Dartz's clothes were first credited to the wrong person.

## Skills that helped

Blender skill packs installed for agents: the scenario-labs `scenario-blender-*` family (sculpting, retopology), EL4CTEO's `blender-*`
(retopology, UVs, asset QA) and arjun988's checklists (anime style, character artist, retopology). For this game's faces the
method in [faces](faces.md#building-a-face-the-method-that-works) beat sculpting from scratch.
