#!/usr/bin/env python3
"""The bundle import check: a DLL importing a runtime the bundle doesn't ship fails, Windows' own DLLs and shipped
files pass."""
import importlib.util
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("check_imports", HERE / "check-imports.py")
check = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(check)


def pe(names, wide=False, delayed=()):
    """A minimal PE file (PE32, or PE32+ when wide) with one section holding import and delay-load directories."""
    section_rva, section_raw = 0x1000, 0x200
    body = bytearray()
    def put(blob):
        at = len(body); body.extend(blob); return section_rva + at
    def text(value):
        return put(value.encode() + b"\0")
    imports = [text(name) for name in names]
    delays = [text(name) for name in delayed]
    while len(body) % 4:
        body.append(0)
    import_rva = put(b"".join(struct.pack("<IIIII", 0, 0, 0, rva, 0) for rva in imports) + bytes(20))
    delay_rva = put(b"".join(struct.pack("<8I", 1, rva, 0, 0, 0, 0, 0, 0) for rva in delays) + bytes(32)) if delayed else 0
    optional_size = 240 if wide else 224
    header = bytearray(0x40)
    header[:2] = b"MZ"
    struct.pack_into("<I", header, 0x3C, 0x40)
    header += b"PE\0\0" + struct.pack("<HHIIIHH", 0x8664 if wide else 0x14C, 1, 0, 0, 0, optional_size, 0x2022)
    optional = bytearray(optional_size)
    struct.pack_into("<H", optional, 0, 0x20B if wide else 0x10B)
    directories = 112 if wide else 96
    struct.pack_into("<II", optional, directories + 8, import_rva, 20 * (len(names) + 1))
    if delayed:
        struct.pack_into("<II", optional, directories + 8 * 13, delay_rva, 32 * (len(delayed) + 1))
    header += optional
    header += b".idata\0\0" + struct.pack("<IIII", len(body), section_rva, len(body), section_raw) + bytes(16)
    return bytes(header.ljust(section_raw, b"\0") + body)


class Imports(unittest.TestCase):
    def test_reads_imports_and_delay_loads_of_32_and_64_bit_files(self):
        for wide in (False, True):
            self.assertEqual(check.imports(pe(["KERNEL32.dll", "msvcrt.dll"], wide, ["USER32.dll"])),
                             ["KERNEL32.dll", "msvcrt.dll", "USER32.dll"])
        self.assertIsNone(check.imports(b"#!/bin/sh\n"))

    def test_a_runtime_the_bundle_does_not_ship_fails_the_release(self):
        with tempfile.TemporaryDirectory() as tmp:
            bundle = Path(tmp)
            (bundle / "yo3-auth.dll").write_bytes(pe(["KERNEL32.dll", "msvcrt.dll", "libgcc_s_dw2-1.dll"]))
            (bundle / "yo3-revival.exe").write_bytes(pe(["kernel32.dll", "api-ms-win-core-synch-l1-2-0.dll", "yo3-own.dll"], True))
            (bundle / "docs").mkdir()
            (bundle / "docs" / "yo3-own.dll").write_bytes(pe(["ntdll.dll"], True))
            (bundle / "README.md").write_text("not a program")
            self.assertEqual(check.missing(bundle), [("yo3-auth.dll", "libgcc_s_dw2-1.dll")])
            run = subprocess.run([sys.executable, str(HERE / "check-imports.py"), str(bundle)], capture_output=True, text=True)
            self.assertEqual(run.returncode, 1)
            self.assertIn("libgcc_s_dw2-1.dll", run.stdout)
            (bundle / "libgcc_s_dw2-1.dll").write_bytes(pe(["KERNEL32.dll"]))
            self.assertEqual(check.missing(bundle), [])


if __name__ == "__main__":
    unittest.main()
