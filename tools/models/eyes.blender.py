"""A character's eyeballs over all of the game's 53 animation sets, in three numbers per eye and one for the skin, against the game's own characters
(docs/3d/checking.md, "The eyes in motion"). A still picture can't show what this finds: the face joints hold an eyeball somewhere
else than where it was modelled, and a mirrored left eye worst of all.

    blender --background FILE.blend --python tools/models/eyes.blender.py -- [--fix OUT.blend] [--json OUT.json]
    task models:eyes -- FILE.blend

FILE is a character file, or one of the game's characters from `task models:game`. Everything is measured against the head:

- twins: how far the left eye's usual place (the median over the sets) is from the right eye's, mirrored
- stray: the most either eye leaves its usual place
- through: in how many sets the eyeball comes out in front of the skin, where nothing covers it
- spikes: how much longer than at rest an edge of the face's skin gets in any set. A lid, brow or lip on a joint the body's
  animations hold elsewhere (`mabuta_upper` on the women's bodies: 17 units off, in every set) is pulled out into a spike

Exit status 1 when a number is over the limit (LIMITS, a little over the game's own). A painted face has no eyeballs: nothing to do.

--fix writes a repaired copy, and measures that: FILE itself is never changed. It takes the joints' offset in the sets' most usual
pose out of the points, shares the eye joints' weight with `neck_face`, and tucks the points that come
through the skin toward the inside of the head, a little at a time; an eye that
won't settle gets less of the joints' motion. The iris and the skin's paint stay as they are; look at the
eyes afterwards, close up and from both sides."""
import json, os, sys
import bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gameview

argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
opt = lambda k: argv[argv.index(k) + 1] if k in argv else None
JOINTS = {1: ('L_eye', 'L_pupil'), -1: ('R_eye', 'R_pupil')}      # by the sign of x
EYE = {j for js in JOINTS.values() for j in js}
SIDE = {1: 'left', -1: 'right'}
# Measured 2026-12-22: Yami Yugi's eyes stray 0.78 at most, Pegasus' 0.55, and neither shows through the skin in any set
# Spikes, measured 2026-12-23: Mai 2.22 (a blink), Pegasus 1.64, Dartz 1.77; lids on a joint held elsewhere 11.49
LIMITS = dict(twins=0.5, stray=0.9, through=0, spikes=2.4)
FRACTIONS = (.15, .3, .5, .7, .9)       # of each set's length
INK = 90                                # skin darker than this is lash or lid wall: the eyeball may touch it


def pieces(me, welded):
    """The mesh's connected pieces, as lists of face indices; points in the same place count as one."""
    parent = {}
    def root(a):
        while parent.setdefault(a, a) != a:
            parent[a] = parent[parent[a]]; a = parent[a]
        return a
    for p in me.polygons:
        for v in p.vertices: parent[root(welded[v])] = root(welded[p.vertices[0]])
    out = {}
    for p in me.polygons: out.setdefault(root(welded[p.vertices[0]]), []).append(p.index)
    return list(out.values())


