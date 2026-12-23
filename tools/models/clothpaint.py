"""The paint for garment.py's pieces, drawn piece by piece in each cell's own units: flat tones, fold wedges with one hard bowed side, ink that
tapers (docs/3d/painting.md; the game has no light, so all shading is this). Needs pycairo, numpy and Pillow.

    from clothpaint import Canvas, rgb
    c = Canvas(cells, 1024)
    with c.cell('skirt') as s:
        s.fill(LIT); s.fold((.2, 20), (.3, 20), (.25, 70), SHADE, ink=1.5); s.ink([(0, 9), (1, 9)], 2)
    c.save('outfit.png')

Line widths are in pixels of the finished picture. It is drawn four times larger and brought down, so edges are clean."""
import math
import cairo
import numpy as np
from PIL import Image

rgb = lambda h: tuple(int(h[i:i + 2], 16) / 255 for i in (0, 2, 4))


def smooth_line(q, closed=False):
    q = [np.array(a, float) for a in q]; n = len(q); at = (lambda i: q[i % n]) if closed else (lambda i: q[min(max(i, 0), n - 1)]); out = []
    for i in range(n if closed else n - 1):
        a, b, c, d = at(i - 1), at(i), at(i + 1), at(i + 2)
        out += [tuple(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3)) for t in np.linspace(0, 1, 9)[:-1]]
    return out if closed else out + [tuple(q[-1])]


class Canvas:
    def __init__(self, cells, size, ground='888888', ink='1d1a22', scale=4):
        self.cells, self.size, self.k, self.ink_colour = cells, size, scale, rgb(ink); self.surface = cairo.ImageSurface(cairo.FORMAT_RGB24, size * scale, size * scale); self.c = cairo.Context(self.surface)
        self.c.scale(scale, scale); self.c.set_source_rgb(*rgb(ground)); self.c.paint()

    def cell(self, name): return Cell(self, name)

    def save(self, path):
        self.surface.flush(); s, k = self.size, self.k; a = np.ndarray((s * k, s * k, 4), np.uint8, self.surface.get_data())[..., 2::-1].astype(np.float32).reshape(s, k, s, k, 3).mean((1, 3))
        Image.fromarray(np.clip(a + .5, 0, 255).astype(np.uint8)).save(path)


class Cell:
    def __init__(self, canvas, name): self.o, self.c = canvas, canvas.c; self.x, self.y, self.w, self.h, self.u0, self.u1, self.v0, self.v1 = canvas.cells[name]
    def __enter__(self): self.c.save(); self.c.rectangle(self.x, self.y, self.w, self.h); self.c.clip(); return self
    def __exit__(self, *_): self.c.restore()
    def at(self, q): return (self.x + .75 + (q[0] - self.u0) / (self.u1 - self.u0) * (self.w - 1.5), self.y + self.h - .75 - (q[1] - self.v0) / (self.v1 - self.v0) * (self.h - 1.5))
    def fill(self, colour): self.c.set_source_rgb(*colour); self.c.rectangle(self.x, self.y, self.w, self.h); self.c.fill()

    def _path(self, q, colour):
        self.c.move_to(*q[0])
        for a in q[1:]: self.c.line_to(*a)
        self.c.close_path(); self.c.set_source_rgb(*colour)

    def poly(self, points, colour, smooth=False, edge=0, ink=None):
        q = [self.at(a) for a in points]; self._path(smooth_line(q, True) if smooth else q, colour)
        if not edge: self.c.fill(); return
        self.c.fill_preserve(); self.c.set_line_width(edge); self.c.set_line_join(cairo.LINE_JOIN_ROUND); self.c.set_source_rgb(*(ink or self.o.ink_colour)); self.c.stroke()

    def disc(self, middle, r, colour, edge=0, a=0, b=2 * math.pi):
        rx, ry = r if np.ndim(r) else (r, r); self.poly([(middle[0] + rx * math.cos(t), middle[1] + ry * math.sin(t)) for t in np.linspace(a, b, 40)], colour, edge=edge)

    def ink(self, points, width=1.5, colour=None, taper=(1, 1), smooth=True):
        """A drawn line, thin at the ends that `taper` says."""
        q = [self.at(a) for a in points]; q = np.array(smooth_line(q) if smooth and len(q) > 2 else [tuple(np.array(a) * (1 - t) + np.array(b) * t) for a, b in zip(q, q[1:]) for t in np.linspace(0, 1, 9)])
        d = np.gradient(q, axis=0); d /= np.linalg.norm(d, axis=1, keepdims=True) + 1e-9; n = np.c_[-d[:, 1], d[:, 0]]; t = np.linspace(0, 1, len(q))
        k = np.minimum(1, t / .35 + .05 if taper[0] else 1) * np.minimum(1, (1 - t) / .55 + .05 if taper[1] else 1); half = (width / 2 * np.broadcast_to(k, t.shape))[:, None]; self._path(np.r_[q + n * half, (q - n * half)[::-1]], colour or self.o.ink_colour); self.c.fill()

    def fold(self, a, b, tip, colour, bend=0., ink=0, ink_colour=None):
        """A fold of cloth: a wedge from the edge a-b to its tip, its sides bowed; ink from a towards the tip."""
        pa, pb, pt = (np.array(self.at(x)) for x in (a, b, tip)); n = np.array([-(pt - pa)[1], (pt - pa)[0]]) * bend; curve = lambda p, m, r, k=14: [tuple((1 - t) ** 2 * p + 2 * t * (1 - t) * m + t * t * r) for t in np.linspace(0, 1, k)]
        one = curve(pa, (pa + pt) / 2 + n, pt); self._path(one + curve(pt, pb * .62 + pt * .38 + n * .8, pb), colour); self.c.fill()
        if ink:
            q = np.array(one[:11]); d = np.gradient(q, axis=0); d /= np.linalg.norm(d, axis=1, keepdims=True) + 1e-9; m = np.c_[-d[:, 1], d[:, 0]]; half = (ink / 2 * (1 - np.linspace(0, 1, len(q)) * .9))[:, None]
            self._path(np.r_[q + m * half, (q - m * half)[::-1]], ink_colour or self.o.ink_colour); self.c.fill()
