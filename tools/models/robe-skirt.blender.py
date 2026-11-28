#!/usr/bin/env python3
"""A long robe skirt on the avatar master's skirt joints: the worked example of a part weighted to `skirt_*`.

    blender --background --python tools/models/robe-skirt.blender.py -- --rig rig-np005.blend --out DIR

The rig made by `tools/models/export-rig.py` carries the master's skirt under `group1`: a chain each of `skirt_L1_01` ->
`skirt_L1_02` (front, 48 degrees round from the front) and `skirt_L2_01` -> `skirt_L2_02` (the side, 85 degrees), `skirt_L3_01`
(the back, 141) and the same on the right (`skirt_R1_01`..., `skirt_R3`). The robe is a closed double-walled ring from the hips
(y 113) to the shins (y 36), flaring to the hem, weighted by its angle round the body to the two nearest of those six anchors and
down each chain by height; the part below a chain's last joint (y 78) swings about it, so a long robe sways further than a
short skirt. The figure builder adds the missing joints from the part and gives them the master's keys (`motion=a`) and, where
the master holds them still, the baked follow-through ([`yo3_data::bake`]). The picture is painted: indigo with pleats, a gold hem."""
import math, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import blender_part as bp

NA, NV = 32, 10
WAIST, HEM = 113.0, 36.0
CZ = -4.3                                       # the hips' depth

def radii(v):
    """Half width and half depth at height fraction v (0 waist, 1 hem): a flare, hips first."""
    return 12.5 + 18.0 * v ** 1.15, 10.5 + 15.5 * v ** 1.15

def point(i, j, layer):
    phi = 2 * math.pi * i / NA                  # 0 at the front, +x (the figure's left) first
    v = j / NV
    rx, rz = radii(v)
    ripple = 1.0 + 0.045 * math.sin(phi * 8 + v * 1.5) * v
    k = ripple if layer == 0 else ripple * 0.97 - 0.7 / max(rx, 1.0)
    return (rx * k * math.sin(phi), WAIST + (HEM - WAIST) * v, CZ - rz * k * math.cos(phi))

ANCHORS = sorted([(48.0, 'L1'), (85.0, 'L2'), (141.0, 'L3'), (-48.0, 'R1'), (-85.0, 'R2'), (-141.0, 'R3')])
Y_TOP, Y_LOW = 111.4, 78.0

def chain(name, y):
    if name.endswith('3'):                      # one joint each: skirt_L3_01 and skirt_R3
        return {'skirt_L3_01' if name[0] == 'L' else 'skirt_R3': 1.0}
    return bp.chain_weights(y, [('skirt_%s_01' % name, Y_TOP), ('skirt_%s_02' % name, Y_LOW)])

def weights(p):
    x, y, z = p
    phi = math.degrees(math.atan2(x, -(z - CZ)))        # -180..180, 0 at the front
    ring = ANCHORS + [(ANCHORS[0][0] + 360.0, ANCHORS[0][1])]
    if phi < ANCHORS[0][0]: phi += 360.0
    for (a0, n0), (a1, n1) in zip(ring, ring[1:]):
        if phi <= a1 or (a1, n1) == ring[-1]:
            t = bp.smooth(a0, a1, phi)
            return bp.mix((1.0 - t, chain(n0, y)), (t, chain(n1, y)))
    return chain(ANCHORS[0][1], y)

def paint(size=256):
    indigo = [(24, 28, 78), (36, 42, 104), (56, 62, 140), (14, 16, 46)]
    gold, gold_dark = (226, 178, 60), (140, 98, 28)
    px = []
    for y in range(size):
        v = y / size
        for x in range(size):
            u = x / size
            pleat = 0.5 + 0.5 * math.sin(u * 2 * math.pi * 16 + v * 1.2)
            c = indigo[1]
            if pleat < 0.3: c = indigo[0]
            elif pleat > 0.88: c = indigo[2]
            if v > 0.8: c = indigo[3] if pleat < 0.55 else indigo[0]
            if v < 0.03 or 0.93 < v < 0.985: c = gold if int(u * 96) % 2 == 0 else gold_dark
            elif 0.03 <= v < 0.05 or 0.905 < v <= 0.93: c = gold_dark
            elif v >= 0.985: c = indigo[3]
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
                uv = {ids[0]: (i / NA, j / NV), ids[1]: ((i + 1) / NA, j / NV), ids[2]: ((i + 1) / NA, (j + 1) / NV), ids[3]: (i / NA, (j + 1) / NV)}
                faces.append((ids, uv))
    def outward(c):
        # The outer wall faces away from the body's axis, the inner one towards it (the game culls the other side).
        v = max(0.0, min(1.0, (WAIST - c[1]) / (WAIST - HEM)))
        rx, rz = radii(v)
        r = math.hypot(c[0] / rx, (c[2] - CZ) / rz)
        sign = -1.0 if r < 0.985 else 1.0
        return (sign * c[0], 0.0, sign * (c[2] - CZ))
    bp.build(o['rig'], 'robe_skirt', verts, faces, weights, 'bodyRobeSkirt', paint(), outward, o['out'])

if __name__ == '__main__':
    main()
