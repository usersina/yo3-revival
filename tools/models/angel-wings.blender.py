#!/usr/bin/env python3
"""A pair of feathered wings: the worked example of bones and animation of a designer's own (docs/designer-guide.md).

    blender --background --python tools/models/angel-wings.blender.py -- --rig rig-np005.blend --out DIR

The rig has no wings, so this adds four bones of its own: `wing_L_01` and `wing_R_01` from `upper_02` (between the shoulder
blades, at the back) and `wing_L_02`, `wing_R_02` from the first ones (the wing's elbow). Each wing is a fan of rigid feathers
(thin closed diamonds: the game culls back faces), the inner ones weighted wholly to `_01`, the outer ones to `_02`, so a wing
bends at the elbow only. Two actions of the rig are exported with it:

  * `all`         a flap, 30 frames a loop (a shoulder beat of 18 degrees, the outer wing lagging a quarter of a beat), used for
                  every animation set: 30 divides the picker's set (`posture_00a`, 90 frames), so the idle loops seamlessly;
  * `summon_00c`  the summon cut-in: the wings open wide and forward over frames 1 to 40, hold, and close by 108 (the set's end).

The material is called body... (not accessory...): the game draws an accessory-kind material over the body it sits behind, so feathers behind the chest showed on it. Painted in the picture (the game's lighting is off): white feathers with a blue vein and a gold tip."""
import math, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import blender_part as bp

ROOT = (5.0, 136.0, 7.0)                    # where the wing joins the back, left wing (game axes: +x its left, +z behind it)
ELBOW = (27.0, 151.0, 14.0)
TIP = (50.0, 163.0, 20.0)

def mirror(p): return (-p[0], p[1], p[2])

def feather(base, ang, length, width, thick=0.55):
    """A closed diamond in the wing's plane (game axes), its apexes in and out of it: (6 vertices, the 8 triangles, the centre)."""
    dx, dy = math.cos(math.radians(ang)), math.sin(math.radians(ang))
    tip = (base[0] + dx * length, base[1] + dy * length, base[2] + 0.12 * length)
    mid = tuple(base[k] + (tip[k] - base[k]) * 0.42 for k in range(3))
    nx, ny = -dy * width / 2, dx * width / 2
    left, right = (mid[0] + nx, mid[1] + ny, mid[2]), (mid[0] - nx, mid[1] - ny, mid[2])
    front, back = (mid[0], mid[1], mid[2] - thick), (mid[0], mid[1], mid[2] + thick)
    verts = [base, left, tip, right, front, back]
    tris = [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4), (1, 0, 5), (2, 1, 5), (3, 2, 5), (0, 3, 5)]
    centre = tuple(sum(v[k] for v in verts) / 6 for k in range(3))
    return verts, tris, centre

def fan(base, bone, angs, lengths, width, side):
    out = []
    for a, l in zip(angs, lengths):
        v, t, c = feather(base, a, l, width)
        if side == 'R': v, c = [mirror(p) for p in v], mirror(c)
        out.append((v, t, c, bone))
    return out

def geometry():
    pieces = []
    for side in ('L', 'R'):
        pieces += fan(ROOT, 'wing_%s_01' % side, [72, 60, 48, 36, 24, 12], [26, 29, 31, 31, 28, 24], 7.0, side)
        pieces += fan(ELBOW, 'wing_%s_02' % side, [48, 38, 28, 18, 8, -2], [20, 24, 27, 28, 26, 22], 6.2, side)
    return pieces

PIECES = geometry()

def weights(p):
    best = min(PIECES, key=lambda f: sum((p[k] - f[2][k]) ** 2 for k in range(3)))
    return {best[3]: 1.0}

def paint(size=256):
    px = []
    for y in range(size):
        v = y / size
        for x in range(size):
            u = x / size
            edge = abs(u - 0.5) * 2
            c = (250, 250, 255)
            if edge < 0.07: c = (128, 170, 224)                               # the vein
            elif edge > 0.8: c = (196, 214, 244)                              # the vane's edge
            elif int(v * 14 + u * 3) % 2 == 0: c = (232, 240, 255)            # the barbs
            if v > 0.9: c = (240, 192, 72) if edge < 0.55 else (186, 138, 40)  # the gold tip (v from the top: the tip is at the top)
            if v < 0.1: c = (172, 196, 236)                                   # the shaft's base
            px += [c[0] / 255, c[1] / 255, c[2] / 255, 1.0]
    # Blender's rows start at the bottom; the picture is painted top down
    rows = [px[r * size * 4:(r + 1) * size * 4] for r in range(size)]
    return [c for row in reversed(rows) for c in row]

def setup(rig):
    bones = []
    for side in ('L', 'R'):
        m = (lambda p: p) if side == 'L' else mirror
        bones += [('wing_%s_01' % side, 'upper_02', m(ROOT), m(ELBOW)), ('wing_%s_02' % side, 'wing_%s_01' % side, m(ELBOW), m(TIP))]
    bp.add_bones(rig, bones)
    # Blender's axes: x the figure's left, y behind it, z up. Raising the left wing's tip is a turn about +y by a negative angle,
    # the right wing's by a positive one (`up`); sweeping it forward is a turn about +z, negative for the left wing, positive for
    # the right (`fwd`).
    up, fwd = {'L': -1.0, 'R': 1.0}, {'L': -1.0, 'R': 1.0}
    Y, Z = (0, 1, 0), (0, 0, 1)
    flap = {}
    for f in range(1, 32, 2):
        t = 2 * math.pi * (f - 1) / 30
        flap[f] = {}
        for side in ('L', 'R'):
            flap[f]['wing_%s_01' % side] = (Y, up[side] * 18.0 * math.sin(t))
            flap[f]['wing_%s_02' % side] = (Y, up[side] * (10.0 + 24.0 * math.sin(t - math.pi / 2)))
    bp.action(rig, 'all', flap)
    summon = {}
    for f, k in ((1, 0.0), (14, 0.55), (28, 1.0), (40, 0.85), (60, 1.0), (80, 0.9), (100, 0.2), (108, 0.0)):
        summon[f] = {}
        for side in ('L', 'R'):
            summon[f]['wing_%s_01' % side] = [(Y, up[side] * 30.0 * k), (Z, fwd[side] * 38.0 * k)]
            summon[f]['wing_%s_02' % side] = (Y, up[side] * 34.0 * k)
    bp.action(rig, 'summon_00c', summon)

def main():
    o = bp.argv()
    verts, faces = [], []
    for v, tris, c, bone in PIECES:
        base = len(verts)
        verts += v
        # v runs from the base (the top of the picture, v 0 in glTF) to the tip
        uvs = {base: (0.5, 1.0), base + 1: (0.05, 0.55), base + 2: (0.5, 0.0), base + 3: (0.95, 0.55), base + 4: (0.5, 0.55), base + 5: (0.5, 0.55)}
        for t in tris: faces.append((tuple(base + k for k in t), uvs))
    centres = [(f[2]) for f in PIECES]
    def outward(c):
        near = min(centres, key=lambda q: sum((c[k] - q[k]) ** 2 for k in range(3)))
        return tuple(c[k] - near[k] for k in range(3))
    bp.build(o['rig'], 'angel_wings', verts, faces, weights, 'bodyWings', paint(), outward, o['out'], setup=setup)

if __name__ == '__main__':
    main()
