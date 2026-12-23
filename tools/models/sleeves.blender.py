"""How a character's arms keep their shape over all of the game's 53 animation sets, against the game's own characters
(docs/3d/checking.md, "The sleeves in motion"). A sleeve that looks right at rest can pinch like a wrung cloth when the arm bends.

    blender --background FILE.blend --python tools/models/sleeves.blender.py -- [--json OUT.json]
    task models:sleeves -- FILE.blend

FILE is a character file, or one of the game's characters from `task models:game`. The arm is cut across at stations along the
T-pose, and the same cut is followed through the sets. In each, the narrowest it gets across, over what it is at rest:

- shoulder: just past the shoulder joint        - upper: along the upper arm
- elbow: right after the joint, where the game's sleeves are whole again (the joint itself may pinch: theirs do)
- forearm: from there to the cuff
- waist: at rest, how much thinner the elbow is than the arm on both sides of it (a waist looks like a flare once bent)

Exit status 1 when a number is past its limit. Nothing is changed."""
import json, os, sys
import bpy
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gameview

FRACTIONS = (0, .15, .3, .5, .7, .9)                                    # of each set's length
STATIONS = dict(shoulder=(18,), upper=(21, 24, 27, 30), elbow=(39.8,), forearm=(42, 45, 48))      # distance from the middle
JOINT, BESIDE = 37, ((30, 33), (42, 45))
# The least part of its thickness each place may keep, and the deepest waist. Measured 2026-12-23 on Pegasus and Yami Yugi
LIMITS = dict(shoulder=.75, upper=.90, elbow=.75, forearm=.84, waist=.06)
SIDE = {1: 'left', -1: 'right'}
ANGLES = np.linspace(0, np.pi, 24, endpoint=False)


def loops(co, tris, x):
    """The closed cuts of a mesh by the plane at x, each as (edges, how far along each edge); points in one place count as one."""
    side = co[:, 0] < x; crossing = {}; links = {}
    for t in tris:
        es = [tuple(sorted((int(a), int(b)))) for a, b in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0])) if side[a] != side[b]]
        if len(es) == 2: links.setdefault(es[0], set()).add(es[1]); links.setdefault(es[1], set()).add(es[0])
    out = []
    while links:
        todo = [next(iter(links))]; seen = []
        while todo:
            e = todo.pop()
            if e in links: seen.append(e); todo += links.pop(e)
        e = np.array(seen); a, b = co[e[:, 0], 0], co[e[:, 1], 0]; out.append((e, (x - a) / (b - a)))
    return out


def across(points, axis):
    """The narrowest and widest a cut is, seen along the arm."""
    axis = axis / np.linalg.norm(axis); u = np.cross(axis, (0, 0, 1) if abs(axis[2]) < .9 else (1, 0, 0)); u /= np.linalg.norm(u)
    d = points @ np.array([u, np.cross(axis, u)]).T @ np.array([np.cos(ANGLES), np.sin(ANGLES)]); w = np.ptp(d, axis=0)
    return float(w.min()), float(w.max())


