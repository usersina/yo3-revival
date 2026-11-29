"""The game's own models into a character file (Blender): a whole character sorted into the part collections
(`task models:new -- --game N`), and the body's duel disk and cards as references that the game view shows as the game puts
them in a figure's hands (every new file, and `task models:open` for an older one). Library: newchar.blender.py and
gameview.py use it."""
import os, sys
import bpy
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import charspec, partimport

GAME_DIR = os.environ.get('YO3_GAME_DIR') or os.path.expanduser('~/.wine/drive_c/Program Files (x86)/Konami/Yu-Gi-Oh! ONLINE 3')
CARD_FRAMES = ('tefuda', 'common_side', 'main_side', 'card')
DISK_FRAMES = ('opt00_disk', 'duel_disc', 'disk', 'ddisk')
PREFIX = {'outfit': 'body', 'hair': 'hair', 'hands': 'body', 'disk': 'ddisk', 'face': 'flesh'}


def load(body, game):
    """(parsed model, its pictures by file name, the head's joint names) of the game's body `body`."""
    import importlib.util
    sys.path.insert(0, os.path.join(HERE, '..', 're'))
    import yo3mdl
    spec = importlib.util.spec_from_file_location('export_rig', os.path.join(HERE, 'export-rig.py'))
    ex = importlib.util.module_from_spec(spec); spec.loader.exec_module(ex)
    model = yo3mdl.parse(ex.read_game(game, 'data/model/np%03d.mdl' % body))
    wanted = {v[1]['textures'][0].decode().rsplit('\\', 1)[-1] for t, v in model if t == 2 and v[1]['textures']}
    files = ex.game_files(game, lambda n: n.startswith('data/model/') and n.rsplit('/', 1)[-1] in wanted)
    head = set()
    def walk(nd, inside):
        here = inside or nd['name'] in (b'neck_face', b'face')
        if here: head.add(nd['name'].decode())
        for t, c in nd['items']:
            if t == 10: walk(c, here)
    skel = ex.skeleton_root(model)
    if skel is not None: walk(skel, False)
    return model, {n.rsplit('/', 1)[-1]: b for n, b in files.items()}, head


def name_of(hand, frame, mesh):
    if hand or frame.startswith('opt') or frame.startswith(DISK_FRAMES): return hand or frame
    return mesh[:-5] if mesh.endswith('Shape') else mesh


def is_card(name): return any(c in name for c in CARD_FRAMES)


def prop_kind(name):
    """'disk' for a piece of the body's duel disk (its frame and what is in it: the deck card, the cards drawn from the disk;
    the game takes them all away when a figure wears a disk of its own, figure::remove_disk), else 'card' (the hand's)."""
    base = name[4:] if name.startswith('REF_') else name
    return 'disk' if base.startswith(DISK_FRAMES) or '_DD' in base else 'card'
def is_disk(o): return o.name.split('.')[0].startswith(DISK_FRAMES) or bool(o.vertex_groups) and all(g.name.startswith(('disc_', 'disk_')) for g in o.vertex_groups)


def as_reference(o, prop):
    """A prop of the game's as a reference: REF_ and its frame's name (the sets' show and hide keys find it), never exported."""
    for c in list(o.users_collection): c.objects.unlink(o)
    o.name = 'REF_' + o.name.split('.')[0]; o.hide_select = True; o['yo3_prop'] = prop
    partimport.collection('reference').objects.link(o)


def bring_props(body, game, rig):
    """The body's duel disk and cards as references, as the game puts them in a figure's hands: the game view shows them (the
    disk only while the file has no disk of its own), the export leaves them out. Once: a file that has them keeps them."""
    if any(o.get('yo3_prop') for o in bpy.data.objects): return []
    model, pictures, _ = load(body, game)
    made = partimport.import_model(model, pictures.get, 'yo3_game_import', rig, name_of=name_of,
                                   keep=lambda hand, frame, mesh: not hand and (is_card(frame) or frame.startswith(DISK_FRAMES)))
    for o in made: as_reference(o, prop_kind(o.name))
    imp = bpy.data.collections.get('yo3_game_import')
    if imp: bpy.data.collections.remove(imp)
    return [o.name for o in made]


def bring_game(body, game, rig):
    """The game's own model of body `body`, sorted into the part collections (see the docstring); returns {kind: [names]}."""
    model, by_name, head = load(body, game)
    made = partimport.import_model(model, by_name.get, 'yo3_game_import', rig, name_of=name_of)
    def head_share(o):
        """How much of the mesh's weight is on the head's joints (and the hair's)."""
        names = {g.index: g.name for g in o.vertex_groups}
        on = total = 0.0
        for v in o.data.vertices:
            for g in v.groups:
                total += g.weight
                if names.get(g.group, '') in head or names.get(g.group, '').startswith(('hair', 'kami')): on += g.weight
        return on / total if total else 0.0
    sorted_ = {}
    for o in made:
        groups = {g.name for g in o.vertex_groups}
        n = o.name.split('.')[0]
        if n in charspec.HANDS: kind = 'hands'
        elif is_card(n): kind = 'cards'
        elif is_disk(o): kind = 'disk'
        elif groups and head_share(o) > 0.5:
            kind = 'hair' if (any(g.startswith(('hair', 'kami')) for g in groups) and not groups & set(charspec.FACE_DETAIL)) or n.startswith(('hair', 'kami')) else 'face'
        else: kind = 'outfit'
        sorted_.setdefault(kind, []).append(o)
    for o in made:
        for c in list(o.users_collection): c.objects.unlink(o)
    for o in sorted_.pop('cards', []): as_reference(o, prop_kind(o.name))   # the cards: shown and hidden as the sets do
    copies = {}
    for kind, objs in sorted_.items():
        col = partimport.collection(kind)
        for o in objs:
            col.objects.link(o); o['yo3_game'] = 'np%03d' % body
            for sl in o.material_slots:
                m = sl.material
                if m is None or m.name.lower().startswith(charspec.MATERIAL[kind]): continue
                key = (kind, m.name)
                if key not in copies:
                    copies[key] = m.copy(); copies[key].name = '%s_%s' % (PREFIX[kind], m.name)
                sl.material = copies[key]
    # one face mesh: the game splits it (face, eyes, mouth, teeth); its eyes and lids move on the face joints, so it is rigged
    faces = sorted_.get('face', [])
    if len(faces) > 1:
        for o in bpy.context.view_layer.objects: o.select_set(o in faces)
        bpy.context.view_layer.objects.active = next((o for o in faces if o.name.startswith('face')), faces[0])
        bpy.ops.object.join()
        faces = [bpy.context.view_layer.objects.active]; sorted_['face'] = faces
    for o in faces:
        o.name = 'face'
        if {g.name for g in o.vertex_groups} & set(charspec.FACE_DETAIL): o[charspec.RIGGED_FACE] = 'rigged'
    imp = bpy.data.collections.get('yo3_game_import')
    if imp: bpy.data.collections.remove(imp)
    return {k: [o.name for o in v] for k, v in sorted_.items()}


