#!/usr/bin/env python3
"""Puts a designer's .glb into the game's data in one command: the converted part into crates/yo3-data/assets/parts, and
either an NPC's figure or a player item pointed at it, then `engine/added-cards.json` made again.

    python3 tools/models/install.py PART.glb --npc NAME [--slot hair|outfit|cape|accessory|disk|face] [--mode replace|add]
                                    [--name PARTNAME] [--tint RRGGBB] [--scale S] [--donor N] [--force] [--dry-run]
    python3 tools/models/install.py PART.glb --item hair|clothes|disk --item-name "Azure Fringe" [--kind 1|2] [--sub 0|1]
                                    [--id N] [--style N] [--text-id N] [--name PARTNAME] [--force] [--dry-run]
    task models:install -- PART.glb --npc Dartz

**--npc NAME**: checks the file (tools/models/part_check.py: a FAIL stops it unless `--force`), converts it to
`assets/parts/PARTNAME.mdl` and its `.png` (PARTNAME: `--name`, else the file's name, lowercase letters, digits and `_`, up
to 16), puts `own:PARTNAME` into the character's `figure` in its file under `engine/added/npcs/custom/` in place of the part of the same kind
(`--slot` to say which; `--mode add` keeps the old one) and runs tools/engine/added-cards.py. Installing the same name again
only refreshes the files. A face (`--slot face`, or a part with `flesh`/`eye` materials) is named `NAME_face` and replaces the figure's
face; the expression textures `NAME_face_smile.png`, `_angry`, `_shocked`, `_closed` beside the .glb are written beside the part
(yo3_data::figure::own_expression). An accessory or glasses part is added (`--mode add`) when the figure already wears one you want to keep. The change to the NPC's file is that one line.

**--item hair|clothes|disk**: the same conversion, written for a player's Avatar Settings: the head joint is written as
`face` as the game's own hair and glasses weight it, and an entry goes into `engine/added/avatar-items.json`
(`avatar_items`): the next id after the ones listed (`--id` to pick; the server refuses one the game uses), the highest free
style of the category and sex (character sets take the lowest, so their numbers never move), the name text after the last one, files `mh1NNN`/`fh`/`mb`/`fb`/`dd` + the id, `from_model:
own:PARTNAME`. `--kind 1` men's (default), `2` women's; `--sub 1` every player owns it, `0` (default) the shop sells it.

Afterwards rebuild (the parts are compiled into yo3-data) and look at it on a scratch server:

    cargo build --release -p yo3-server -p yo3-launcher -p yo3-engine     # or task build:dev
    task dev:server                                          # prints the client exports; then task client -- start
    (NPC: Kaiba Corporation (765,275), pick the character; item: Avatar Settings > the category's list)

Needs the game's files for the rig check only through the rig (`task models:rig`), not for the install itself."""
import json, os, re, subprocess, sys
import modelkit as mk
import part_check

CATEGORY = {'hair': 1, 'clothes': 6, 'disk': 8}
PREFIX = {('hair', 1): 'mh', ('hair', 2): 'fh', ('clothes', 1): 'mb', ('clothes', 2): 'fb', ('disk', 1): 'dd', ('disk', 2): 'dd'}
STYLES = {  # yo3_data::added's NEW_* ranges: the styles new items take, by category and sex
    (1, 1): [21] + list(range(64, 128)), (1, 2): list(range(128, 192)),
    (6, 1): list(range(109, 173)), (6, 2): list(range(173, 237)),
    (8, 1): list(range(108, 128)), (8, 2): list(range(108, 128)),
}


def parse(argv):
    o = dict(donor=None, npc=None, item=None, item_name=None, kind='1', sub='0', id=None, style=None, text_id=None, slot=None, mode='replace', name=None,
             tint=None, scale=None, rig=None, force=False, dry_run=False)
    files, i = [], 0
    while i < len(argv):
        a = argv[i]
        if a in ('-h', '--help'): print(__doc__); sys.exit(0)
        if a in ('--force', '--dry-run'): o[a[2:].replace('-', '_')] = True; i += 1
        elif a.startswith('--') and a[2:].replace('-', '_') in o:
            if i + 1 >= len(argv): sys.exit(a + ' needs a value')
            o[a[2:].replace('-', '_')] = argv[i + 1]; i += 2
        elif a.startswith('--'): sys.exit('unknown option %s (--help lists them)' % a)
        else: files.append(a); i += 1
    if len(files) != 1: sys.exit('one .glb file, please (--help)')
    o['glb'] = files[0]
    if bool(o['npc']) == bool(o['item']): sys.exit('give --npc NAME or --item hair|clothes|disk')
    if o['item'] and o['item'] not in CATEGORY: sys.exit('--item is one of %s' % ', '.join(CATEGORY))
    if o['item'] and not o['item_name']: sys.exit('--item needs --item-name "Name shown in Avatar Settings"')
    if o['kind'] not in ('1', '2'): sys.exit('--kind is 1 (men\'s) or 2 (women\'s)')
    return o


