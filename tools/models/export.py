#!/usr/bin/env python3
"""Exports a part from a .blend made on the starter file into a .glb, headless: `python3 tools/models/export.py FILE.blend
--collection hair --out hair.glb` (several --collection allowed; without them each non-empty part collection is exported
beside the file). It runs `blender --background FILE.blend --python tools/models/export-part.py`; export-part.py says which
mistakes it stops for. `task models:export -- FILE.blend --collection hair --out hair.glb`."""
import os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))


def main(argv):
    if not argv or argv[0] in ('-h', '--help'):
        print(__doc__); return 0 if argv else 2
    blend, rest = argv[0], argv[1:]
    if not os.path.isfile(blend): sys.exit('no such file: ' + blend)
    r = subprocess.run(['blender', '--background', blend, '--python', os.path.join(HERE, 'export-part.py'), '--'] + rest, capture_output=True, text=True)
    out = [l for l in (r.stdout + r.stderr).splitlines() if l.startswith(('wrote', 'not exported', '  ', 'nothing', 'no ')) or 'Error' in l]
    print('\n'.join(out) if out else (r.stdout + r.stderr)[-1500:])
    return r.returncode


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
