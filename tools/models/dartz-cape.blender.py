#!/usr/bin/env python3
"""Dartz's cape, modelled by script on the reference rig: the worked example of a part with joints of its own.

    blender --background --python tools/models/dartz-cape.blender.py -- --rig rig-np005.blend --out DIR

The donor body has no cape joints. The rig made by `tools/models/export-rig.py` carries the avatar master's: `mant_root`
(behind the neck), the centre chain `mantC_1`, `mantC_2` down the spine, and a chain a side, `mantL_01`..`mantL_03` and
`mantR_01`..`mantR_03`, out and down. This cape is a two-sided cloak hanging from the shoulders behind the figure, flaring
towards the hem, in the rig's bind pose, weighted to those joints: the top edge to `mant_root`, the middle strip down
`mantC_1`/`mantC_2`, the outer parts down their side's chain. `tools/models/gltf-to-mdl.py` writes the joints' frames into the
part; the figure builder adds them to the donor and gives them the avatar master's keys, so the cape swings in the
cut-ins that move it (a tribute summon, an attack, a spell). The cape is painted in the picture (the game's lighting is
off): deep violet folds, a gold border."""
import math, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import blender_part as bp

NU, NV = 28, 14
TOP, HEM = 147.0, 66.0                  # the neck line and the hem
def half(v): return 20.0 + 25.0 * v ** 0.9                 # the half width: the shoulders, flaring to the hem
def z_of(u, v):
    """Behind the back (game +z): the cloak's depth; the shoulders carry it forward at the edge, folds ripple the hem."""
    return 10.5 + 7.5 * v ** 1.3 - 6.5 * (abs(u) ** 2.4) * (1.0 - v) + 1.7 * math.sin(u * 3.0 * math.pi + 0.7) * v ** 0.9
def top_y(u): return TOP + 3.5 * (1.0 - abs(u)) ** 1.5      # the neckline rises behind the neck

def point(i, j, layer):
    u = -1.0 + 2.0 * i / NU
    v = j / NV
    y = top_y(u) + (HEM - top_y(u)) * v
    return (u * half(v), y, z_of(u, v) + (0.0 if layer == 0 else 0.7))

def weights(p):
    x, y, z = p
    side = 'L' if x >= 0 else 'R'
    w = abs(x) / half(max(0.0, (TOP - y) / (TOP - HEM)))
    outer = bp.smooth(0.3, 0.85, w)
    centre = bp.chain_weights(y, [('mant_root', 146.0), ('mantC_1', 138.0), ('mantC_2', 118.2)])
    out = bp.chain_weights(y, [('mant_root', 146.0), ('mantL_01'.replace('L', side), 138.0), ('mantL_02'.replace('L', side), 131.0), ('mantL_03'.replace('L', side), 105.0)])
    return bp.mix((1.0 - outer, centre), (outer, out))

def paint(size=256):
    violet = [(46, 20, 88), (66, 30, 118), (98, 52, 156), (28, 12, 56)]        # shadow, base, fold light, hem shade
    gold, gold_dark = (232, 184, 64), (150, 104, 30)
    px = []
    for y in range(size):
        v = y / size
        for x in range(size):
            u = x / size
            fold = 0.5 + 0.5 * math.sin(u * 2 * math.pi * 3.5 + 0.7 + v * 2.0)
            c = violet[1]
            if fold < 0.28: c = violet[0]
            elif fold > 0.86: c = violet[2]
            if v > 0.82: c = violet[3] if fold < 0.5 else violet[0]
            edge = min(u, 1 - u)
            if v < 0.035 or v > 0.945 or edge < 0.022:
                c = gold if (int(u * 64) + int(v * 64)) % 2 == 0 else gold_dark
            elif v > 0.91 and v <= 0.945 or 0.035 <= v < 0.05 or 0.022 <= edge < 0.03:
                c = gold_dark
            px += [c[0] / 255, c[1] / 255, c[2] / 255, 1.0]
    return px

def main():
    o = bp.argv()
    verts, faces = [], []
    for layer in (0, 1):
        for i in range(NU + 1):
            for j in range(NV + 1): verts.append(point(i, j, layer))
    at = lambda layer, i, j: layer * (NU + 1) * (NV + 1) + i * (NV + 1) + j
    for layer in (0, 1):
        for i in range(NU):
            for j in range(NV):
                ids = (at(layer, i, j), at(layer, i + 1, j), at(layer, i + 1, j + 1), at(layer, i, j + 1))
                uv = {ids[0]: (i / NU, j / NV), ids[1]: ((i + 1) / NU, j / NV), ids[2]: ((i + 1) / NU, (j + 1) / NV), ids[3]: (i / NU, (j + 1) / NV)}
                faces.append((ids, uv))
    # The outer layer (behind) faces back (game +z), the inner one faces the body: the game culls the other side.
    n_outer = (NU + 1) * (NV + 1)
    def outward(c):
        # a face of layer 1 is the inner one: found by its depth against the outer layer's at the same u, v
        u = c[0] / half(max(0.0, (TOP - c[1]) / (TOP - HEM)))
        v = max(0.0, min(1.0, (TOP - c[1]) / (TOP - HEM)))
        inner = c[2] < z_of(max(-1.0, min(1.0, u)), v) + 0.35
        return (0.0, 0.0, -1.0) if inner else (0.0, 0.0, 1.0)
    bp.build(o['rig'], 'dartz_cape', verts, faces, weights, 'bodyDartzCape', paint(), outward, o['out'])

if __name__ == '__main__':
    main()
