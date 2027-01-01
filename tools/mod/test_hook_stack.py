#!/usr/bin/env python3
"""Every game function the connection DLL hooks (yo3_detour, or a vtable slot) pops the same bytes as its hook, and every
one it calls (at an address, or through an object's vtable) the bytes its declaration here pushes.

A thiscall or stdcall function takes its stack arguments off itself (`ret N`). A hook declared with one argument less
returns with the stack N bytes off, and its caller goes on with the wrong locals: v0.1.85's duel-end hook did, a crash at
Next. One compiler's tail call (a jump into the game's function) hid it here, the release's did not, so build.sh turns those
off. This builds the DLL's code as build.sh does and compares its `ret`s with the game's. No compiler checks a call into the
game either, so those are read from the sources: a vtable call must be on an object named in RECEIVERS. Needs mingw-w64, a built tree
(tools/mod/build.sh) and the game's yo3.exe (YO3_GAME_DIR); skips without them.

    tools/mod/test_hook_stack.py [-v]
"""
import os
import re
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

MOD = Path(__file__).resolve().parent
CC = 'i686-w64-mingw32-gcc'
GAME = Path(os.environ.get('YO3_GAME_DIR', Path.home() / '.wine/drive_c/Program Files (x86)/Konami/Yu-Gi-Oh! ONLINE 3')) / 'yo3.exe'
DETOUR = re.compile(r'yo3_detour\(\s*(0x[0-9a-fA-F]+)\s*,[^;]*?\(void \*\)\s*(\w+)\s*,')
# The destructors kept.h takes the place of: {vtable, destructor, "class", ...}.
KEPT = re.compile(r'\{0x[0-9a-fA-F]+,(0x[0-9a-fA-F]+),"')

# Hooks put in a vtable slot instead: (the game's function there, the hook, its file).
SLOTS = [(0x51bf90, 'npc_block_load', 'npc-duel-log.h'), (0x4b6fb0, 'present_accept', 'present-send.h'),
         (0x46f320, 'tag_hall_accept', 'tag-hall.h'), (0x49d8f0, 'tag_menu_accept', 'tag-lobby.h'),
         (0x44b540, 'tag_deck_update', 'tag-hall.h'),
         (0x43f190, 'desk_editor_accept', 'deck-desk.h'), (0x4636d0, 'desk_accept', 'deck-desk.h'),
         (0x4fee70, 'tag_slide_manager_event', 'tag-slide.h'), (0x4e2b90, 'tag_start_avatar_hook', 'tag-duel.h'),
         (0x4e3d00, 'tag_start_npc_hook', 'tag-duel.h'), (0x497760, 'card_search_filter_test', 'card-search.h'),
         (0x4358f0, 'chat_event', 'chat-lobby.h'), (0x522a50, 'tag_janken_pop', 'tag-hall.h'),
         (0x435710, 'chat_reset', 'chat-lobby.h'), (0x515a30, 'duel_observer_update', 'duel-observer.h')]

# What the sources call through a vtable: the variable (in a file, or anywhere) and its class's vtable (tools/re/rtti.py). The
# interface where several classes come there: they share its slots.
RECEIVERS = {
    'map': 0x793b5c, 'data': 0x793b5c,              # EasyMultiPlayDataSet
    'object': 0x793e94, 'value': 0x793e94,          # EasyMultiPlayDataString
    'sender': 0x7b4adc,                             # EasyMultiPlayPacketClient
    'registry': 0x793c64,                           # Yo3App's components
    'processor': 0x7b4db8,                          # AddCallbackVisitor@FxDelegateHandler
    'movie': 0x760690, 'gate': 0x7b1f5c, 'window': 0x7a48dc, 'effects': 0x7b01e4, 'viewer': 0x7af0ac,
    'manager': 0x7b6b4c, 'driver': 0x7b6b4c, ('manager', 0x38): 0x7b317c,   # CD3D9Driver (the textures, the size); DuelManager
    ('pile-look.h', 'scene'): 0x7b338c, ('tag-hall.h', 'scene'): 0x7a9884,
    'cut': 0x7af694, 'lead': 0x7af694, 'model': 0x7af694, ('tag-hall.h', 'self'): 0x7af694,  # CutinForNPC
    'node': 0x7b2434, 'mine': 0x7b2434, 'theirs': 0x7b2434,     # ISceneNode
    ('hand-roulette.h', 'node'): 0x7baa6c, 'frame': 0x7baa6c, 'shown': 0x7baa6c,    # CBillboardSceneNode
}
# The resource manager's class has no name; the game's own call at 0x41A058 passes this one argument.
KNOWN = {('card-profile.h', 'self', 0x98)}
WORDS = {'double': 2, 'int64_t': 2, 'uint64_t': 2, 'long long': 2, 'GameString': 7, 'typeof(rule)': 2}
CONVENTION = r'(?:__attribute__\(\((\w+)[^)]*\)\)\s*|__(\w+)\s*)?'


