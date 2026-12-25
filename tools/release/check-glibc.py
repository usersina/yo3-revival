#!/usr/bin/env python3
"""Every Linux program in a bundle starts on the oldest distribution the guides name: Ubuntu 22.04 (glibc 2.35), so also
Debian 12 (2.36) and Ubuntu 24.04 (2.39). The loader refuses a whole program for one function newer than its glibc, and
a build takes the newest versions its own system has: Desktop up to v0.1.75 needed glibc 2.43, the server 2.39.

usage: check-glibc.py DIRECTORY...   (exit 1 and one line per function that is too new; needs binutils' objdump)

A glibc function it names goes in crates/yo3-tunnel/src/old_glibc.rs."""
import os
import re
import subprocess
import sys
from pathlib import Path

# Ubuntu 22.04's: glibc 2.35, and GCC 12's libstdc++ and libgcc.
NEWEST = {"GLIBC": (2, 35), "GLIBCXX": (3, 4, 30), "CXXABI": (1, 3, 13), "GCC": (12, 0, 0)}
# An undefined symbol of `objdump -T`: "0000000000000000  w   DF *UND*  0000000000000000 (GLIBC_2.39) pidfd_getpid"
SYMBOL = re.compile(r"\*UND\*\s+[0-9a-f]+\s+\(?([A-Z]+)_([0-9][0-9.]*)\)?\s+(\S+)")


def too_new(table):
    """(function, version) of each symbol in an `objdump -T` table that the oldest distribution doesn't have."""
    found = []
    for library, version, name in SYMBOL.findall(table):
        if library in NEWEST and tuple(int(n) for n in version.split(".")) > NEWEST[library]:
            found.append((name, f"{library}_{version}"))
    return sorted(set(found))


def programs(directory):
    for path in sorted(Path(directory).rglob("*")):
        if path.is_file() and not path.is_symlink():
            with path.open("rb") as f:
                if f.read(4) == b"\x7fELF":
                    yield path


def check(directory):
    """The problems of a bundle folder, one line each."""
    found = list(programs(directory))
    if not found:
        return [f"{directory}: no Linux programs in it"]
    problems = []
    for path in found:
        table = subprocess.run(["objdump", "-T", str(path)], env={**os.environ, "LC_ALL": "C"}, check=True,
                               capture_output=True, text=True).stdout
        problems += [f"{path}: {name} needs {version}" for name, version in too_new(table)]
    return problems


def main():
    if len(sys.argv) < 2 or sys.argv[1] in ("-h", "--help"):
        print(__doc__)
        sys.exit(0 if len(sys.argv) > 1 else 2)
    problems = [line for directory in sys.argv[1:] for line in check(directory)]
    print("\n".join(problems) or "every Linux program starts on glibc 2.35 and newer")
    sys.exit(bool(problems))


if __name__ == "__main__":
    main()
