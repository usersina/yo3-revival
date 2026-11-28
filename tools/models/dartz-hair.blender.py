#!/usr/bin/env python3
"""Dartz's long turquoise hair, modelled by script on the reference rig: the worked example of a designer's delivery.

    blender --background --python tools/models/dartz-hair.blender.py -- --rig rig-np005.blend --out DIR

(`tools/models/export-rig.py` makes the rig from your game files.) It builds one skinned mesh (a hair shell over the head
that hangs past the shoulders: the fringe stops above the eyes, side locks fall in front of the shoulders, the back falls
to the middle of the back, strands end in points), skins it with vertex groups named for the donor's joints (`neck_face`
for the head, blending to `upper_02` down the back), UVs it, paints a 256x256 cel-shaded texture (three tones, the strands
and one highlight band: the game's lighting is off, so the shading is in the picture) and exports `dartz-hair.glb`.
Coordinates are written in the game's axes and mapped to Blender's (x, z, y) (see export-rig.py)."""
import math, os, sys

def argv():
    a = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else sys.argv[1:]
    o = {'rig': None, 'out': None}
    for i in range(0, len(a), 2):
        if a[i] in ('-h', '--help'): print(__doc__); sys.exit(0)
        o[a[i].lstrip('-')] = a[i + 1]
    if not o['rig'] or not o['out']: sys.exit('--rig FILE.blend and --out DIR are required')
    return o

NU, NV = 48, 20
CX, CY, CZ = 0.0, 158.0, -3.0          # the avatar head's centre: the face mesh spans y 144-165, x +-10.3, z -12.7 to 6 (neck_face is at y 153)
RX, RY, RZ = 11.8, 17.5, 11.0           # the hair shell: the skull and a margin (the crown at y 175)

def bottom(th):
    """Where a column ends (game y); th 0 is the back, pi the front."""
    d = abs(th - math.pi)                                   # 0 at the front
    strand = 4.0 * (1 if int(round(th / (2 * math.pi) * NU)) % 2 else -1)   # points
    if d < 0.45: return 161.5 + 0.6 * strand                # the fringe, above the eyes
    if d < 1.15:                                            # the side locks: from the fringe's end down past the shoulders
        t = (d - 0.45) / 0.7
        return 161.5 + (126.0 - 161.5) * min(1.0, t * 1.4) + 0.5 * strand
    return 121.0 + 5.0 * math.cos(th) + 0.8 * strand        # the back: longest at the middle

def profile(y):
    """The shell's half widths (x, z) and centre z at height y: the head above the ears, then flaring to clear the shoulders."""
    ear = CY - 2.0
    if y >= ear:
        s = math.sqrt(max(0.0, 1 - ((y - CY) / RY) ** 2))
        return RX * s, RZ * s, CZ
    s_e = math.sqrt(max(0.0, 1 - (2.0 / RY) ** 2))
    k = min(1.0, (ear - y) / 22.0)
    return RX * s_e + (17.2 - RX * s_e) * k, RZ * s_e + (10.5 - RZ * s_e) * k, CZ + (-1.2 - CZ) * k

def build():
    ring = []
    for i in range(NU):
        th = 2 * math.pi * i / NU
        y_top, y_b = CY + RY * 0.995, bottom(th)
        col = []
        for j in range(NV + 1):
            y = y_top + (y_b - y_top) * j / NV
            rx, rz, cz = profile(y)
            col.append((CX + rx * math.sin(th), y, cz + rz * math.cos(th)))
        ring.append(col)
    return ring

def weights(p):
    """neck_face for the head, blending to upper_02 (the chest) down the hair."""
    w = min(1.0, max(0.0, (p[1] - 128.0) / (153.0 - 128.0)))
    return {'neck_face': w, 'upper_02': 1.0 - w} if w < 1.0 else {'neck_face': 1.0}