def close(text, at):
    """The index of the parenthesis that closes the one at `at`."""
    depth = 0
    for i in range(at, len(text)):
        depth += (text[i] == '(') - (text[i] == ')')
        if not depth:
            return i
    raise ValueError(text[at:at + 80])


def pushed(convention, arguments):
    """The stack bytes a call of that convention has its function pop."""
    out, depth, word = [], 0, ''
    for c in arguments + ',':
        depth += (c in '([') - (c in ')]')
        if c == ',' and not depth:
            out.append(word.strip())
            word = ''
        else:
            word += c
    out = [a for a in out if a and a != 'void'][{'thiscall': 1, 'fastcall': 2}.get(convention, 0):]
    return 0 if convention == 'cdecl' else 4 * sum(next((n for t, n in WORDS.items() if t in a and '*' not in a), 1) for a in out)


def calls(sources):
    """(file:line, game address, None, bytes) and (file:line, receiver, slot offset, bytes) of every call into the game."""
    out, types = [], {}
    sources = {f: re.sub(r'/\*.*?\*/', lambda m: re.sub(r'[^\n]', ' ', m[0]), t, flags=re.S) for f, t in sources.items()}
    def signature(text, m):
        end = close(text, m.end() - 1)
        return pushed(m[1] or m[2] or 'cdecl', text[m.end():end]), end
    for text in sources.values():
        for m in re.finditer(rf'typedef\s+[^;(]*\(\s*{CONVENTION}\*\s*(\w+)\)\s*\(', text):
            types[m[3]] = signature(text, m)[0]
    for file, text in sources.items():
        found = []  # (where, the text after the cast, bytes)
        for m in re.finditer(rf'\(\s*[\w ]+[\s*]*\(\s*{CONVENTION}\*\s*\)\s*\(', text):
            size, end = signature(text, m)
            found.append((m.start(), text[end + 1:end + 160], size))
        for m in re.finditer(r'\(\s*(\w+)\s*\)(?=\s*(?:\(uintptr_t\)\s*)?(?:game_address|\(\*\())', text):
            if m[1] in types:
                found.append((m.start(), ')' + text[m.end():m.end() + 160], types[m[1]]))
        for m in re.finditer(rf'\(\s*{CONVENTION}\*\s*(\w+)\)\s*\(', text):
            size = signature(text, m)[0]
            for use in re.finditer(rf'\b{m[3]}\s*=\s*(?:\(void \*\)\s*)?(?=game_address)', text):
                found.append((use.start(), ')' + text[use.end():use.end() + 160], size))
        for m in re.finditer(r'\(\((\w+)\)(vt|table)\[(0x\w+)/4\]\)\((\w+)', text):
            if m[1] in types:
                out.append((f'{file}:{text.count(chr(10), 0, m.start()) + 1}', m[4], int(m[3], 16), types[m[1]]))
        for at, rest, size in found:
            where = f'{file}:{text.count(chr(10), 0, at) + 1}'
            if m := re.match(r'\)\s*(?:\(uintptr_t\)\s*)?game_address\((0x[0-9a-fA-F]+)\)', rest):
                out.append((where, int(m[1], 16), None, size))
            elif m := re.match(r'\)\s*\(\*\((?:DWORD|void) \*\*\*?\)\s*(\w+)\)\[(0x[0-9a-fA-F]+|\d+)(?: ?/ ?(4))?\]', rest):
                out.append((where, m[1], int(m[2], 16 if m[2].startswith('0x') else 10) * (1 if m[3] else 4), size))
            elif m := re.match(r'\)\s*(?:vt|table)\[(0x\w+)/4\]\)\((\w+)', rest):
                out.append((where, m[2], int(m[1], 16), size))
            elif m := re.match(r'\)\s*\*\*\(DWORD \*\*\)\s*(\w+)\)', rest):
                out.append((where, m[1], 0, size))
    return sorted(set(out), key=str)


def receiver(file, name, offset):
    return next((RECEIVERS[k] for k in ((name, offset), (file, name), name) if k in RECEIVERS), None)


def detours():
    """(address, hook, file) of every detour in the DLL's sources."""
    out = []
    for path in sorted([*MOD.glob('*.h'), MOD / 'auth.c']):
        text = path.read_text()
        for m in DETOUR.finditer(text):
            # A hook written in assembly has its own symbol: void hook(void) __asm__("symbol").
            alias = re.search(rf'\b{m[2]}\([^)]*\)\s*__asm__\("(\w+)"\)', text)
            out.append((int(m[1], 16), alias[1] if alias else '_' + m[2], path.name))
    kept = [(int(m[1], 16), 'kept_gone', 'kept.h') for m in KEPT.finditer((MOD / 'kept.h').read_text())]
    return out + SLOTS + kept


