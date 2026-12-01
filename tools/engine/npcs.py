#!/usr/bin/env python3
"""The NPC files: one JSON file per NPC under engine/added/npcs/, checked against engine/added/schemas/.

    engine/added/npcs/custom/25-dartz.json     a character the game never had (slots 25-99; npc.schema.json)
    engine/added/npcs/game/01-seto-kaiba.json  what we add to one of the game's own 25 (game-npc.schema.json)

A file is named by its slot (two digits) and its name in lowercase with hyphens, and starts with `"$schema"` so editors
complete and check it. Every tool reads them through `load()` (tools/engine/added-cards.py carries them into
engine/added-cards.json, which the server and the launcher read) and finds one through `find()`.

    tools/engine/npcs.py check        every file against its schema, its name and the slots (exit 1 on a problem)
    tools/engine/npcs.py list         slot, name and file of each
    tools/engine/npcs.py new SLOT NAME   an empty custom NPC's file, to fill in (docs/custom-npcs.md)
"""
import json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, '..', '..'))
ADDED = os.path.join(ROOT, 'engine', 'added')
DIR = os.path.join(ADDED, 'npcs')
SCHEMAS = os.path.join(ADDED, 'schemas')
# folder under DIR, the document key added-cards.json carries them as, the schema
KINDS = {'custom': ('npcs', 'npc.schema.json'), 'game': ('game_npcs', 'game-npc.schema.json')}


def slug(name):
    return re.sub(r'[^a-z0-9]+', '-', name.lower()).strip('-')


def file_name(npc):
    return '%02d-%s.json' % (npc['slot'], slug(npc['name']))


def files(root=DIR):
    """(kind, path) of every NPC file, by slot."""
    out = []
    for kind in KINDS:
        d = os.path.join(root, kind)
        if os.path.isdir(d):
            out += [(kind, os.path.join(d, f)) for f in sorted(os.listdir(d)) if f.endswith('.json')]
    return out


def read(path):
    with open(path, encoding='utf-8') as f:
        npc = json.load(f)
    npc.pop('$schema', None)
    return npc


def load(root=DIR):
    """{'npcs': [custom NPCs], 'game_npcs': [the game's]}, each by slot, without `$schema`."""
    doc = {key: [] for key, _ in KINDS.values()}
    for kind, path in files(root):
        doc[KINDS[kind][0]].append(read(path))
    for v in doc.values():
        v.sort(key=lambda n: n['slot'])
    return doc


def find(name, root=DIR):
    """(npc, path) of the custom NPC called `name` (case-insensitive) or in slot `name`."""
    found = []
    for kind, path in files(root):
        if kind != 'custom': continue
        n = read(path)
        if str(n['name']).lower() == str(name).lower() or str(n['slot']) == str(name): return n, path
        found.append(n['name'])
    raise SystemExit('no NPC called %r in %s (%s)' % (name, os.path.join(root, 'custom'), ', '.join(found)))


def dump(npc, kind):
    """An NPC file's text: `$schema` first, then the fields as given, one-space indent."""
    rel = os.path.relpath(os.path.join(SCHEMAS, KINDS[kind][1]), os.path.join(DIR, kind)).replace(os.sep, '/')
    return json.dumps({'$schema': rel, **{k: v for k, v in npc.items() if k != '$schema'}}, indent=1, ensure_ascii=False) + '\n'


# A JSON Schema check of the parts our schemas use (type, enum, required, properties, additionalProperties,
# propertyNames, items, minItems/maxItems, minimum/maximum, minLength, pattern, $ref within and across the files): the
# standard library only, so the check runs everywhere the tools do.
TYPES = {'object': dict, 'array': list, 'string': str, 'boolean': bool}


def schema(name, root=SCHEMAS):
    with open(os.path.join(root, name), encoding='utf-8') as f:
        return json.load(f)


