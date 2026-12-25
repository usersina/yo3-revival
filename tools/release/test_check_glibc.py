#!/usr/bin/env python3
"""The Linux bundle check: functions newer than Ubuntu 22.04's libraries are named, older and unversioned ones pass."""
import importlib.util
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("check_glibc", HERE / "check-glibc.py")
check = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(check)

ROW = "0000000000000000 {kind}   DF *UND*\t0000000000000000 {version} {name}\n"


def table(*rows):
    return "\nyo3-revival:     file format elf64-x86-64\n\nDYNAMIC SYMBOL TABLE:\n" + "".join(
        ROW.format(kind=kind, version=version, name=name) for kind, version, name in rows)


class TooNew(unittest.TestCase):
    def test_the_functions_that_stopped_v0_1_75(self):
        rows = table((" ", "(GLIBC_2.43)", "atan2f"), ("w", "(GLIBC_2.39)", "pidfd_spawnp"), (" ", "(GLIBC_2.35)", "hypotf"))
        self.assertEqual(check.too_new(rows), [("atan2f", "GLIBC_2.43"), ("pidfd_spawnp", "GLIBC_2.39")])

    def test_versions_compare_as_numbers(self):
        self.assertEqual(check.too_new(table((" ", "(GLIBC_2.4)", "a"), (" ", "(GLIBC_2.2.5)", "b"), (" ", "(GCC_4.2.0)", "c"))), [])
        self.assertEqual(check.too_new(table((" ", "(GLIBC_2.100)", "a"))), [("a", "GLIBC_2.100")])

    def test_the_c_plus_plus_library(self):
        rows = table((" ", "(GLIBCXX_3.4.30)", "old"), (" ", "(GLIBCXX_3.4.31)", "new"), (" ", "(CXXABI_1.3.15)", "abi"))
        self.assertEqual(check.too_new(rows), [("abi", "CXXABI_1.3.15"), ("new", "GLIBCXX_3.4.31")])

    def test_unversioned_and_defined_symbols_pass(self):
        rows = table((" ", "            ", "__gmon_start__"))
        rows += "0000000000016f80 g    DF .text\t0000000000000057  GLIBC_2.43  acosf\n"
        self.assertEqual(check.too_new(rows), [])

    def test_a_folder_without_programs_fails(self):
        with tempfile.TemporaryDirectory() as folder:
            (Path(folder) / "README.md").write_text("no programs")
            self.assertEqual(len(check.check(folder)), 1)


if __name__ == "__main__":
    unittest.main()
