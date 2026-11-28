#!/usr/bin/env python3
"""A high stand-up collar on the avatar master's collar joints: the worked example of a part weighted to `eri_*`.

    blender --background --python tools/models/high-collar.blender.py -- --rig rig-np005.blend --out DIR

The rig made by `tools/models/export-rig.py` carries the master's collar under `upper_02`: `eri_L` (at the left of the neck's
base) and `eri_R` (the right, with `eri_Rrim`). The collar is an open ring round the neck, double-walled, from the neck's base
(y 140) to the jaw (y 151), flaring outward and open at the front: its lower edge is weighted to `neck`, its upper edge to
`eri_L` on the figure's left and `eri_R` on the right, so the tips sway as the body moves (the master's keys where the
donor-less joints are keyed, else the baked follow-through). Painted in the picture: dark red cloth, a gold edge."""
import math, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import blender_part as bp

NA, NV = 22, 5
BOTTOM, TOP = 140.0, 151.0
CZ = -0.6                                       # the neck's depth
GAP = 28.0                                      # degrees left open at the front, each side of it

def point(i, j, layer):
    phi = math.radians(GAP + (360.0 - 2 * GAP) * i / NA)       # round the neck from the front-left, behind, to the front-right
    v = j / NV
    rx, rz = 6.6 + 4.6 * v ** 1.2, 6.4 + 4.0 * v ** 1.2
    k = 1.0 if layer == 0 else 0.93
    return (rx * k * math.sin(phi), BOTTOM + (TOP - BOTTOM) * v + 1.5 * (v ** 2) * abs(math.cos(phi)), CZ - rz * k * math.cos(phi))

def weights(p):
    x, y, z = p
    v = max(0.0, min(1.0, (y - BOTTOM) / (TOP - BOTTOM)))
    top = 'eri_L' if x >= 0 else 'eri_R'
    t = bp.smooth(0.1, 0.9, v)
    return bp.mix((1.0 - t, {'neck': 1.0}), (t, {top: 1.0}))

def paint(size=128):
    red, red_dark, gold = (118, 22, 38), (70, 12, 26), (226, 178, 60)
    px = []
    for y in range(size):
        v = y / size
        for x in range(size):
            u = x / size
            fold = 0.5 + 0.5 * math.sin(u * 2 * math.pi * 6 + v * 2)
            c = red if fold > 0.35 else red_dark
            if v < 0.1: c = gold
            elif v < 0.16: c = red_dark
            px += [c[0] / 255, c[1] / 255, c[2] / 255, 1.0]
    return px

def main():
    o = bp.argv()
    verts, faces = [], []
    for layer in (0, 1):
        for i in range(NA + 1):
            for j in range(NV + 1): verts.append(point(i, j, layer))
    at = lambda layer, i, j: layer * (NA + 1) * (NV + 1) + i * (NV + 1) + j
    for layer in (0, 1):
        for i in range(NA):
            for j in range(NV):
                ids = (at(layer, i, j), at(layer, i + 1, j), at(layer, i + 1, j + 1), at(layer, i, j + 1))
                uv = {ids[0]: (i / NA, 1 - j / NV), ids[1]: ((i + 1) / NA, 1 - j / NV), ids[2]: ((i + 1) / NA, 1 - (j + 1) / NV), ids[3]: (i / NA, 1 - (j + 1) / NV)}
                faces.append((ids, uv))
    def outward(c):
        v = max(0.0, min(1.0, (c[1] - BOTTOM) / (TOP - BOTTOM)))
        rx, rz = 6.6 + 4.6 * v ** 1.2, 6.4 + 4.0 * v ** 1.2
        inner = math.hypot(c[0] / rx, (c[2] - CZ) / rz) < 0.965
        sign = -1.0 if inner else 1.0
        return (sign * c[0], 0.0, sign * (c[2] - CZ))
    bp.build(o['rig'], 'high_collar', verts, faces, weights, 'bodyHighCollar', paint(), outward, o['out'], size=128)

if __name__ == '__main__':
    main()
