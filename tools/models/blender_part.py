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

def add_bones(rig, bones):
    """Adds bones of the designer's own to the rig: `bones` is [(name, parent, head, tail)] in the game's axes, each hung from
    a rig bone or an earlier new one (`gltf-to-mdl.py` takes new bones that descend from a rig bone; rig bones are never
    moved or renamed). Call it after the rig is open (`build(..., setup=...)`)."""
    import bpy
    bl = lambda p: (p[0], p[2], p[1])
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode='EDIT')
    for name, parent, head, tail in bones:
        b = rig.data.edit_bones.new(name)
        b.head, b.tail = bl(head), bl(tail)
        b.parent = rig.data.edit_bones[parent]
    bpy.ops.object.mode_set(mode='OBJECT')

def action(rig, name, poses, interpolation='BEZIER'):
    """An action of the rig named `name` (the game's set `summon_00c`, its number `3`, or `all`: a loop for every set): `poses`
    is {frame: {bone: (axis, degrees) or a list of them}}, the bone turned that much about a world axis (a Blender (x, y, z) vector: x the
    figure's left, y behind it, z up) from its bind pose, as the game's keys turn a joint in the axes the figure was bound in.
    Frames are the game's (the scene runs at 30 a second); a bone not named in a frame is at its bind pose there."""
    import bpy, mathutils, math
    if rig.animation_data is None: rig.animation_data_create()
    act = bpy.data.actions.new(name)
    act.use_fake_user = True
    rig.animation_data.action = act
    bones = {b for pose in poses.values() for b in pose}
    for pb in rig.pose.bones:
        pb.rotation_mode = 'QUATERNION'
    for f in sorted(poses):
        for bn in bones:
            pb = rig.pose.bones[bn]
            turns = poses[f].get(bn, ((0, 0, 1), 0.0))
            if isinstance(turns[0], (int, float)) is False and isinstance(turns[0][0], (int, float)): turns = [turns]    # one turn, or a list of them
            rest = rig.data.bones[bn].matrix_local.to_3x3()
            turn = mathutils.Matrix.Identity(3)
            for axis, deg in turns:
                turn = turn @ mathutils.Matrix.Rotation(math.radians(deg), 3, mathutils.Vector(axis).normalized())
            pb.rotation_quaternion = (rest.inverted() @ turn @ rest).to_quaternion()
            pb.keyframe_insert('rotation_quaternion', frame=f)
    for fc in act.fcurves if hasattr(act, 'fcurves') else []:
        for k in fc.keyframe_points: k.interpolation = interpolation
    for pb in rig.pose.bones: pb.rotation_quaternion = (1, 0, 0, 0)
    rig.animation_data.action = None
    return act

def build(rig_path, name, verts, faces, weights, material, pixels, outward, out_dir, size=256, setup=None):
    """Builds one skinned mesh and writes `out_dir/NAME.blend` and `NAME.glb`.
    verts   [(x, y, z)] in the game's axes.
    faces   [(vertex indices, {vertex index: (u, v)})]: the corners' UVs by vertex (v from the top, as glTF writes it).
    weights function (x, y, z) -> {joint name: weight} (a vertex group per joint of the rig; normalised by the converter).
    outward function (x, y, z of a face's centre, game axes) -> (dx, dy, dz): each face is wound to face that way.
    pixels  RGBA floats, size*size*4, row 0 the bottom (Blender's order)."""
    import bpy, bmesh, mathutils
    bpy.ops.wm.open_mainfile(filepath=rig_path)
    rig = bpy.data.objects['rig']
    if setup: setup(rig)                       # new bones and actions (add_bones, action)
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
    mat = bpy.data.materials.new(material)
    if bpy.app.version < (5, 0, 0):
        mat.use_nodes = True  # always on from Blender 5 (the property goes in 6)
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