def part_name(o):
    n = o['name'] or os.path.splitext(os.path.basename(o['glb']))[0]
    n = re.sub(r'[^a-z0-9_]', '_', n.lower().replace('-', '_'))
    if not re.fullmatch(r'[a-z][a-z0-9_]{0,15}', n): sys.exit('the part name %r must start with a letter and be at most 16 letters, digits or _ (--name)' % n)
    return n


def face_name_problem(kind, name):
    """Why a face part cannot be installed under `name`, or None: yo3_data::figure takes an own part named `face` or ending `_face` as the figure's face."""
    if kind == 'face' and not (name == 'face' or name.endswith('_face')):
        return 'a face is named so the figure builder knows it: use --name %s_face' % name
    return None


def set_figure(text, npc_name, new):
    """`text` of an NPC's file (engine/added/npcs/custom/) with the `figure` of the NPC called `npc_name` replaced by `new`: that line only."""
    i = text.index('"name": ' + json.dumps(npc_name))
    j = text.index('"figure": ', i)
    if '"slot":' in text[i:j]: raise ValueError('%s has no figure line' % npc_name)
    end = text.index('\n', j)
    comma = ',' if text[j:end].rstrip().endswith(',') else ''
    return text[:j] + '"figure": ' + json.dumps(new, ensure_ascii=False) + comma + text[end:]


def write_part(mdl, textures, name, frame_name=None):
    folder = mk.part_dir(name)
    os.makedirs(folder, exist_ok=True)
    for f in os.listdir(folder):                     # NAME.png and NAME_k.png of an earlier install go
        if f == name + '.png' or re.fullmatch(re.escape(name) + r'_(\d+|smile|angry|shocked|closed)\.png', f): os.remove(os.path.join(folder, f))
    with open(os.path.join(folder, name + '.mdl'), 'wb') as f: f.write(mdl)
    for tf, png in textures:
        with open(os.path.join(folder, tf), 'wb') as f: f.write(png)
    return [name + '.mdl'] + [t for t, _ in textures]


def regenerate():
    r = subprocess.run([sys.executable, os.path.join(mk.ROOT, 'tools', 'engine', 'added-cards.py')], cwd=mk.ROOT, capture_output=True, text=True)
    if r.returncode: sys.exit('added-cards.py failed:\n' + (r.stdout + r.stderr)[-1500:])
    return (r.stdout.strip().splitlines() or ['engine/added-cards.json written'])[-1]


def drop_animations(mdl):
    """(the part without the animations its actions became, whether it had any): a player item's file is the game's own kind of
    part, which carries none (the keys are for an NPC figure: docs/3d/pieces.md, "Bones and animation of your own")."""
    import yo3mdl
    top = yo3mdl.parse(mdl)
    kept = [(t, v) for t, v in top if t not in (0x28, 1)]
    return (yo3mdl.encode(kept), True) if len(kept) != len(top) else (mdl, False)


def convert(o, data, name, rename=None, frame_name=None):
    """The converted part; a face (`NAME_face`) takes the expression textures beside the .glb (`NAME_smile.png`...)."""
    rigp = mk.find_rig(o['rig'], int(o['donor'] or 5))
    rig = mk.rig_joints(rigp) if rigp else None
    if rig is None: print('note: no rig found (task models:rig): the bone names are not compared', file=sys.stderr)
    try:
        conv = mk.converter()
        expressions = conv.expressions_beside(os.path.dirname(os.path.abspath(o['glb'])), name) if name == 'face' or name.endswith('_face') else None
        return conv.convert(data, name, rig, rename, frame_name, expressions), rig
    except ValueError as e:
        sys.exit('conversion stopped: %s' % e)