def problems(value, sch, name, root=SCHEMAS, where='', cache=None):
    """What in `value` breaks schema `sch` (from file `name`), as 'path: why' lines."""
    cache = {} if cache is None else cache
    out = []
    if '$ref' in sch:
        file, _, ptr = sch['$ref'].partition('#')
        file = file or name
        if file not in cache: cache[file] = schema(file, root)
        target = cache[file]
        for part in [p for p in ptr.split('/') if p]:
            target = target[part]
        out += problems(value, target, file, root, where, cache)
    at = where or '(top)'
    if 'enum' in sch and value not in sch['enum']:
        return out + ['%s: %r is not one of %s' % (at, value, sch['enum'])]
    t = sch.get('type')
    if t == 'integer':
        if not isinstance(value, int) or isinstance(value, bool): return out + ['%s: %r is not a whole number' % (at, value)]
    elif t and not isinstance(value, TYPES[t]):
        return out + ['%s: %r is not a%s %s' % (at, value if not isinstance(value, (dict, list)) else type(value).__name__, 'n' if t[0] in 'aeiou' else '', t)]
    if isinstance(value, (int, float)) and not isinstance(value, bool):
        if 'minimum' in sch and value < sch['minimum']: out.append('%s: %s is below %s' % (at, value, sch['minimum']))
        if 'maximum' in sch and value > sch['maximum']: out.append('%s: %s is above %s' % (at, value, sch['maximum']))
    if isinstance(value, str):
        if len(value) < sch.get('minLength', 0): out.append('%s: empty' % at)
        if 'pattern' in sch and not re.search(sch['pattern'], value): out.append('%s: %r does not match %s' % (at, value, sch['pattern']))
    if isinstance(value, list):
        if len(value) < sch.get('minItems', 0): out.append('%s: fewer than %d items' % (at, sch['minItems']))
        if 'maxItems' in sch and len(value) > sch['maxItems']: out.append('%s: more than %d items' % (at, sch['maxItems']))
        if 'items' in sch:
            for i, v in enumerate(value):
                out += problems(v, sch['items'], name, root, '%s[%d]' % (where, i), cache)
    if isinstance(value, dict):
        props = sch.get('properties', {})
        for k in sch.get('required', []):
            if k not in value: out.append('%s: `%s` is missing' % (at, k))
        for k, v in value.items():
            path = '%s.%s' % (where, k) if where else k
            if 'propertyNames' in sch:
                out += problems(k, sch['propertyNames'], name, root, path + ' (name)', cache)
            if k in props:
                out += problems(v, props[k], name, root, path, cache)
            elif sch.get('additionalProperties') is False:
                out.append('%s: `%s` is not a field here (%s)' % (at, k, ', '.join(props)))
            elif isinstance(sch.get('additionalProperties'), dict):
                out += problems(v, sch['additionalProperties'], name, root, path, cache)
    return out


def check(root=DIR, schemas=SCHEMAS):
    """Every problem with the NPC files: the schema, the file's name, its `$schema`, a slot used twice."""
    out, slots = [], {}
    for kind, path in files(root):
        rel = os.path.relpath(path, ROOT)
        try:
            with open(path, encoding='utf-8') as f: raw = json.load(f)
        except ValueError as e:
            out.append('%s: not JSON (%s)' % (rel, e)); continue
        out += ['%s: %s' % (rel, p) for p in problems(raw, schema(KINDS[kind][1], schemas), KINDS[kind][1], schemas)]
        if not isinstance(raw, dict) or not isinstance(raw.get('slot'), int) or not isinstance(raw.get('name'), str): continue
        if os.path.basename(path) != file_name(raw):
            out.append('%s: should be named %s (its slot and name)' % (rel, file_name(raw)))
        if raw.get('$schema') != json.loads(dump(raw, kind))['$schema']:
            out.append('%s: `$schema` should be %r' % (rel, json.loads(dump(raw, kind))['$schema']))
        key = (kind, raw['slot'])
        if key in slots: out.append('%s: slot %d is %s\'s too' % (rel, raw['slot'], slots[key]))
        slots[key] = rel
    return out


def main(argv):
    cmd = argv[0] if argv else '--help'
    if cmd == 'check':
        bad = check()
        for p in bad: print(p)
        print('%d NPC files, %d problems' % (len(files()), len(bad)))
        return 1 if bad else 0
    if cmd == 'list':
        for kind, path in files():
            n = read(path); print('%-6s %2d  %-28s %s' % (kind, n['slot'], n['name'], os.path.relpath(path, ROOT)))
        return 0
    if cmd == 'new' and len(argv) == 3:
        npc = {'slot': int(argv[1]), 'name': argv[2], 'help': '', 'series': 0, 'body': 5, 'figure': 'mannequin',
               'levels': [{'title': '', 'deck': []} for _ in range(3)], 'lines': {}}
        path = os.path.join(DIR, 'custom', file_name(npc))
        if os.path.exists(path) or any(read(p)['slot'] == npc['slot'] for k, p in files() if k == 'custom'):
            raise SystemExit('slot %d is taken' % npc['slot'])
        with open(path, 'w', encoding='utf-8') as f: f.write(dump(npc, 'custom'))
        print('wrote', os.path.relpath(path, ROOT)); return 0
    print(__doc__.strip())
    return 0 if cmd in ('-h', '--help') else 2


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