class Eyes:
    """The figure's head meshes, split into eyeballs and skin."""
    def __init__(self):
        self.sc, self.rig = bpy.context.scene, bpy.data.objects['rig']
        self.balls, self.skins, self.weld = [], [], {}
        for ob in bpy.data.objects:
            if ob.type != 'MESH' or ob.name.startswith('REF_') or not ob.vertex_groups: continue
            if not (any(c.name == 'face' for c in ob.users_collection) or ob.name in ('face', 'eyes', 'leftEye', 'rightEye')): continue
            names = {g.index: g.name for g in ob.vertex_groups}
            keys = {}; weld = [keys.setdefault(tuple(round(c, 3) for c in v.co), len(keys)) for v in ob.data.vertices]
            self.weld[ob.name] = weld
            on_eye = [sum(e.weight for e in v.groups if names[e.group] in EYE) for v in ob.data.vertices]
            skin = []
            for faces in pieces(ob.data, weld):
                vs = {v for f in faces for v in ob.data.polygons[f].vertices}
                if sum(on_eye[v] for v in vs) / len(vs) > .15:
                    for s in SIDE:
                        mine = [f for f in faces if (ob.matrix_world @ ob.data.polygons[f].center).x * s > 0]
                        if mine: self.balls.append((ob, s, mine))
                else: skin += faces
            if skin: self.skins.append((ob, skin))
        self.seen = []; self.start = {}; self.spike = (0.0, None, None); self.edges = {}
        self.ink = {ob.name: self.dark(ob) for ob, _ in self.skins}
        self.shots = [(label.split(' ', 1)[1], int(n * k)) for label, n in gameview.sets() for k in FRACTIONS]

    @staticmethod
    def dark(ob):
        """The faces painted as line or lid wall."""
        uv = ob.data.uv_layers.active.data; pictures = {}; out = set()
        for p in ob.data.polygons:
            i = p.material_index
            if i not in pictures:
                node = gameview.base_image_node(ob.data.materials[i]) if i < len(ob.data.materials) and ob.data.materials[i] else None
                im = node.image if node else None
                pictures[i] = np.array(im.pixels[:]).reshape(im.size[1], im.size[0], -1)[..., :3] * 255 if im and im.size[0] else None
            a = pictures[i]
            if a is None: continue
            u, v = np.mean([uv[k].uv[:] for k in p.loop_indices], 0)
            if a[int(v * a.shape[0]) % a.shape[0], int(u * a.shape[1]) % a.shape[1]].max() < INK: out.add(p.index)
        return out

    def pose(self, name, frame):
        """Set the frame; the matrix from the posed world to the head at rest."""
        gameview.view(self.sc, 'CUTIN', name, frame); self.sc.frame_set(frame)
        self.dg = bpy.context.evaluated_depsgraph_get(); W = self.rig.matrix_world
        return (W @ self.joint('neck_face') @ W.inverted()).inverted()

    def joint(self, name):
        b = self.rig.pose.bones[name]
        return b.matrix @ b.bone.matrix_local.inverted()

    def points(self, ob, M):
        ev = ob.evaluated_get(self.dg); me = ev.to_mesh(); T = M @ ev.matrix_world
        out = [T @ v.co for v in me.vertices]; ev.to_mesh_clear()
        return out

    def stretch(self, ob, faces, P, name, frame):
        """Keep the face's most stretched edge: (how much longer than at rest, where). The neck bends: only the head's own points count."""
        if ob.name not in self.edges:
            names = {g.index: g.name for g in ob.vertex_groups}; neck = {v.index for v in ob.data.vertices if any(g.weight > .01 and names[g.group].startswith(('neck', 'upper')) and names[g.group] != 'neck_face' for g in v.groups)}
            pairs = sorted({k for f in faces for k in ob.data.polygons[f].edge_keys if not neck & set(k)}); C = np.array([(ob.matrix_world @ v.co)[:] for v in ob.data.vertices])
            E = np.array(pairs); self.edges[ob.name] = E, np.linalg.norm(C[E[:, 0]] - C[E[:, 1]], axis=1)
        E, rest = self.edges[ob.name]; C = np.array([p[:] for p in P]); more = np.linalg.norm(C[E[:, 0]] - C[E[:, 1]], axis=1) - rest
        if more.max() > self.spike[0]: self.spike = (float(more.max()), name, frame)

    def skin(self):
        """Only the skin's stretch, for a face whose eyeballs are fixed to the head."""
        for name, frame in self.shots:
            M = self.pose(name, frame)
            for ob, faces in self.skins: self.stretch(ob, faces, self.points(ob, M), name, frame)

    def measure(self, shots=None):
        """(numbers per side, {(mesh, welded point): how deep it must go} for the points that come through, those shots)."""
        place = {s: [] for s in SIDE}; sets = {s: set() for s in SIDE}; need = {}; bad = []
        back = Vector((0, 1, 0))
        for name, frame in shots or self.shots:
            M = self.pose(name, frame); found = len(bad); at = {o.name: self.points(o, M) for o in {o for o, *_ in self.balls} | {o for o, _ in self.skins}}
            verts, polys, ink = [], [], []
            for ob, faces in self.skins:
                base = len(verts); verts += at[ob.name]
                for f in faces: polys.append([base + v for v in ob.data.polygons[f].vertices]); ink.append(f in self.ink[ob.name])
                self.stretch(ob, faces, at[ob.name], name, frame)
            tree = BVHTree.FromPolygons(verts, polys); mean = {s: [] for s in SIDE}
            for ob, s, faces in self.balls:
                P = at[ob.name]
                mean[s] += [P[v][:] for v in sorted({v for f in faces for v in ob.data.polygons[f].vertices})]
                for f in faces:
                    vs = ob.data.polygons[f].vertices; c = sum((P[v] for v in vs), Vector()) / len(vs)
                    if (P[vs[1]] - P[vs[0]]).cross(P[vs[2]] - P[vs[0]]).y >= 0: continue          # faces the back of the head
                    for v in vs:
                        for t in (.02, .35, .7):
                            p = P[v].lerp(c, t); _, normal, i, depth = tree.ray_cast(p, back, .7)
                            if i is None or ink[i] or normal.y >= 0 or tree.ray_cast(p - back * .004, -back, 30)[2] is not None: continue
                            sets[s].add(name); bad[found:] = [(name, frame)]; k = (ob.name, self.weld[ob.name][v]); need[k] = max(need.get(k, 0), depth)
            for s, pts in mean.items():
                if pts: place[s].append(np.mean(pts, 0))
        out = {}
        for s, rows in place.items():
            if rows:
                rows = np.array(rows); usual = np.median(rows, 0)
                out[s] = dict(usual=usual, stray=float(np.linalg.norm(rows - usual, axis=1).max()), through=len(sets[s]))
        return out, need, bad

    def steady(self, share):
        """Take the usual pose's joint offset out of the points and leave the eye joints `share` of their weight, per side."""
        inner = self.rig.matrix_world.inverted(); names = [j for js in JOINTS.values() for j in js if j in self.rig.pose.bones]
        if not self.seen:
            for name, frame in self.shots:
                self.pose(name, frame); head = self.joint('neck_face').inverted(); self.seen.append([np.array(head @ self.joint(j)) for j in names])
        seen = np.array(self.seen); usual = {}
        for s, js in JOINTS.items():
            at = [names.index(j) for j in js if j in names]
            if not at: continue
            rows = seen[:, at].reshape(len(seen), -1); best = int(np.argmin(np.linalg.norm(rows - np.median(rows, 0), axis=1)))
            for i in at: usual[names[i]] = Matrix(seen[best][i].tolist())
        for ob in {o for o, *_ in self.balls}:
            groups = {g.index: g.name for g in ob.vertex_groups}; W = ob.matrix_world; head = ob.vertex_groups.get('neck_face') or ob.vertex_groups.new(name='neck_face')
            mine = {v for o, _, faces in self.balls if o is ob for f in faces for v in ob.data.polygons[f].vertices}
            for i in mine:
                v = ob.data.vertices[i]; w = {groups[e.group]: e.weight for e in v.groups if e.weight > 0}; total = sum(w.values())
                side = next((s for s, js in JOINTS.items() if any(j in w for j in js)), None)
                if side is None: continue
                w = {g: x / total * (share[side] if g in EYE else 1) for g, x in w.items()}; w['neck_face'] = w.get('neck_face', 0) + 1 - sum(w.values())
                M = Matrix(((0,) * 4,) * 4)
                for g, x in w.items():
                    (head if g == 'neck_face' else ob.vertex_groups[g]).add([i], x, 'REPLACE'); M = M + usual.get(g, Matrix.Identity(4)) * x
                v.co = W.inverted() @ self.rig.matrix_world @ M.inverted() @ inner @ W @ v.co
            ob.data.update()

    def keep(self):
        """Remember the eyeballs' points and weights; restore() puts them back."""
        for ob in {o for o, *_ in self.balls}:
            self.start[ob.name] = [(v.co.copy(), [(g.group, g.weight) for g in v.groups]) for v in ob.data.vertices]

    def restore(self):
        for name, points in self.start.items():
            ob = bpy.data.objects[name]
            for i in {v for o, _, faces in self.balls if o is ob for f in faces for v in ob.data.polygons[f].vertices}:
                co, weights = points[i]; ob.data.vertices[i].co = co
                for g in [g.group for g in ob.data.vertices[i].groups]: ob.vertex_groups[g].remove([i])
                for g, w in weights: ob.vertex_groups[g].add([i], w, 'REPLACE')
            ob.data.update()

    def repair(self):
        """Steady the eyes and tuck their edges in. An eye whose edge doesn't settle starts over with less of the joints' motion."""
        self.keep(); shares = (.65, .5, .35, .2, .1); at = {s: 0 for s in SIDE}
        while True:
            self.restore(); self.steady({s: shares[i] for s, i in at.items()}); stuck = set()
            for _ in range(4):                      # all the shots, then those that fail until they pass, then all of them again
                m, need, shots = self.measure()
                for _ in range(8):
                    if not need: break
                    self.tuck(need); _, need, shots = self.measure(shots)
                stuck = {1 if (bpy.data.objects[n].matrix_world @ bpy.data.objects[n].data.vertices[self.weld[n].index(k)].co).x > 0 else -1 for n, k in need}
                if stuck or not any(r['through'] for r in m.values()): break
            print('EYES the eye joints keep %s of their weight%s' % (', '.join('%.2f (%s)' % (shares[i], SIDE[s]) for s, i in sorted(at.items())), ': points still come through' if stuck else ''), flush=True)
            if not stuck or any(at[s] + 1 == len(shares) for s in stuck): return m
            for s in stuck: at[s] += 1

    def tuck(self, need):
        """The points that come through, a step toward the inside of the head: straight back would bring them out at the temple."""
        for (name, k), depth in need.items():
            ob = bpy.data.objects[name]; L = ob.matrix_world.to_3x3().inverted()
            for i, w in enumerate(self.weld[name]):
                if w != k: continue
                v = ob.data.vertices[i]; s = 1 if (ob.matrix_world @ v.co).x > 0 else -1
                v.co = v.co + L @ Vector((-s * .75, .66, 0)) * min(depth + .03, .15)
            ob.data.update()


