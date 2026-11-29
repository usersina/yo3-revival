#!/usr/bin/env python3
"""The print on the doll's shirt, as the "Artwork not found" card's model wears it: KAIBA / KORPORATION, a rule, and
MISSING ART DEPARTMENT, white on a transparent ground. `tools/models/doll.blender.py` runs it at the start of a build
and prints the picture on the shirt's front (the doll's committed textures carry it). Needs Pillow and the Noto Sans fonts (SIL Open Font
License; the picture is ours).

    python3 tools/models/doll-shirt.py [--fonts DIR] [--out FILE]
"""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
W, H = 640, 400  # the print's area on the chest, about 18 by 11 game units


def main(argv):
    if '-h' in argv or '--help' in argv:
        print(__doc__)
        return 0
    from PIL import Image, ImageDraw, ImageFont
    fonts = argv[argv.index('--fonts') + 1] if '--fonts' in argv else '/usr/share/fonts/noto'
    out = argv[argv.index('--out') + 1] if '--out' in argv else 'doll-shirt.png'
    font = lambda name, size: ImageFont.truetype(os.path.join(fonts, name), size)
    im = Image.new('L', (W, H), 0)
    d = ImageDraw.Draw(im)
    def fit(text, name, height, width):
        """The font of `name` whose capitals are `height` tall, narrowed to `width` if wider."""
        size = height
        f = font(name, size)
        while True:
            box = d.textbbox((0, 0), text, font=f)
            if box[2] - box[0] <= width and box[3] - box[1] <= height:
                return f, box
            size -= 2
            f = font(name, size)
    y = 8
    for text, name, height in (('KAIBA', 'NotoSans-CondensedBlackItalic.ttf', 150), ('KORPORATION', 'NotoSans-CondensedBold.ttf', 96)):
        f, box = fit(text, name, height, W - 24)
        d.text(((W - (box[2] - box[0])) / 2 - box[0], y - box[1]), text, font=f, fill=255)
        y += box[3] - box[1] + 22
    d.rectangle((40, y, W - 40, y + 9), fill=255)
    y += 9 + 22
    f, box = fit('MISSING ART DEPARTMENT', 'NotoSans-CondensedBold.ttf', 52, W - 80)
    d.text(((W - (box[2] - box[0])) / 2 - box[0], y - box[1]), 'MISSING ART DEPARTMENT', font=f, fill=255)
    im = im.crop((0, 0, W, min(H, y + box[3] - box[1] + 10)))  # the print alone, no empty band under it
    os.makedirs(os.path.dirname(out), exist_ok=True)
    im.save(out, optimize=True)
    print('wrote', out)
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
