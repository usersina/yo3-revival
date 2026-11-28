"""The glue the Blender scripts of our own body parts share (dartz-hair.blender.py, dartz-cape.blender.py): open the
reference rig, build a skinned mesh from game-axes vertices, give it a painted base-colour texture, export the .glb that
tools/models/gltf-to-mdl.py converts. Imported by those scripts inside Blender; coordinates are written in the game's axes
and mapped to Blender's (x, z, y) here (see export-rig.py)."""
import math, os, sys

def argv(extra=()):
    a = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else sys.argv[1:]
    o = {'rig': None, 'out': None}
    for k in extra: o[k] = None
    for i in range(0, len(a), 2):
        if a[i] in ('-h', '--help'): print(sys.modules['__main__'].__doc__); sys.exit(0)
        o[a[i].lstrip('-')] = a[i + 1]
    if not o['rig'] or not o['out']: sys.exit('--rig FILE.blend and --out DIR are required')
    return o

def smooth(a, b, x):
    t = min(1.0, max(0.0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)

def chain_weights(y, chain):
    """Weights along a chain of (joint, y) from the top down: the joint at the top above its y, the two neighbours blended
    between theirs, the last joint below its y. A vertex hanging from the chain moves with the joint it is nearest."""
    if y >= chain[0][1]: return {chain[0][0]: 1.0}
    for (j0, y0), (j1, y1) in zip(chain, chain[1:]):
        if y >= y1:
            t = (y0 - y) / (y0 - y1)
            return {j0: 1.0 - t, j1: t}
    return {chain[-1][0]: 1.0}

def mix(*parts):
    """Sums weight dicts given as (factor, dict) and drops what is under 1/1000."""
    out = {}
    for f, d in parts:
        for j, w in d.items(): out[j] = out.get(j, 0.0) + f * w
    return {j: w for j, w in out.items() if w > 1e-3}

def build(rig_path, name, verts, faces, weights, material, pixels, outward, out_dir, size=256):
    """Builds one skinned mesh and writes `out_dir/NAME.blend` and `NAME.glb`.
    verts   [(x, y, z)] in the game's axes.
    faces   [(vertex indices, {vertex index: (u, v)})]: the corners' UVs by vertex (v from the top, as glTF writes it).
    weights function (x, y, z) -> {joint name: weight} (a vertex group per joint of the rig; normalised by the converter).
    outward function (x, y, z of a face's centre, game axes) -> (dx, dy, dz): each face is wound to face that way.
    pixels  RGBA floats, size*size*4, row 0 the bottom (Blender's order)."""
    import bpy, bmesh, mathutils
    bpy.ops.wm.open_mainfile(filepath=rig_path)
    rig = bpy.data.objects['rig']
    bl = lambda p: (p[0], p[2], p[1])
    bm = bmesh.new()
    uv = bm.loops.layers.uv.new('UVMap')
    bv = [bm.verts.new(bl(v)) for v in verts]
    bm.verts.index_update()
    for idx, uvs in faces:
        f = bm.faces.new([bv[i] for i in idx])
        c = f.calc_center_median()
        o = outward((c.x, c.z, c.y))
        n = mathutils.Vector(bl(o))
        bm.normal_update()
        if f.normal.dot(n) < 0:
            f.normal_flip(); bm.normal_update()
        for l in f.loops: l[uv].uv = uvs[l.vert.index]
    mesh = bpy.data.meshes.new(name); bm.to_mesh(mesh); bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    for v in mesh.vertices:
        for jn, w in weights((v.co.x, v.co.z, v.co.y)).items():
            g = obj.vertex_groups.get(jn) or obj.vertex_groups.new(name=jn)
            g.add([v.index], w, 'REPLACE')
    obj.parent = rig
    mod = obj.modifiers.new('Armature', 'ARMATURE'); mod.object = rig
    img = bpy.data.images.new(name, size, size, alpha=True); img.pixels = pixels; img.pack()
    img.file_format = 'PNG'
    mat = bpy.data.materials.new(material); mat.use_nodes = True
    nt = mat.node_tree; bsdf = nt.nodes['Principled BSDF']
    tex = nt.nodes.new('ShaderNodeTexImage'); tex.image = img; tex.interpolation = 'Closest'
    nt.links.new(tex.outputs['Color'], bsdf.inputs['Base Color'])
    mesh.materials.append(mat)
    mesh.polygons.foreach_set('use_smooth', [False] * len(mesh.polygons))
    os.makedirs(out_dir, exist_ok=True)
    stem = os.path.join(out_dir, name.replace('_', '-'))
    bpy.ops.wm.save_as_mainfile(filepath=stem + '.blend')
    for ob in bpy.data.objects: ob.select_set(ob in (rig, obj))
    bpy.ops.export_scene.gltf(filepath=stem + '.glb', export_format='GLB', export_yup=True, export_skins=True,
                              use_selection=True, export_image_format='AUTO')
    print('wrote', stem + '.glb', len(mesh.vertices), 'vertices', len(mesh.polygons), 'faces')
    return obj
