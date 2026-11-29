"""The custom NPCs' doll: a realistic, sexless mannequin made with MakeHuman (the MPFB extension), fitted to the game's
skeleton and painted in the game's own three skin tones. Run in Blender 4.2+ with MPFB installed (Blender's extensions
site; its human models are CC0), headless:

    blender --background --python tools/models/doll.blender.py -- [--starter FILE.blend] [--out DIR] [--size 512]

It opens the designer's starter file (`task models:starter`, made from your game files), builds the doll in its `outfit`
collection, and writes DIR/doll.blend, DIR/doll.png and DIR/doll.glb (DIR: logs/models/doll). Then
`task models:convert -- DIR/doll.glb --name doll` makes the committed part (crates/yo3-data/assets/parts/doll.mdl, .png).

The steps, as they were made with Blender's MCP and checked against the preview (docs/custom-npcs.md, "The doll"):
1. MakeHuman's neutral human: gender 0.62, no bust (cupsize 0), muscle 0.55, ideal proportions 0.7; no genitals (the base
   mesh has none).
2. Its proportions moved toward the game skeleton's joints with MakeHuman's own measurement targets (longer legs, higher
   hips, narrower shoulders and hips, longer forearms), weights solved by least squares on the joints' positions.
3. MPFB's rig poses it from its A-pose into the game's T-pose (arms along x, legs straight down); the pose, the shape and
   the targets are frozen into the mesh, MakeHuman's helper geometry (eyes, teeth, clothes helpers) removed.
4. Scaled to the game's 171 units, feet at 0, reduced to 9,000 triangles (the format takes 21,845 a mesh), skinned with
   Blender's automatic weights to the game body's own joints only (hips, spine, neck, head, shoulders, arms, hands, legs,
   feet). Its hands are cut on a plane just past the donor's wrist joint: the donor's own hand meshes (fist, open, scissors,
   switched by the animations, with the cards in hand placed for them) overlap the forearm's end. Cut where the doll's own
   hand weights fell (live 2026-11-29) the game's fist floated beside a ragged wrist, and a deeper chest swallowed the hand
   the picker's pose rests on it: hence the clean cut and the slimmer torso.
5. Lit by a soft key, fill and rim, the lighting baked to a brightness map, then painted in the donor's three skin tones
   (lit 255,230,206; shade 219,184,159; dark 189,158,135), a cel look as the game's.
"""
import os, sys, math
import bpy

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
def arg(name, default):
    return argv[argv.index(name) + 1] if name in argv else default
STARTER = arg('--starter', os.path.join(ROOT, 'logs', 'models', 'starter', 'yo3-starter-np005.blend'))
OUT = arg('--out', os.path.join(ROOT, 'logs', 'models', 'doll'))
SIZE = int(arg('--size', '512'))
MACROS = dict(gender=0.62, cupsize=0.0, muscle=0.55, proportions=0.7)
TARGETS = {'legs/measure-upperleg-height-incr': 0.31, 'legs/measure-lowerleg-height-incr': 0.74,
           'torso/measure-shoulder-dist-decr': 1.0, 'arms/measure-lowerarm-length-incr': 0.56,
           'hip/hip-scale-horiz-decr': 0.86, 'hip/hip-trans-up': 1.0,
           # a slimmer chest and belly: the donor's poses lay a hand flat on its chest (the picker's), which a deeper body swallows
           'torso/torso-scale-depth-decr': 1.0, 'stomach/stomach-pregnant-decr': 0.5}
WRIST_CUT = 66.0
HAND_FROM = 65.0  # the hands are cut from here out, overlapping the forearm's end by a unit
# The game's janken hands (frame names the animations show and hide): fist, scissors, open; and how each finger joint of
# MakeHuman's hand turns toward the palm for it (degrees; finger 1 the thumb). The open hand is the T-pose's own.
GESTURES = {'goo': ('opt11_goo_L', 'opt12_goo_R'), 'choki': ('opt13_choki_L', 'opt14_choki_R'), 'par': ('opt15_par_L', 'opt16_par_R')}
FIST = {1: (40, 40, 30), 2: (70, 95, 70), 3: (70, 95, 70), 4: (70, 95, 70), 5: (70, 95, 70)}
CURLS = {'goo': FIST, 'choki': {**FIST, 2: (0, 0, 0), 3: (0, 0, 0)}}  # checked in Blender: a closed fist, the thumb across
CHEST_HALF, CHEST_Z = 11.0, (105.0, 146.0)  # the chest's middle (game units), weighted to the spine only
TONES = [(189, 158, 135), (219, 184, 159), (255, 230, 206)]  # dark, shade, lit: the donor's skin
BODY = {'under', 'upper_01', 'upper_02', 'neck', 'neck_face'}
for s in 'LR':
    BODY |= {f'{s}_shoulder', f'{s}_arm_01', f'{s}_arm_02', f'{s}_hand', f'{s}_leg_01', f'{s}_leg_03', f'{s}_foot_01', f'{s}_foot_02'}


