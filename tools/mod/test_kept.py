#!/usr/bin/env python3
"""Every game object the connection DLL remembers between two calls is forgotten when the game destroys it.

A `static` that holds a game object (a movie, a scene, a model, a window) is stale the moment the game frees it, and the
next object often gets the same address: five crashes and mix-ups came from that. kept.h lists each one and clears it from
the object's own destructor. This reads the DLL's sources for file-scope pointers, and for numbers named after an object, and
fails on one that is neither in kept.h nor below with the reason it needn't be. Hermetic: no compiler, no game.

    tools/mod/test_kept.py [-v]
"""
import re
import unittest
from pathlib import Path

MOD = Path(__file__).resolve().parent

# Pointers that are not a game object kept: why.
CODE = 'an address in the game\'s code or our trampoline to it'
OURS = 'our own memory'
TABLE = 'a table of the game\'s that stays for its whole run'
EXCEPTIONS = {
    'pile_look.dialog': 'compared with the scene\'s own list dialog at each update, before any use; goes with pile_look.scene',
    'tag_box_named': 'compared with the registry\'s own agent, cleared when that leaves its last step',
    'tag_face_viewer': 'made by us with a vtable of ours (tag_face_vtable), whose destructor clears it',
    'tag_own_faces': 'textures, which the game\'s texture manager keeps; read only while tag_faces_scene is the duel\'s scene',
    'tag_partner_faces': 'as tag_own_faces',
    'card_rows': TABLE, 'card_genre': TABLE, 'card_text_table': TABLE, 'card_tags_table': TABLE,
    'netlog_table': OURS, 'netlog_object.vtable': OURS, 'tag_face_vtable': OURS, 'kept_places': OURS,
    'yo3_kept.places': OURS, 'crash_code': CODE,
}
IS_CODE = re.compile(r'(_original|_game|_back|_load|_fn|_ctor|_tramp|_next|_hook)$|^(card_tramp|card_orig|card_search|new_types_back|field_change)')
OBJECT_NUMBER = re.compile(r'(^|_)(scene|movie|window|manager|dialog|connection|viewer|model|cutin)$')
POINTER = re.compile(r'^(?:static\s+)?(?:volatile\s+)?(?:const\s+)?(?:void|BYTE|DWORD|int|uint32_t|unsigned char)\s*\*')
NUMBER = re.compile(r'^(?:static\s+)?(?:volatile\s+)?(?:DWORD|uint32_t|uintptr_t|unsigned)\s+[^*(]*$')


TOKEN = re.compile(r'/\*.*?\*/|//[^\n]*|"(?:[^"\\\n]|\\.)*"|\'(?:[^\'\\\n]|\\.)*\'', re.S)


def bare(text):
    """The source without comments, strings, attributes and preprocessor lines."""
    text = TOKEN.sub(lambda m: {'"': '""', "'": '0'}.get(m[0][0], ' '), text)
    text = re.sub(r'^[ \t]*#(?:[^\n]*\\\n)*[^\n]*', ' ', text, flags=re.M)
    while True:
        shorter = re.sub(r'__attribute__\s*\(\((?:[^()]|\([^()]*\))*\)\)', ' ', text)
        if shorter == text:
            return text
        text = shorter


def statements(text):
    """The file-scope declarations, `{...}` bodies kept for structs and types, dropped with their function otherwise."""
    out, depth, start = [], 0, 0
    for i, c in enumerate(text):
        if c == '{':
            depth += 1
        elif c == '}':
            depth -= 1
            head = text[start:i].lstrip()
            if depth == 0 and re.match(r'[^{;=]*\)\s*\{', head):  # a function
                start = i + 1
        elif c == ';' and depth == 0:
            out.append(' '.join(text[start:i].split()))
            start = i + 1
    return out


def names(declarators):
    """The names in `*a, *b[2], c=NULL`."""
    declarators = re.sub(r'=\s*\{.*\}|=[^,]*', '', declarators)
    return [m[1] for part in declarators.split(',') if (m := re.search(r'(\w+)\s*(?:\[[^\]]*\]\s*)*$', part.strip()))]


def held(decl):
    """The pointers and object-named numbers of one declaration's names."""
    if '(' in decl.split('=')[0]:
        return []
    if m := POINTER.match(decl):
        return names(decl[m.end() - 1:])
    if NUMBER.match(decl.split('=')[0]):
        return [n for n in names(decl.split(None, 1)[1]) if OBJECT_NUMBER.search(n)]
    return []


def kept_statics(sources):
    """{name: file} of what the sources keep: file-scope statics, and members of file-scope structs as `struct.member`."""
    found, types, instances = {}, {}, []
    for file, text in sources.items():
        for s in statements(bare(text)):
            body = re.match(r'(typedef|static)?\s*(?:const\s+)?struct\s*\w*\s*\{(.*)\}\s*(\w+)', s)
            if body and body[1] == 'typedef':
                types[body[3]] = body[2]
            elif body and body[1] == 'static':
                instances.append((file, body[3], body[2].split('}')[0]))
            elif m := re.match(r'static (Yo3\w+) (\w+)$', s):
                instances.append((file, m[2], m[1]))
            else:
                for n in held(s):
                    found[n] = file
    for file, name, body in instances:
        for member in types.get(body, body).split(';'):
            for n in held(member.strip()):
                found[f'{name}.{n}'] = file
    return found


def listed(text):
    """The places kept.h clears."""
    body = re.search(r'kept_places\[\]=\{(.*?)\};', bare(text), re.S)[1]
    return {re.sub(r'\[\d+\]', '', m[1]) for m in re.finditer(r'&([\w.]+(?:\[\d+\])?)', body)}


def missing(sources, places):
    return sorted(f'{file}: {name}' for name, file in kept_statics(sources).items()
                  if name not in places and name not in EXCEPTIONS and not IS_CODE.search(name))


class Kept(unittest.TestCase):
    def setUp(self):
        self.sources = {p.name: p.read_text() for p in [*sorted(MOD.glob('*.h')), MOD / 'auth.c']}
        self.places = listed(self.sources['kept.h'])

    def test_everything_kept_is_forgotten_with_its_object(self):
        self.assertEqual([], missing(self.sources, self.places),
                         'add it to kept_places (and its class to kept_classes) in tools/mod/kept.h, or here with the reason')

    def test_the_reader_sees_every_place_kept_h_lists(self):
        self.assertEqual(set(), self.places - set(kept_statics(self.sources)))

    def test_exceptions_are_still_there(self):
        self.assertEqual(set(), set(EXCEPTIONS) - set(kept_statics(self.sources)))

    def test_new_ones_are_found(self):
        def found(text):
            return missing({'new.h': text}, self.places)
        self.assertEqual(['new.h: my_movie'], found('static void *my_movie; /* a movie */'))
        self.assertEqual(['new.h: my_movie'], found("static int f(int c) { return c=='\"' || c=='{'; }\nstatic void *my_movie;"))
        self.assertEqual(['new.h: a', 'new.h: b'], found('static BYTE *a, *b[2];'))
        self.assertEqual(['new.h: thing.scene'], found('static struct { void *scene; int on; } thing={NULL,0};'))
        self.assertEqual(['new.h: thing.scene'], found('static struct { uint32_t seq,scene; int on; } thing;'))
        self.assertEqual(['new.h: s.window'], found('typedef struct { int step; uintptr_t window; } Yo3S;\nstatic Yo3S s;'))
        self.assertEqual([], found('static int f(void *movie) { static void *x; void *scene=0; return 1; }\nstatic unsigned count;'))


if __name__ == '__main__':
    unittest.main()
