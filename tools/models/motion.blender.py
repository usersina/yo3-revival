"""The game's motion inside Blender: each of the donor's animation sets as actions on the file's `rig`, its cut-in camera, and
which janken hand (and card) it shows frame by frame, so a model is seen moving as the game moves it before it is exported.
From `motion.json`/`motion.bin` (crates/yo3-data/examples/figure_motion.rs: the same skinning the preview and the game apply).

    blender --background FILE.blend --python tools/models/motion.blender.py -- --motion DIR [--save | --out NEW.blend]
    task models:motion -- FILE.blend [--npc NAME]        (makes DIR from your game files, then this)

It adds, per set (`03 summon_00c`...):
  * an action on `rig`: every joint's pose at every frame (frame N is the game's frame N, 30 a second);
  * `REF_cutin_camera` and its target `REF_cutin_target`, keyed to the set's camera (position, target, field of view): look
    through it (Numpad 0) and the frame is the cut-in's;
  * the visibility of the objects named as the frames the set shows and hides (`opt11_goo_L`... in `hands`, and the starter's
    `REF_opt11_goo_L`...): one hand shape at a time, as in the game.
Then the text `yo3_motion.py` (Text > Run Script, with its SET line) switches the file to a set: the actions, the frame range
and the camera. `yo3_motion.py` with SET = "" puts the rig back in its bind pose for modelling.
"""
import json, os, struct, sys
import bpy
from mathutils import Matrix, Quaternion

argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
def arg(name, default=None):
    return argv[argv.index(name) + 1] if name in argv else default

S = Matrix(((1, 0, 0, 0), (0, 0, 1, 0), (0, 1, 0, 0), (0, 0, 0, 1)))   # the game's axes (x, up, forward) and Blender's (x, y, z)
CAMERA, TARGET = 'REF_cutin_camera', 'REF_cutin_target'


def fcurves(action, owner):
    """The F-curve collection of `action` for `owner` (an ID): a layered action's channelbag (Blender 4.4+), or its own."""
    if not hasattr(action, 'layers'): return action.fcurves
    slot = next((s for s in action.slots if s.target_id_type == owner.id_type), None) or action.slots.new(id_type=owner.id_type, name=owner.name)
    layer = action.layers[0] if action.layers else action.layers.new('Layer')
    strip = layer.strips[0] if layer.strips else layer.strips.new(type='KEYFRAME')
    return strip.channelbag(slot, ensure=True).fcurves


def assign(owner, action):
    """Plays `action` on `owner` (None: none)."""
    ad = owner.animation_data or owner.animation_data_create()
    ad.action = action
    if action is not None and hasattr(ad, 'action_slot') and action.slots:
        ad.action_slot = next((s for s in action.slots if s.target_id_type == owner.id_type), action.slots[0])


def curve(fcs, path, index, frames, values, group=None, constant=False):
    fc = fcs.new(path, index=index, group_name=group) if group else fcs.new(path, index=index)
    fc.keyframe_points.add(len(frames))
    fc.keyframe_points.foreach_set('co', [c for f, v in zip(frames, values) for c in (f, v)])
    if constant:
        for k in fc.keyframe_points: k.interpolation = 'CONSTANT'
    fc.update()


def game_to_blender(m16):
    """A row-vector game matrix (16 floats) as a Blender matrix in Blender's axes."""
    g = Matrix([m16[0:4], m16[4:8], m16[8:12], m16[12:16]]).transposed()
    return S @ g @ S