def paint(size=256):
    """The cel-shaded texture: u around the head in 48 columns of strands, v from the crown to the tips."""
    tones = [(30, 150, 152), (44, 200, 190), (150, 238, 224), (14, 96, 112)]    # shade, base, light, tip
    px = []
    for y in range(size):
        v = y / size
        for x in range(size):
            u = x / size
            strand = int(u * NU * 1.0)
            t = 1                                                   # base
            if (int(u * NU * 2) % 2) and 0.10 < v < 0.9: t = 0 if (strand * 7) % 3 else 1   # a shaded strand in some columns
            if 0.24 < v < 0.34 and (int(u * NU * 4) % 4) != 3: t = 2            # one highlight band round the head
            if v < 0.06: t = 0                                      # the crown
            if v > 0.90: t = 3                                      # the tips
            r, g, b = tones[t]
            px += [r / 255, g / 255, b / 255, 1.0]
    return px

def main():
    o = argv()
    import bpy, bmesh, mathutils
    bpy.ops.wm.open_mainfile(filepath=o['rig'])
    rig = bpy.data.objects['rig']
    ring = build()
    bm = bmesh.new()
    uv = bm.loops.layers.uv.new('UVMap')
    verts = [[bm.verts.new((p[0], p[2], p[1])) for p in col] for col in ring]      # game (x, y, z) -> Blender (x, z, y)
    faces = []
    for i in range(NU):
        i2 = (i + 1) % NU
        for j in range(NV):
            a, b, c, d = verts[i][j], verts[i2][j], verts[i2][j + 1], verts[i][j + 1]
            f = bm.faces.new((a, d, c, b) if j else (a, d, c))   # the crown row is a triangle (the poles coincide)
            faces.append((f, i, j))
    # Outward, whichever way the loop went: the shell's normals must point away from the head's centre.
    c0 = mathutils.Vector((CX, CZ, CY))
    bm.normal_update()
    out = sum(1 for f, _, _ in faces if (f.calc_center_median() - c0).dot(f.normal) > 0)
    if out < len(faces) / 2:
        for f, _, _ in faces: f.normal_flip()
    for f, i, j in faces:
        for l in f.loops:
            u_i = i if l.vert in verts[i] else i + 1
            jj = verts[i].index(l.vert) if l.vert in verts[i] else verts[(i + 1) % NU].index(l.vert)
            l[uv].uv = (u_i / NU, 1.0 - jj / NV)
    mesh = bpy.data.meshes.new('dartz_hair'); bm.to_mesh(mesh); bm.free()
    obj = bpy.data.objects.new('dartz_hair', mesh)
    bpy.context.scene.collection.objects.link(obj)
    # Vertex groups on the donor's joint names; weights sum to 1.
    pos_game = lambda v: (v.co.x, v.co.z, v.co.y)
    for v in mesh.vertices:
        for name, w in weights(pos_game(v)).items():
            g = obj.vertex_groups.get(name) or obj.vertex_groups.new(name=name)
            g.add([v.index], w, 'REPLACE')
    obj.parent = rig
    mod = obj.modifiers.new('Armature', 'ARMATURE'); mod.object = rig
    # The texture and its material (Principled BSDF: the glTF exporter reads the base colour image).
    img = bpy.data.images.new('dartz_hair', 256, 256, alpha=True); img.pixels = paint(); img.pack()
    img.file_format = 'PNG'
    mat = bpy.data.materials.new('hairDartz'); mat.use_nodes = True
    nt = mat.node_tree; bsdf = nt.nodes['Principled BSDF']
    tex = nt.nodes.new('ShaderNodeTexImage'); tex.image = img; tex.interpolation = 'Closest'
    nt.links.new(tex.outputs['Color'], bsdf.inputs['Base Color'])
    mesh.materials.append(mat)
    mesh.polygons.foreach_set('use_smooth', [False] * len(mesh.polygons))
    os.makedirs(o['out'], exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(o['out'], 'dartz-hair.blend'))
    for ob in bpy.data.objects: ob.select_set(ob in (rig, obj))
    bpy.ops.export_scene.gltf(filepath=os.path.join(o['out'], 'dartz-hair.glb'), export_format='GLB', export_yup=True,
                              export_skins=True, use_selection=True, export_image_format='AUTO')
    print('wrote', os.path.join(o['out'], 'dartz-hair.glb'), len(mesh.vertices), 'vertices', len(mesh.polygons), 'faces')

if __name__ == '__main__':
    main()
