"""A stylised head of our own for garment.py: a face of flat planes from a table of outlines, with openings for the eyes and a slit for the mouth,
eyeballs and a mouth piece behind them, and the weights the game's own faces have (docs/3d/faces.md). No game mesh is in it.

    from animehead import Head
    h = Head(rows, eye=[(x, z), ...])      # rows: (z, half width, front y, back y) from the neck up; the left eye's outline, inner corner first
    h.build(g)                             # g: a Garment with the cells skin, iris, mouth (Head.CELLS gives their units)

The skin's cell is the face unrolled round the head: across, the distance round it (0 the middle of the face, + the figure's left), up, z. Keep the
eyes near x 3.8, z 157.6 and the mouth near z 152.4: the joints that move them sit there on the women's body and the men's. On the men's (np005) pass
`still=True`: the game never binds its left eye's joints, and they hold an eyeball 12 units off; the eyes turn so little that nobody misses it."""
import math
import numpy as np
from scipy.spatial import Delaunay

lerp, R = np.interp, 8.0


def inside(poly, p):
    hit = False
    for (x0, y0), (x1, y1) in zip(poly, poly[1:] + poly[:1]):
        if (y0 > p[1]) != (y1 > p[1]) and p[0] < (x1 - x0) * (p[1] - y0) / (y1 - y0) + x0: hit = not hit
    return hit


