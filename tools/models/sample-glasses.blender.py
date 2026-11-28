#!/usr/bin/env python3
"""A pair of round glasses of our own, modelled by script on the reference rig: the worked example of an accessory.

    blender --background --python tools/models/sample-glasses.blender.py -- --rig rig-np005.blend --out DIR

Two thin rims round the eyes, a bridge over the nose and two arms back to the ears, in the rig's bind pose, all weighted to the
head joint `neck_face` (the glasses move with the head and nothing else). A 32x32 texture painted flat (the game's lighting is
off): gold. The material is called `accessorySample`: the game picks an accessory by the name's start (`accessory`, `glass`). A
figure wears it as any accessory or glasses part (`avatar:...,own:sample_glasses`), a character set as its accessory or glasses."""
import math, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import blender_part as bp

EYE_X, EYE_Y, FRONT_Z = 3.7, 158.3, -13.4       # an eye's place on the face; the head shell's front is at z -12.5 there
RIM_R, TUBE = 3.0, 0.38
SEG, AROUND = 20, 6

def ring(cx):
    """A torus round the eye at x `cx`: SEG steps round, AROUND round the tube. Vertices and quads (indices into them)."""
    verts = []
    for i in range(SEG):
        a = 2 * math.pi * i / SEG
        for k in range(AROUND):
            b = 2 * math.pi * k / AROUND
            r = RIM_R + TUBE * math.cos(b)
            verts.append((cx + r * math.cos(a), EYE_Y + r * math.sin(a), FRONT_Z + TUBE * math.sin(b)))
    quads = [(i * AROUND + k, ((i + 1) % SEG) * AROUND + k, ((i + 1) % SEG) * AROUND + (k + 1) % AROUND, i * AROUND + (k + 1) % AROUND) for i in range(SEG) for k in range(AROUND)]
    return verts, quads, (cx, EYE_Y, FRONT_Z)

def bar(p, q, r=0.3):
    """A thin square bar from p to q."""
    d = [q[i] - p[i] for i in range(3)]
    n = math.sqrt(sum(c * c for c in d)); d = [c / n for c in d]
    up = (0.0, 1.0, 0.0) if abs(d[1]) < 0.9 else (1.0, 0.0, 0.0)
    u = [d[1] * up[2] - d[2] * up[1], d[2] * up[0] - d[0] * up[2], d[0] * up[1] - d[1] * up[0]]
    m = math.sqrt(sum(c * c for c in u)); u = [c / m for c in u]
    v = [d[1] * u[2] - d[2] * u[1], d[2] * u[0] - d[0] * u[2], d[0] * u[1] - d[1] * u[0]]
    corners = [tuple(base[i] + r * (su * u[i] + sv * v[i]) for i in range(3)) for base in (p, q) for su, sv in ((1, 1), (-1, 1), (-1, -1), (1, -1))]
    quads = [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)]
    mid = tuple((p[i] + q[i]) / 2 for i in range(3))
    return corners, quads, mid

def main():
    o = bp.argv()
    pieces = [ring(EYE_X), ring(-EYE_X),
              bar((EYE_X - RIM_R, EYE_Y, FRONT_Z), (-EYE_X + RIM_R, EYE_Y, FRONT_Z)),                       # the bridge
              bar((EYE_X + RIM_R, EYE_Y, FRONT_Z), (10.4, EYE_Y + 0.5, -4.0)), bar((-EYE_X - RIM_R, EYE_Y, FRONT_Z), (-10.4, EYE_Y + 0.5, -4.0))]   # the arms
    verts, faces, centres = [], [], []
    for pv, pq, c in pieces:
        base = len(verts); verts += pv
        for quad in pq:
            idx = tuple(base + i for i in quad)
            faces.append((idx, {i: ((n % 2) * 0.5 + 0.25, 0.5) for n, i in enumerate(idx)}))   # one flat colour: every UV at the same spot
            centres.append(c)
    # each face is wound to face away from its piece's middle
    at = {}
    for (idx, _), c in zip(faces, centres): at[idx] = c
    def outward(centre):
        best = min(at.values(), key=lambda c: sum((c[i] - centre[i]) ** 2 for i in range(3)))   # the piece whose middle is nearest
        return tuple(centre[i] - best[i] for i in range(3))
    size = 32
    px = []
    for y in range(size):
        for x in range(size):
            px += [0.86, 0.68, 0.22, 1.0]
    bp.build(o['rig'], 'sample_glasses', verts, faces, lambda p: {'neck_face': 1.0}, 'accessorySample', px, outward, o['out'], size=size)

if __name__ == '__main__':
    main()