class Sleeves:
    def __init__(self):
        self.sc, self.rig = bpy.context.scene, bpy.data.objects['rig']; self.names = [b.name for b in self.rig.data.bones]
        co, tris, weight = [], [], []; base = 0
        for ob in bpy.data.objects:
            if ob.type != 'MESH' or ob.name.startswith('REF_') or not (ob.name == 'body' or any(c.name == 'outfit' for c in ob.users_collection)): continue
            of = {g.index: self.names.index(g.name) for g in ob.vertex_groups if g.name in self.names}; me = ob.data; me.calc_loop_triangles(); keys = {}
            weld = [keys.setdefault(tuple(round(c, 3) for c in v.co), len(keys)) for v in me.vertices]; W = np.zeros((len(keys), len(self.names))); P = np.zeros((len(keys), 3))
            for v in me.vertices:
                P[weld[v.index]] = (ob.matrix_world @ v.co)[:]; W[weld[v.index]] = 0
                for g in v.groups:
                    if g.group in of: W[weld[v.index], of[g.group]] = g.weight
            co.append(P); weight.append(W / np.maximum(W.sum(1, keepdims=True), 1e-9)); tris += [[base + weld[i] for i in t.vertices] for t in me.loop_triangles]; base += len(P)
        self.co, self.weight, self.tris = np.concatenate(co), np.concatenate(weight), np.array(tris)
        self.rest = np.array([np.array(b.matrix_local.inverted()) for b in self.rig.data.bones])

    def pose(self, name, frame):
        gameview.view(self.sc, 'CUTIN', name, frame); self.sc.frame_set(frame)
        J = np.array([np.array(self.rig.pose.bones[n].matrix) for n in self.names]) @ self.rest
        return np.einsum('vj,jab,vb->va', self.weight, J[:, :3], np.c_[self.co, np.ones(len(self.co))], optimize=True)

    def cut(self, s, x):
        """The arm's cut at x: of the ones that go round the bone, the innermost (a shoulder piece hangs outside the sleeve)."""
        near = self.tris[(np.abs(self.co[self.tris][:, :, 2] - 141.3) < 14).all(1)]; found = []
        for e, t in loops(self.co * (s, 1, 1), near, x):
            p = self.co[e[:, 0]] * (1 - t)[:, None] + self.co[e[:, 1]] * t[:, None]; q = p[:, 1:] - (2.1, 141.3)
            turn = np.sort(np.arctan2(q[:, 1], q[:, 0])); gap = np.diff(np.r_[turn, turn[0] + 2 * np.pi]).max()
            if len(e) > 3 and gap < 2.6: found.append((across(p, np.array((1., 0, 0)))[1], e, t))
        return min(found, key=lambda f: f[0])[1:] if found else None

    def measure(self):
        want = sorted({x for xs in STATIONS.values() for x in xs} | {JOINT} | {x for xs in BESIDE for x in xs}); cuts = {(s, x): self.cut(s, x) for s in SIDE for x in want}
        at = lambda V, c: V[c[0][:, 0]] * (1 - c[1])[:, None] + V[c[0][:, 1]] * c[1][:, None]
        def widths(V):
            out = {}
            for (s, x), c in cuts.items():
                if c is None: continue
                i = want.index(x); ends = [cuts[s, want[k]] for k in (max(i - 1, 0), min(i + 1, len(want) - 1))]; ends = [e or c for e in ends]
                out[s, x] = across(at(V, c), at(V, ends[1]).mean(0) - at(V, ends[0]).mean(0) + 1e-9)[0]
            return out
        rest = widths(self.co); worst = {k: (9., None) for k in rest}
        for label, n in gameview.sets():
            for f in FRACTIONS:
                name, frame = label.split(' ', 1)[1], int(n * f)
                for k, w in widths(self.pose(name, frame)).items(): worst[k] = min(worst[k], (w / rest[k], (name, frame)), key=lambda t: t[0])
        out = {}
        for s in SIDE:
            for place, xs in STATIONS.items():
                have = [worst[s, x] for x in xs if (s, x) in worst]
                if have: out[SIDE[s], place] = min(have, key=lambda t: t[0])
            sides = [max(rest.get((s, x), 0) for x in xs) for xs in BESIDE]
            if (s, JOINT) in rest: out[SIDE[s], 'waist'] = (1 - rest[s, JOINT] / min(sides), None)
        return out


def main():
    argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
    for ob in bpy.data.objects:         # only the joints are wanted
        if ob.type == 'MESH':
            for m in ob.modifiers: m.show_viewport = False
    found = Sleeves().measure(); fails = 0
    for (side, place), (value, where) in found.items():
        bad = value > LIMITS[place] if place == 'waist' else value < LIMITS[place]; fails += bad
        text = f'is {value:.0%} thinner than the arm beside it (limit {LIMITS[place]:.0%})' if place == 'waist' else f'keeps {value:.0%} of its thickness at worst (limit {LIMITS[place]:.0%}), {where[0]} frame {where[1]}'
        print(f'SLEEVES {"FAIL" if bad else "PASS"}  {side:<5} {place:<8} {text}')
    if '--json' in argv: json.dump({f'{a} {b}': v for (a, b), v in found.items()}, open(argv[argv.index('--json') + 1], 'w'), indent=1)
    if not found: print('SLEEVES nothing to measure: no clothes weighted to the arms')
    sys.exit(1 if fails or not found else 0)


if __name__ == '__main__': main()
