#!/usr/bin/env python3
"""A simple face of our own with its five expressions, modelled by script on the reference rig: the worked example of a face.

    blender --background --python tools/models/sample-face.blender.py -- --rig rig-np005.blend --out DIR

It builds one skinned head shell (an ellipsoid, denser at the front where the features are), UVs it, paints a 256x256 texture
per expression (neutral, smile, angry, shocked, closed: the game's lighting is off, so the eyes, brows and mouth are painted)
and exports `sample-face.glb` with the neutral picture, and `sample_face_smile.png`, `_angry`, `_shocked`, `_closed` beside it.

The face moves: its eyes, eyelids, brows, lips and chin are weighted to the face-detail joints the game keys in its 53 cut-in
animations (docs/designer-guide.md, "Faces that move"). The eyes' region is on `L_eye`/`R_eye` (the eyeballs turn a little in
27 of the sets), the band above each eye on `mabuta_upper` and the one below on `mabuta_lower` (the blink: the upper lid is a
joint at the middle of the head, so turning it sweeps the lid's vertices down), the brows on `mayu_inner` (by the nose) and
`mayu_outer` (the temple), the mouth on the lip joints (`lip_up_cent_s`, `lip_up_mid_L_s`, `lip_end_L_s`... by height and by
distance from the middle: the lips move in the sets where he speaks) and the chin on `ago` (the jaw). The rest is on `neck_face`.
Coordinates are written in the game's axes (x the figure's left, y up, the face towards -z) and mapped to Blender's (x, z, y)."""
import math, os, sys, struct, zlib
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import blender_part as bp

NU, NV = 32, 16
CX, CY, CZ = 0.0, 156.0, -3.0              # the head shell: the face mesh spans y 144-165, x +-10.3, z -12.7 to 6
RX, RY, RZ = 10.0, 11.5, 9.5
EYE_X, EYE_Y = 3.7, 158.3                  # an eye's centre on the surface (the figure's left is +x)
MOUTH_Y = 152.6

def phi(t): return math.pi * (0.30 * t + 0.70 * t ** 3)           # round the head from the front (0), dense at the front
def lat(s): return (math.pi / 2) * (0.45 * s + 0.55 * s ** 3)     # latitude, dense about the middle

def point(t, s):
    f, a = phi(t), lat(s)
    return (CX + RX * math.cos(a) * math.sin(f), CY + RY * math.sin(a), CZ - RZ * math.cos(a) * math.cos(f))

def bump(x, c, half):
    """1 at `c`, falling to 0 `half` away."""
    return 1.0 - bp.smooth(0.0, 1.0, abs(x - c) / half)

def weights(p):
    """The face's regions on the joints that move them; what is left stays on the head."""
    x, y, z = p
    ax, side = abs(x), 'L' if x >= 0 else 'R'
    front = bp.smooth(CZ - 3.5, CZ - 7.0, z)                         # the face side only
    dx = bump(ax, EYE_X, 2.7)
    upper = front * dx * bump(y, 160.2, 1.3)
    lower = front * dx * bump(y, 156.9, 1.0)
    eye = front * dx * bump(y, EYE_Y, 1.7) * (1.0 - max(upper, lower))
    brow = front * bump(y, 162.0, 1.0) * (1.0 - bp.smooth(5.5, 7.5, ax))
    inner = 1.0 - bp.smooth(2.5, 4.5, ax)
    mouth = front * (1.0 - bp.smooth(2.4, 3.6, ax)) * bump(y, MOUTH_Y, 1.8)
    up = bp.smooth(152.1, 153.1, y)
    cent, end = 1.0 - bp.smooth(0.3, 1.1, ax), bp.smooth(1.2, 2.0, ax)
    mid = 1.0 - cent - end
    jaw = front * (1.0 - bp.smooth(5.5, 7.5, ax)) * (1.0 - bp.smooth(148.0, 151.4, y)) * (1.0 - mouth)
    parts = [(eye, {'%s_eye' % side: 1.0}), (upper, {'mabuta_upper': 1.0}), (lower, {'mabuta_lower': 1.0}),
             (brow, {'mayu_inner': inner, 'mayu_outer': 1.0 - inner}),
             (mouth * up, {'lip_up_cent_s': cent, 'lip_up_mid_%s_s' % side: mid, 'lip_end_%s_s' % side: end}),
             (mouth * (1.0 - up), {'lip_low_cent_s': cent, 'lip_low_mid_%s_s' % side: mid, 'lip_end_%s_s' % side: end}),
             (jaw, {'ago': 1.0})]
    total = sum(f for f, _ in parts)
    k = 1.0 / total if total > 1.0 else 1.0
    out = bp.mix(*[(f * k, d) for f, d in parts])
    out['neck_face'] = out.get('neck_face', 0.0) + max(0.0, 1.0 - sum(out.values()))
    return {j: w for j, w in out.items() if w > 1e-3}

SKIN, SHADE = (238, 196, 164), (212, 166, 138)
INK, WHITE, IRIS, PUPIL, LIP, MOUTH_IN, BROW, CHEEK = (58, 30, 34), (250, 250, 252), (52, 104, 190), (14, 14, 30), (196, 84, 90), (120, 36, 46), (62, 40, 34), (240, 160, 150)

def curve(x, y, cx, cy, half, bow, thick):
    """On a parabola through (cx - half, cy), (cx, cy + bow), (cx + half, cy), `thick` wide."""
    d = (x - cx) / half
    return abs(d) <= 1.0 and abs(y - (cy + bow * (1.0 - d * d))) < thick

