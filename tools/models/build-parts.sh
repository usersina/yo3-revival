#!/usr/bin/env bash
# Rebuilds our own body parts from their Blender scripts: the reference rig from your game files, each script's .glb, and the
# conversion into crates/yo3-data/assets/parts (the files that are committed). Needs Blender 4.2+ and the game installed.
#
#   tools/models/build-parts.sh [WORK_DIR]        (WORK_DIR: /tmp/yo3-models; YO3_GAME_DIR as for the other tools)
#
# A new part: write its script beside dartz-cape.blender.py (it writes NAME.glb through blender_part.build), add its name to
# PARTS below, run this; commit the .mdl and .png it writes. The rig and the .glb files stay out of git (the rig is the
# game's skeleton).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
WORK="${1:-/tmp/yo3-models}"
PARTS=(dartz-hair dartz-cape robe-skirt high-collar angel-wings sample-face sample-glasses)
mkdir -p "$WORK"
GAME_ARGS=()
[ -n "${YO3_GAME_DIR:-}" ] && GAME_ARGS=(--game-dir "$YO3_GAME_DIR")
blender --background --python "$ROOT/tools/models/export-rig.py" -- "${GAME_ARGS[@]}" --out "$WORK/rig" | grep -E "joints|wrote"
for p in "${PARTS[@]}"; do
  blender --background --python "$ROOT/tools/models/$p.blender.py" -- --rig "$WORK/rig/rig-np005.blend" --out "$WORK/$p" | grep wrote
  python3 "$ROOT/tools/models/gltf-to-mdl.py" "$WORK/$p/$p.glb" --name "${p//-/_}" --rig "$WORK/rig/rig-np005.glb"
done
