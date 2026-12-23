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
4. Scaled to the game's 171 units, feet at 0, reduced to 9,000 triangles (the format takes 21,845 a mesh); the arms moved
   onto the game's arm line (np005's arms and hands are centred 139.8 high, 1.5 deep: MakeHuman's hung 3.5 lower and 4 in
   front, so the elbow joint sat on the arm's top surface and the hands missed the cards placed for them); skinned with
   Blender's automatic weights to the game body's own joints only, the chest's middle to the spine only; the arm's move
   fades in over the whole shoulder and upper chest, and the shoulders are weighted as the game weights its own T-shirt
   (mb001: the shoulder and its `_exp` joint to 18 units out, the arm's joint past it, the chest's side on the spine).
5. Its own janken hands (fist, scissors, open) posed with MPFB's finger bones as the game's own hands lie (the hand along
   the arm, the open hand's fingers straight, together and flat: the props are placed for those shapes), cut straight at the wrist, scaled to the
   game's hands (15 long, 10 across) and made plainer (about 420 triangles), each rigid on its hand joint.
6. Painted as the client shows it, lighting off, so the shading is the paint: one key light from the front, the viewer's
   left and above, baked with its shadows with the arms lowered 45 degrees (the creases in the T-pose) and cut hard into two white-grey tones (lit 238,238,234; shade 186,188,194,
   the default avatar's skin contrast), with dark-grey lines where the creases are deep (ambient occlusion); each gesture's
   hands baked from their own shape into their own picture (doll_goo/choki/par.png).
7. Dressed, in the same paint, in the "Artwork not found" card's shirt: a blue T-shirt printed KAIBA KORPORATION /
   MISSING ART DEPARTMENT (tools/models/doll-shirt.py, run first: Pillow and the Noto Sans fonts), each texel's place on
   the body baked first (position and normal), the print laid on the chest's front.
8. Its arms weighted by the profile Mai and Pegasus share, its hands bent up at the knuckles under the held card
   (tools/models/doll-base.blender.py, which also brings an older file made from the doll up to date).
"""
import os, sys, math
import bpy

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
def arg(name, default):
    return argv[argv.index(name) + 1] if name in argv else default
STARTER = arg('--starter', os.path.join(ROOT, 'logs', 'models', 'starter', 'yo3-starter-np005.blend'))
OUT = arg('--out', os.path.join(ROOT, 'logs', 'models', 'doll'))
SIZE = int(arg('--size', '1024'))  # 1024: the shirt's small print stays legible (the game takes it on an NPC's parts)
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
# The open hand as the game holds its own: straight, the fingers together and flat (MakeHuman's rest droops them about 30
# degrees and spreads them, and a card the game places at its open hand's fingers floated above ours, live 2026-11-29).
PAR = {1: (0, 10, 5), 2: (-26, -12, -6), 3: (-26, -12, -6), 4: (-26, -12, -6), 5: (-26, -12, -6)}
# the scissors hand holds the card: two fingers together, the thumb out beside them, as the game's (an open V let the card show between)
CURLS = {'goo': FIST, 'choki': {**FIST, 1: (5, 15, 10), 2: PAR[2], 3: PAR[3]}, 'par': PAR}
# Each finger's first joint turned about its own Z (degrees): the fingers lie together, as Mai's and Pegasus' do
SPREAD = {'par': {2: -20, 3: -6, 4: 8, 5: 22}, 'choki': {2: -19, 3: 4}}
CHEST_HALF, CHEST_Z = 11.0, (105.0, 146.0)  # the chest's middle (game units), weighted to the spine only
# A mannequin's white-grey, painted as the game paints skin: two hard-edged tones and line work, with the default avatar's
# contrast between them (mf0000.png's lit 248,202,167 against shade 195,150,117, about 1.27 in brightness). The client
# draws with lighting off: all the shading is this paint. Skin tones made the doll look like a bald, naked person.
LIT, SHADE, LINE = (238, 238, 234), (186, 188, 194), (104, 106, 114)
# Where the game's arms and hands are (game units, Blender axes: height z, depth y): np005's sleeve and its janken hands
# are centred at 139.8 high and 1.5 deep, about the joints' line (141.3, 2.1). MakeHuman's arm hung 3.5 lower and 4 in
# front, so the elbow joint sat on its top surface (every bend pinched it) and the hands missed the cards placed for them.
ARM_LINE = (139.8, 1.5)
ARM_FROM = (4.0, 22.0)  # |x| over which the arm's move fades in: the whole shoulder takes it, gradually
ARM_FADE = (112.0, 136.0)  # and the height over which it does: a narrow band (13-20 out, 122-130 up) left a step on the
                           # shoulder's top and a dent down the chest's side when the arm swung (live 2026-11-29)
# The game's hands: the open hand 15.2 long, 9.7 across the fingers, 4.9 thick; about 300-450 triangles, plain shapes
# that still read at a cut-in's size. MakeHuman's were 19.3 x 13.4 x 7.3 and 900 triangles of thin fingers.
HAND_SCALE = (0.75, 0.86, 0.85)  # along the arm, across the fingers (depth), thickness (height)
HAND_TRIANGLES = 420
# The key light the paint is baked from: front, from the viewer's left and above, so the shade shows in the cut-ins
# (under the jaw, down the neck, the arms' undersides), as the default avatar's does; no fill (it flattened the paint).
KEY_FROM = (-0.55, -1.0, 1.3)
# The shirt of the "Artwork not found" card's model: a blue T-shirt (short sleeves, to the hips) printed KAIBA
# KORPORATION / MISSING ART DEPARTMENT (tools/models/doll-shirt.py makes the print). Blender axes, game units.
SHIRT = (40, 70, 200), (28, 48, 150), (16, 24, 70)   # lit, shade, line
PRINT = (246, 246, 246), (192, 196, 210)              # lit, shade
SHIRT_HEM, SHIRT_SLEEVE, SHIRT_TOP = 101.0, 26.0, 147.5  # the hem's height, the sleeves' reach |x|, over the shoulders
NECK = (8.0, 6.0, 3.0)  # the neck opening: half its width, its depth in front and at the back, from SHIRT_TOP down
PRINT_AT = (0.0, 137.0, 21.0)  # the print's centre x, its top, its width (its height from the picture)
PRINT_FILE = os.path.join(OUT, 'doll-shirt.png')  # made by tools/models/doll-shirt.py at the build's start
ARMS_DOWN = 45.0  # degrees the arms are lowered from the T-pose for the light's bake (an A-pose: clear of the chest)
SHADE_BELOW = 0.5   # irradiance against the brightest, under which a texel is shade
LINE_BELOW = 0.5    # ambient occlusion under which a texel is a crease line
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
        # the hand itself along the arm, as the game's hands lie: the wrist to the middle finger's knuckle along x. Aligning
        # the wrist bone alone left the hand yawed about 15 degrees and tipped down, off the cards placed for the game's.
        pb = rig.pose.bones[f'wrist.{side}']
        bpy.context.view_layer.update()
        cur = (rig.pose.bones[f'finger3-1.{side}'].head - pb.head).normalized()
        m = pb.matrix.copy()
        head = m.to_translation()
        pb.matrix = Matrix.Translation(head) @ cur.rotation_difference(Vector((sign, 0, 0))).to_matrix().to_4x4() @ Matrix.Translation(-head) @ m
        bpy.context.view_layer.update()
    bpy.ops.object.mode_set(mode='OBJECT')



def curl_fingers(rig, curls, spread=None):
    """Sets MakeHuman's fingers: each joint of `curls` bent by its angle about the bone's own X axis (MPFB's rig rolls its
    finger bones so that X is the knuckle's hinge, the same on both sides), the others at rest."""
    for b in rig.pose.bones:
        if b.name.startswith('finger'):
            b.rotation_mode = 'XYZ'
            b.rotation_euler = (0, 0, 0)
    spread = spread or {}
    for finger, angles in curls.items():
        for joint, angle in enumerate(angles, start=1):
            for side in 'LR':
                bone = rig.pose.bones.get(f'finger{finger}-{joint}.{side}')
                if bone is not None:
                    turn = spread.get(finger, 0) if joint == 1 else 0
                    bone.rotation_euler = (math.radians(angle), 0, math.radians(turn if side == 'L' else -turn))
    bpy.context.view_layer.update()


def gesture_copies(human, rig):
    """{gesture: a frozen copy of the human with its fingers so}: the fist and the scissors (the open hand is the body's)."""
    select_only(human)
    bpy.ops.object.shape_key_remove(all=True, apply_mix=True)
    out = {}
    for name, curls in CURLS.items():
        curl_fingers(rig, curls, SPREAD.get(name))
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


def onto_arm_line(human, others=()):
    """Moves the arms and hands onto the game's arm line ([`ARM_LINE`]): each slice of the arm by what its centre lacks,
    measured on the body (the same move for the gesture copies), blended in from the torso's side."""
    def smooth(x, a, b):
        t = min(max((x - a) / (b - a), 0.0), 1.0)
        return t * t * (3 - 2 * t)
    slices = {}
    for x0 in range(int(ARM_FROM[1]), int(HAND_FROM) + 1, 3):
        pts = [v.co for v in human.data.vertices if abs(abs(v.co.x) - x0) < 2.0 and v.co.z > 125]
        if len(pts) < 6:  # the reduced mesh is sparse in places: a slice too thin to measure is left out
            continue
        zs, ys = [p.z for p in pts], [p.y for p in pts]
        slices[x0] = (ARM_LINE[0] - (min(zs) + max(zs)) / 2, ARM_LINE[1] - (min(ys) + max(ys)) / 2)
    xs = sorted(slices)
    def move(ax):
        ax = min(max(ax, xs[0]), xs[-1])
        for a, b in zip(xs, xs[1:]):
            if a <= ax <= b:
                t = (ax - a) / (b - a)
                return tuple(slices[a][k] * (1 - t) + slices[b][k] * t for k in range(2))
        return slices[xs[-1]]
    for obj in (human, *others):
        for v in obj.data.vertices:
            w = smooth(abs(v.co.x), *ARM_FROM) * smooth(v.co.z, *ARM_FADE)
            if w > 0:
                dz, dy = move(abs(v.co.x))
                v.co.z += w * dz
                v.co.y += w * dy
        obj.data.update()


# How the game weights a shoulder: its own T-shirt outfit (mb001, the default avatar's), per 3 units out from the middle,
# the mean weight on each joint along the top of the shoulder and under it (`_exp` is `L_shoulder_exp`, a joint the
# animations move to keep the shoulder's shape). The arm's joint takes over only from about 18 units out, and under the
# arm the chest's side stays on the spine. Automatic weights gave the arm's joint the shoulder from 12 and weight down the
# chest's side, so a swung arm pinched its root to a wedge and dented the side (live 2026-11-29).
SHOULDER = {  # |x| (a bin's middle): (top, under)
    7.5: ({'upper_02': 0.90, 'shoulder': 0.10}, {'upper_02': 0.80, 'shoulder': 0.20}),
    10.5: ({'shoulder': 0.57, '_exp': 0.27, 'upper_02': 0.16}, {'upper_02': 0.84, 'shoulder': 0.16}),
    13.5: ({'_exp': 0.58, 'shoulder': 0.42}, {'upper_02': 0.50, 'shoulder': 0.44, 'upper_01': 0.06}),
    16.5: ({'_exp': 0.57, 'shoulder': 0.39, 'arm_01': 0.04}, {'arm_01': 0.54, 'shoulder': 0.28, '_exp': 0.18}),
    19.5: ({'arm_01': 0.92, '_exp': 0.08}, {'arm_01': 0.92, '_exp': 0.08}),
    22.5: ({'arm_01': 1.0}, {'arm_01': 1.0}),
}
SHOULDER_TOP = 150.0  # above the shoulders (the neck, the ears) the automatic weights stay
SHOULDER_FROM = 126.0  # below this the body is the chest's side and belly: no arm or shoulder weight at all


def shoulders(human):
    """The shoulders weighted as the game weights its own ([`SHOULDER`]): between the table's rows by |x|, between its top
    and under rows by height about the arm's line; below [`SHOULDER_FROM`] the arm and shoulder joints let go."""
    def smooth(x, a, b):
        t = min(max((x - a) / (b - a), 0.0), 1.0)
        return t * t * (3 - 2 * t)
    xs = sorted(SHOULDER)
    def row(ax, k):
        ax = min(max(ax, xs[0]), xs[-1])
        for a, b in zip(xs, xs[1:]):
            if a <= ax <= b:
                t = (ax - a) / (b - a)
                ra, rb = SHOULDER[a][k], SHOULDER[b][k]
                return {j: ra.get(j, 0.0) * (1 - t) + rb.get(j, 0.0) * t for j in set(ra) | set(rb)}
    for side in 'LR':
        sign = 1 if side == 'L' else -1
        names = {'upper_02': 'upper_02', 'upper_01': 'upper_01', 'shoulder': f'{side}_shoulder', '_exp': f'{side}_shoulder_exp', 'arm_01': f'{side}_arm_01'}
        index = {n: (human.vertex_groups.get(n) or human.vertex_groups.new(name=n)).index for n in names.values()}
        limb = {g.index for g in human.vertex_groups if g.name.startswith(side + '_') and g.name[2:] in ('shoulder', 'shoulder_exp', 'arm_01', 'arm_02', 'hand')}
        for v in human.data.vertices:
            ax = v.co.x * sign
            if ax <= 0:
                continue
            if v.co.z < SHOULDER_FROM:
                own = {g.group: g.weight for g in v.groups}
                if not any(g in limb for g in own):
                    continue
                kept = {g: w for g, w in own.items() if g not in limb}
                total = sum(kept.values())
                if total <= 0:
                    continue
                for g in [g for g in own if g in limb]:
                    human.vertex_groups[g].remove([v.index])
                for g, w in kept.items():
                    human.vertex_groups[g].add([v.index], w / total, 'REPLACE')
                continue
            if not (xs[0] - 1.5 <= ax <= xs[-1]) or v.co.z > SHOULDER_TOP:
                continue
            t = smooth(v.co.z, ARM_LINE[0] - 4.0, ARM_LINE[0] + 1.0)  # 0 under the arm, 1 on top
            top, under = row(ax, 0), row(ax, 1)
            want = {names[j]: top.get(j, 0.0) * t + under.get(j, 0.0) * (1 - t) for j in set(top) | set(under)}
            blend = smooth(ax, xs[0] - 1.5, xs[0] + 1.5)  # from the neck's own weights into the table's
            own = {human.vertex_groups[g.group].name: g.weight for g in v.groups}
            mixed = {n: own.get(n, 0.0) * (1 - blend) + want.get(n, 0.0) * blend for n in set(own) | set(want)}
            total = sum(mixed.values())
            for n, w in mixed.items():
                g = human.vertex_groups[n]
                if w / total < 0.01:
                    if n in own:
                        g.remove([v.index])
                else:
                    g.add([v.index], w / total, 'REPLACE')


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
    shoulders(human)
    col = bpy.data.collections.get('outfit')
    for c in list(human.users_collection):
        c.objects.unlink(human)
    (col or bpy.context.scene.collection).objects.link(human)
    human.name = human.data.name = 'doll'


def cel_lights():
    """The one key light and a dim world the paint is baked from (and Cycles set up for baking)."""
    from mathutils import Vector
    sc = bpy.context.scene
    sc.render.engine = 'CYCLES'
    sc.cycles.device = 'CPU'
    sc.cycles.samples = 128
    sc.cycles.seed = 0
    light = bpy.data.lights.new('yo3_key', 'SUN')
    light.energy = 3.0
    light.angle = math.radians(4)
    o = bpy.data.objects.new('yo3_key', light)
    sc.collection.objects.link(o)
    o.rotation_euler = Vector(KEY_FROM).to_track_quat('Z', 'Y').to_euler()
    world = sc.world or bpy.data.worlds.new('World')
    sc.world = world
    world.light_settings.distance = 4.0  # the creases' occlusion reaches 4 units
    bg = next(n for n in world.node_tree.nodes if n.type == 'BACKGROUND')
    bg.inputs['Color'].default_value = (1, 1, 1, 1)
    bg.inputs['Strength'].default_value = 0.0


def cel_material(name, size):
    """A material whose picture the bake writes, white underneath (the bake measures light, not colour)."""
    img = bpy.data.images.new(name, size, size, alpha=False)
    mat = bpy.data.materials.new(name)
    mat.use_fake_user = True
    if bpy.app.version < (5, 0, 0):
        mat.use_nodes = True
    nt = mat.node_tree
    bsdf = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    bsdf.inputs['Base Color'].default_value = (1, 1, 1, 1)
    bsdf.inputs['Roughness'].default_value = 1.0
    tex = nt.nodes.new('ShaderNodeTexImage')
    tex.image = img
    nt.nodes.active = tex
    return mat, img, tex, bsdf


def bake_where(objs, mat, img, tex, bsdf):
    """Each texel's world position and normal ((size, size, 3) arrays), baked through an emission of the geometry's own:
    where on the body a texel is, for painting the shirt."""
    import numpy as np
    sc = bpy.context.scene
    size = img.size[0]
    nt = mat.node_tree
    out = next(n for n in nt.nodes if n.type == 'OUTPUT_MATERIAL')
    geo = nt.nodes.new('ShaderNodeNewGeometry')
    em = nt.nodes.new('ShaderNodeEmission')
    scale = nt.nodes.new('ShaderNodeVectorMath')
    scale.operation = 'MULTIPLY_ADD'
    nt.links.new(scale.outputs[0], em.inputs['Color'])
    nt.links.new(em.outputs['Emission'], out.inputs['Surface'])
    probe = bpy.data.images.new(img.name + '_where', size, size, alpha=False, float_buffer=True)
    tex.image = probe
    got = []
    for socket, mul, add in (('Position', 1 / 200, 0.5), ('Normal', 0.5, 0.5)):
        nt.links.new(geo.outputs[socket], scale.inputs[0])
        scale.inputs[1].default_value = (mul, mul, mul)
        scale.inputs[2].default_value = (add, add, add)
        bpy.ops.object.bake(type='EMIT')
        px = np.array(probe.pixels[:]).reshape(size, size, 4)[..., :3]
        got.append((px - add) / mul)
    for n in (geo, em, scale):
        nt.nodes.remove(n)
    nt.links.new(bsdf.outputs[0], out.inputs['Surface'])
    tex.image = img
    bpy.data.images.remove(probe)
    return got


def shirt_masks(pos, nrm):
    """(shirt, print alpha) per texel from its position and normal: the T-shirt's region and its print on the chest."""
    import numpy as np
    x, y, z = pos[..., 0], pos[..., 1], pos[..., 2]
    ax = np.abs(x)
    front = y < 0
    depth = np.where(front, NECK[1], NECK[2])
    opening = (x / NECK[0]) ** 2 + ((SHIRT_TOP - z) / depth) ** 2 < 1
    shirt = (z > SHIRT_HEM) & (z < SHIRT_TOP + 2) & (ax < SHIRT_SLEEVE) & ~opening
    shirt &= ~((ax < 6.5) & (z > SHIRT_TOP - 1))  # the neck itself stays bare
    print_alpha = np.zeros(x.shape)
    if os.path.exists(PRINT_FILE):
        pic = bpy.data.images.load(PRINT_FILE)
        pw, ph = pic.size
        a = np.array(pic.pixels[:]).reshape(ph, pw, pic.channels)[..., 0][::-1]  # Blender's rows go bottom up
        bpy.data.images.remove(pic)
        cx, top, width = PRINT_AT
        height = width * ph / pw
        u = (x - (cx - width / 2)) / width
        v = (top - z) / height
        on = shirt & (nrm[..., 1] < -0.3) & (u >= 0) & (u < 1) & (v >= 0) & (v < 1)
        iu = np.clip((u * pw).astype(int), 0, pw - 1)
        iv = np.clip((v * ph).astype(int), 0, ph - 1)
        print_alpha = np.where(on, a[iv, iu], 0.0)
    return shirt, print_alpha


def arms_down(on):
    """Lowers the rig's arms for the light's bake ([`ARMS_DOWN`]), or puts them back. Baked in the T-pose, the arms'
    undersides were shade, and a cut-in that swings an arm forward turned that shade to the camera: a dark wedge at the
    shoulder (live 2026-11-29). The game's characters are painted standing, the arms down."""
    from mathutils import Matrix, Vector
    rig = bpy.data.objects['rig']
    for side, sign in (('L', 1), ('R', -1)):
        pb = rig.pose.bones[f'{side}_arm_01']
        if not on:
            pb.matrix_basis.identity()
            continue
        bpy.context.view_layer.update()
        m = pb.matrix.copy()
        head = m.to_translation()
        pb.matrix = Matrix.Translation(head) @ Matrix.Rotation(math.radians(ARMS_DOWN * sign), 4, Vector((0, 1, 0))) @ Matrix.Translation(-head) @ m
    bpy.context.view_layer.update()


def bake_cel(objs, mat, img, tex, bsdf, file, shirt=False):
    """Bakes `objs` (sharing `mat`) alone in the scene: the key light's irradiance with its shadows, then the creases'
    ambient occlusion, and paints `img` in the game's cel: lit or shade by the light, a line where the crease is deep."""
    import numpy as np
    sc = bpy.context.scene
    size = img.size[0]
    hidden = [o for o in sc.objects if o.type == 'MESH' and o not in objs and not o.hide_render]
    for o in hidden:
        o.hide_render = True
    for o in sc.objects:
        o.select_set(o in objs)
    bpy.context.view_layer.objects.active = objs[0]
    bake = sc.render.bake
    bake.margin = 4
    bake.use_pass_direct, bake.use_pass_indirect, bake.use_pass_color = True, False, False
    where = bake_where(objs, mat, img, tex, bsdf) if shirt else None  # in the T-pose: the shirt is cut by place
    bpy.ops.object.bake(type='AO')  # the creases in the T-pose: lowered, the arm touching the chest read as one
    ao = np.array(img.pixels[:]).reshape(size, size, 4)[..., :3].mean(axis=2)
    arms_down(True)
    bpy.ops.object.bake(type='DIFFUSE')
    light = np.array(img.pixels[:]).reshape(size, size, 4)[..., :3].mean(axis=2)
    arms_down(False)
    # the occlusion is noisy: averaged over a 5x5 neighbourhood, a crease stays and the specks along the arms go
    k = 2
    pad = np.pad(ao, k, mode='edge')
    ao = sum(pad[k + dy:k + dy + size, k + dx:k + dx + size] for dy in range(-k, k + 1) for dx in range(-k, k + 1)) / (2 * k + 1) ** 2
    for o in hidden:
        o.hide_render = False
    used = light > 1e-4
    top = np.percentile(light[used], 99) if used.any() else 1.0
    def step(x, edge, band):  # a hard edge, a pixel's width of blend so it doesn't stair-step
        return np.clip((x - edge) / band + 0.5, 0, 1)[..., None]
    lit, shade, line = (np.array(t) / 255 for t in (LIT, SHADE, LINE))
    a = step(light / top, SHADE_BELOW, 0.04)
    l = step(ao, LINE_BELOW, 0.06)
    col = shade * (1 - a) + lit * a
    col = line * (1 - l) + col * l
    if shirt:
        on, ink = shirt_masks(*where)
        s_lit, s_shade, s_line = (np.array(t) / 255 for t in SHIRT)
        p_lit, p_shade = (np.array(t) / 255 for t in PRINT)
        cloth = s_shade * (1 - a) + s_lit * a
        ink = ink[..., None]
        cloth = cloth * (1 - ink) + (p_shade * (1 - a) + p_lit * a) * ink
        cloth = s_line * (1 - l) + cloth * l
        col = np.where(on[..., None], cloth, col)
    out = np.ones((size, size, 4))
    out[..., :3] = col
    img.pixels[:] = out.ravel()
    img.filepath_raw = os.path.join(OUT, file)
    img.file_format = 'PNG'
    img.save()
    mat.node_tree.links.new(tex.outputs['Color'], bsdf.inputs['Base Color'])


def paint(human):
    cel_lights()
    mat, img, tex, bsdf = cel_material('body_doll', SIZE)
    human.data.materials.clear()
    human.data.materials.append(mat)
    bake_cel([human], mat, img, tex, bsdf, 'doll.png', shirt=True)


def shrink_hand(hand, sign):
    """The hand at the game's size ([`HAND_SCALE`]) about its wrist, the cut ring left where it is, then plainer
    ([`HAND_TRIANGLES`])."""
    ring = [v.co for v in hand.data.vertices if abs(v.co.x * sign - HAND_FROM) < 0.6]
    cy = sum(p.y for p in ring) / len(ring)
    cz = sum(p.z for p in ring) / len(ring)
    fx, fy, fz = HAND_SCALE
    for v in hand.data.vertices:
        d = v.co.x * sign - HAND_FROM
        t = min(max(d / 3.0, 0.0), 1.0)
        t = t * t * (3 - 2 * t)
        v.co.x = sign * (HAND_FROM + d * (1 - (1 - fx) * t))
        v.co.y = cy + (v.co.y - cy) * (1 - (1 - fy) * t)
        v.co.z = cz + (v.co.z - cz) * (1 - (1 - fz) * t)
    hand.data.update()
    tris = sum(len(p.vertices) - 2 for p in hand.data.polygons)
    if tris > HAND_TRIANGLES:
        mod = hand.modifiers.new('decimate', 'DECIMATE')
        mod.decimate_type = 'COLLAPSE'
        mod.ratio = HAND_TRIANGLES / tris
        mod.use_collapse_triangulate = True
        select_only(hand)
        bpy.ops.object.modifier_apply(modifier='decimate')


def make_hands(body, copies, rig):
    """The six janken hands, each rigid on its hand joint, at the game's size and each gesture painted from its own shape
    (a fist's knuckles face the light the open hand's backs did not); then the body's own hands go."""
    sources = dict(copies)
    col = body.users_collection[0]
    pictures = {g: cel_material(f'hand_{g}', 256) for g in GESTURES}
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
            shrink_hand(hand, sign)
            group = hand.vertex_groups.new(name=f'{side}_hand')
            group.add([v.index for v in hand.data.vertices], 1.0, 'REPLACE')
            hand.data.materials.clear()
            hand.data.materials.append(pictures[gesture][0])
            hand.parent = rig
            hand.matrix_parent_inverse = rig.matrix_world.inverted()
            mod = hand.modifiers.new('Armature', 'ARMATURE')
            mod.object = rig
            hand.name = hand.data.name = name
            made.append(hand)
    for src in sources.values():
        bpy.data.objects.remove(src, do_unlink=True)
    for gesture, names in GESTURES.items():
        bake_cel([o for o in made if o.name in names], *pictures[gesture], f'doll_{gesture}.png')
    cut(body, WRIST_CUT, keep_above=False)
    cut(body, -WRIST_CUT, keep_above=True)
    return made


def as_the_game():
    """doll-base.blender.py: what every character started from the doll keeps."""
    import importlib.util
    spec = importlib.util.spec_from_file_location('doll_base', os.path.join(ROOT, 'tools', 'models', 'doll-base.blender.py'))
    module = importlib.util.module_from_spec(spec); spec.loader.exec_module(module); return module


def main():
    os.makedirs(OUT, exist_ok=True)
    import subprocess
    subprocess.run(['python3', os.path.join(ROOT, 'tools', 'models', 'doll-shirt.py'), '--out', PRINT_FILE], check=True)
    bpy.ops.wm.open_mainfile(filepath=STARTER)
    for o in bpy.data.objects:
        if o.name.startswith('REF_') and o.type == 'MESH':
            o.hide_render = True
    human, rig_mh = make_human()
    t_pose(rig_mh)
    copies = gesture_copies(human, rig_mh)
    freeze(human, rig_mh)
    to_game_scale(human, copies.values())
    onto_arm_line(human, copies.values())
    rig = bpy.data.objects['rig']
    skin(human, rig)
    paint(human)
    hands = make_hands(human, copies, rig)
    base = as_the_game()                # the arms weighted and the hands bent as the game's own (after the paint: it moves nothing the picture shows)
    base.arms(human)
    for h in hands: base.bend(h)
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT, 'doll.blend'))
    select_only(human)
    for h in hands:
        h.select_set(True)
    rig.select_set(True)
    bpy.ops.export_scene.gltf(filepath=os.path.join(OUT, 'doll.glb'), export_format='GLB', export_yup=True, export_skins=True,
                              use_selection=True, export_image_format='AUTO', export_animations=False)
    print('wrote', os.path.join(OUT, 'doll.glb'), len(human.data.vertices), 'vertices')


main()