def feature(look, x, y):
    """The colour painted at the surface point (x, y) (the face side), or None for skin."""
    ax = abs(x)
    dx, dy = ax - EYE_X, y - EYE_Y
    # eyes
    if look in ('neutral', 'angry', 'shocked'):
        rx, ry = (2.2, 1.9) if look == 'shocked' else (2.0, 1.35)
        inside = (dx / rx) ** 2 + (dy / ry) ** 2 < 1.0
        if look == 'angry' and y > 158.1 + 0.55 * (ax - 3.0): inside = False     # the lid cut slanting down towards the nose
        if inside:
            ir, pr = (0.65, 0.32) if look == 'shocked' else (1.15, 0.55)
            if (ax - EYE_X) ** 2 + (y - EYE_Y + 0.1) ** 2 < pr ** 2: return PUPIL
            if (ax - EYE_X - 0.4) ** 2 + (y - EYE_Y - 0.45) ** 2 < 0.12: return WHITE
            if (ax - EYE_X) ** 2 + (y - EYE_Y + 0.1) ** 2 < ir ** 2: return IRIS
            return WHITE
        if (dx / (rx + 0.3)) ** 2 + (dy / (ry + 0.3)) ** 2 < 1.0 and dy > -0.2 and not (look == 'angry' and y > 158.1 + 0.55 * (ax - 3.0)): return INK   # the lash line
    if look == 'smile' and curve(ax, y, EYE_X, 157.6, 2.1, 1.0, 0.30): return INK                 # a happy squint, an arch
    if look == 'closed' and curve(ax, y, EYE_X, 158.7, 2.1, -0.8, 0.28): return INK                # shut: a curve with its ends up
    # brows
    brow_y = {'neutral': 161.4 + 0.05 * (ax - 1.8), 'smile': 161.7 + 0.05 * (ax - 1.8), 'shocked': 162.6 + 0.1 * (ax - 1.8),
              'closed': 161.5, 'angry': 160.5 + 0.42 * (ax - 1.8)}[look]
    if 1.8 < ax < 5.9 and abs(y - brow_y) < (0.55 if look == 'angry' else 0.38): return BROW
    # mouth
    if look == 'shocked':
        if (x / 1.0) ** 2 + ((y - 151.9) / 1.15) ** 2 < 1.0: return MOUTH_IN
        if (x / 1.25) ** 2 + ((y - 151.9) / 1.4) ** 2 < 1.0: return LIP
    elif look == 'smile':
        if curve(x, y, 0.0, 152.3, 2.5, -0.9, 0.3): return LIP
    elif look == 'angry':
        if curve(x, y, 0.0, 151.9, 2.1, 0.7, 0.3): return LIP
    elif look == 'closed':
        if curve(x, y, 0.0, 152.4, 1.8, -0.35, 0.25): return LIP
    elif abs(x) < 1.9 and abs(y - MOUTH_Y) < 0.25: return LIP
    if abs(x) in (0.0,) or (0.5 < ax < 0.8 and 154.6 < y < 155.2): return SHADE      # the nose
    if look == 'smile' and 0.0 < (ax - 5.2) ** 2 + (y - 155.6) ** 2 < 1.4: return CHEEK
    return None

def paint(look, size=256):
    """The texture: u across the head from the back (0) through the front (0.5) to the back, v up from the chin."""
    px = []
    for row in range(size):
        v = (row + 0.5) / size
        s = 2 * v - 1
        for col in range(size):
            u = (col + 0.5) / size
            t = 2 * u - 1
            x, y, z = point(t, s)
            c = None
            if z < CZ - 3.0: c = feature(look, x, y)
            if c is None:
                c = SKIN
                if y < 149.0 or abs(x) > 8.0: c = SHADE                       # under the jaw and at the sides: the cel shadow
            px += [c[0] / 255, c[1] / 255, c[2] / 255, 1.0]
    return px

def save_png(path, pixels, size):
    """An RGBA PNG from `pixels` (Blender's order: row 0 the bottom)."""
    rows = []
    for r in range(size - 1, -1, -1):
        rows.append(b'\0' + bytes(int(round(c * 255)) for c in pixels[r * size * 4:(r + 1) * size * 4]))
    def chunk(kind, data): return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))
    with open(path, 'wb') as f:
        f.write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', size, size, 8, 6, 0, 0, 0)) +
                chunk(b'IDAT', zlib.compress(b''.join(rows), 9)) + chunk(b'IEND', b''))

def main():
    o = bp.argv()
    verts, faces = [], []
    at = lambda i, j: i * (NV + 1) + j
    for i in range(NU + 1):                        # the seam's column twice: its UV is 0 on one side and 1 on the other
        for j in range(NV + 1):
            verts.append(point(-1.0 + 2.0 * i / NU, -1.0 + 2.0 * j / NV))
    for i in range(NU):
        for j in range(NV):
            a, b, c, d = at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)
            uvs = {a: (i / NU, j / NV), b: ((i + 1) / NU, j / NV), c: ((i + 1) / NU, (j + 1) / NV), d: (i / NU, (j + 1) / NV)}
            if j == 0: faces.append(((a, c, d), uvs))                    # the chin's pole: a triangle
            elif j == NV - 1: faces.append(((a, b, c), uvs))             # the crown's
            else: faces.append(((a, d, c, b), uvs))
    centre = (CX, CY, CZ)
    outward = lambda c: (c[0] - centre[0], c[1] - centre[1], c[2] - centre[2])
    bp.build(o['rig'], 'sample_face', verts, faces, weights, 'fleshSample', paint('neutral'), outward, o['out'])
    for look in ('smile', 'angry', 'shocked', 'closed'):
        save_png(os.path.join(o['out'], 'sample_face_%s.png' % look), paint(look), 256)
        print('wrote', os.path.join(o['out'], 'sample_face_%s.png' % look))

if __name__ == '__main__':
    main()
