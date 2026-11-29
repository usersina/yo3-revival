#!/usr/bin/env python3
"""The game's avatar items with their names and part files: each row of `data/extra/yo3pbininfo.bin` (kind 1 men's, 2 women's),
its English name (`txttbl_E.bin`), its category and style (`yo3.exe` 0x78D2E8) and the model and texture its style record names
(the record tables and file-name tables of docs/avatar-items.md, "The tables a new item touches"). For choosing the game's parts
for a figure (`avatar:mb024,...`) by the names players see.

    python3 tools/re/avatar-catalogue.py [--game-dir DIR] [--category N] [--grep TEXT] [--tsv]

Hair (1) and back hair (7) are listed with the default back (men's 0, women's 4) or front (women's 33); eyes (4) with the
first mouth (men's 0, women's 3), mouths (5) with the first eyes (men's 0, women's 9), as the game pairs them in one model.
The rows: men's hair `back + 4 * front`, women's `back + 3 * front`; men's faces `mouth + 3 * eyes`, women's `mouth + 2 * eyes`,
each from its table's start with the styles as the catalogue numbers them. Reads the player's own game files; prints, writes nothing."""
import os, struct, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

BASE = 0x400000
STYLE_OF_ID = 0x78D2E8
HAIR_MEN, HAIR_WOMEN = 0x78C360, 0x78C580
FACE_MEN, FACE_WOMEN = 0x78C780, 0x78CAF8
CLOTHES, DISKS, ACCESSORIES = 0x78CC20, 0x78CF88, 0x78D130
MODELS, TEXTURES = 0x7F5BD0, 0x7F6040
CATEGORY = {1: 'hair', 2: 'accessory 1', 3: 'colour', 4: 'eyes', 5: 'mouth', 6: 'clothes', 7: 'hair back', 8: 'disk',
            9: 'accessory 2'}


class Exe:
    def __init__(self, path):
        import pefile
        self.pe = pefile.PE(path, fast_load=True)
        self.data = open(path, 'rb').read()

    def at(self, va, n):
        off = self.pe.get_offset_from_rva(va - BASE)
        return self.data[off:off + n]

    def u32(self, va):
        return struct.unpack('<I', self.at(va, 4))[0]

    def i32(self, va):
        return struct.unpack('<i', self.at(va, 4))[0]

    def cstr(self, va):
        if not va:
            return ''
        b = self.at(va, 64)
        return b.split(b'\0')[0].decode('latin-1')


def texts(table):
    count = struct.unpack_from('<I', table, 0)[0]
    base = 8 + 8 * count
    out = {}
    for i in range(count):
        tid, off = struct.unpack_from('<II', table, 4 + 8 * i)
        s = table[base + off:]
        end = 0
        while end + 1 < len(s) and s[end:end + 2] != b'\0\0':
            end += 2
        out[tid] = s[:end].decode('utf-16-le', 'replace')
    return out


def record(exe, cat, kind, style):
    """(model index, texture index) of a style, or None."""
    women = kind == 2
    if cat == 1:
        va = HAIR_WOMEN + (4 + 3 * style) * 8 if women else HAIR_MEN + (0 + 4 * style) * 8
    elif cat == 7:
        va = HAIR_WOMEN + (style + 3 * 33) * 8 if women else HAIR_MEN + style * 8
    elif cat == 4:
        va = FACE_WOMEN + (3 + 2 * style) * 8 if women else FACE_MEN + (0 + 3 * style) * 8
    elif cat == 5:
        va = FACE_WOMEN + (style + 2 * 9) * 8 if women else FACE_MEN + style * 8
    elif cat == 6:
        va = CLOTHES + style * 8
    elif cat == 8:
        va = DISKS + style * 8
    elif cat in (2, 9):
        va = ACCESSORIES + style * 8
    else:
        return None
    return exe.u32(va), exe.u32(va + 4)


def read_member(package, name):
    """A file of the game's archives (`package/*.ypk`, tools/re/ypk.py's reader), the last archive holding it winning."""
    import glob, zlib
    from ypk import entries
    found = None
    for path in sorted(glob.glob(os.path.join(package, '*.ypk'))):
        for n, meth, csz, _, _, d, off in entries(path):
            if n == name:
                raw = d[off:off + csz]
                found = raw if meth == 0 else zlib.decompress(raw, -15)
    if found is None:
        raise SystemExit('the game has no ' + name)
    return found


def rows(game):
    cat_bin = read_member(os.path.join(game, 'package'), 'data/extra/yo3pbininfo.bin')
    names = texts(read_member(os.path.join(game, 'package'), 'data/text/txttbl_E.bin'))
    exe = Exe(os.path.join(game, 'yo3.exe'))
    out = []
    for i in range((len(cat_bin) - 4) // 8):
        pid, sub, kind, a, b = struct.unpack_from('<HBBHH', cat_bin, 4 + 8 * i)
        if kind not in (1, 2) or pid >= 0x4FA:
            continue
        cat, style = exe.u32(STYLE_OF_ID + pid * 8), exe.i32(STYLE_OF_ID + pid * 8 + 4)
        rec = record(exe, a, kind, style) if style >= 0 else None
        model = texture = ''
        if rec:
            model = exe.cstr(exe.u32(MODELS + 4 * rec[0])) if rec[0] < 300 else ''
            texture = exe.cstr(exe.u32(TEXTURES + 4 * rec[1])) if rec[1] < 450 else ''
        if os.path.basename(model.replace('\\', '/')).lower().startswith(('mmaster', 'fmaster')):
            model = '(face decal)'  # a texture laid on the face (markings, a plaster): no model of its own
        out.append(dict(id=pid, kind='men' if kind == 1 else 'women', category=a, cat=CATEGORY.get(a, a), style=style,
                        sub=sub, name=names.get(b, ''), model=os.path.basename(model.replace('\\', '/')),
                        texture=os.path.basename(texture.replace('\\', '/'))))
    return out


def main(argv):
    if '-h' in argv or '--help' in argv:
        print(__doc__); return 0
    game = argv[argv.index('--game-dir') + 1] if '--game-dir' in argv else os.environ.get(
        'YO3_GAME_DIR', os.path.expanduser('~/.wine/drive_c/Program Files (x86)/Konami/Yu-Gi-Oh! ONLINE 3'))
    want_cat = int(argv[argv.index('--category') + 1]) if '--category' in argv else None
    grep = argv[argv.index('--grep') + 1].lower() if '--grep' in argv else None
    for r in rows(game):
        if want_cat is not None and r['category'] != want_cat:
            continue
        if grep and grep not in r['name'].lower():
            continue
        if '--tsv' in argv:
            print('\t'.join(str(r[k]) for k in ('id', 'kind', 'category', 'cat', 'style', 'sub', 'name', 'model', 'texture')))
        else:
            print('%4d %-5s %-11s style %3d  %-28s %-10s %s' % (r['id'], r['kind'], r['cat'], r['style'], r['name'], r['model'], r['texture']))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