def main(argv):
    o = parse(argv)
    with open(o['glb'], 'rb') as f: data = f.read()
    name = part_name(o)
    npc = None
    if o['npc']:
        npc, npc_file = mk.npc(o['npc'])
        o['donor'] = o['donor'] or str(npc['body'])
        fig = npc.get('figure') or ''
        if not fig.startswith('avatar:'): sys.exit('%s wears %r, not a figure of avatar parts: only those can wear a part' % (npc['name'], fig or 'the donor body'))
    donor = int(o['donor'] or 5)
    rigp = mk.find_rig(o['rig'], donor)
    rig = mk.rig_joints(rigp) if rigp else None
    scale = float(o['scale']) if o['scale'] else (1.0 if not npc else float((re.search(r'scale=([0-9.]+)', npc['figure']) or [0, 1.0])[1]))
    rep = part_check.check_glb(data, os.path.basename(o['glb']), rig, o['slot'], scale, mk.game_dir(), bool(o['item']), donor=donor)
    print(rep.render())
    if rep.failed and not o['force']:
        sys.exit('\nnot installed: the check failed (--force installs anyway)')
    # what it is
    import yo3mdl
    probe, _ = mk.converter().convert(data, name, None)
    top = yo3mdl.parse(probe)
    joints = [d['name'].decode() for t, v in top if t == 10 and v['name'] != b'body_sk' for d in iter_weights(v)]
    kind = o['slot'] or mk.part_kind([v[0].decode() for t, v in top if t == 2], joints)
    if o['item']:
        want = {'hair': 'hair', 'clothes': 'outfit', 'disk': 'disk'}[o['item']]
        if kind != want and not o['slot']: print('note: the file looks like %s but is installed as %s' % (kind, want), file=sys.stderr)
        kind = want
    if face_name_problem(kind, name): sys.exit(face_name_problem(kind, name))
    if not kind: sys.exit('cannot tell what kind of part this is: give --slot hair|outfit|cape|accessory|disk|face')
    rename = {'neck_face': 'face'} if o['item'] and kind in ('hair', 'accessory') else None
    frame_name = ('duel_disc_' + name)[:30] if kind == 'disk' else None
    (mdl, textures), _ = convert(o, data, name, rename, frame_name)
    if o['item']:
        mdl, dropped = drop_animations(mdl)
        if dropped: print('note: the file\'s actions are left out of a player item (they move NPC figures)', file=sys.stderr)
    plan = []
    if npc:
        entry = 'own:' + name + ('~' + o['tint'] if o['tint'] else '')
        if re.search(r'(?<![A-Za-z0-9_])own:%s(?![A-Za-z0-9_])' % name, npc['figure']):
            new, old = npc['figure'], None
        else:
            new, old = mk.swap_part(npc['figure'], kind, entry if kind != 'disk' else 'own:' + name, o['mode'])
        if o['scale']: new = re.sub(r'scale=[0-9.]+', 'scale=%g' % scale, new) if 'scale=' in new else new + ',scale=%g' % scale
        plan.append('%s figure: %s' % (npc['name'], new))
        if old: plan.append('  (replaces %s)' % old)
    else:
        item = item_entry(o, name, kind)
        plan.append('avatar item: ' + json.dumps(item))
    print('\n' + '\n'.join(plan))
    if o['dry_run']:
        print('dry run: nothing written'); return 0
    wrote = write_part(mdl, textures, name)
    print('wrote %s/: ' % os.path.relpath(mk.part_dir(name), mk.ROOT) + ', '.join(wrote))
    if npc:
        if new != npc['figure']:
            with open(npc_file, encoding='utf-8') as f: text = f.read()
            with open(npc_file, 'w', encoding='utf-8') as f: f.write(set_figure(text, npc['name'], new))
            print('changed %s: the figure of %s' % (os.path.relpath(npc_file, mk.ROOT), npc['name']))
    else:
        with open(mk.ITEMS, encoding='utf-8') as f: doc = json.load(f)
        doc.setdefault('avatar_items', []).append(item)
        with open(mk.ITEMS, 'w', encoding='utf-8') as f: json.dump(doc, f, indent=1, ensure_ascii=False); f.write('\n')
        print('added to engine/added/avatar-items.json: item', item['id'], item['name'])
    print(regenerate())
    print('\nnext: cargo build --release -p yo3-server -p yo3-launcher -p yo3-engine (the parts are compiled in), task dev:server, then look at it (docs/custom-npcs.md, "Checking a part")')
    return 0


def item_entry(o, name, kind):
    """The avatar_items entry for the part. The ids, styles and texts already in use are those of the expanded file (character
    sets take the lowest free style and text, so a new item takes the highest style and the text after the last one: the sets'
    numbers never move)."""
    with open(mk.ITEMS, encoding='utf-8') as f: doc = json.load(f)
    spec = mk.load('added_cards', os.path.join('..', 'engine', 'added-cards.py'))
    try:
        items, _ = spec.expand_avatar(doc)
    except ValueError as e:
        sys.exit('engine/added/avatar-items.json: %s' % e)
    ids = {i['id'] for i in items}
    category, sex = CATEGORY[o['item']], int(o['kind'])
    taken = {i['style'] for i in items if i['category'] == category and (category == 8 or i.get('kind', 1) == sex)}
    ident = int(o['id']) if o['id'] else (max(ids) + 1 if ids else 50)
    if ident in ids: sys.exit('id %d is already an item or a character set\'s part in engine/added/avatar-items.json' % ident)
    free = [s for s in STYLES[(category, sex)] if s not in taken]
    style = int(o['style']) if o['style'] else (free[-1] if free else None)
    if style is None or style not in STYLES[(category, sex)]: sys.exit('no free style for this category and sex (the ranges: docs/avatar-items.md)')
    if style in taken: sys.exit('style %d is already an item\'s' % style)
    text = int(o['text_id']) if o['text_id'] else max([i['text_id'] for i in items] + [26699]) + 1
    if not 26700 <= text <= 26999 or any(i['text_id'] == text for i in items): sys.exit('name text %d: 26700-26999, unused' % text)
    stem = PREFIX[(o['item'], sex)] + str(1000 + ident)
    entry = {'id': ident, 'name': o['item_name'], 'text_id': text, 'category': category}
    if sex != 1: entry['kind'] = sex
    entry.update({'style': style, 'sub': int(o['sub']), 'model': stem, 'texture': stem + '0', 'from_model': 'own:' + name, 'from_texture': name, 'hue': 0})
    return entry


def iter_weights(frame):
    for t, v in frame['items']:
        if t == 10:
            yield from iter_weights(v)
        if t == 0x14:
            for st, d in v['sub']:
                if st == 0x46: yield d


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
