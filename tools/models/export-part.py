#!/usr/bin/env python3
"""Exports a part from the designer's starter file (or any file on the rig) as a .glb the converter takes: the `rig` armature and
the meshes of one collection, with skinning, PNG images, +Y up, and none of the REF_* objects.

    blender --background FILE.blend --python tools/models/export-part.py -- --collection hair --out hair.glb
    task models:export -- FILE.blend --collection hair --out hair.glb
    (inside Blender: Text editor > Run Script exports every non-empty part collection to <collection>.glb beside the file)

Stops with a plain message when a mesh is not weighted to the rig (no Armature modifier, no vertex groups), has no UV map or no
material with an image, so a mistake shows here and not as a missing part in the game. `--collection` may be given more than
once to export several collections into one file."""
import os, sys
from contextlib import contextmanager


@contextmanager
def as_designed(rig):
    """The file as designed while the part is written (gameview.designed: the rig at its own size in its bind pose, each face's
    neutral picture), whatever view it was saved in: one saved in the Picker view made Dartz twice as tall in the game. Run from
    a file's own text without the repository's tools, at least the view's height comes off the rig."""
    try:
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        from gameview import designed
    except ImportError:
        s = tuple(rig.scale); rig.scale = (1.0, 1.0, 1.0)
        try: yield
        finally: rig.scale = s
        return
    with designed(): yield

@contextmanager
def own_actions_only():
    """The file's own actions exported, never the game's motion in it (actions marked `yo3_motion`: the 53 sets, their cameras
    and the hands' showing): it is made from the player's game files, no part carries it, and sampling it was most of an export's
    time. Through the glTF exporter's action filter (the scene's `gltf_action_filter`, which its UI fills)."""
    import bpy
    S = bpy.types.Scene
    try:
        import io_scene_gltf2
        made = not hasattr(S, 'gltf_action_filter')
        if made:
            S.gltf_action_filter = bpy.props.CollectionProperty(type=io_scene_gltf2.GLTF2_filter_action)
            S.gltf_action_filter_active = bpy.props.IntProperty()
    except (ImportError, AttributeError):
        yield; return
    items = bpy.data.scenes[0].gltf_action_filter
    items.clear()
    for a in bpy.data.actions:
        it = items.add(); it.action = a; it.keep = not a.get('yo3_motion')
    try: yield
    finally:
        items.clear()
        if made: del S.gltf_action_filter; del S.gltf_action_filter_active

KINDS = ('hair', 'outfit', 'cape', 'accessory', 'disk')


def problems(bpy, objs, rig):
    out = []
    for ob in objs:
        if not any(m.type == 'ARMATURE' and m.object == rig for m in ob.modifiers):
            out.append('%s: no Armature modifier on the rig (Add Modifier > Deform > Armature, object `rig`)' % ob.name)
        if not ob.vertex_groups:
            out.append('%s: no vertex groups (Weights > Assign Automatic from Bones)' % ob.name)
        if not ob.data.uv_layers:
            out.append('%s: no UV map (Mesh > UV Unwrap)' % ob.name)
        imgs = [n.image for m in ob.data.materials if m and m.node_tree for n in m.node_tree.nodes if n.type == 'TEX_IMAGE' and n.image]
        if not imgs:
            out.append('%s: no material with an Image Texture into Base Color (the starter has hair_main, body_main... to copy)' % ob.name)
    return out


def export(collections, out):
    import bpy
    rig = bpy.data.objects.get('rig')
    if rig is None: sys.exit('no object called `rig`: start from the starter file (task models:starter)')
    objs = []
    for name in collections:
        c = bpy.data.collections.get(name)
        if c is None: sys.exit('no collection %r (the starter has %s)' % (name, ', '.join(KINDS)))
        objs += [o for o in c.all_objects if o.type == 'MESH' and not o.name.startswith('REF_')]
    if not objs: sys.exit('nothing to export: no mesh in %s' % ', '.join(collections))
    bad = problems(bpy, objs, rig)
    if bad: sys.exit('not exported:\n  ' + '\n  '.join(bad))
    if bpy.context.object and bpy.context.object.mode != 'OBJECT': bpy.ops.object.mode_set(mode='OBJECT')
    # the exporter takes a rig's actions only when it has animation data: a file whose rig never played one exported none
    if rig.animation_data is None: rig.animation_data_create()
    with as_designed(rig), own_actions_only():          # first: a piece the view hid can't be selected, and an unselected piece isn't written
        for ob in bpy.data.objects: ob.select_set(False)
        for ob in objs + [rig]:
            ob.hide_set(False); ob.select_set(True)
        bpy.context.view_layer.objects.active = rig
        bpy.ops.export_scene.gltf(filepath=out, export_format='GLB', export_yup=True, export_skins=True, use_selection=True,
                                  export_image_format='AUTO', export_apply=False, export_animations=True, export_animation_mode='ACTIONS')
    print('wrote', out, '(%d meshes: %s)' % (len(objs), ', '.join(o.name for o in objs)))


def main():
    import bpy
    a = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
    if '-h' in a or '--help' in a:
        print(__doc__); return
    cols, out, i = [], None, 0
    while i < len(a):
        if a[i] == '--collection': cols.append(a[i + 1]); i += 2
        elif a[i] == '--out': out = a[i + 1]; i += 2
        else: sys.exit('unknown option ' + a[i])
    if cols:
        export(cols, os.path.abspath(out or cols[0] + '.glb'))
        return
    # inside Blender, no arguments: each non-empty part collection beside the .blend file
    base = bpy.path.abspath('//') or os.getcwd()
    done = 0
    for k in KINDS:
        c = bpy.data.collections.get(k)
        if c and any(o.type == 'MESH' for o in c.all_objects):
            export([k], os.path.join(base, k + '.glb')); done += 1
    if not done: print('no mesh in any of the collections: %s' % ', '.join(KINDS))


main()
