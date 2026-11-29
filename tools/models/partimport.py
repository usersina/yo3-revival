"""One of our own committed parts (crates/yo3-data/assets/parts/NAME.mdl and its pictures) back into Blender: its meshes with their
weights, UVs, materials and pictures, on the file's `rig`, in a collection. Used inside Blender by tools/models/new-character.py
(the doll as a new character's start) and helpers.blender.py's `hands` step (the doll's janken hands in a skin's colours).

    import partimport
    partimport.import_part('doll', 'outfit', rig, keep=lambda frame: frame not in charspec.HANDS)

A mesh under one of the game's janken-hand frames (`opt11_goo_L`...) is named for that frame; any other is named for the part
(`doll`, `doll.001`...). Positions are the part's bind pose in the game's axes, written in Blender's (x, z, y), as the
converter (gltf-to-mdl.py) reads them back."""
import os, struct, sys
import bpy, bmesh
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..'))
PARTS = os.path.join(ROOT, 'crates', 'yo3-data', 'assets', 'parts')
sys.path[:0] = [HERE, os.path.join(ROOT, 'tools', 're')]
import charspec


def collection(name):
    col = bpy.data.collections.get(name) or bpy.data.collections.new(name)
    if col.name not in bpy.context.scene.collection.children and col.users == 0: bpy.context.scene.collection.children.link(col)
    return col


def import_part(name, into, rig, keep=lambda frame: True, recolour=None, parts=PARTS):
    """The meshes of part `name` whose frame `keep` accepts, as objects in collection `into` on `rig`. `recolour(pixels)` (a
    numpy array of RGBA rows, 0-1) repaints each picture as it is loaded. Returns the objects."""
    import numpy as np
    import yo3mdl
    model = yo3mdl.parse(open(os.path.join(parts, name + '.mdl'), 'rb').read())
    textures = {v[0]: v[1]['textures'][0].decode().rsplit('\\', 1)[-1] for t, v in model if t == 2 and v[1]['textures']}
    images, materials = {}, {}

    def image(file):
        if file not in images:
            im = bpy.data.images.load(os.path.join(parts, file), check_existing=False)
            if recolour is not None:
                px = np.array(im.pixels[:], dtype=np.float32).reshape(-1, 4)
                im.pixels[:] = recolour(px).ravel()
            im.name = file[:-4]; im.pack()
            images[file] = im
        return images[file]

    def material(ref):
        if ref not in materials:
            mat = bpy.data.materials.new(ref.decode())
            if bpy.app.version < (5, 0, 0): mat.use_nodes = True
            bsdf = next(n for n in mat.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
            tex = textures.get(ref)
            if tex and os.path.isfile(os.path.join(parts, tex)):
                node = mat.node_tree.nodes.new('ShaderNodeTexImage'); node.image = image(tex); node.interpolation = 'Closest'
                mat.node_tree.links.new(node.outputs['Color'], bsdf.inputs['Base Color'])
            materials[ref] = mat
        return materials[ref]

    found = []
    def walk(nd, hand):
        here = nd['name'].decode() if nd['name'].decode() in charspec.HANDS else hand
        for t, v in nd['items']:
            if t == 10: walk(v, here)
            elif t == 0x14: found.append((here, v))
    for t, v in model:
        if t == 10: walk(v, None)

    col = collection(into)
    made = []
    for hand, me in found:
        if not keep(hand): continue
        pos = struct.unpack('<%df' % (len(me['pos']) // 4), me['pos'])
        uvs = next((struct.unpack('<%df' % (len(d) // 4), d) for st, d in me['sub'] if st == 0x16), None)
        mlist = next((d for st, d in me['sub'] if st in (0x18, 0x1a)), None)
        refs = [m[1] for m in mlist['mats']] if mlist else []
        per_face = mlist['idx'] if mlist and mlist.get('idx') else None
        weights = [d for st, d in me['sub'] if st == 0x46]
        corner = {}
        for w in weights:
            ids = [i for start, run in w['idruns'] for i in range(start, start + run)]
            for i, raw in zip(ids, w['vals']): corner.setdefault(i, []).append((w['name'].decode(), struct.unpack('<f', raw)[0]))
        joints = sorted({j for ws in corner.values() for j, _ in ws})
        bm = bmesh.new(); uvl = bm.loops.layers.uv.new('UVMap'); dl = bm.verts.layers.deform.verify()
        at = 0
        for fi, size in enumerate(me['face_sizes']):
            vs = []
            for k in range(size):
                c = at + k
                v = bm.verts.new((pos[c * 3], pos[c * 3 + 2], pos[c * 3 + 1]))
                for j, val in corner.get(c, []): v[dl][joints.index(j)] = val
                vs.append(v)
            try:
                f = bm.faces.new(vs)
                if per_face: f.material_index = per_face[fi] if fi < len(per_face) else 0
                if uvs:
                    for k, l in enumerate(f.loops): l[uvl].uv = (uvs[(at + k) * 2], 1 - uvs[(at + k) * 2 + 1])
            except ValueError:
                pass
            at += size
        bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4)
        bm.normal_update()
        mid = sum((v.co for v in bm.verts), Vector()) / max(len(bm.verts), 1)
        if sum(1 for f in bm.faces if f.normal.dot(f.calc_center_median() - mid) > 0) < len(bm.faces) / 2:
            for f in bm.faces: f.normal_flip()
        mesh = bpy.data.meshes.new(hand or name); bm.to_mesh(mesh); bm.free()
        for ref in refs: mesh.materials.append(material(ref))
        obj = bpy.data.objects.new(hand or name, mesh)
        for j in joints: obj.vertex_groups.new(name=j)
        col.objects.link(obj)
        obj.parent = rig
        obj.modifiers.new('rig', 'ARMATURE').object = rig
        made.append(obj)
    return made
