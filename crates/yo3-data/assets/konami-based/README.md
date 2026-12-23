# Models based on Konami's

The only place in this repository for 3D models made by reworking the game's own. Everything here may have to go one day, so it is kept apart and nothing
else depends on it: **delete this folder (or one character's) and the project still builds and runs**, with that character on the plain mannequin.

| Folder | Character | What comes from the game |
| --- | --- | --- |
| `dartz/` | Dartz | the face: Pegasus's head, mirrored, reshaped and repainted, with its weights ([how](../../../../docs/3d/dartz.md#how-the-face-was-made)). The rest isn't Konami's mesh but is kept here with it ([credit](LICENSE.md)) |

**License:** [separate from the project's](LICENSE.md). The MIT license covers nothing in this folder. Dartz's hair, clothes, disk and jewellery are adapted from
czeak6464's model under CC BY 4.0, which asks for the credit given there, so keep that file while the models are here. His face carries no license.

- **What may go in:** a finished character's reworked model (`NAME.mdl` and its `.png`s), in a folder of its own, with its row above and its own section in
  [LICENSE.md](LICENSE.md). Never a mesh or picture
  copied from the game as it is.
- **What stays out:** models with nothing of the game's in them go in [`../parts`](../parts). The mannequin is there: it is ours, made with MakeHuman.

## Taking a character out

1. `git rm -r crates/yo3-data/assets/konami-based/dartz`, then make a release. Players' launchers rebuild him as the mannequin when they update.
2. Also his, if the complaint is about the character and not only the model: `screenshots/dartz.png` and the pages showing it, `docs/3d/dartz.md`,
   `tools/models/dartz-*`, and the early `../parts/dartz_hair` and `dartz_cape` (made from scratch, worn by nobody, used by tests).
3. Deleting only affects versions from then on: git's history, and releases and container images already published, still have the files. Those need
   removing separately.
