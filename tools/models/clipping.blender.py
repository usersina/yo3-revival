"""How far a character's hands and forearms go into its head and torso in the game's motion: every set, every few frames, in
Blender's game view (which matches the game). A number per set instead of looking for it shot by shot.

    blender --background FILE.blend --python tools/models/clipping.blender.py -- [--step 3] [--min 0.8] [--json OUT.json]

A vertex counts as inside when it is on the inner side of the nearest surface of the head or torso (the triangle's normal
facing away from it) and within 8 units of it; its depth is that distance. Which mesh is which is read from the weights: the
head is what is mostly on `neck_face`, the torso on `under`, `upper_01`, `upper_02`, `neck` (and the shoulders); the hands and
forearms on `L_hand`/`R_hand`/`L_arm_02`/`R_arm_02` (the janken hands too, only while shown). Prints one line per set with its
deepest point (`--min`: smaller depths are not listed) and a total; `--json` writes every frame's worst."""
import json, os, sys
import bpy
from mathutils.bvhtree import BVHTree

argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
opt = lambda k, d: argv[argv.index(k) + 1] if k in argv else d
STEP, MIN, OUT = int(opt('--step', 3)), float(opt('--min', 0.8)), opt('--json', None)
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gameview

HEAD = {'neck_face'}
TORSO = {'under', 'upper_01', 'upper_02', 'neck', 'L_shoulder', 'R_shoulder', 'bust_01'}
LIMB = {'L_hand', 'R_hand', 'L_arm_02', 'R_arm_02', 'L_hand_exp', 'R_hand_exp'}


def kind_of_vertex(ob, v):
    g = max(v.groups, key=lambda g: g.weight, default=None)
    if g is None: return None
    n = ob.vertex_groups[g.group].name
    return 'head' if n in HEAD else 'torso' if n in TORSO else 'limb' if n in LIMB else None


def meshes():
    return [o for o in bpy.data.objects if o.type == 'MESH' and not o.name.startswith('REF_') and o.vertex_groups
            and any(c.name in ('face', 'hair', 'outfit', 'cape', 'accessory', 'hands') for c in o.users_collection)]


def frame_state(dg):
    """(head and torso surfaces as BVH trees, limb points) in world space at the current frame."""
    tris = {'head': ([], []), 'torso': ([], [])}
    limb = []
    for ob in meshes():
        if ob.hide_render: continue
        ev = ob.evaluated_get(dg); me = ev.to_mesh()
        mw = ob.matrix_world
        kinds = [kind_of_vertex(ob, v) for v in ob.data.vertices]
        co = [mw @ v.co for v in me.vertices]
        for p in me.polygons:
            ks = {kinds[i] for i in p.vertices}
            for k in ('head', 'torso'):
                if ks == {k}:
                    verts, polys = tris[k]
                    base = len(verts); verts += [co[i] for i in p.vertices]; polys.append(list(range(base, base + len(p.vertices))))
        limb += [co[i] for i, k in enumerate(kinds) if k == 'limb']
        ev.to_mesh_clear()
    trees = {k: BVHTree.FromPolygons(v, p) for k, (v, p) in tris.items() if p}
    return trees, limb


def worst(trees, points):
    out = {}
    for k, tree in trees.items():
        best = 0.0
        for p in points:
            hit = tree.find_nearest(p, 8.0)
            if hit[0] is None: continue
            loc, normal, _i, dist = hit
            if (p - loc).dot(normal) < 0 and dist > best: best = dist
        out[k] = best
    return out


def main():
    sc = bpy.context.scene
    dg = bpy.context.evaluated_depsgraph_get()
    rows, total = [], 0
    for label, frames in gameview.sets():
        gameview.view(sc, 'CUTIN', label.split(' ', 1)[1], 0)
        deepest = (0.0, None, None)
        for f in range(0, frames, STEP):
            sc.frame_set(f); dg.update()
            trees, limb = frame_state(dg)
            w = worst(trees, limb)
            for k, d in w.items():
                rows.append(dict(set=label, frame=f, into=k, depth=round(d, 2)))
                if d > deepest[0]: deepest = (d, f, k)
        if deepest[0] >= MIN:
            total += 1
            print('CLIP %-24s %5.1f into the %s at frame %d' % (label, deepest[0], deepest[2], deepest[1]))
    print('CLIP %d of %d sets have a hand or forearm %.1f or more into the head or torso' % (total, len(gameview.sets()), MIN))
    if OUT:
        with open(OUT, 'w') as fh: json.dump(rows, fh)


main()