def mpfb(module):
    import importlib
    for prefix in ('bl_ext.user_default.mpfb', 'bl_ext.blender_org.mpfb', 'mpfb'):
        if prefix not in bpy.context.preferences.addons:
            try:
                bpy.ops.preferences.addon_enable(module=prefix)  # installed but not enabled in this Blender (background)
            except Exception:
                continue
        try:
            return importlib.import_module(f'{prefix}.{module}')
        except ImportError:
            continue
    raise SystemExit('MPFB is not installed (Blender: Edit > Preferences > Get Extensions > MPFB)')


def select_only(obj):
    for o in bpy.context.selected_objects:
        o.select_set(False)
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj


def make_human():
    hs = mpfb('services.humanservice').HumanService
    ts = mpfb('services.targetservice').TargetService
    props = mpfb('entities.objectproperties').HumanObjectProperties
    human = hs.create_human(feet_on_ground=True, scale=0.1)
    for k, v in MACROS.items():
        props.set_value(k, v, entity_reference=human)
    ts.reapply_macro_details(human)
    root = os.path.dirname(mpfb('services.humanservice').__file__)
    targets = os.path.join(os.path.dirname(root), 'data', 'targets')
    for name, weight in TARGETS.items():
        ts.load_target(human, os.path.join(targets, name + '.target.gz'), weight=weight)
    rig = hs.add_builtin_rig(human, 'default')
    return human, rig


def t_pose(rig):
    from mathutils import Vector, Matrix
    select_only(rig)
    bpy.ops.object.mode_set(mode='POSE')
    def align(names, target):
        for n in names:
            pb = rig.pose.bones[n]
            bpy.context.view_layer.update()
            m = pb.matrix.copy()
            head = m.to_translation()
            cur = (m.to_3x3() @ Vector((0, 1, 0))).normalized()
            rot = cur.rotation_difference(target).to_matrix().to_4x4()
            pb.matrix = Matrix.Translation(head) @ rot @ Matrix.Translation(-head) @ m
        bpy.context.view_layer.update()
    for side, sign in (('L', 1), ('R', -1)):
        align([f'{n}.{side}' for n in ('upperarm01', 'upperarm02', 'lowerarm01', 'lowerarm02', 'wrist')], Vector((sign, 0, 0)))
        align([f'{n}.{side}' for n in ('upperleg01', 'upperleg02', 'lowerleg01', 'lowerleg02')], Vector((0, 0, -1)))
    bpy.ops.object.mode_set(mode='OBJECT')



def curl_fingers(rig, curls):
    """Sets MakeHuman's fingers: each joint of `curls` bent by its angle about the bone's own X axis (MPFB's rig rolls its
    finger bones so that X is the knuckle's hinge, the same on both sides), the others at rest."""
    for b in rig.pose.bones:
        if b.name.startswith('finger'):
            b.rotation_mode = 'XYZ'
            b.rotation_euler = (0, 0, 0)
    for finger, angles in curls.items():
        for joint, angle in enumerate(angles, start=1):
            for side in 'LR':
                bone = rig.pose.bones.get(f'finger{finger}-{joint}.{side}')
                if bone is not None:
                    bone.rotation_euler = (math.radians(angle), 0, 0)
    bpy.context.view_layer.update()


def gesture_copies(human, rig):
    """{gesture: a frozen copy of the human with its fingers so}: the fist and the scissors (the open hand is the body's)."""
    select_only(human)
    bpy.ops.object.shape_key_remove(all=True, apply_mix=True)
    out = {}
    for name, curls in CURLS.items():
        curl_fingers(rig, curls)
        copy = human.copy()
        copy.data = human.data.copy()
        bpy.context.scene.collection.objects.link(copy)
        freeze_mesh(copy)
        out[name] = copy
    curl_fingers(rig, {})
    return out


def freeze_mesh(obj):
    """The pose and shape into the mesh; MakeHuman's helper geometry (eyes, teeth, clothes helpers) removed."""
    select_only(obj)
    if obj.data.shape_keys:
        bpy.ops.object.shape_key_remove(all=True, apply_mix=True)
    for mod in list(obj.modifiers):
        if mod.type == 'ARMATURE':
            bpy.ops.object.modifier_apply(modifier=mod.name)
    for mod in list(obj.modifiers):
        obj.modifiers.remove(mod)
    keep = obj.vertex_groups['body'].index
    delete_vertices(obj, lambda v: not any(g.group == keep and g.weight > 0.5 for g in v.groups))
    obj.parent = None
    select_only(obj)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)


