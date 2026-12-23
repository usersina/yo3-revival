"""The game view inside Blender: a character file seen exactly as the game shows it, and the buttons that make it.

    task models:open -- FILE.blend                    (Blender with the YO3 panel and the game view; docs/3d/game-view.md)
    blender FILE.blend --python tools/models/gameview.py
    blender --background FILE.blend --python tools/models/gameview.py -- --shots OUT_DIR --list 46@0,summon_00c@0.5 [--size 480x360]
    blender --background FILE.blend --python tools/models/gameview.py -- --save      (the game view's look and loader into the file)

What the game does to a figure, done here the same way (figure.rs, render.rs):
  * the look: no lighting, each picture as it is (Workbench, flat, texture colour, the Standard view transform), the image wired
    to the material's Base Color (the one exported) shown, filtered as the client filters, back faces culled;
  * the size: the figure `yo3_scale` tall and `yo3_scale * yo3_width` across and through (Scene > Custom Properties), and the
    picker's and cut-ins' cameras taken out as far for a figure taller than 1.0, as `figure::compose` does;
  * the views: Model (the bind pose at the rig's own size, the reference meshes shown), Picker (animation set 46's stance
    through its camera, what the NPC picker and the talk show) and Cut-in (any of the 53 sets, any frame, through its own
    camera), with the janken hands shown and hidden as the set does;
  * the duel faces: neutral, smile, angry, shocked, closed (the face pictures packed in the file).

The panel (3D view > sidebar > YO3) switches these and has Check (the character file's rules), Export to game
(`task models:character`, which ends with the match check) and Compare with game (`task models:match`: the same shots by
Blender and by the launcher's renderer, side by side, with the difference). Nothing here changes the design: the view
settings only (the rig's object scale, the cameras' parent, which action plays, which face picture the material shows).
"""
import json, os, re, subprocess, sys
import bpy
from bpy.app.handlers import persistent

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..'))
BACKGROUND = (0.22, 0.22, 0.27)              # the match check's flat background, both renderers (0-1)
EXPRESSIONS = ('neutral', 'smile', 'angry', 'shocked', 'closed')
FACE_IMAGE = re.compile(r'^(?:.*_)?face_(smile|angry|shocked|closed)(?:\.png)?(?:\.\d{3})?$')
CAMERAS = ('REF_picker_camera', 'REF_picker_target', 'REF_cutin_camera', 'REF_cutin_target')
SPACE = 'REF_game_cameras'
PICKER_SET = 46


# --- what the file says
def sizing(sc):
    s = float(sc.get('yo3_scale') or 1.0); w = float(sc.get('yo3_width') or 1.0)
    return s, s * w

def sets():
    rig = bpy.data.objects.get('rig')
    return [tuple(x) for x in json.loads(rig.get('yo3_motion_sets', '[]'))] if rig else []

def set_label(name):
    """The action label ('46 posture_00c') of a set by its number, name or name on another body (summon_00 finds summon_00c)."""
    stem = lambda n: n.rstrip('abcdefghijklmnopqrstuvwxyz') if n[-1:].isalpha() and n[-2:-1].isdigit() else n
    labels = [l for l, n in sets()]
    name = str(name)
    for l in labels:
        idx, nm = l.split(' ', 1)
        if (name.isdigit() and int(idx) == int(name)) or nm == name: return l
    return next((l for l in labels if stem(l.split(' ', 1)[1]) == stem(name)), None)


# --- the look
def look(sc):
    sc.render.engine = 'BLENDER_WORKBENCH'
    for sh in [sc.display.shading] + [s.shading for scr in bpy.data.screens for a in scr.areas for s in a.spaces if s.type == 'VIEW_3D']:
        if hasattr(sh, 'type'): sh.type = 'SOLID'
        sh.light = 'FLAT'; sh.color_type = 'TEXTURE'; sh.show_backface_culling = True
        for k in ('show_object_outline', 'show_cavity', 'show_shadows', 'show_specular_highlight', 'show_xray', 'use_dof'):
            if hasattr(sh, k): setattr(sh, k, False)
        if hasattr(sh, 'background_type'): sh.background_type = 'WORLD'
    sc.view_settings.view_transform = 'Standard'; sc.view_settings.look = 'None'
    sc.view_settings.exposure = 0.0; sc.view_settings.gamma = 1.0
    lin = lambda c: c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4   # the world's colour is linear; shown as sRGB
    sc.world = sc.world or bpy.data.worlds.new('World'); sc.world.color = tuple(lin(c) for c in BACKGROUND)
    sc.display.render_aa = '8'
    for m in bpy.data.materials:
        tex = base_image_node(m)
        if tex: m.node_tree.nodes.active = tex; tex.interpolation = 'Linear'