def pops(image, base, start):
    """The stack bytes each `ret` of the function at `start` pops, over every branch; none when it only jumps away."""
    import capstone
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    seen, todo, found = set(), [start], set()
    while todo:
        at = todo.pop()
        while at not in seen and base <= at < base + len(image):
            seen.add(at)
            ins = next(md.disasm(image[at - base:at - base + 16], at), None)
            if ins is None:
                break
            if ins.mnemonic == 'ret':
                found.add(int(ins.op_str or '0', 16))
                break
            if ins.mnemonic.startswith('j'):
                if ins.op_str.startswith('0x'):
                    todo.append(int(ins.op_str, 16))
                if ins.mnemonic == 'jmp':
                    break
            if ins.mnemonic == 'int3':
                break
            at += ins.size
    return found


class HookStack(unittest.TestCase):
    def test_the_sources_are_read(self):
        found = {hook for _, hook, _ in detours()}
        self.assertIn('_duel_scene_end', found)
        self.assertGreater(len(found), 25)

    @unittest.skipUnless(shutil.which(CC) and GAME.exists(), 'needs mingw-w64 and the game')
    def test_each_hook_pops_what_the_game_function_does(self):
        import pefile
        build = tempfile.TemporaryDirectory()
        self.addCleanup(build.cleanup)
        dll_path = Path(build.name) / 'auth.dll'
        line = next(l for l in (MOD / 'build.sh').read_text().replace('\\\n', ' ').splitlines()
                    if l.startswith('"$CC"') and '-o build/yo3-auth.dll' in l)
        line = line.replace('-o build/yo3-auth.dll', f'-o "{dll_path}"')
        subprocess.run(['bash', '-c', f'CC={CC}; VERSION=0; {line}'], cwd=MOD, check=True, capture_output=True, text=True)
        game, dll = pefile.PE(str(GAME), fast_load=True), pefile.PE(str(dll_path), fast_load=True)
        images = {pe: (pe.get_memory_mapped_image(), pe.OPTIONAL_HEADER.ImageBase) for pe in (game, dll)}
        names = subprocess.run(['i686-w64-mingw32-nm', str(dll_path)], capture_output=True, text=True, check=True).stdout
        symbols = {f[2]: int(f[0], 16) for f in map(str.split, names.splitlines()) if len(f) == 3}
        compared = 0
        for address, hook, file in detours():
            with self.subTest(hook=hook, file=file, address=hex(address)):
                symbol = next((s for n, s in symbols.items() if re.fullmatch(rf'[_@]?{hook.lstrip("_")}(@\d+)?', n)), None)
                self.assertIsNotNone(symbol, 'not in the DLL')
                ours, theirs = pops(*images[dll], symbol), pops(*images[game], address)
                if ours and theirs:  # else one of them ends in a jump elsewhere, which takes the stack as it came
                    self.assertEqual(ours, theirs)
                    compared += 1
        self.assertGreater(compared, 25)

    def test_the_calls_are_read(self):
        text = """typedef void (__attribute__((thiscall)) *Two)(void *, int, const GfxValue *);
            ((void (__attribute__((thiscall)) *)(void *,GameString,unsigned))(*(DWORD **)map)[0x14/4])(map,key,id);
            ((Two)(*(DWORD **)cut)[0x5c/4])(cut,1,v); ((Two)vt[0x90/4])(cut,1,v); f=(Two)game_address(0x401000);
            ((void *(__attribute__((cdecl)) *)(unsigned))game_address(0x6d67c4))(4);
            ((void *(__attribute__((thiscall)) *)(void *,unsigned))**(DWORD **)cut)(cut,1);"""
        self.assertEqual({(a, b, c) for _, a, b, c in calls({'x.h': text})},
                         {('map', 0x14, 32), ('cut', 0x5c, 8), ('cut', 0x90, 8), (0x401000, None, 8), (0x6d67c4, None, 0), ('cut', 0, 4)})
        self.assertEqual(pushed('fastcall', 'unsigned, uint32_t *, void *'), 4)
        self.assertEqual(pushed('stdcall', 'void *, double, float'), 16)

    @unittest.skipUnless(GAME.exists(), 'needs the game')
    def test_each_call_pushes_what_the_game_function_pops(self):
        import pefile
        game = pefile.PE(str(GAME), fast_load=True)
        image, base = game.get_memory_mapped_image(), game.OPTIONAL_HEADER.ImageBase
        compared = {'direct': 0, 'vtable': 0}
        for where, target, offset, size in calls({p.name: p.read_text() for p in [*sorted(MOD.glob('*.h')), MOD / 'auth.c']}):
            with self.subTest(call=where, target=target if offset is not None else hex(target), offset=offset and hex(offset)):
                if offset is not None:
                    vtable = receiver(where.split(':')[0], target, offset)
                    if (where.split(':')[0], target, offset) in KNOWN:
                        continue
                    self.assertIsNotNone(vtable, 'name its class in RECEIVERS')
                    target = int.from_bytes(image[vtable + offset - base:vtable + offset - base + 4], 'little')
                theirs = pops(image, base, target)
                if theirs:  # else it ends in a jump elsewhere (operator new)
                    self.assertEqual({size}, theirs)
                    compared['direct' if offset is None else 'vtable'] += 1
        self.assertGreater(compared['direct'], 55)
        self.assertGreater(compared['vtable'], 55)


if __name__ == '__main__':
    unittest.main()
