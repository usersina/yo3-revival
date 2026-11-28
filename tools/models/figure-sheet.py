#!/usr/bin/env python3
"""A labelled contact sheet of composed figures: runs `cargo run -p yo3-data --example figure_sheet` (the game's files are
needed) and writes each cell's label on it. `figure-sheet.py OUT.png [--head] [--window X,Y,H] [--cols N] [--set 46|tpose] [--donor N]
(--npcs FILE | SPEC...)`, a SPEC being `avatar:mh001+mh0100,mf001,mb001+mb0010,scale=0.9,width=1.1`, `mannequin` or
`donor`. `--window X,Y,H` makes square 256 px cells of that centre and height in world units (a close-up). `--labels a,b,c` names the cells (default: the NPC's name or the spec)."""
import subprocess, sys
from PIL import Image, ImageDraw

def main():
    if len(sys.argv) < 3 or sys.argv[1] in ('-h', '--help'):
        print(__doc__); return
    out, rest = sys.argv[1], sys.argv[2:]
    labels = None
    if '--labels' in rest:
        i = rest.index('--labels'); labels = rest[i + 1].split(','); del rest[i:i + 2]
    cols = int(rest[rest.index('--cols') + 1]) if '--cols' in rest else 6
    head = '--head' in rest
    run = subprocess.run(['cargo', 'run', '-q', '-p', 'yo3-data', '--example', 'figure_sheet', '--', out] + rest,
                         capture_output=True, text=True)
    if run.returncode:
        sys.exit(run.stderr)
    cells = [l.split('\t') for l in run.stdout.splitlines() if l.count('\t') == 2]
    img = Image.open(out).convert('RGB')
    import os
    cw, ch = (256, 256) if '--window' in rest else ((360, 360) if os.environ.get('YO3_SHEET_BIG') else (200, 200)) if head else (180, 360)
    d = ImageDraw.Draw(img)
    for i, (_, name, spec) in enumerate(cells):
        text = labels[i] if labels else (name if name != spec else spec.replace('avatar:', ''))
        x, y = (i % cols) * cw + 3, (i // cols) * ch + 3
        d.rectangle([x - 2, y - 2, x + 6 * len(text) + 2, y + 11], fill=(0, 0, 0))
        d.text((x, y), text, fill=(255, 255, 0))
    img.save(out)

main()
