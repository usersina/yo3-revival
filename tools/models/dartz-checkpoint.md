# Dartz design checkpoint

Earlier checkpoints, kept as locators for the archive. How Dartz is made now, and his current state: docs/3d/dartz.md.

Approved visual checkpoint before the next facial proportion revision (2026-11-29).

The project keeps generated models and textures outside git. The complete packed Blender files, static renders, maps, attribution and audit remain in the ignored local review archive. Git records the original build/paint scripts and this checkpoint locator.

Local review directory: `logs/models/archive/dartz-history/dartz-shoulder-edge-refinement/`.

Checkpoint files (SHA-256):

- `dartz-shoulder-edge-unlit.blend`: `7812ea6a485a5538dfa1a80fb67fa877ee68e1229ca53fa4e03f2beb326f6180`
- `dartz-shoulder-edge-studio.blend`: `7bffdc3234721fd8630198366dea33bc5d8c82d5fa274e37afcf5fc09c9cf698`
- `Dartz-shoulder-edge-review.zip`: `e14ba7b7a25779543b550a932a256ba2367e833f85732de15518b0afcc2c6274`
- `static-audit.json`: `7211bcfd6fc31e26d4c87df922e4d483a1133d27bf6363733f1f535c98743fd7`

Approved state: source-mesh face with centred heterochromatic eyes, rebuilt forehead jewellery and necklace, detailed clothes and boots, full blue shoulder binding, white inner shoulder caps and narrow folded edges, blue waist sash.

Verification: static front/quarter/rear/underside renders, geometry/UV/normal/weight/transform hashes, unchanged unrelated image hashes, texture-region scope, archive integrity, and Python syntax compilation. No game, duel, animation, posed integration or installation tests were run: the user has deferred those until design approval. Rust sources and unrelated work in progress are outside this checkpoint.

These art iteration scripts expect their source mesh, atlas metadata and intermediate Blender files under `logs/models/archive/dartz-history/` (moved there on 2026-11-29); the packed checkpoint Blender files are independently editable. The supplied mesh is credited in the archive’s `ATTRIBUTION.txt`. No third-party or game binary assets are included in this commit.

## Approved face and eye checkpoint (2026-11-29)

Checkpoint before the final lower outer eye-corner and brow adjustment. Local directory: `logs/models/archive/dartz-history/dartz-eye-edge-finish/`.

Both heterochromatic eyes are applied to the complete model: the approved tapered opening and measured broad iris/pupil arcs, original layered pigments and small catchlights, shaped upper lids, fading lower rims, short corner accents, and a slightly wider outer edge with the obsolete baked crease removed. Face proportions and the lowered forehead jewellery are included. Hair, clothing, blue sash, necklace and Duel Disk retain the approved appearance.

Packed Blender files and generated art remain local and ignored. The full-model review copy differs only in camera/viewport presentation. Git records the original Python tools and this locator; no game assets, third-party mesh or texture data are committed.

Checkpoint files (SHA-256):

- `dartz-eye-edge-finish-unlit.blend`: `faaff0b77e6baa196f06148f8c6bb3bcd4c44049013175dfb8370daf296b342b`
- `dartz-eye-edge-finish-studio.blend`: `00368e20b8cd6bef81bb9d811f6209e570a25d9055f7528193638a7f654c98ce`
- `dartz-full-model-review.blend`: `90d555c118e62cff609ca052cab4e40732a5d2a1581800327adc99ab9a3cbfd5`
- `Dartz-eye-edge-finish-review.zip`: `ceb94f143c94a2cb51444598b3b99a7249ec457e029bd03d58d48ab85f7d5a02`
- `static-audit.json`: `a7ec86c16510d5936b06af4d62bc3170c47f93e0c184ca3d4feb68208a36f420`
- `full-model-review.json`: `cdc7630ec893137a6d99e2fb38fd830279fa5f949fff4d4bdfeeb1a47bbb75fa`

Verification: saved-model geometry, normals, UVs, weights, transforms and active packed texture hashes; texture scope masks; unchanged prior archives; complete-model front/quarter camera bounds; review-copy equivalence; archive integrity; and Python syntax. Static design only: game, duel, animation, posed integration and installation checks remain deferred at the user’s request. Unrelated Rust work and its test state are outside this art checkpoint.

## The working file (2026-11-29)

Dartz is now one character file, `logs/models/characters/Dartz/dartz.blend` (`task models:new`, docs/3d/character-file.md, "The
character file"): the design below, fitted to the game (hands, arms, wrists, face on the head joint), with the face's lower half
measured onto the anime's proportions (a longer chin into a V, a narrower mouth, the nose forward in profile, flat eye areas)
and the jaw's shade repainted as a clean V on all five faces. The earlier iterations are archived in
`logs/models/archive/dartz-history/`; work only in the character file.