def twins(m):
    return float(np.linalg.norm(m[1]['usual'] * (-1, 1, 1) - m[-1]['usual'])) if len(m) == 2 else None


def report(m, title, spike=None):
    bad = 0; t = twins(m)
    def line(ok, text):
        print('EYES %s  %s' % ('PASS' if ok else 'FAIL', text)); return not ok
    print('EYES %s' % title)
    if t is not None: bad += line(t <= LIMITS['twins'], 'twins    the left eye sits %.2f from the right one mirrored (limit %.1f)' % (t, LIMITS['twins']))
    for s, r in sorted(m.items()):
        bad += line(r['stray'] <= LIMITS['stray'], 'stray    the %s eye leaves its usual place by %.2f at most (limit %.1f)' % (SIDE[s], r['stray'], LIMITS['stray']))
        bad += line(r['through'] <= LIMITS['through'], 'through  the %s eyeball shows through the skin in %d sets (limit %d)' % (SIDE[s], r['through'], LIMITS['through']))
    if spike: bad += line(spike[0] <= LIMITS['spikes'], "spikes   the face's skin stretches %.2f at most (limit %.1f), %s frame %s" % (spike[0], LIMITS['spikes'], spike[1], spike[2]))
    return bad


def main():
    e = Eyes()
    if not e.balls:
        if not e.skins: print('EYES no face to measure'); return 0
        e.skin(); return 1 if report({}, 'no eyeballs on the eye joints: only the skin moves', e.spike) else 0
    m, _, _ = e.measure(); bad = report(m, 'as it is', e.spike); out = opt('--fix')
    if out:
        if os.path.abspath(out) == bpy.data.filepath: print('EYES give --fix another file: the original stays'); return 2
        frame = bpy.context.scene.frame_current
        e.spike = (0.0, None, None); m = e.repair()
        bad = report(m, 'repaired: %s' % out, e.spike)
        bpy.context.scene.frame_set(frame); bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(out), copy=True)
    if opt('--json'):
        with open(opt('--json'), 'w') as fh:
            json.dump(dict(twins=twins(m), eyes={SIDE[s]: dict(r, usual=[round(float(c), 3) for c in r['usual']]) for s, r in m.items()}), fh, indent=1)
    return 1 if bad else 0


if __name__ == '__main__':
    code = main(); sys.stdout.flush(); os._exit(code)      # Blender would end with 0 whatever was found
