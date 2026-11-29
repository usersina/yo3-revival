# Dartz design checkpoint

Approved visual checkpoint before the next facial proportion revision (2026-11-29).

The project keeps generated models and textures outside git. The complete packed Blender files, static renders, maps, attribution and audit remain in the ignored local review archive. Git records the original build/paint scripts and this checkpoint locator.

Local review directory: `logs/models/dartz-shoulder-edge-refinement/`.

Checkpoint files (SHA-256):

- `dartz-shoulder-edge-unlit.blend`: `7812ea6a485a5538dfa1a80fb67fa877ee68e1229ca53fa4e03f2beb326f6180`
- `dartz-shoulder-edge-studio.blend`: `7bffdc3234721fd8630198366dea33bc5d8c82d5fa274e37afcf5fc09c9cf698`
- `Dartz-shoulder-edge-review.zip`: `e14ba7b7a25779543b550a932a256ba2367e833f85732de15518b0afcc2c6274`
- `static-audit.json`: `7211bcfd6fc31e26d4c87df922e4d483a1133d27bf6363733f1f535c98743fd7`

Approved state: source-mesh face with centred heterochromatic eyes, rebuilt forehead jewellery and necklace, detailed clothes and boots, full blue shoulder binding, white inner shoulder caps and narrow folded edges, blue waist sash.

Verification: static front/quarter/rear/underside renders, geometry/UV/normal/weight/transform hashes, unchanged unrelated image hashes, texture-region scope, archive integrity, and Python syntax compilation. No game, duel, animation, posed integration or installation tests were run: the user has deferred those until design approval. Rust sources and unrelated work in progress are outside this checkpoint.

These art iteration scripts expect their source mesh, atlas metadata and intermediate Blender files under `logs/models/`; the packed checkpoint Blender files are independently editable. The supplied mesh is credited in the archive’s `ATTRIBUTION.txt`. No third-party or game binary assets are included in this commit.