def base_image_node(m):
    """The image node wired into the material's Base Color (through mix and the like): the picture that is exported."""
    if not m or not m.node_tree: return None
    bsdf = next((n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED'), None)
    sock = bsdf.inputs['Base Color'] if bsdf else None
    while sock is not None and sock.links:
        n = sock.links[0].from_node
        if n.type == 'TEX_IMAGE': return n
        sock = next((i for i in n.inputs if i.links), None)
    return None


# --- the size and the cameras
def camera_space():
    """An empty at the feet the cameras hang from: scaled with a tall figure, as the game takes its cameras out."""
    sp = bpy.data.objects.get(SPACE)
    if sp is None:
        sp = bpy.data.objects.new(SPACE, None); sp.empty_display_size = 5; sp.hide_select = True
        (bpy.data.collections.get('reference') or bpy.context.scene.collection).objects.link(sp)
    for n in CAMERAS:
        ob = bpy.data.objects.get(n)
        if ob is not None and ob.parent is None:
            mw = ob.matrix_world.copy(); ob.parent = sp; ob.matrix_parent_inverse.identity(); ob.matrix_world = mw
    return sp

def game_size(sc, on):
    rig = bpy.data.objects.get('rig')
    s, w = sizing(sc)
    if rig: rig.scale = (w, w, s) if on else (1.0, 1.0, 1.0)
    k = s if on and s > 1.0 else 1.0
    camera_space().scale = (k, k, k); camera_space().location = (0, 0, 0)

def lower_camera(sc, label):
    """A small figure's cut-in camera comes down to it, as the game's does (`figure::lower_cameras`): it aims at the same place on the body,
    from as far away. The picker's stays."""
    s, tgt = sizing(sc)[0], bpy.data.objects.get('REF_cutin_target')
    if s >= 1.0 or tgt is None or label.split(' ', 1)[-1].startswith('posture'): return
    sc.frame_set(0); camera_space().location = tgt.matrix_basis.translation * (s - 1.0)


# --- the design, whatever the view shows
class designed:
    """While the block runs, the file as designed whatever the game view shows: the rig at its own size in its bind pose with no
    set playing, the cameras' space unscaled, each face showing its neutral picture and the panel on Model; the view comes back
    after. Every save, the check and the export work on this: a save in the Picker view had written the view's height into the
    file, and the export then made Dartz twice as tall (a smile shown would have been exported as his neutral face)."""
    def __enter__(self):
        self.back = []
        sc = bpy.context.scene
        rig, sp = bpy.data.objects.get('rig'), bpy.data.objects.get(SPACE)
        for ob in (rig, sp):
            if ob is not None and tuple(ob.scale) != (1.0, 1.0, 1.0):
                self.back.append(lambda ob=ob, s=tuple(ob.scale): setattr(ob, 'scale', s)); ob.scale = (1.0, 1.0, 1.0)
        ad = rig.animation_data if rig is not None else None
        if rig is not None:
            basis = {pb.name: pb.matrix_basis.copy() for pb in rig.pose.bones}
            act, slot = (ad.action, getattr(ad, 'action_slot', None)) if ad else (None, None)
            nla, blend = (ad.use_nla, ad.action_blend_type) if ad else (None, None)
            def back():
                if ad is not None: ad.use_nla, ad.action_blend_type = nla, blend
                if act is not None:
                    ad.action = act
                    if slot is not None: ad.action_slot = slot
                for pb in rig.pose.bones: pb.matrix_basis = basis[pb.name]
            self.back.append(back)
            # no set and no layer playing: the game's motion and the file's layers (NLA tracks, the action edited) all off
            if ad is not None: ad.action = None; ad.use_nla = False; ad.action_blend_type = 'REPLACE'
            for pb in rig.pose.bones: pb.matrix_basis.identity()
        for m in bpy.data.materials:
            if 'yo3_neutral' not in m: continue
            node, neutral = base_image_node(m), bpy.data.images.get(neutral_name(m))
            if node is not None and neutral is not None and node.image != neutral:
                if node.image is not None: node.image.use_fake_user = True    # the expression shown stays in the file
                self.back.append(lambda node=node, im=node.image: setattr(node, 'image', im)); node.image = neutral
        # the pieces a set shows and hides (its janken hands): all there, with no set's keys on them. A hand the Picker view had
        # hidden could not be selected, so the export left it out and the game drew an empty cuff
        pieces = {}
        for ob in bpy.data.objects:
            if not ob.name.startswith('REF_'): pieces.setdefault(ob.name.split('.')[0], []).append(ob)
        done = set()
        for a in bpy.data.actions:
            kind = str(a.get('yo3_motion', ''))
            for ob in pieces.get(kind[5:], []) if kind.startswith('show:') else []:
                if ob.name in done: continue
                done.add(ob.name)
                oad = ob.animation_data
                was = (oad.action if oad else None, getattr(oad, 'action_slot', None) if oad else None, ob.hide_viewport, ob.hide_render)
                def back(ob=ob, oad=oad, was=was):
                    if was[0] is not None:
                        oad.action = was[0]
                        if was[1] is not None: oad.action_slot = was[1]
                    ob.hide_viewport, ob.hide_render = was[2], was[3]
                self.back.append(back)
                if oad is not None: oad.action = None
                ob.hide_viewport = ob.hide_render = False
        for k in ('yo3_view', 'yo3_expression'):   # the panel's own choices, set without their update (which would redo the view)
            if sc.get(k, 0) != 0:
                self.back.append(lambda k=k, v=sc[k]: sc.__setitem__(k, v)); sc[k] = 0
        bpy.context.view_layer.update()
        return self

    def __exit__(self, *exc):
        for f in reversed(self.back): f()
        bpy.context.view_layer.update()
        return False

_saving = []

@persistent
def yo3_save_pre(*_):
    _saving.append(designed().__enter__())

@persistent
def yo3_save_post(*_):
    while _saving: _saving.pop().__exit__(None, None, None)

SAVE_HANDLERS = (('save_pre', yo3_save_pre), ('save_post', yo3_save_post), ('save_post_fail', yo3_save_post))


# --- motion
def play(owner, action):
    ad = owner.animation_data or owner.animation_data_create()
    ad.action = action
    if action is not None and hasattr(ad, 'action_slot') and action.slots:
        ad.action_slot = next((s for s in action.slots if s.target_id_type == owner.id_type), action.slots[0])

# --- the file's own motion: layers on the game's (yo3_data::rigs::layer)
# Every action of the file on the rig that is not the game's motion is a layer, named for the set it is for (`summon_00c`, its number,
# `summon_*`) or `all` (a loop over every set). Each goes on top of the motion under it with Blender's Combine blending: the game's
# action is an NLA strip, `all` a strip above it repeated over the set, the set's own layer the action on top, where keys go. The
# figure builder applies the same layers the same way in the game.
ALL = 'all'
GAME_TRACK, LOOP_TRACK = 'YO3 game', 'YO3 all'

def stem(name):
    """A set's name without its last letter (rigs::stem): `summon_00c` -> `summon_00`."""
    return name[:-1] if len(name) > 1 and name[-1].isalpha() and (name[-2].isdigit() or name[-2] == '_') else name

def is_for(name, set_name, index):
    """Whether an action called `name` is for the set `set_name` at `index` (rigs::is_for)."""
    n, s = name.lower(), set_name.lower()
    if n.endswith('*'): return len(n) > 1 and stem(s).startswith(n[:-1])
    return stem(n) == stem(s) or (n.isdigit() and int(n) == index)

def action_curves(a):
    if hasattr(a, 'layers'): return [fc for l in a.layers for st in l.strips for cb in getattr(st, 'channelbags', []) for fc in cb.fcurves]
    return list(getattr(a, 'fcurves', []))

def layers():
    """The file's own actions on the rig: not the game's motion, keying pose bones."""
    return [a for a in bpy.data.actions if not a.get('yo3_motion') and any(fc.data_path.startswith('pose.bones') for fc in action_curves(a))]

def loop_layer():
    return next((a for a in bpy.data.actions if a.name.lower() == ALL and not a.get('yo3_motion')), None)

def set_layer(label):
    """The layer for the set `label` ('03 summon_00c'): by its name, its stem, its number, then a prefix (the most specific)."""
    if not label: return None
    idx, name = label.split(' ', 1)
    mine = [a for a in bpy.data.actions if not a.get('yo3_motion') and a.name.lower() != ALL and is_for(a.name, name, int(idx))]
    rank = lambda a: (a.name.lower() != name.lower(), stem(a.name.lower()) != stem(name.lower()), not a.name.isdigit())
    return min(mine, key=rank, default=None)

def slot_for(owner, action):
    if hasattr(action, 'slots'):
        return next((s for s in action.slots if s.target_id_type == owner.id_type), None) or action.slots.new(id_type=owner.id_type, name=owner.name)
    return None

def play_layers(rig, label, frames):
    """The rig's motion in set `label`: the game's action, the loop and the set's layer over it (None: nothing playing)."""
    ad = rig.animation_data or rig.animation_data_create()
    for t in [t for t in ad.nla_tracks if t.name in (GAME_TRACK, LOOP_TRACK)]: ad.nla_tracks.remove(t)
    ad.action = None; ad.action_blend_type = 'REPLACE'
    if not label: return
    game = next((a for a in bpy.data.actions if a.get('yo3_motion') == 'rig' and a.name == label), None)
    track = None
    def strip(name, start, action, blend):
        nonlocal track
        track = ad.nla_tracks.new(prev=track) if track else ad.nla_tracks.new()
        track.name = name
        st = track.strips.new(name, int(start), action)
        if hasattr(st, 'action_slot'): st.action_slot = slot_for(rig, action)
        st.blend_type = blend; st.extrapolation = 'HOLD'
        return st
    if game is not None: strip(GAME_TRACK, 0, game, 'REPLACE')
    loop = loop_layer()
    editing_loop = bpy.context.scene.get('yo3_edit') == ALL
    if loop is not None and not editing_loop:
        f0, f1 = (int(round(x)) for x in loop.frame_range)
        st = strip(LOOP_TRACK, 1, loop, 'COMBINE')       # a loop's first key plays at the set's frame 1 (rigs::looped)
        if f1 > f0: st.action_frame_start, st.action_frame_end = f0, f1; st.repeat = max(1.0, (frames - 1) / (f1 - f0) + 1)
    own = loop if editing_loop else set_layer(label)
    if own is not None:
        ad.action = own
        slot = slot_for(rig, own)
        if slot is not None: ad.action_slot = slot
        ad.action_blend_type = 'COMBINE'; ad.action_extrapolation = 'HOLD'; ad.action_influence = 1.0
    ad.use_nla = True

def play_set(label):
    """The rig, the cut-in camera and the hands as the set plays them, the file's layers on the rig's (label None: the bind pose)."""
    rig = bpy.data.objects['rig']
    by = lambda kind: {a.name: a for a in bpy.data.actions if str(a.get('yo3_motion', '')).startswith(kind)}
    play_layers(rig, label, dict(sets()).get(label, 1))
    if not label:
        for pb in rig.pose.bones: pb.matrix_basis.identity()
    cam, tgt = bpy.data.objects.get('REF_cutin_camera'), bpy.data.objects.get('REF_cutin_target')
    if cam:
        play(cam, by('camera').get('%s camera' % label)); play(tgt, by('target').get('%s target' % label)); play(cam.data, by('lens').get('%s lens' % label))
    # what the set shows and hides: first every object back to shown, then this set's keys on the objects of those names (a
    # frame of several meshes is several objects: NAME, NAME.001...)
    shows = by('show:')
    named = {}
    for ob in bpy.data.objects: named.setdefault(ob.name.split('.')[0], []).append(ob)
    for a in shows.values():
        name = a['yo3_motion'][5:]
        for ob in named.get(name, []) + named.get('REF_' + name, []):
            play(ob, None); ob.hide_viewport = ob.hide_render = False
    if label:
        for a in shows.values():
            name = a['yo3_motion'][5:]
            if a.name != '%s %s' % (label, name): continue
            own, refs = named.get(name, []), named.get('REF_' + name, [])
            for ob in own: play(ob, a)
            for ref in refs:
                if not own and not replaced(ref): play(ref, a)
                else: ref.hide_viewport = ref.hide_render = True        # the file's own hand stands in for the reference one
    frames = dict(sets()).get(label, 1)
    sc = bpy.context.scene
    sc.frame_start, sc.frame_end = 0, max(frames - 1, 0)
    return frames


# --- the views
def own_disk():
    col = bpy.data.collections.get('disk')
    return bool(col and any(o.type == 'MESH' for o in col.all_objects))

def replaced(ob):
    """A reference prop the file has its own of (the body's disk under a disk of the file's)."""
    return ob.get('yo3_prop') == 'disk' and own_disk()

def reference(visible):
    for ob in bpy.data.objects:
        if ob.get('yo3_prop'):                      # the body's disk and cards: shown as the game shows them
            if replaced(ob): ob.hide_viewport = ob.hide_render = True
            elif not (ob.animation_data and ob.animation_data.action): ob.hide_viewport = ob.hide_render = False
            continue
        if ob.name.startswith('REF_') and ob.type == 'MESH':
            if not (ob.animation_data and ob.animation_data.action): ob.hide_viewport = ob.hide_render = not visible
            elif not visible and bpy.data.objects.get(ob.name[4:]) is not None: ob.hide_viewport = ob.hide_render = True
    for n in ('REF_ground',):
        ob = bpy.data.objects.get(n)
        if ob: ob.hide_viewport = ob.hide_render = not visible

def viewports(game):
    """The 3D views: in a game view through the game's camera with Blender's helpers (bones, cameras, empties) out of the way,
    as the game shows it; in the Model view the helpers back."""
    for scr in bpy.data.screens:
        for a in scr.areas:
            if a.type != 'VIEW_3D': continue
            for sp in a.spaces:
                if sp.type != 'VIEW_3D': continue
                sp.overlay.show_overlays = not game
                if game and sp.region_3d: sp.region_3d.view_perspective = 'CAMERA'

def view(sc, kind, set_name=None, frame=None):
    """'MODEL', 'PICKER' or 'CUTIN' (with a set and a frame: an int, or a float under 1 for that much of its length)."""
    look(sc)
    viewports(kind != 'MODEL')
    if kind == 'MODEL':
        game_size(sc, False); play_set(None); reference(True)
        cam = bpy.data.objects.get('REF_picker_camera')
        if cam: sc.camera = cam
        sc.frame_set(0)
        return None, 0
    label = set_label(PICKER_SET if kind == 'PICKER' else (set_name or 'summon_00c'))
    if label is None: raise RuntimeError('this file has no game motion yet: task models:motion -- FILE.blend --npc NAME')
    game_size(sc, True)
    frames = play_set(label)
    reference(False)
    f = 0 if kind == 'PICKER' or frame is None else (round(frame * (frames - 1)) if isinstance(frame, float) and frame < 1 else int(frame))
    f = max(0, min(f, frames - 1))
    lower_camera(sc, label)
    cam = bpy.data.objects.get('REF_cutin_camera')
    if cam: sc.camera = cam
    sc.render.resolution_x, sc.render.resolution_y = 1024, 768
    sc.frame_set(f)
    return label, f

def face_material():
    col = bpy.data.collections.get('face')
    for ob in (col.all_objects if col else []):
        for sl in ob.material_slots:
            if base_image_node(sl.material): return sl.material
    return None

def face_picture(name):
    for im in bpy.data.images:
        m = FACE_IMAGE.match(im.name)
        if m and m.group(1) == name: return im
    return None

def neutral_name(m):
    """The name of face material `m`'s neutral picture: the one noted in 'yo3_neutral' while an expression is shown, else the one shown. A
    face repainted into a new picture left the note on the old one, and the export sent that (Dartz, 2026-12-22)."""
    node = base_image_node(m)
    if node is not None and node.image is not None and not FACE_IMAGE.match(node.image.name): m['yo3_neutral'] = node.image.name
    return m.get('yo3_neutral', '')

def expression(name):
    m = face_material()
    if m is None: return False
    node = base_image_node(m)
    neutral = neutral_name(m)
    im = bpy.data.images.get(neutral) if name == 'neutral' else face_picture(name)
    if im is None: return False
    # the picture taken off keeps a user, or Blender leaves it out of the next save (the neutral face lost to a smile shown)
    if node.image is not None: node.image.use_fake_user = True
    node.image = im; m.node_tree.nodes.active = node
    return True


# --- the shots the match check compares
def render_shots(out, shots, width, height):
    """Renders each shot ('46@0', 'summon_00c@0.5', '3@20') through its set's camera at the game's size; writes OUT/blender_N.png
    and OUT/shots.json (the set's index and the frame each resolved to, for the launcher's renderer)."""
    sc = bpy.context.scene
    os.makedirs(out, exist_ok=True)
    made = []
    shots = layered_shots(shots)
    for k, shot in enumerate(shots):
        name, _, at = shot.partition('@')
        at = float(at) if at else 0.0
        label, f = view(sc, 'CUTIN', name, at if at < 1 else int(at))
        sc.render.resolution_x, sc.render.resolution_y, sc.render.resolution_percentage = width, height, 100
        sc.render.film_transparent = False
        sc.render.image_settings.file_format = 'PNG'
        sc.render.filepath = os.path.join(out, 'blender_%d.png' % k)
        bpy.ops.render.render(write_still=True)
        made.append(dict(shot=shot, set=int(label.split(' ', 1)[0]), name=label.split(' ', 1)[1], frame=f))
    s, w = sizing(sc)
    head = dict(npc=sc.get('yo3_npc', ''), prefix=sc.get('yo3_prefix', ''), donor=int(sc.get('yo3_donor', 5)), scale=float(sc.get('yo3_scale') or 1.0),
                width=float(sc.get('yo3_width') or 1.0), background=[round(c * 255) for c in BACKGROUND], size=[width, height])
    with open(os.path.join(out, 'shots.json'), 'w') as fh: json.dump(dict(head, shots=made), fh, indent=1)
    return made


def layered_shots(shots):
    """`shots` with `layers` replaced by shots of the sets the file's layers change: a third and the middle of each set with a layer
    of its own, and with a loop (`all`) a third of the picker's idle and the middle of the first summon. (Not the summons' last
    quarter: the summoned card fills the frame there, its face in the game and the reference card's back in Blender.)"""
    if 'layers' not in shots: return shots
    out = [s for s in shots if s != 'layers']
    for l, n in sets():
        if set_layer(l) is not None: out += ['%s@0.3' % l.split(' ', 1)[1], '%s@0.5' % l.split(' ', 1)[1]]
    if loop_layer() is not None: out += ['%d@0.33' % PICKER_SET, 'summon_00@0.5']
    seen, kept = set(), []
    for s in out:
        name, _, at = s.partition('@')
        k = (set_label(name) or name, at)
        if k not in seen: seen.add(k); kept.append(s)
    return kept


# --- the panel
def _apply(self, context):
    sc = context.scene
    try:
        view(sc, sc.yo3_view, sc.yo3_set or None, 0)
        expression(sc.yo3_expression)
    except RuntimeError as e:
        sc.yo3_status = str(e)

def _set_items(self, context):
    return [(l.split(' ', 1)[1], l, '') for l, n in sets()] or [('', 'no motion in this file', '')]

def _expression(self, context):
    if not expression(context.scene.yo3_expression): context.scene.yo3_status = 'no %s picture in the file' % context.scene.yo3_expression

_jobs = {}

def _launch(kind, args, sc):
    log = os.path.join(bpy.app.tempdir or '/tmp', 'yo3_%s.log' % kind)
    fh = open(log, 'w')
    _jobs[kind] = (subprocess.Popen(args, cwd=ROOT, stdout=fh, stderr=subprocess.STDOUT, text=True), log, fh)
    sc.yo3_status = '%s: running' % kind
    def poll():
        p, log, fh = _jobs[kind]
        if p.poll() is None: return 1.0
        fh.close()
        text = open(log).read()
        t = bpy.data.texts.get('YO3 %s' % kind) or bpy.data.texts.new('YO3 %s' % kind)
        t.clear(); t.write(text)
        last = [l for l in text.splitlines() if l.strip()]
        bpy.context.scene.yo3_status = '%s: %s (Text editor: "YO3 %s")' % (kind, 'done' if p.returncode == 0 else 'FAILED', kind)
        sheet = next((l.split(':', 1)[1].strip() for l in last if l.startswith('match sheet:')), None)
        if sheet and os.path.isfile(sheet):
            im = bpy.data.images.get('YO3 match') or bpy.data.images.load(sheet); im.filepath = sheet; im.reload(); im.name = 'YO3 match'
        return None
    bpy.app.timers.register(poll, first_interval=1.0)

class YO3_OT_check(bpy.types.Operator):
    bl_idname = 'yo3.check'; bl_label = 'Check'; bl_description = "The character file's rules (what the export will do)"
    def execute(self, context):
        import io, contextlib, runpy
        buf = io.StringIO()
        old = sys.argv; sys.argv = ['blender', '--']
        try:
            with contextlib.redirect_stdout(buf): runpy.run_path(os.path.join(HERE, 'charfile.blender.py'), run_name='__main__')
        finally: sys.argv = old
        text = buf.getvalue()
        t = bpy.data.texts.get('YO3 check') or bpy.data.texts.new('YO3 check'); t.clear(); t.write(text)
        line = next((l for l in reversed(text.splitlines()) if 'FAIL,' in l), 'see the text "YO3 check"')
        context.scene.yo3_status = 'check: ' + line.strip()
        self.report({'ERROR' if re.search(r'[1-9]\d* FAIL', line) else 'INFO'}, line.strip())
        return {'FINISHED'}

class YO3_OT_export(bpy.types.Operator):
    bl_idname = 'yo3.export'; bl_label = 'Export to game'; bl_description = 'Save, then make the character in the game (task models:character): check, export, install, and the match check'
    def execute(self, context):
        if not bpy.data.filepath: self.report({'ERROR'}, 'save the file first'); return {'CANCELLED'}
        save_file()
        _launch('export', [sys_python(), os.path.join(HERE, 'character.py'), bpy.data.filepath], context.scene)
        return {'FINISHED'}

class YO3_OT_match(bpy.types.Operator):
    bl_idname = 'yo3.match'; bl_label = 'Compare with game'; bl_description = "Save, then render the same shots here and with the launcher's renderer and show the difference (task models:match)"
    def execute(self, context):
        if not bpy.data.filepath: self.report({'ERROR'}, 'save the file first'); return {'CANCELLED'}
        save_file()
        _launch('match', [sys_python(), os.path.join(HERE, 'match.py'), bpy.data.filepath], context.scene)
        return {'FINISHED'}

def _current_label(sc):
    return set_label(PICKER_SET if sc.yo3_view == 'PICKER' else (sc.yo3_set or 'summon_00c'))

def _pose_overlays(on):
    """Bones shown over the game view while posing a layer (the game view hides Blender's helpers): thin sticks drawn in front of
    the figure, so they don't hide it; Done puts the rig's own display back."""
    for scr in bpy.data.screens:
        for a in scr.areas:
            for sp in a.spaces:
                if sp.type == 'VIEW_3D': sp.overlay.show_overlays = on
    rig = bpy.data.objects.get('rig')
    if rig is None: return
    if on and 'yo3_display' not in rig:
        rig['yo3_display'] = '%s %d' % (rig.data.display_type, int(rig.show_in_front))
        rig.data.display_type = 'STICK'; rig.show_in_front = True
    elif not on and 'yo3_display' in rig:
        kind, front = str(rig['yo3_display']).split()
        rig.data.display_type, rig.show_in_front = kind, front == '1'
        del rig['yo3_display']

class YO3_OT_layer(bpy.types.Operator):
    bl_idname = 'yo3.layer'; bl_label = 'Edit motion'
    bl_description = ("Pose the rig on top of the game's motion in this set (or in every set, the loop `all`): select bones, turn them "
                      'and key them (I). Your keys are a layer: the game plays the game\'s motion with your change on it')
    target: bpy.props.EnumProperty(items=[('SET', 'This set', 'a layer for the set shown'), ('ALL', 'Every set', 'the loop `all`, over every set')])
    def execute(self, context):
        sc = context.scene
        if sc.yo3_view == 'MODEL': self.report({'ERROR'}, 'pick the Picker or a Cut-in first: a layer goes on a set'); return {'CANCELLED'}
        label = _current_label(sc)
        if label is None: self.report({'ERROR'}, 'this file has no game motion yet: task models:motion -- FILE.blend --npc NAME'); return {'CANCELLED'}
        rig = bpy.data.objects['rig']
        if self.target == 'ALL':
            sc['yo3_edit'] = ALL
            act = loop_layer() or bpy.data.actions.new(ALL)
        else:
            sc['yo3_edit'] = ''
            act = set_layer(label) or bpy.data.actions.new(label.split(' ', 1)[1])
        act.use_fake_user = True
        slot_for(rig, act)
        for pb in rig.pose.bones: pb.rotation_mode = 'QUATERNION'
        f = sc.frame_current
        play_layers(rig, label, dict(sets()).get(label, 1)); sc.frame_set(f)
        if context.object and context.object.mode != 'OBJECT': bpy.ops.object.mode_set(mode='OBJECT')
        for o in context.view_layer.objects: o.select_set(o == rig)
        context.view_layer.objects.active = rig
        bpy.ops.object.mode_set(mode='POSE')
        _pose_overlays(True)
        sc.yo3_status = 'layer %s: pose bones and key them (I) on top of the game\'s motion; Done when finished' % act.name
        return {'FINISHED'}

class YO3_OT_layer_done(bpy.types.Operator):
    bl_idname = 'yo3.layer_done'; bl_label = 'Done'; bl_description = 'Back to the game view as the game shows it (bones hidden)'
    def execute(self, context):
        sc = context.scene
        if context.object and context.object.mode != 'OBJECT': bpy.ops.object.mode_set(mode='OBJECT')
        sc['yo3_edit'] = ''
        _pose_overlays(False)
        if sc.yo3_view == 'MODEL': viewports(False)
        f = sc.frame_current
        view(sc, sc.yo3_view, sc.yo3_set or None, 0); sc.frame_set(f)
        sc.yo3_status = ''
        return {'FINISHED'}

def save_file():
    """Painted pictures into the file (a packed picture painted on is not saved by Save alone), then the file."""
    for im in bpy.data.images:
        if im.is_dirty and im.source in ('FILE', 'GENERATED'): im.pack()
    bpy.ops.wm.save_mainfile()

def sys_python():
    for p in ('/usr/bin/python3', '/usr/local/bin/python3'):
        if os.path.exists(p): return p
    return 'python3'

class YO3_OT_paint(bpy.types.Operator):
    bl_idname = 'yo3.paint'; bl_label = 'Paint face'
    bl_description = ("The face picture of the expression chosen, flat in an image editor beside the 3D view, with the mesh's UV lines "
                      'over it: paint on either, every stroke shows on the model as the game will show it')
    def execute(self, context):
        sc = context.scene
        m = face_material(); node = base_image_node(m) if m else None
        face = next((o for o in (bpy.data.collections['face'].all_objects if 'face' in bpy.data.collections else []) if o.type == 'MESH'), None)
        if node is None or face is None or node.image is None: self.report({'ERROR'}, 'no face with a picture in the `face` collection'); return {'CANCELLED'}
        expression(sc.yo3_expression); im = node.image
        if context.object and context.object.mode != 'OBJECT': bpy.ops.object.mode_set(mode='OBJECT')
        for o in context.view_layer.objects: o.select_set(o == face)
        context.view_layer.objects.active = face
        bpy.ops.object.mode_set(mode='TEXTURE_PAINT')
        ip = sc.tool_settings.image_paint; ip.mode = 'IMAGE'; ip.canvas = im
        # an image editor beside the 3D view (or the one already open), painting on the same picture
        screen = context.window.screen
        ed = next((a for a in screen.areas if a.type == 'IMAGE_EDITOR'), None)
        if ed is None:
            v3d = max((a for a in screen.areas if a.type == 'VIEW_3D'), key=lambda a: a.width * a.height, default=None)
            if v3d is None: self.report({'ERROR'}, 'no 3D view to open the painter beside'); return {'CANCELLED'}
            before = set(screen.areas)
            with context.temp_override(area=v3d, region=next(r for r in v3d.regions if r.type == 'WINDOW')):
                bpy.ops.screen.area_split(direction='VERTICAL', factor=0.5)
            ed = next(a for a in screen.areas if a not in before)
            ed.type = 'IMAGE_EDITOR'
        sp = ed.spaces.active; sp.image = im
        if hasattr(sp, 'ui_mode'): sp.ui_mode = 'PAINT'
        elif hasattr(sp, 'mode'): sp.mode = 'PAINT'
        if hasattr(sp, 'uv_editor') and hasattr(sp.uv_editor, 'show_texpaint'): sp.uv_editor.show_texpaint = True
        sc.yo3_status = 'painting %s: Export saves it into the file (Tab or the mode menu leaves painting)' % im.name
        return {'FINISHED'}

class YO3_PT_game(bpy.types.Panel):
    bl_space_type = 'VIEW_3D'; bl_region_type = 'UI'; bl_category = 'YO3'; bl_label = 'Game view'
    def draw(self, context):
        sc = context.scene; L = self.layout
        L.label(text='%s  (scale %.2f, width %.2f)' % (sc.get('yo3_npc') or 'no yo3_npc', *(float(sc.get(k) or 1) for k in ('yo3_scale', 'yo3_width'))))
        L.prop(sc, 'yo3_view', expand=True)
        if sc.yo3_view == 'CUTIN':
            L.prop(sc, 'yo3_set', text='Set')
            L.prop(sc, 'frame_current', text='Frame')
            L.label(text='Space plays it; Numpad 0 looks through the camera')
        if sc.yo3_view != 'MODEL':
            label = _current_label(sc)
            own = loop_layer() if sc.get('yo3_edit') == ALL else set_layer(label)
            box = L.box()
            box.label(text='Motion: %s' % ('the game\'s + your layer `%s`' % own.name if own else 'the game\'s'), icon='ARMATURE_DATA')
            if loop_layer() is not None and sc.get('yo3_edit') != ALL: box.label(text='and your loop `all` on every set')
            row = box.row(align=True)
            row.operator('yo3.layer', text='Edit this set').target = 'SET'
            row.operator('yo3.layer', text='Edit every set').target = 'ALL'
            if context.object and context.object.mode == 'POSE': box.operator('yo3.layer_done', icon='CHECKMARK')
        row = L.row(align=True); row.prop(sc, 'yo3_expression', text='Face'); row.operator('yo3.paint', text='', icon='BRUSH_DATA')
        col = L.column(align=True)
        col.operator('yo3.check', icon='CHECKMARK')
        col.operator('yo3.match', icon='IMAGE_DATA')
        col.operator('yo3.export', icon='EXPORT')
        if sc.yo3_status: L.label(text=sc.yo3_status)

CLASSES = (YO3_OT_check, YO3_OT_export, YO3_OT_match, YO3_OT_paint, YO3_OT_layer, YO3_OT_layer_done, YO3_PT_game)

def register():
    unregister()
    S = bpy.types.Scene
    S.yo3_view = bpy.props.EnumProperty(name='View', items=[('MODEL', 'Model', 'the bind pose at the rig\'s own size, references shown'),
        ('PICKER', 'Picker', 'set 46 through its camera, at the game\'s size: the NPC picker and the talk'),
        ('CUTIN', 'Cut-in', 'any set through its own camera, at the game\'s size')], default='MODEL', update=_apply)
    S.yo3_set = bpy.props.EnumProperty(name='Set', items=_set_items, update=_apply)
    S.yo3_expression = bpy.props.EnumProperty(name='Face', items=[(e, e.capitalize(), '') for e in EXPRESSIONS], default='neutral', update=_expression)
    S.yo3_status = bpy.props.StringProperty(name='Status', default='')
    for c in CLASSES: bpy.utils.register_class(c)
    for event, f in SAVE_HANDLERS:      # every save writes the file as designed, whatever the view shows
        if hasattr(bpy.app.handlers, event): getattr(bpy.app.handlers, event).append(f)

def unregister():
    for c in reversed(CLASSES):
        if getattr(c, 'is_registered', False): bpy.utils.unregister_class(c)
    for k in ('yo3_view', 'yo3_set', 'yo3_expression', 'yo3_status'):
        if hasattr(bpy.types.Scene, k): delattr(bpy.types.Scene, k)
    for event, f in SAVE_HANDLERS:      # by name: an earlier load's of this module too (the loader reloads it)
        for h in list(getattr(bpy.app.handlers, event, [])):
            if getattr(h, '__name__', None) == f.__name__: getattr(bpy.app.handlers, event).remove(h)


LOADER = '''# The YO3 game view (docs/3d/game-view.md, "The game view"): 3D view > sidebar > YO3. Registered when the file opens
# with Python scripts allowed, or by Text > Run Script. It runs the repository's tools/models/gameview.py.
import os, sys
TOOLS = os.environ.get("YO3_MODELS_TOOLS", %r)
if TOOLS not in sys.path: sys.path.insert(0, TOOLS)
import importlib, gameview
importlib.reload(gameview); gameview.register()
'''


def main():
    argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
    if '--shots' in argv:
        out = argv[argv.index('--shots') + 1]
        shots = argv[argv.index('--list') + 1].split(',') if '--list' in argv else ['46@0']
        w, h = (int(v) for v in (argv[argv.index('--size') + 1] if '--size' in argv else '480x360').split('x'))
        for m in render_shots(out, shots, w, h): print('shot', json.dumps(m))
        return
    register()
    sc = bpy.context.scene
    camera_space(); look(sc)
    # the body's disk and cards, as the game puts them in the figure's hands (a file made before they came with it)
    rig = bpy.data.objects.get('rig')
    if rig is not None and not any(o.get('yo3_prop') for o in bpy.data.objects):
        try:
            import gameimport
            n = gameimport.bring_props(int(sc.get('yo3_donor', 5)), gameimport.GAME_DIR, rig)
            print('YO3: the body\'s disk and cards added as references: %d' % len(n))
        except Exception as e:
            print('YO3: the body\'s disk and cards could not be added (%s): set YO3_GAME_DIR' % e)
    # a loader in the file, so the panel comes back each time it is opened (with Python scripts allowed: Preferences > Save &
    # Load > Auto Run Python Scripts; else Text editor > yo3_game_view.py > Run Script, or `task models:open`)
    t = bpy.data.texts.get('yo3_game_view.py') or bpy.data.texts.new('yo3_game_view.py')
    t.clear(); t.write(LOADER % HERE); t.use_module = True; t.use_fake_user = True
    if '--save' in argv:
        bpy.ops.wm.save_mainfile(); print('saved', bpy.data.filepath)
    if not bpy.app.background: print('YO3: the game view is on (3D view > sidebar > YO3)')


if __name__ == '__main__':
    main()