def make_actions(folder):
    doc = json.load(open(os.path.join(folder, 'motion.json')))
    raw = open(os.path.join(folder, 'motion.bin'), 'rb').read()
    floats = struct.unpack('<%df' % (len(raw) // 4), raw)
    rig = bpy.data.objects.get('rig')
    if rig is None: raise SystemExit('no object called `rig`: a file made on the starter (task models:starter)')
    names = doc['joints']
    index = {n: i for i, n in enumerate(names)}
    bones = [b for b in rig.data.bones if b.name in index]
    W, Wi = rig.matrix_world, rig.matrix_world.inverted()
    rest = {b.name: b.matrix_local for b in bones}
    # the cut-in camera and its target, as the starter's picker camera is made
    cam = bpy.data.objects.get(CAMERA)
    if cam is None:
        cd = bpy.data.cameras.new(CAMERA); cd.sensor_fit = 'VERTICAL'; cd.clip_start = 1; cd.clip_end = 3000
        cam = bpy.data.objects.new(CAMERA, cd)
        tgt = bpy.data.objects.new(TARGET, None); tgt.empty_display_type = 'PLAIN_AXES'; tgt.hide_select = True
        col = bpy.data.collections.get('reference') or bpy.context.scene.collection
        col.objects.link(cam); col.objects.link(tgt)
        con = cam.constraints.new('TRACK_TO'); con.target = tgt; con.track_axis = 'TRACK_NEGATIVE_Z'; con.up_axis = 'UP_Y'
    tgt = bpy.data.objects[TARGET]
    for a in [a for a in bpy.data.actions if a.get('yo3_motion')]: bpy.data.actions.remove(a)
    made = []
    for s in doc['sets']:
        label = '%02d %s' % (s['index'], s['name'])
        n = s['frames'] + 1
        frames = list(range(n))
        act = bpy.data.actions.new(label); act['yo3_motion'] = 'rig'; act.use_fake_user = True
        fcs = fcurves(act, rig)
        at = s['offset']
        per = len(names) * 16
        deform = [[None] * len(names) for _ in frames]
        for f in frames:
            base = at + f * per
            for j, name in enumerate(names):
                if name in rest: deform[f][j] = Wi @ game_to_blender(floats[base + j * 16: base + j * 16 + 16]) @ W
        for b in bones:
            j = index[b.name]
            pj = index.get(b.parent.name) if b.parent else None
            R, Ri = rest[b.name], rest[b.name].inverted()
            locs, rots, scales, prev = [], [], [], None
            for f in frames:
                D = deform[f][j]
                P = deform[f][pj] if pj is not None and deform[f][pj] is not None else Matrix.Identity(4)
                basis = Ri @ P.inverted() @ D @ R
                loc, rot, sca = basis.decompose()
                if prev is not None and prev.dot(rot) < 0: rot = -rot
                prev = rot
                locs.append(loc); rots.append(rot); scales.append(sca)
            group = b.name
            for i in range(3): curve(fcs, 'pose.bones["%s"].location' % b.name, i, frames, [v[i] for v in locs], group)
            for i in range(4): curve(fcs, 'pose.bones["%s"].rotation_quaternion' % b.name, i, frames, [q[i] for q in rots], group)
            if any(abs(v[i] - 1) > 1e-4 for v in scales for i in range(3)):
                for i in range(3): curve(fcs, 'pose.bones["%s"].scale' % b.name, i, frames, [v[i] for v in scales], group)
        # the camera
        if s['camera']:
            c = s['camera']
            ca = bpy.data.actions.new(label + ' camera'); ca['yo3_motion'] = 'camera'; ca.use_fake_user = True
            cf = fcurves(ca, cam)
            for i, k in enumerate((0, 2, 1)): curve(cf, 'location', i, frames, [v[k] for v in c])
            ta = bpy.data.actions.new(label + ' target'); ta['yo3_motion'] = 'target'; ta.use_fake_user = True
            tf = fcurves(ta, tgt)
            for i, k in enumerate((3, 5, 4)): curve(tf, 'location', i, frames, [v[k] for v in c])
            la = bpy.data.actions.new(label + ' lens'); la['yo3_motion'] = 'lens'; la.use_fake_user = True
            # the focal length for the field of view (`angle_y` is derived, and Blender does not animate it)
            import math
            curve(fcurves(la, cam.data), 'lens', 0, frames, [cam.data.sensor_height / 2 / math.tan(v[6] / 2) for v in c])
        # what the set shows and hides: one action per frame name, for every object of that name (or REF_ and that name)
        for frame_name, hidden in s['hidden'].items():
            off = set(hidden)
            va = bpy.data.actions.new('%s %s' % (label, frame_name)); va['yo3_motion'] = 'show:' + frame_name; va.use_fake_user = True
            vf = fcurves(va, bpy.data.objects.get(frame_name) or bpy.data.objects.get('REF_' + frame_name) or rig)
            vals = [1.0 if f in off else 0.0 for f in frames]
            curve(vf, 'hide_viewport', 0, frames, vals, constant=True)
            curve(vf, 'hide_render', 0, frames, vals, constant=True)
        made.append((label, n))
    rig['yo3_motion_sets'] = json.dumps([[l, n] for l, n in made])
    rig.rotation_mode = rig.rotation_mode
    for pb in rig.pose.bones: pb.rotation_mode = 'QUATERNION'
    bpy.context.scene.render.fps = doc.get('fps', 30); bpy.context.scene.render.fps_base = 1.0
    return made


SWITCH = '''# The game's motion (docs/3d/game-view.md, "See it move"): set SET to an animation set's name or number and
# Text > Run Script. The rig plays it, the hands show as the game shows them, and REF_cutin_camera (Numpad 0) is its cut-in
# camera. SET = "" puts the rig back in its bind pose for modelling. The sets: see the rig's yo3_motion_sets property.
# This plays the game's motion alone; the YO3 panel's Cut-in plays it with your own motion layered on it.
SET = "summon_00c"
import bpy, json
rig = bpy.data.objects["rig"]
sets = json.loads(rig.get("yo3_motion_sets", "[]"))
# a set by its name, its number, or its name on any body: the bodies end their sets' names in their own letter (summon_00a
# on Yami Yugi's, summon_00c on Pegasus's), so "summon_00" and "summon_00c" find either
stem = lambda n: n.rstrip("abcdefghijklmnopqrstuvwxyz") if n[-1:].isalpha() and n[-2:-1].isdigit() else n
label = next((l for l, n in sets if SET and (l.split(" ", 1)[1] == SET or l.split(" ", 1)[0] == ("%02d" % int(SET) if SET.isdigit() else ""))), None)
label = label or next((l for l, n in sets if SET and stem(l.split(" ", 1)[1]) == stem(SET)), None)
frames = dict(sets).get(label, 1)
def play(owner, action):
    ad = owner.animation_data or owner.animation_data_create()
    ad.action = action
    if action is not None and hasattr(ad, "action_slot") and action.slots:
        ad.action_slot = next((s for s in action.slots if s.target_id_type == owner.id_type), action.slots[0])
by = lambda kind: {a.name: a for a in bpy.data.actions if str(a.get("yo3_motion", "")).startswith(kind)}
# the game's motion alone: the game view's layers (its NLA tracks and your action on top) off; the YO3 panel plays them
ad = rig.animation_data or rig.animation_data_create()
for t in [t for t in ad.nla_tracks if t.name in ("YO3 game", "YO3 all")]: ad.nla_tracks.remove(t)
ad.action_blend_type = "REPLACE"
play(rig, by("rig").get(label))
if not label:
    for pb in rig.pose.bones: pb.matrix_basis.identity()
cam, tgt = bpy.data.objects.get("REF_cutin_camera"), bpy.data.objects.get("REF_cutin_target")
if cam:
    play(cam, by("camera").get(f"{label} camera")); play(tgt, by("target").get(f"{label} target")); play(cam.data, by("lens").get(f"{label} lens"))
for a in [a for a in bpy.data.actions if str(a.get("yo3_motion", "")).startswith("show:")]:
    name = a["yo3_motion"][5:]
    for ob in (bpy.data.objects.get(name), bpy.data.objects.get("REF_" + name)):
        if ob is None: continue
        if label and a.name == f"{label} {name}": play(ob, a)
        elif ob.animation_data and ob.animation_data.action and str(ob.animation_data.action.get("yo3_motion", "")).startswith("show:") and not (label and ob.animation_data.action.name.startswith(label + " ")):
            play(ob, None); ob.hide_viewport = ob.hide_render = False
# the game's body and face for scale are in the bind pose only: hidden while a set plays
for n in ("REF_body", "REF_face", "REF_head"):
    ob = bpy.data.objects.get(n)
    if ob: ob.hide_viewport = ob.hide_render = bool(label)
sc = bpy.context.scene
sc.frame_start, sc.frame_end = 0, max(frames - 1, 0)
sc.frame_set(0)
if label and cam: sc.camera = cam
print("playing", label or "the bind pose", "(%d frames)" % frames)
'''


def main():
    if '-h' in argv or '--help' in argv or not arg('--motion'):
        print(__doc__); return
    made = make_actions(arg('--motion'))
    t = bpy.data.texts.get('yo3_motion.py') or bpy.data.texts.new('yo3_motion.py')
    t.clear(); t.write(SWITCH); t.use_fake_user = True
    print('motion: %d sets as actions on rig (%d frames), the cut-in camera and the hands\' visibility; switch with yo3_motion.py'
          % (len(made), sum(n for _, n in made)))
    if arg('--out') or '--save' in argv:
        path = os.path.abspath(arg('--out')) if arg('--out') else bpy.data.filepath
        bpy.ops.wm.save_as_mainfile(filepath=path)
        print('saved', path)


main()