def freeze(human, rig):
    freeze_mesh(human)
    bpy.data.objects.remove(rig, do_unlink=True)


def delete_vertices(obj, test):
    select_only(obj)
    bpy.ops.object.mode_set(mode='EDIT'); bpy.ops.mesh.select_all(action='DESELECT'); bpy.ops.object.mode_set(mode='OBJECT')
    for v in obj.data.vertices:
        v.select = test(v)
    bpy.ops.object.mode_set(mode='EDIT'); bpy.ops.mesh.delete(type='VERT'); bpy.ops.object.mode_set(mode='OBJECT')


def cut(obj, x, keep_above):
    """A straight cut across the mesh on the plane at `x` (game units along the arms), keeping one side: a clean wrist
    ring, where deleting whole vertices left a ragged edge of half triangles."""
    import bmesh
    from mathutils import Vector
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    geom = bm.verts[:] + bm.edges[:] + bm.faces[:]
    bmesh.ops.bisect_plane(bm, geom=geom, dist=1e-4, plane_co=Vector((x, 0, 0)), plane_no=Vector((1, 0, 0)),
                           clear_inner=keep_above, clear_outer=not keep_above)
    bm.to_mesh(obj.data)
    bm.free()
    obj.data.update()


def to_game_scale(human, others=()):
    from mathutils import Vector
    zs = [v.co.z for v in human.data.vertices]
    zmin, zmax = min(zs), max(zs)
    s = 171.0 / (zmax - zmin)
    for obj in (human, *others):
        for v in obj.data.vertices:
            v.co = Vector((v.co.x * s, v.co.y * s, (v.co.z - zmin) * s))
        obj.data.update()
        mod = obj.modifiers.new('decimate', 'DECIMATE')
        mod.decimate_type = 'COLLAPSE'
        mod.ratio = 9000 / sum(len(p.vertices) - 2 for p in obj.data.polygons)
        mod.use_collapse_triangulate = True
        select_only(obj)
        bpy.ops.object.modifier_apply(modifier='decimate')


def skin(human, rig):
    saved = {b.name: b.use_deform for b in rig.data.bones}
    for b in rig.data.bones:
        b.use_deform = b.name in BODY
    for vg in list(human.vertex_groups):
        human.vertex_groups.remove(vg)
    select_only(human)
    rig.select_set(True)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.parent_set(type='ARMATURE_AUTO')
    for n, v in saved.items():
        rig.data.bones[n].use_deform = v
    # The chest's middle follows the spine only. Automatic weights let the shoulders and arms pull on it, so when a pose
    # swings the arm in to rest the hand on the chest (the picker's), the chest skin came forward with the arm, through the
    # hand (live 2026-11-29); the game's own bodies weight that area to the spine.
    arm = {g.index for g in human.vertex_groups if g.name[2:] in ('shoulder', 'arm_01', 'arm_02', 'hand')}
    for v in human.data.vertices:
        if abs(v.co.x) < CHEST_HALF and CHEST_Z[0] < v.co.z < CHEST_Z[1]:
            kept = [(g.group, g.weight) for g in v.groups if g.group not in arm and g.weight > 0]
            total = sum(w for _, w in kept)
            if not kept or total <= 0:
                continue
            for g in [g.group for g in v.groups if g.group in arm]:
                human.vertex_groups[g].remove([v.index])
            for g, w in kept:
                human.vertex_groups[g].add([v.index], w / total, 'REPLACE')
    col = bpy.data.collections.get('outfit')
    for c in list(human.users_collection):
        c.objects.unlink(human)
    (col or bpy.context.scene.collection).objects.link(human)
    human.name = human.data.name = 'doll'


