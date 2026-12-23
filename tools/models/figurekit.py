"""What the characters made from code share (tools/models/figures/NAME/shape.py): pieces cut from the mannequin, bands that follow it, wrists
and cuffs, blades of hair. Built on garment.py; units and axes are its (z up, the figure facing -y, its left +x).

    kit = Kit('cut.npz')                         # what garment.blender.py --cut wrote
    g = Garment(kit.rig, 1024, CELLS)
    with g.mirrored(): kit.sleeved(g, 'jack', jacket, 'jacket', 'sleeve')
    kit.band(g, kit.whole('jack'), [(116, .5), (120, .5)], 'rib', kit.near('jack'), 'rib', [0, 1])"""
import json
import math
import numpy as np

ip, pi = np.interp, math.pi


def smooth(t): t = min(max(t, 0), 1); return t * t * (3 - 2 * t)


def cast(co, tri, a, z, cx, cy):
    """How far a surface is from an upright axis at an angle (0 the front) and a height; None where there is none."""
    d = np.array([math.sin(a), -math.cos(a), 0]); p = co[tri]; e1 = p[:, 1] - p[:, 0]; e2 = p[:, 2] - p[:, 0]; q = np.cross(d, e2); det = (e1 * q).sum(1); ok = abs(det) > 1e-9; det = np.where(ok, det, 1)
    s = np.array([cx, cy, z]) - p[:, 0]; u = (s * q).sum(1) / det; w = np.cross(s, e1); v = (w @ d) / det; t = (e2 * w).sum(1) / det; t = t[ok & (u >= -1e-6) & (v >= -1e-6) & (u + v <= 1 + 1e-6) & (t > 0)]
    return t.max() if len(t) else None


class Kit:
    N = 26
    A = [2 * pi * j / 26 for j in range(26)]
    U = [j / 26 for j in range(27)]

    def __init__(self, path):
        self.Z = np.load(path, allow_pickle=True); self.bones, self.rig = [str(b) for b in self.Z['bones']], [str(b) for b in self.Z['rig']]; self.co = {}

    def points(self, n):
        """A cut piece's points, the seam exactly in the middle; change them in place to reshape the piece."""
        if n not in self.co: c = self.Z[n + '_co'].copy(); c[abs(c[:, 0]) < 1e-3, 0] = 0; self.co[n] = c
        return self.co[n]

    def tris(self, n): return self.Z[n + '_t']
    def weights(self, n): return np.array(self.Z[n + '_W'], float)
    def whole(self, n): c, t = self.points(n), self.tris(n); return np.r_[c, c * (-1, 1, 1)], np.r_[t, t[:, ::-1] + len(c)]

    def near(self, n):
        """The weights of a cut piece's nearest point, on either side."""
        c, W = self.points(n).copy(), self.Z[n + '_W']
        def f(p):
            i = int(np.argmin(((c - np.array([abs(p[0]), p[1], p[2]])) ** 2).sum(1))); return {(b.replace('L_', 'R_', 1) if p[0] < 0 and b.startswith('L_') else b): w for b, w in zip(self.bones, W[i]) if w > 0}
        return f

    def sleeved(self, g, n, uv, body, sleeve, tag, W=None, x=14.5):
        """A cut top: `uv(p)` for its body; its sleeve is unrolled (x along the arm, 0 to 1 round it from below)."""
        def at(p, m):
            if m[0] < x: return uv(p)
            k = lambda q: (math.atan2(-(q[1] - 1.5), -(q[2] - 139.8)) / (2 * pi)) % 1; a, b = k(p), k(m); a += (b - a > .5) - (a - b > .5); return float(np.clip(p[0], 12, 66)), float(np.clip(a, 0, 1))
        g.mesh(self.points(n), self.tris(n), self.weights(n) if W is None else W, self.Z['bones'], at, lambda m: body if m[0] < x else sleeve, tag)

    def legged(self, g, n, uv, body, leg, tag, z=96):
        """Cut trousers: `uv(p)` above `z`; below it the leg is unrolled (.5 its front, .75 its outer side)."""
        y = lambda h: float(ip(h, [12, 56, 100], [3, -2.2, -3.4]))
        def at(p, m):
            if m[2] >= z: return uv(p)
            k = lambda q: (.5 + math.atan2(q[0] - 7.4, -(q[1] - y(q[2]))) / (2 * pi)) % 1; a, b = k(p), k(m); a += (b - a > .5) - (a - b > .5); return float(np.clip(a, 0, 1)), float(p[2])
        g.mesh(self.points(n), self.tris(n), self.Z[n + '_W'], self.Z['bones'], at, lambda m: leg if m[2] < z else body, tag)

    def boots(self, g, n, cell, tag, top=44):
        g.mesh(self.points(n), self.tris(n), self.Z[n + '_W'], self.Z['bones'], lambda p, m: (float(np.clip((p[1] + 19) / 29, 0, 1)) if m[2] < 11 else float(np.clip((p[1] + 8) / 17, 0, 1)), float(np.clip(p[2], 0, top))), cell, tag)

    def band(self, g, S, rows, cell, near, tag, v, cy=-2.6, cx=0, within=None, shape=None, **more):
        """A band round a surface: rows of (height, how far out). `within`: heights at which the surface is measured; `shape(p, i)` moves a point."""
        R = np.array([[(cast(*S, a, z if within is None else np.clip(z, *within), cx, cy) or 9) + o for a in self.A] for z, o in rows]); R = (np.roll(R, 1, 1) + 2 * R + np.roll(R, -1, 1)) / 4
        P = [[np.array([cx + R[i][j] * math.sin(a), cy - R[i][j] * math.cos(a), z]) for j, a in enumerate(self.A)] for i, (z, _) in enumerate(rows)]
        if shape: P = [[shape(p, i) for p in t] for i, t in enumerate(P)]
        lo, hi = sorted((rows[0][0], rows[-1][0])); return g.grid(P, [[near(p) for p in t] for t in P], cell, self.U, v, tag, lambda m: (cx, cy, np.clip(m[2], lo + .8, hi - .8)), closed=True, **more)

    def cuff(self, g, cell, rows=((57.8, 3.0), (58.0, 4.3), (63.0, 4.0), (63.4, 3.6)), v=(0, .1, .9, 1)):
        """An open cuff on the figure's left arm, dark inside."""
        P = lambda x, R: [np.array([x, 1.5 - R * math.cos(a), 139.8 + R * math.sin(a)]) for a in self.A[::2]]; u = [i / 13 for i in range(14)]; W = {'L_arm_02': 1}; x1, r1 = rows[-1]
        g.grid([P(*t) for t in rows], W, cell, u, v, 'cuff', lambda m: (np.clip(m[0], rows[0][0] + 1.2, x1 - 1.4), 1.5, 139.8), closed=True)
        I = g.grid([P(x1 - .1, r1), P(x1 - 1.6, 3.2)], W, cell, u, [.05, 0], 'cuff inside', lambda m: np.array([m[0], 1.5 + (m[1] - 1.5) * 3, 139.8 + (m[2] - 139.8) * 3]), closed=True); g.cap(I[-1], cell, (.2, .03), 'cuff inside', lambda m: m - np.array([5., 0, 0]))

    def wrist(self, g, cell='wrist'):
        """The left wrist: skin from inside the cuff to the hand, bending with it, or the cuff gapes when the hand turns."""
        rows = [(60.6, .98, 0), (63.0, 1.0, .35), (64.4, 1.0, .7), (65.9, .96, 1)]
        g.grid([[np.array([x, 1.58 - 2.26 * k * math.cos(a), 139.8 + 1.82 * k * math.sin(a)]) for a in np.arange(12) * 2 * pi / 12] for x, k, _ in rows], [{'L_arm_02': 1 - h, 'L_hand': h} for *_, h in rows], cell, [i / 12 for i in range(13)], [0, .35, .7, 1], 'wrist', lambda m: (np.clip(m[0], 61, 65), 1.58, 139.8), closed=True)


