"""Clothes as clean pieces, built from code (docs/3d/pieces.md, "Clothes from
code"). Plain Python and numpy; `garment.blender.py` cuts pieces from the mannequin and puts the result into a character's file.

    from garment import Garment
    g = Garment(bones, 1024, {'skirt': (0, 0, 500, 400, 0, 1, 8, 106)})     # a cell of the picture: x, y, w, h, then its own units u0, u1, v0, v1
    g.grid(rings, weights, 'skirt', u, v, 'skirt', inside, closed=True)     # rows of points; closed: a tube
    with g.mirrored(): g.plate(...)                                         # the figure's left, and the same on the right
    g.save('outfit.npz')

Units are the game's (T-pose, z up, the figure facing -y, its left +x). Every piece owns a cell of one picture and is unwrapped in units of its
own, so the paint is drawn in centimetres of cloth and not in pixels. Each face is turned outward from `inside`, a point or a function of the
face's middle, so a piece never disappears because it was built the wrong way round; `lined=` adds the same faces seen from behind with their
own points (the game hides a face's back, and Blender drops a copy that shares points)."""
import contextlib
import numpy as np


class Garment:
    def __init__(self, bones, size, cells):
        self.bones = list(map(str, bones)); self.index = {b: i for i, b in enumerate(self.bones)}; self.size, self.cells = size, cells
        self.V, self.W, self.F, self.UV, self.C, self.T = [], [], [], [], [], []
        def twin(b): return b.replace('L_', 'R_', 1) if b.startswith('L_') else b.replace('_L', '_R', 1) if '_L' in b else b.replace('mantL', 'mantR') if 'mantL' in b else b
        self.twin = [self.index.get(twin(b), i) for i, b in enumerate(self.bones)]

    # --- points, faces
    def weight(self, w):
        if isinstance(w, np.ndarray): return w / w.sum()
        out = np.zeros(len(self.bones))
        for k, x in w.items(): out[self.index[k]] += max(x, 0)
        return out / out.sum()

    def point(self, p, w): self.V.append(np.array(p, float)); self.W.append(self.weight(w)); return len(self.V) - 1

    def face(self, ids, uv, cell, tag, inside=None, lined=None):
        ids, uv = list(ids), [tuple(q) for q in uv]; p = np.array([self.V[i] for i in ids]); n = sum(np.cross(p[k] - p[0], p[k + 1] - p[0]) for k in range(1, len(p) - 1)); mid = p.mean(0)
        if inside is not None and n @ (mid - np.array(inside(mid) if callable(inside) else inside, float)) < 0: ids, uv = ids[::-1], uv[::-1]
        self.F.append(ids); self.UV.append(uv); self.C.append(cell); self.T.append(tag)
        if lined: self.F.append([self.point(self.V[i], self.W[i]) for i in ids[::-1]]); self.UV.append(uv[::-1]); self.C.append(lined); self.T.append(tag + ' lining')

    def grid(self, P, W, cell, u, v, tag, inside=None, closed=False, lined=None):
        """Rows of points P[i][j] with weights W[i][j] (or one per row, or one for all); u per column (one more when closed), v per row or per point."""
        n, m = len(P), len(P[0]); one = isinstance(W, (dict, np.ndarray)); w = lambda i, j: W if one else W[i] if isinstance(W[i], (dict, np.ndarray)) else W[i][j]
        I = [[self.point(P[i][j], w(i, j)) for j in range(m)] for i in range(n)]
        uu = lambda i, j: u[i][j] if np.ndim(u[0]) else u[j]; vv = lambda i, j: v[i][j % len(v[i])] if np.ndim(v[0]) else v[i]
        for i in range(n - 1):
            for j in range(m if closed else m - 1):
                k = (j + 1) % m; self.face([I[i][j], I[i][k], I[i + 1][k], I[i + 1][j]], [(uu(i, j), vv(i, j)), (uu(i, j + 1), vv(i, j + 1)), (uu(i + 1, j + 1), vv(i + 1, j + 1)), (uu(i + 1, j), vv(i + 1, j))], cell, tag, inside, lined)
        return I

    def cap(self, ring, cell, uv, tag, inside, lift=(0, 0, 0)):
        """Closes a ring of points with a fan to its middle."""
        c = self.point(np.mean([self.V[i] for i in ring], 0) + lift, sum(self.W[i] for i in ring))
        for a, b in zip(ring, ring[1:] + ring[:1]): self.face([a, b, c], [uv] * 3, cell, tag, inside)

    def plate(self, outline, cell, uv, w, tag, at, thick, inside, triangles=None):
        """A flat-cut ornament: `outline` in its own 2D units, laid on a surface by `at(x, y, lift)`, `thick` deep, with its rim. `uv(x, y)` in the cell."""
        t = triangles or ears(outline); weigh = w if callable(w) else lambda p: w
        top = [self.point(q := at(x, y, thick), weigh(q)) for x, y in outline]; low = [self.point(q := at(x, y, 0), weigh(q)) for x, y in outline]
        for f in t: self.face([top[i] for i in f], [uv(*outline[i]) for i in f], cell, tag, inside)
        mid = np.mean([self.V[i] for i in top], 0); n = len(outline); turn = np.sign(area(outline))
        for i in range(n):
            j = (i + 1) % n; a, b = np.array(outline[i]), np.array(outline[j]); d = b - a; o = (a + b) / 2 - turn * np.array([-d[1], d[0]]) / (np.linalg.norm(d) + 1e-9)
            self.face([top[i], top[j], low[j], low[i]], [uv(*outline[i]), uv(*outline[j])] * 1 + [uv(*(np.array(outline[j]) * .96)), uv(*(np.array(outline[i]) * .96))], cell, tag + ' rim', lambda m, o=o, e=(a + b) / 2: m - (np.array(at(*o, thick / 2)) - np.array(at(*e, thick / 2))))

    @contextlib.contextmanager
    def mirrored(self):
        """What is built inside is on the figure's left; the same follows on the right, on the same picture."""
        a, f = len(self.V), len(self.F); yield
        m = {}
        for i in range(a, len(self.V)):
            w = np.zeros(len(self.bones)); np.add.at(w, self.twin, self.W[i]); m[i] = self.point(self.V[i] * (-1, 1, 1), w)
        for k in range(f, len(self.F)): self.F.append([m[i] for i in self.F[k]][::-1]); self.UV.append(self.UV[k][::-1]); self.C.append(self.C[k]); self.T.append(self.T[k] + ' right')

    def mesh(self, co, tris, W, bones, uv, cell, tag, lined=None):
        """A piece cut from the mannequin (garment.blender.py --cut): its points, triangles and weights as they are; `uv(p, middle)` gives each corner's place."""
        at = [self.index[str(b)] for b in bones]; ids = []
        for p, w in zip(co, W): full = np.zeros(len(self.bones)); np.add.at(full, at, w); ids.append(self.point(p, full))
        for t in tris: mid = co[t].mean(0); self.face([ids[i] for i in t], [uv(co[i], mid) for i in t], cell(mid) if callable(cell) else cell, tag, None, lined)

    # --- the end
    def save(self, path):
        W = np.array(self.W)
        for w in W:
            keep = np.argsort(-w)[:4]; k = np.zeros_like(w); k[keep] = np.where(w[keep] > .004, w[keep], 0); w[:] = k / k.sum()
        UV = []
        for c, uv in zip(self.C, self.UV):
            x, y, w, h, u0, u1, v0, v1 = self.cells[c]; UV.append([((x + .75 + np.clip((u - u0) / (u1 - u0), 0, 1) * (w - 1.5)) / self.size, 1 - (y + h - .75 - np.clip((v - v0) / (v1 - v0), 0, 1) * (h - 1.5)) / self.size) for u, v in uv])
        obj = lambda a: np.array([*a, None], dtype=object)[:-1]
        np.savez(path, V=np.array(self.V), W=W, bones=self.bones, F=obj(self.F), UV=obj(UV), cell=self.C, tag=self.T)
        return sum(len(f) - 2 for f in self.F)


