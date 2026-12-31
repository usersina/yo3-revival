#!/usr/bin/env python3
"""Every game function the connection DLL hooks (yo3_detour, or a vtable slot) pops the same bytes as its hook.

A thiscall or stdcall function takes its stack arguments off itself (`ret N`). A hook declared with one argument less
returns with the stack N bytes off, and its caller goes on with the wrong locals: v0.1.85's duel-end hook did, a crash at
Next. One compiler's tail call (a jump into the game's function) hid it here, the release's did not, so build.sh turns those
off. This builds the DLL's code as build.sh does and compares its `ret`s with the game's. Needs mingw-w64, a built tree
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

# Hooks put in a vtable slot instead: (the game's function there, the hook, its file).
SLOTS = [(0x51bf90, 'npc_block_load', 'npc-duel-log.h'), (0x4b6fb0, 'present_accept', 'present-send.h'),
         (0x46f320, 'tag_hall_accept', 'tag-hall.h'), (0x49d8f0, 'tag_menu_accept', 'tag-lobby.h'),
         (0x4fee70, 'tag_slide_manager_event', 'tag-slide.h'), (0x4e2b90, 'tag_start_avatar_hook', 'tag-duel.h'),
         (0x4e3d00, 'tag_start_npc_hook', 'tag-duel.h'), (0x497760, 'card_search_filter_test', 'card-search.h'),
         (0x463250, 'card_tags_gone', 'card-tags.h'), (0x4358f0, 'chat_event', 'chat-lobby.h'),
         (0x435710, 'chat_reset', 'chat-lobby.h'), (0x515a30, 'duel_observer_update', 'duel-observer.h')]


def detours():
    """(address, hook, file) of every detour in the DLL's sources."""
    out = []
    for path in sorted([*MOD.glob('*.h'), MOD / 'auth.c']):
        text = path.read_text()
        for m in DETOUR.finditer(text):
            # A hook written in assembly has its own symbol: void hook(void) __asm__("symbol").
            alias = re.search(rf'\b{m[2]}\([^)]*\)\s*__asm__\("(\w+)"\)', text)
            out.append((int(m[1], 16), alias[1] if alias else '_' + m[2], path.name))
    return out + SLOTS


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


if __name__ == '__main__':
    unittest.main()