def blade(g, pts, wide, thick, u0, w={'neck_face': 1}, middle=(0, -1, 160), cell='lock', n=7, tag='lock'):
    """A flat-sided lock of hair along a path, its broad side away from the head's `middle`; four of them share the cell side by side (`u0` 0, .25...)."""
    q = np.array(pts, float); t = np.linspace(0, len(q) - 1, n); C = np.array([[ip(x, range(len(q)), q[:, k]) for k in range(3)] for x in t]); C[1:-1] = (C[:-2] + 2 * C[1:-1] + C[2:]) / 4; rows = []
    for i, c in enumerate(C):
        d = C[min(i + 1, n - 1)] - C[max(i - 1, 0)]; d /= np.linalg.norm(d); o = c - np.array(middle, float); o -= d * (o @ d); o /= np.linalg.norm(o); s = np.cross(d, o); k = float(ip(i / (n - 1), [0, .17, .33, .5, .67, .83, 1], [.55, .95, 1, .88, .66, .36, .04])); rows.append([c + s * wide * k, c + o * thick * k, c - s * wide * k, c - o * thick * k * .6])
    g.grid(rows, w, cell, [u0 + x * .24 for x in (0, .3, .6, .8, 1)], [1 - i / (n - 1) for i in range(n)], tag, lambda m: C[np.argmin(((C - m) ** 2).sum(1))], closed=True)


def box(g, c, ax, ay, az, cell, w, tag):
    """A closed box from its middle and three half sides."""
    c, ax, ay, az = (np.array(v, float) for v in (c, ax, ay, az))
    for u, v, n in ((ax, ay, az), (ax, ay, -az), (ax, az, ay), (ax, az, -ay), (ay, az, ax), (ay, az, -ax)): g.face([g.point(c + n + u * i + v * j, w) for i, j in ((-1, -1), (1, -1), (1, 1), (-1, 1))], [(0, 0), (1, 0), (1, 1), (0, 1)], cell, tag, c)


def bigger_head(k, *garments, neck=(0, -.4, 147.5), over=3.5):
    """A child's head: everything above the neck grows `k` times from it, over `over` units of height so the throat stays closed. The body then
    stands at a child's height (figure.json's `scale`). Give it the face, the hair and what is worn on the head, before saving them."""
    c = np.array(neck, float)
    for g in garments:
        for i, p in enumerate(g.V): g.V[i] = c + (p - c) * (1 + (k - 1) * smooth((p[2] - c[2] + over / 2) / over))


def finish(cells, head, colours, sizes):
    """Writes what paint.py reads (the cells, the face's openings) and a flat-coloured picture of each piece, to judge the shape before painting."""
    from PIL import Image, ImageDraw
    with open('cells.json', 'w') as fh: json.dump(cells, fh)
    with open('holes.json', 'w') as fh: json.dump(head.openings(), fh, default=float)
    for n, c in cells.items():
        im = Image.new('RGB', (sizes[n],) * 2, '#888888'); d = ImageDraw.Draw(im); [d.rectangle([x, y, x + w, y + h], fill='#' + colours[k]) for k, (x, y, w, h, *_) in c.items()]; im.save('flat_%s.png' % n)
