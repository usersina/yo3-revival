#!/usr/bin/env python3
"""Dartz's long turquoise hair, modelled by script on the reference rig: the worked example of a designer's delivery.

    blender --background --python tools/models/dartz-hair.blender.py -- --rig rig-np005.blend --out DIR

(`tools/models/export-rig.py` makes the rig from your game files.) It builds one skinned mesh (a hair shell over the head
that hangs past the shoulders: the fringe stops above the eyes, side locks fall in front of the shoulders, the back falls
to the middle of the back, strands end in points), UVs it, paints a 256x256 cel-shaded texture (three tones, the strands
and one highlight band: the game's lighting is off, so the shading is in the picture) and exports `dartz-hair.glb`.

It swings: the hair is weighted to the hair joints the game's own hair keys (the donor bodies and the avatar master both
have them, with keys in the draw, set, shock and attack animations): the crown and the fringe rigid on `neck_face`; the
back of the head blending down `hair02`, `hair03` and `hair4` (a chain falling down the back); each side lock down its
side's `hair_L11`/`hair_L12`/`hair_L1rim` (`hair_R...` on the right). The weights are all there is to it: the motion is the
joints' own, from the donor's animations, or from the avatar master's when the donor lacks the joint.
Coordinates are written in the game's axes and mapped to Blender's (x, z, y) (see export-rig.py)."""
import math, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import blender_part as bp

NU, NV = 48, 20
CX, CY, CZ = 0.0, 158.0, -3.0          # the avatar head's centre: the face mesh spans y 144-165, x +-10.3, z -12.7 to 6 (neck_face is at y 153)
RX, RY, RZ = 11.8, 17.5, 11.0           # the hair shell: the skull and a margin (the crown at y 175)

def bottom(th):
    """Where a column ends (game y); th 0 is the back, pi the front."""
    d = abs(th - math.pi)                                   # 0 at the front
    strand = 4.0 * (1 if int(round(th / (2 * math.pi) * NU)) % 2 else -1)   # points
    if d < 0.45: return 161.5 + 0.6 * strand                # the fringe, above the eyes
    if d < 1.15:                                            # the side locks: from the fringe's end down past the shoulders
        t = (d - 0.45) / 0.7
        return 161.5 + (126.0 - 161.5) * min(1.0, t * 1.4) + 0.5 * strand
    return 121.0 + 5.0 * math.cos(th) + 0.8 * strand        # the back: longest at the middle

def profile(y):
    """The shell's half widths (x, z) and centre z at height y: the head above the ears, then flaring to clear the shoulders."""
    ear = CY - 2.0
    if y >= ear:
        s = math.sqrt(max(0.0, 1 - ((y - CY) / RY) ** 2))
        return RX * s, RZ * s, CZ
    s_e = math.sqrt(max(0.0, 1 - (2.0 / RY) ** 2))
    k = min(1.0, (ear - y) / 22.0)
    return RX * s_e + (17.2 - RX * s_e) * k, RZ * s_e + (10.5 - RZ * s_e) * k, CZ + (-1.2 - CZ) * k

def build():
    ring = []
    for i in range(NU):
        th = 2 * math.pi * i / NU
        y_top, y_b = CY + RY * 0.995, bottom(th)
        col = []
        for j in range(NV + 1):
            y = y_top + (y_b - y_top) * j / NV
            rx, rz, cz = profile(y)
            col.append((CX + rx * math.sin(th), y, cz + rz * math.cos(th)))
        ring.append(col)
    return ring

def weights(p):
    """The head's joint for the crown and the fringe; below the ears the back's chain and each side's, by the strand's angle."""
    x, y, z = p
    d = abs(math.atan2(x, z - CZ) % (2 * math.pi) - math.pi)         # 0 at the front, pi at the back
    side = 'L' if x >= 0 else 'R'
    head = {'neck_face': 1.0}
    back = bp.chain_weights(y, [('neck_face', 160.0), ('hair02', 152.0), ('hair03', 139.9), ('hair4', 125.6)])
    lock = bp.chain_weights(y, [('neck_face', 163.0), ('hair_%s12' % side, 157.0), ('hair_%s1rim' % side, 148.0)])
    s_side = bp.smooth(0.35, 0.7, d) * (1.0 - bp.smooth(1.0, 1.35, d))
    s_back = bp.smooth(1.0, 1.35, d)
    return bp.mix((1.0 - bp.smooth(0.35, 0.7, d), head), (s_side, lock), (s_back, back))

def paint(size=256):
    """The cel-shaded texture: u around the head in 48 columns of strands, v from the crown to the tips."""
    tones = [(30, 150, 152), (44, 200, 190), (150, 238, 224), (14, 96, 112)]    # shade, base, light, tip
    px = []
    for y in range(size):
        v = y / size
        for x in range(size):
            u = x / size
            strand = int(u * NU * 1.0)
            t = 1                                                   # base
            if (int(u * NU * 2) % 2) and 0.10 < v < 0.9: t = 0 if (strand * 7) % 3 else 1   # a shaded strand in some columns
            if 0.24 < v < 0.34 and (int(u * NU * 4) % 4) != 3: t = 2            # one highlight band round the head
            if v < 0.06: t = 0                                      # the crown
            if v > 0.90: t = 3                                      # the tips
            r, g, b = tones[t]
            px += [r / 255, g / 255, b / 255, 1.0]
    return px

def main():
    o = bp.argv()
    ring = build()
    verts, faces = [], []
    for i in range(NU + 1):                       # the seam's column twice: its UV is 0 on one side and 1 on the other
        for j in range(NV + 1): verts.append(ring[i % NU][j])
    at = lambda i, j: i * (NV + 1) + j
    for i in range(NU):
        for j in range(NV):
            a, b, c, d = at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)
            uv = {at(i, j): (i / NU, 1.0 - j / NV), at(i + 1, j): ((i + 1) / NU, 1.0 - j / NV),
                  at(i + 1, j + 1): ((i + 1) / NU, 1.0 - (j + 1) / NV), at(i, j + 1): (i / NU, 1.0 - (j + 1) / NV)}
            faces.append(((a, d, c, b) if j else (a, d, c), uv))      # the crown row is a triangle (the poles coincide)
    centre = (CX, CY, CZ)
    outward = lambda c: (c[0] - centre[0], c[1] - centre[1], c[2] - centre[2])
    bp.build(o['rig'], 'dartz_hair', verts, faces, weights, 'hairDartz', paint(), outward, o['out'])

if __name__ == '__main__':
    main()
