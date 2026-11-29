"""The game's own model of one of its 25 characters, imported into a copy of that body's starter so it can be studied in Blender:
every mesh with its game texture and skin weights on the file's `rig`, named as the game names it. tools/models/game-model.py
runs it (`task models:game`); docs/designer-guide.md, "Study the game's own characters".

    blender --background npNNN.blend --python tools/models/gamemodel.blender.py -- --body N [--game-dir DIR] --save

The meshes go in the collection `game`: the head, hair, eyes, mouth and body as the game splits them (a mesh named for its mesh,
`face`, `hair`, `eyes`, `kuchi`...), and the props by the frame the animations show and hide them by (the janken hands
`opt11_goo_L`..., the cards, the disk), so `yo3_motion.py` plays them as the game does. The starter's reference body, face and
hands (`REF_body`, `REF_face`, `REF_opt...`) are removed: the whole model is here instead. Konami's data: the file stays in
logs/ and is never committed or shared."""
import importlib.util, os, sys
import bpy
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, '..', 're')]
import partimport, yo3mdl

argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
def arg(name, default=None):
    return argv[argv.index(name) + 1] if name in argv else default


def main():
    if '-h' in argv or '--help' in argv or arg('--body') is None:
        print(__doc__); return
    body = int(arg('--body'))
    game = arg('--game-dir', os.path.expanduser('~/.wine/drive_c/Program Files (x86)/Konami/Yu-Gi-Oh! ONLINE 3'))
    spec = importlib.util.spec_from_file_location('export_rig', os.path.join(HERE, 'export-rig.py'))
    ex = importlib.util.module_from_spec(spec); spec.loader.exec_module(ex)
    path = 'data/model/np%03d.mdl' % body
    model = yo3mdl.parse(ex.read_game(game, path))
    # its textures, read from the archives in one pass
    wanted = set()
    def textures(nd):
        for t, v in nd.get('items', []):
            if t == 10: textures(v)
    for t, v in model:
        if t == 2 and v[1]['textures']: wanted.add(v[1]['textures'][0].decode().rsplit('\\', 1)[-1])
    files = ex.game_files(game, lambda n: n.startswith('data/model/') and n.rsplit('/', 1)[-1] in wanted)
    by_name = {n.rsplit('/', 1)[-1]: b for n, b in files.items()}
    for name in [n for n in bpy.data.objects.keys() if n in ('REF_body', 'REF_face', 'REF_head') or n.startswith('REF_opt')]:
        bpy.data.objects.remove(bpy.data.objects[name])
    rig = bpy.data.objects['rig']
    def name_of(hand, frame, mesh):
        if hand or frame.startswith(('opt', 'duel_disc', 'disk', 'disc')): return frame
        return mesh[:-5] if mesh.endswith('Shape') else mesh
    made = partimport.import_model(model, by_name.get, 'game', rig, name_of=name_of)
    bpy.context.scene['yo3_game_body'] = body
    print('game: np%03d: %d meshes (%s), %d textures' % (body, len(made), ', '.join(sorted(o.name for o in made)), len(by_name)))
    if '--save' in argv:
        bpy.ops.wm.save_mainfile()
        print('saved', bpy.data.filepath)


main()
