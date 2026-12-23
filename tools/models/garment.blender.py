"""garment.py's two steps inside Blender.

    blender --background DOLL.blend --python tools/models/garment.blender.py -- --cut OUT.npz PIECE...
        PIECE = NAME:TRIANGLES:OFFSET:x0:x1:z0:z1   the mannequin's surface between those planes (its left half), as so many triangles, moved out
        by OFFSET, with its weights; mirrored exactly. x0 = 0 gives one piece across the middle.
    blender --background FILE.blend --python tools/models/garment.blender.py -- --put COLLECTION NAME MATERIAL PIECES.npz PICTURE.png ... --out OUT.blend
        each set of five replaces (or makes) the object NAME in COLLECTION with the pieces and the picture"""
import os, sys
import bpy, bmesh
import numpy as np
from mathutils import Vector
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)


def cut(out, pieces):
    doll = next(o for o in bpy.data.objects if o.type == 'MESH' and any(c.name == 'outfit' for c in o.users_collection)); names = [g.name for g in doll.vertex_groups]; rig = next(o for o in bpy.data.objects if o.type == 'ARMATURE'); result = {'bones': names, 'rig': [b.name for b in rig.data.bones]}       # the cut's own columns; every bone a piece may use
    for spec in pieces:
        name, *n = spec.split(':'); count, off, x0, x1, z0, z1 = map(float, n); bm = bmesh.new(); bm.from_mesh(doll.data); bm.transform(doll.matrix_world)
        for v in bm.verts: v.select = False
        bm.normal_update(); normal = {v: v.normal.copy() for v in bm.verts}
        for v in bm.verts: v.co += normal[v] * off
        bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4)
        for at, no in (((x0, 0, 0), (-1, 0, 0)), ((x1, 0, 0), (1, 0, 0)), ((0, 0, z0), (0, 0, -1)), ((0, 0, z1), (0, 0, 1))):
            bmesh.ops.bisect_plane(bm, geom=bm.verts[:] + bm.edges[:] + bm.faces[:], dist=1e-5, plane_co=at, plane_no=no, clear_outer=True)
        me = bpy.data.meshes.new(name); bmesh.ops.triangulate(bm, faces=bm.faces); bm.to_mesh(me); bm.free(); ob = bpy.data.objects.new(name, me); bpy.context.scene.collection.objects.link(ob)
        for g in names: ob.vertex_groups.new(name=g)
        d = ob.modifiers.new('d', 'DECIMATE'); d.ratio = min(1, count / max(1, len(me.polygons))); d.use_collapse_triangulate = True
        ev = ob.evaluated_get(bpy.context.evaluated_depsgraph_get()); m = ev.to_mesh(); m.calc_loop_triangles()
        co = np.array([v.co[:] for v in m.vertices]); tri = np.array([t.vertices[:] for t in m.loop_triangles]); W = np.zeros((len(co), len(names)))
        for v in m.vertices:
            for g in v.groups: W[v.index, g.group] = g.weight
        W /= np.maximum(W.sum(1, keepdims=True), 1e-9); result.update({name + '_co': co, name + '_t': tri, name + '_W': W}); print('cut', name, len(tri), 'triangles,', len(co), 'points'); ev.to_mesh_clear(); bpy.data.objects.remove(ob)
    np.savez(out, **result)


def put(coll, name, material, pieces, picture):
    Z = np.load(pieces, allow_pickle=True); V, W, F, UV, bones = Z['V'], Z['W'], list(Z['F']), list(Z['UV']), list(Z['bones']); seen, at, keep = {}, [], []
    lined = {i for f, t in zip(F, Z['tag']) if 'lining' in t for i in f}
    for i in range(len(V)):         # one point per place and weights; a lining keeps its own
        k = (i,) if i in lined else (*np.round(V[i], 3), *np.round(W[i], 3))
        if k not in seen: seen[k] = len(keep); keep.append(i)
        at.append(seen[k])
    faces, uvs = [], []
    for f, u in zip(F, UV):
        f = [at[i] for i in f]; own = [k for k in range(len(f)) if f.index(f[k]) == k]
        if len(own) > 2: faces.append([f[k] for k in own]); uvs.append([u[k] for k in own])
    me = bpy.data.meshes.new(name); me.from_pydata([Vector(V[i]) for i in keep], [], faces); layer = me.uv_layers.new(name='UVMap')
    if len(me.polygons) != len(faces): raise SystemExit('faces were lost')
    for p, u in zip(me.polygons, uvs):
        p.use_smooth = True
        for l, t in zip(p.loop_indices, u): layer.data[l].uv = t
    old = bpy.data.objects.get(name)
    if old: bpy.data.objects.remove(old)
    ob = bpy.data.objects.new(name, me); c = bpy.data.collections.get(coll) or bpy.data.collections.new(coll)
    if c.name not in [x.name for x in bpy.context.scene.collection.children_recursive]: bpy.context.scene.collection.children.link(c)
    c.objects.link(ob); rig = bpy.data.objects['rig']; ob.parent = rig; ob.modifiers.new('Armature', 'ARMATURE').object = rig
    for i, b in enumerate(bones):
        rows = [k for k, v in enumerate(keep) if W[v, i] > 0]
        if rows:
            g = ob.vertex_groups.new(name=str(b))
            for k in rows: g.add([k], float(W[keep[k], i]), 'REPLACE')
    image = bpy.data.images.load(picture); image.name = os.path.splitext(os.path.basename(picture))[0]; image.pack(); mat = bpy.data.materials.get(material) or bpy.data.materials.new(material); mat.use_nodes = True; tree = mat.node_tree
    tree.nodes.clear(); tex = tree.nodes.new('ShaderNodeTexImage'); tex.image = image; b = tree.nodes.new('ShaderNodeBsdfPrincipled'); o = tree.nodes.new('ShaderNodeOutputMaterial')
    tree.links.new(tex.outputs['Color'], b.inputs['Base Color']); tree.links.new(b.outputs[0], o.inputs['Surface']); mat.use_backface_culling = True; me.materials.append(mat); me.validate(); print('put', name, 'in', coll, len(me.polygons), 'faces')


def main():
    a = sys.argv[sys.argv.index('--') + 1:]
    if '--cut' in a: cut(a[1], a[2:]); return
    rows = a[a.index('--put') + 1:a.index('--out')]
    for i in range(0, len(rows), 5): put(*rows[i:i + 5])
    import gameview
    gameview.look(bpy.context.scene); bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(a[a.index('--out') + 1]), copy=True)


if __name__ == '__main__': main()