def paint(human):
    import numpy as np
    sc = bpy.context.scene
    sc.render.engine = 'CYCLES'
    sc.cycles.device = 'CPU'
    sc.cycles.samples = 64
    sc.cycles.seed = 0
    img = bpy.data.images.new('doll', SIZE, SIZE, alpha=False)
    mat = bpy.data.materials.new('body_doll')
    mat.use_fake_user = True
    if bpy.app.version < (5, 0, 0):
        mat.use_nodes = True
    nt = mat.node_tree
    bsdf = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    bsdf.inputs['Base Color'].default_value = (0.8, 0.8, 0.8, 1)
    bsdf.inputs['Roughness'].default_value = 0.55
    tex = nt.nodes.new('ShaderNodeTexImage')
    tex.image = img
    nt.nodes.active = tex
    human.data.materials.clear()
    human.data.materials.append(mat)
    for name, energy, rot in (('yo3_key', 1.6, (55, 0, -30)), ('yo3_fill', 0.6, (70, 0, 40)), ('yo3_rim', 0.9, (-60, 0, 180))):
        light = bpy.data.lights.new(name, 'SUN')
        light.energy = energy
        light.angle = math.radians(25)
        o = bpy.data.objects.new(name, light)
        sc.collection.objects.link(o)
        o.rotation_euler = [math.radians(a) for a in rot]
    world = sc.world or bpy.data.worlds.new('World')
    sc.world = world
    bg = next(n for n in world.node_tree.nodes if n.type == 'BACKGROUND')
    bg.inputs['Strength'].default_value = 0.22
    bake = sc.render.bake
    bake.use_pass_direct = bake.use_pass_indirect = bake.use_pass_diffuse = True
    bake.use_pass_emit = bake.use_pass_transmission = bake.use_pass_glossy = False
    bake.margin = 6
    # only the body casts light and shadow: the gesture copies stand where its hands are and would smudge the bake
    hidden = [o for o in sc.objects if o.type == 'MESH' and o is not human and not o.hide_render]
    for o in hidden:
        o.hide_render = True
    select_only(human)
    bpy.ops.object.bake(type='COMBINED')
    for o in hidden:
        o.hide_render = False
    px = np.array(img.pixels[:]).reshape(SIZE, SIZE, 4)
    lum = px[..., :3].mean(axis=2)
    vals = np.sort(lum[lum > 0.01])
    t_dark, t_shade = vals[int(len(vals) * 0.10)], vals[int(len(vals) * 0.42)]
    dark, shade, lit = (np.array(t) / 255 for t in TONES)
    def step(x, a, b):
        t = np.clip((x - a) / (b - a), 0, 1)
        return (t * t * (3 - 2 * t))[..., None]
    band = 0.015
    col = dark * (1 - step(lum, t_dark - band, t_dark + band)) + shade * step(lum, t_dark - band, t_dark + band)
    a = step(lum, t_shade - band, t_shade + band)
    col = col * (1 - a) + lit * a
    out = np.ones((SIZE, SIZE, 4))
    out[..., :3] = col
    img.pixels[:] = out.ravel()
    img.filepath_raw = os.path.join(OUT, 'doll.png')
    img.file_format = 'PNG'
    img.save()
    nt.links.new(tex.outputs['Color'], bsdf.inputs['Base Color'])


def make_hands(body, copies, rig):
    """The six janken hands, each rigid on its hand joint, painted with the body's material; then the body's own hands go."""
    sources = dict(copies)
    par = body.copy()
    par.data = body.data.copy()
    bpy.context.scene.collection.objects.link(par)
    sources['par'] = par
    mat = body.data.materials[0]
    col = body.users_collection[0]
    made = []
    for gesture, names in GESTURES.items():
        for side, name in zip('LR', names):
            src = sources[gesture]
            hand = src.copy()
            hand.data = src.data.copy()
            col.objects.link(hand)
            sign = 1 if side == 'L' else -1
            cut(hand, sign * HAND_FROM, keep_above=side == 'L')
            for vg in list(hand.vertex_groups):
                hand.vertex_groups.remove(vg)
            for mod in list(hand.modifiers):
                hand.modifiers.remove(mod)
            group = hand.vertex_groups.new(name=f'{side}_hand')
            group.add([v.index for v in hand.data.vertices], 1.0, 'REPLACE')
            hand.data.materials.clear()
            hand.data.materials.append(mat)
            hand.parent = rig
            hand.matrix_parent_inverse = rig.matrix_world.inverted()
            mod = hand.modifiers.new('Armature', 'ARMATURE')
            mod.object = rig
            hand.name = hand.data.name = name
            made.append(hand)
    for src in sources.values():
        bpy.data.objects.remove(src, do_unlink=True)
    cut(body, WRIST_CUT, keep_above=False)
    cut(body, -WRIST_CUT, keep_above=True)
    return made


def main():
    os.makedirs(OUT, exist_ok=True)
    bpy.ops.wm.open_mainfile(filepath=STARTER)
    for o in bpy.data.objects:
        if o.name.startswith('REF_') and o.type == 'MESH':
            o.hide_render = True
    human, rig_mh = make_human()
    t_pose(rig_mh)
    copies = gesture_copies(human, rig_mh)
    freeze(human, rig_mh)
    to_game_scale(human, copies.values())
    rig = bpy.data.objects['rig']
    skin(human, rig)
    paint(human)
    hands = make_hands(human, copies, rig)
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT, 'doll.blend'))
    select_only(human)
    for h in hands:
        h.select_set(True)
    rig.select_set(True)
    bpy.ops.export_scene.gltf(filepath=os.path.join(OUT, 'doll.glb'), export_format='GLB', export_yup=True, export_skins=True,
                              use_selection=True, export_image_format='AUTO', export_animations=False)
    print('wrote', os.path.join(OUT, 'doll.glb'), len(human.data.vertices), 'vertices')


main()