def area(p): p = np.array(p, float); q = np.roll(p, -1, 0); return .5 * float((p[:, 0] * q[:, 1] - q[:, 0] * p[:, 1]).sum())


def ears(outline):
    """The triangles of a simple outline (ear clipping)."""
    p = [np.array(q, float) for q in outline]; s = np.sign(area(outline)); left = list(range(len(p))); out = []
    cross = lambda a, b, c: s * ((b - a)[0] * (c - a)[1] - (b - a)[1] * (c - a)[0])
    while len(left) > 3:
        best = None
        for k in range(len(left)):
            a, b, c = left[k - 1], left[k], left[(k + 1) % len(left)]
            if cross(p[a], p[b], p[c]) <= 1e-9 or any(cross(p[a], p[b], p[d]) >= 0 and cross(p[b], p[c], p[d]) >= 0 and cross(p[c], p[a], p[d]) >= 0 for d in left if d not in (a, b, c)): continue
            q = cross(p[a], p[b], p[c]) / (sum(np.sum((p[i] - p[j]) ** 2) for i, j in ((a, b), (b, c), (c, a))) + 1e-9)
            if best is None or q > best[0]: best = q, k, (a, b, c)
        if best is None: break
        out.append(best[2]); left.pop(best[1])
    return out + [tuple(left)]


def spline(table, x):
    """A smooth row between a table's rows (its first column falling or rising): Catmull-Rom, no overshoot past a neighbour."""
    t = np.array(table, float); t = t[np.argsort(t[:, 0])]; i = int(np.clip(np.searchsorted(t[:, 0], x) - 1, 0, len(t) - 2)); a, b, c, d = t[max(i - 1, 0)], t[i], t[i + 1], t[min(i + 2, len(t) - 1)]
    k = np.clip((x - b[0]) / (c[0] - b[0]), 0, 1); v = .5 * (2 * b + (c - a) * k + (2 * a - 5 * b + 4 * c - d) * k * k + (3 * b - a - 3 * c + d) * k ** 3); return np.clip(v, np.minimum(b, c), np.maximum(b, c))[1:]
