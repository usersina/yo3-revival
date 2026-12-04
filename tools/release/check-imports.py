#!/usr/bin/env python3
"""Every Windows program and DLL in a bundle loads on a clean Windows: each one imports only Windows' own DLLs or
files shipped beside it. A DLL linked against a compiler runtime the bundle doesn't carry (libgcc_s_dw2-1.dll in
v0.1.36 to v0.1.38's yo3-auth.dll) fails to load on a player's PC, while a developer machine or Wine that has the
runtime installed never notices.

usage: check-imports.py DIRECTORY...   (exit 1 and one line per missing DLL)"""
import struct
import sys
from pathlib import Path

# Windows' own DLLs, present on every supported Windows (10/11). Lower case. Add one only when it ships with Windows.
SYSTEM = {
    "advapi32.dll", "bcrypt.dll", "bcryptprimitives.dll", "combase.dll", "comctl32.dll", "comdlg32.dll", "crypt32.dll", "d3d11.dll",
    "d3d12.dll", "d3d9.dll", "dbghelp.dll", "dwmapi.dll", "dwrite.dll", "dxgi.dll", "gdi32.dll", "gdiplus.dll",
    "imm32.dll", "iphlpapi.dll", "kernel32.dll", "msimg32.dll", "msvcrt.dll", "ncrypt.dll", "netapi32.dll", "ntdll.dll",
    "ole32.dll", "oleaut32.dll", "opengl32.dll", "powrprof.dll", "propsys.dll", "psapi.dll", "rpcrt4.dll",
    "secur32.dll", "setupapi.dll", "shcore.dll", "shell32.dll", "shlwapi.dll", "synchronization.dll", "user32.dll",
    "userenv.dll", "uxtheme.dll", "version.dll", "winhttp.dll", "wininet.dll", "winmm.dll", "ws2_32.dll",
    "wsock32.dll", "wtsapi32.dll", "xinput1_4.dll",
}
# The Universal CRT's API sets and forwarders (Windows 10 on).
SYSTEM_PREFIXES = ("api-ms-win-", "ext-ms-win-")


def imports(data):
    """The DLL names a PE file imports (normal and delay-load), or None when it isn't a PE file."""
    if data[:2] != b"MZ" or len(data) < 0x40:
        return None
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    if data[pe:pe + 4] != b"PE\0\0":
        return None
    sections, optional_size = struct.unpack_from("<H", data, pe + 6)[0], struct.unpack_from("<H", data, pe + 20)[0]
    optional = pe + 24
    magic = struct.unpack_from("<H", data, optional)[0]
    directories = optional + {0x10B: 96, 0x20B: 112}[magic]
    table = [struct.unpack_from("<II", data, directories + 8 * i) for i in range(16)]
    spans = [struct.unpack_from("<IIII", data, optional + optional_size + 40 * i + 8) for i in range(sections)]

    def offset(rva):
        for size, address, raw_size, raw in spans:
            if address <= rva < address + max(size, raw_size):
                return raw + rva - address
        raise ValueError(f"RVA {rva:#x} outside every section")

    def name(rva):
        start = offset(rva)
        return data[start:data.index(b"\0", start)].decode("ascii")

    names = []
    for index, entry_size, name_field in ((1, 20, 12), (13, 32, 4)):  # imports; delay-load imports
        rva = table[index][0]
        while rva:
            at = offset(rva)
            entry = data[at:at + entry_size]
            if entry == bytes(entry_size):
                break
            names.append(name(struct.unpack_from("<I", entry, name_field)[0]))
            rva += entry_size
    return names


def missing(directory):
    """(file, DLL) for each import that is neither Windows' own nor a file beside it."""
    directory = Path(directory)
    shipped = {path.name.lower() for path in directory.rglob("*") if path.is_file()}
    problems = []
    for path in sorted(directory.rglob("*")):
        if not path.is_file() or path.suffix.lower() not in (".dll", ".exe"):
            continue
        names = imports(path.read_bytes())
        for dll in names or ():
            lower = dll.lower()
            if lower not in SYSTEM and not lower.startswith(SYSTEM_PREFIXES) and lower not in shipped:
                problems.append((path.relative_to(directory).as_posix(), dll))
    return problems


def main(arguments):
    if not arguments or arguments[0] in ("-h", "--help"):
        print(__doc__)
        return 0 if arguments else 2
    problems = [(directory, *problem) for directory in arguments for problem in missing(directory)]
    for directory, file, dll in problems:
        print(f"{directory}/{file} imports {dll}, which Windows doesn't have and the bundle doesn't ship")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
