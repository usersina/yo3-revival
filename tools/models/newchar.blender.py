"""Fills a copy of the starter as a character file (tools/models/new-character.py runs it; docs/designer-guide.md, "Start a
character"): the scene properties, and the pieces to start from, either the doll or an earlier model.

    blender --background CHARACTER.blend --python tools/models/newchar.blender.py -- --npc NAME --prefix P --donor N
            [--scale S] [--width W] [--from OLD.blend] --save

Without `--from`: the doll (crates/yo3-data/assets/parts/doll.mdl, ours): its body in `outfit` and its six janken hands in
`hands`, a figure that passes every rule and moves as the game moves it, to model over and replace piece by piece.
With `--from OLD.blend` (a file on the same rig): the meshes of its part collections, with their materials and pictures, the
face's expression pictures (images named face_smile...), moved onto this file's `rig`; the old file's own rig is dropped."""
import os, sys
import bpy
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import charspec, partimport

argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
def arg(name, default=None):
    return argv[argv.index(name) + 1] if name in argv else default


def bring(path, rig):
    """The meshes of `path`'s part collections, onto `rig`; returns their names."""
    with bpy.data.libraries.load(path, link=False) as (src, dst):
        dst.collections = [c for c in src.collections if c in charspec.COLLECTIONS]
        dst.images = [i for i in src.images if charspec.EXPRESSION_IMAGE.match(i)]
    brought = []
    for col in dst.collections:
        if col is None: continue
        into = partimport.collection(col.name.split('.')[0])
        for o in list(col.all_objects):
            if o.type != 'MESH' or o.name.startswith('REF_'): continue
            into.objects.link(o)
            o.parent = rig
            for m in o.modifiers:
                if m.type == 'ARMATURE': m.object = rig
            if not any(m.type == 'ARMATURE' for m in o.modifiers): o.modifiers.new('rig', 'ARMATURE').object = rig
            brought.append(o.name)
        bpy.data.collections.remove(col)
    for im in dst.images:
        if im is not None:
            im.use_fake_user = True
            if not im.packed_file: im.pack()
    for o in [o for o in bpy.data.objects if o.type == 'ARMATURE' and o.name != rig.name]:
        bpy.data.objects.remove(o)                        # the old file's rig came along with its meshes' parents
    for o in [o for o in bpy.data.objects if o.users == 0]: bpy.data.objects.remove(o)
    return brought


def main():
    if '-h' in argv or '--help' in argv or not arg('--npc'):
        print(__doc__); return
    sc = bpy.context.scene
    sc['yo3_npc'] = arg('--npc'); sc['yo3_prefix'] = arg('--prefix'); sc['yo3_donor'] = int(arg('--donor', 5))
    for k in ('scale', 'width'):
        if arg('--' + k): sc['yo3_' + k] = float(arg('--' + k))
    rig = bpy.data.objects['rig']
    if arg('--from'):
        names = bring(os.path.abspath(arg('--from')), rig)
        print('new: from %s: %s' % (arg('--from'), ', '.join(sorted(names))))
    else:
        body = partimport.import_part('doll', 'outfit', rig, keep=lambda frame: frame not in charspec.HANDS)
        hands = partimport.import_part('doll', 'hands', rig, keep=lambda frame: frame in charspec.HANDS)
        for m in {s.material for o in hands for s in o.material_slots if s.material}:
            if not m.name.startswith(charspec.MATERIAL['hands']): m.name = 'body_' + m.name   # the game's kind by its prefix
        print('new: the doll: %s in outfit, %d janken hands in hands' % (', '.join(o.name for o in body), len(hands)))
    if '--save' in argv:
        bpy.ops.wm.save_mainfile()
        print('saved', bpy.data.filepath)


main()