class Head:
    CELLS = {'skin': (-13, 13, 143, 168), 'iris': (-1, 1, -1, 1), 'mouth': (-1, 1, -1, 1), 'lid': (0, 1, 0, 1)}
    ACROSS = (0, .5, 1.15, 2.1, 3.3, 4.6, 6.0, 7.4, 9.0, 11, 13.5, 17, 21, math.pi * R)

    def __init__(self, rows, eye, nose=1.9, nose_z=(153.3, 154.1, 158.2), mouth=(1.05, 152.35), socket=None, iris=(3.7, 157.5, 2.7), still=False):
        self.rows, self.eye, self.nose, self.nose_z, self.mouth, self.iris, self.still = rows, list(eye), nose, nose_z, mouth, iris, still
        self.socket = socket if socket is not None else .5 if still else .7       # how deep the eyeball sits: deeper shows the lid's wall as a slab from the side, shallower and an eye that turns comes through the skin

    def at(self, s, z, out=0):
        """The skin's point at a distance round the head and a height; `out` moves it off the skin."""
        w, f, b = (float(lerp(z, [r[0] for r in self.rows], [r[i] for r in self.rows])) for i in (1, 2, 3)); a = s / R; c = math.cos(a); p = np.array([(w + out) * math.sin(a), (f + b) / 2 - ((b - f) / 2 + out) * c, z])
        if c > 0:
            lo, tip, hi = self.nose_z; p[1] -= self.nose * max(0, 1 - abs(p[0]) / 1.2) * float(lerp(z, [lo, tip, hi], [0, 1, .1])) * (lo < z < hi)
            for sx in (1, -1): p[1] += .55 * math.exp(-((p[0] - sx * 3.6) / 2.0) ** 2 - ((z - 157.7) / 1.5) ** 2)       # the socket
        return p

    def round(self, x, z):
        """The distance round the head of the skin's point at `x`."""
        w = float(lerp(z, [r[0] for r in self.rows], [r[1] for r in self.rows])); return math.asin(max(-1, min(1, x / w))) * R

    def weight(self, s, z):
        x = self.at(s, z)[0]; ax = abs(x); front = abs(s) < 11
        if z < 146: return {'neck': .6, 'upper_02': .4}
        if z < 148.7: return {'neck': .75, 'neck_face': .25}
        w = {'neck_face': 1.0}
        if not front: return w
        def take(joint, k):
            for j in w: w[j] *= 1 - k
            w[joint] = w.get(joint, 0) + k
        cx, cz = np.mean(self.eye, 0); mz = self.mouth[1]; near = math.hypot((ax - cx) / 3.0, (z - cz) / 1.9)
        if near < 1.25:         # the lash joints, never `mabuta_upper`: the women's animations hold it 17 units from its rest
            k = min(1, 2.4 - 1.9 * near) if near > .74 else 1; take('mabuta_lower' if z < cz - .15 else 'mejiri' if ax > cx + .9 else 'matuge', max(0, k) * .8)
        elif 159.2 < z < 161.6 and ax < 7: take('mayu_inner' if ax < 3.8 else 'mayu_outer', .35)
        m = math.hypot(x / 1.7, (z - mz) / .8); side = 'L' if x > 0 else 'R'
        if m < 1: take(('lip_up_' if z >= mz else 'lip_low_') + ('cent_s' if ax < .4 else 'mid_%s_s' % side) if ax < .95 else 'lip_end_%s_s' % side, min(1, 1.5 - 1.5 * m + .2))
        elif z < mz and ax < 6: take('ago', .7 * min(1, (mz - z) / 1.2) * min(1, (z - 148.7) / .8 + .3))
        return w

    def openings(self):
        left = [(self.round(x, z), z) for x, z in self.eye]; mw, mz = self.mouth; ring = [(mw * math.cos(t), mz + .11 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 13)[:-1]]
        return left, [(-s, z) for s, z in left][::-1], [(self.round(x, z), z) for x, z in ring]

    def build(self, g, tag='face'):
        holes = self.openings(); grow = lambda P, k, d: [tuple(np.mean(P, 0) + (np.array(p) - np.mean(P, 0)) * k + np.sign(np.array(p) - np.mean(P, 0)) * d) for p in P]
        zs = [r[0] for r in self.rows]; keep = [grow(P, 1.0, .55 if i < 2 else .4) for i, P in enumerate(holes)]; pts = []
        for z in zs:
            for s in self.ACROSS:
                for q in ({s, -s}): pts.append((q, z))
        pts = [p for p in pts if not any(inside(k, p) for k in keep)]; rims = []
        for i, P in enumerate(holes):
            rims.append(range(len(pts), len(pts) + len(P))); pts += P
            pts += grow(P, 1.0, .6 if i < 2 else .45)
        P2 = np.array(pts); tri = Delaunay(P2 * (1, 1.0001)).simplices; ids = [g.point(self.at(s, z), self.weight(s, z)) for s, z in pts]; clamp = lambda p: (max(-13, min(13, p[0])), max(143, min(168, p[1])))
        for t in tri:
            a, b, c = P2[t]; mid = (a + b + c) / 3
            if abs((b - a)[0] * (c - a)[1] - (b - a)[1] * (c - a)[0]) < 1e-5 or any(inside(list(h), mid) for h in holes): continue
            g.face([ids[i] for i in t], [clamp(P2[i]) for i in t], 'skin', tag, lambda m: (0, -1.5, m[2] - (2 if m[2] > 150 else -2 if m[2] > 148.6 else 0)))
        cx, cz, r = self.iris
        for k, sx in ((0, 1), (1, -1)):       # the lid's wall, then the eyeball: a shallow dome wider than the opening
            rim = [ids[i] for i in rims[k]]; n = len(rim); mid = np.mean([g.V[i] for i in rim], 0); back = [g.point(np.array(g.V[i]) + (0, self.socket + .35, 0) + (np.array(g.V[i]) - mid) * (.10, 0, .10), g.W[i]) for i in rim]
            for i in range(n): j = (i + 1) % n; g.face([rim[i], rim[j], back[j], back[i]], [(0, 0), (1, 0), (1, 1), (0, 1)], 'lid', tag + ' lid', lambda m, c=mid: 2 * m - np.array([c[0], m[1], c[2]]))
            J = {'neck_face': 1} if self.still else {('L' if sx > 0 else 'R') + '_pupil': .66, 'neck_face': .34}; E = np.array(holes[k]); c0 = E.mean(0); w = (np.ptp(E[:, 0]) / 2 + .55, np.ptp(E[:, 1]) / 2 + .55); rings = []
            def ball(q, f):
                s, z = c0[0] + w[0] * f * math.cos(q), c0[1] + w[1] * f * math.sin(q); p = self.at(s, z); p[1] += self.socket * (.62 + .38 * f * f); return g.point(p, J), ((sx * p[0] - cx) / r * sx, (z - cz) / r)
            Q = np.linspace(0, 2 * math.pi, 17)[:-1]; hub = ball(0, 0); A = [ball(q, .5) for q in Q]; B = [ball(q, 1) for q in Q]
            for i in range(16):
                j = (i + 1) % 16; g.face([hub[0], A[i][0], A[j][0]], [hub[1], A[i][1], A[j][1]], 'iris', tag + ' eye', lambda m: m + np.array([0, 5, 0])); g.face([A[i][0], B[i][0], B[j][0], A[j][0]], [A[i][1], B[i][1], B[j][1], A[j][1]], 'iris', tag + ' eye', lambda m: m + np.array([0, 5, 0]))
        mw, mz = self.mouth; xs = [-1.7, -.8, 0, .8, 1.7]; rows = [[g.point(self.at(self.round(x * mw, mz + dz), mz + dz) + np.array([0, .55, 0]), {'neck_face': .5, 'ago': .5} if dz < 0 else {'neck_face': 1}) for x in xs] for dz in (.8, 0, -.8)]
        for i in range(2):
            for j in range(4): g.face([rows[i][j], rows[i][j + 1], rows[i + 1][j + 1], rows[i + 1][j]], [(xs[j] / 1.7, 1 - i), (xs[j + 1] / 1.7, 1 - i), (xs[j + 1] / 1.7, -i), (xs[j] / 1.7, -i)], 'mouth', tag + ' mouth', lambda m: m + np.array([0, 5, 0]))
        return self
