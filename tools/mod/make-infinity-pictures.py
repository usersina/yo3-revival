#!/usr/bin/env python3
"""The duel's "∞" pictures (tools/mod/duel-numbers.h): the connection DLL carries them inside itself, as the C header
infinity-pictures.h, and shows them where the game's own digits have no ∞:

  lp-infinity.png            the LP disc, for ∞ LP (in place of the LP counter's five digits)
  damage-infinity-loss.png   the damage pop-up of an ∞ loss ("-∞", red as the game's loss digits)
  damage-infinity-gain.png   the damage pop-up of an ∞ gain ("∞", cyan as the game's gain digits)
  k-lp.png, k-damage-loss.png, k-damage-gain.png   the "k" after those digits for a finite number above 99,999 ("150k")

and, into type-pictures.h, the Types the game never had (tools/mod/new-types.h):

  type-{illusion,creator-god,wyrm,yokai}.png    the card panel's Type picture (16x16 on screen)
  field-{illusion,creator-god,wyrm,yokai}.png   the duel field's Type label under a monster

and, into tag-pictures.h, Edit Deck's mark on the printed cards the game never had (tools/mod/card-tags.h, #146):

  more-mark.png   "MORE!" on a More card's trunk row, as the game's own "NEW!" (64x32, shown at its own size)

Usage:
  make-infinity-pictures.py           the headers from the PNGs in tools/mod/art/ (after changing one)
  make-infinity-pictures.py --check   exit 1 when a header is not made from them

Each picture: a PNG with an alpha channel (colour type 6, 8 bits) on a transparent background, drawn at four times the
screen's size (the DLL shows it at 25%, its middle on the middle of the digits it replaces). Each has its source SVG beside
it (tools/mod/art/README.md: the specs and how to render them)."""
import sys as _sys
if _sys.argv[1:2] in (["-h"], ["--help"]):
    print(__doc__); raise SystemExit(0)
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ART = os.path.join(HERE, "art")
HEADER = os.path.join(HERE, "infinity-pictures.h")
TYPE_HEADER = os.path.join(HERE, "type-pictures.h")
# (file in art/, the C name of its bytes, of its width and of its height)
PICTURES = [
    ("lp-infinity.png", "yo3_lp_infinity_png", "YO3_LP_INFINITY_W", "YO3_LP_INFINITY_H"),
    ("damage-infinity-loss.png", "yo3_damage_loss_png", "YO3_DAMAGE_LOSS_W", "YO3_DAMAGE_LOSS_H"),
    ("damage-infinity-gain.png", "yo3_damage_gain_png", "YO3_DAMAGE_GAIN_W", "YO3_DAMAGE_GAIN_H"),
    ("k-lp.png", "yo3_k_lp_png", "YO3_K_LP_W", "YO3_K_LP_H"),
    ("k-damage-loss.png", "yo3_k_loss_png", "YO3_K_LOSS_W", "YO3_K_LOSS_H"),
    ("k-damage-gain.png", "yo3_k_gain_png", "YO3_K_GAIN_W", "YO3_K_GAIN_H"),
]
TYPE_PICTURES = [
    ("type-illusion.png", "yo3_type_illusion_png", "YO3_TYPE_ILLUSION_W", "YO3_TYPE_ILLUSION_H"),
    ("type-creator-god.png", "yo3_type_creator_god_png", "YO3_TYPE_CREATOR_GOD_W", "YO3_TYPE_CREATOR_GOD_H"),
    ("type-wyrm.png", "yo3_type_wyrm_png", "YO3_TYPE_WYRM_W", "YO3_TYPE_WYRM_H"),
    ("type-yokai.png", "yo3_type_yokai_png", "YO3_TYPE_YOKAI_W", "YO3_TYPE_YOKAI_H"),
    ("field-illusion.png", "yo3_field_illusion_png", "YO3_FIELD_ILLUSION_W", "YO3_FIELD_ILLUSION_H"),
    ("field-creator-god.png", "yo3_field_creator_god_png", "YO3_FIELD_CREATOR_GOD_W", "YO3_FIELD_CREATOR_GOD_H"),
    ("field-wyrm.png", "yo3_field_wyrm_png", "YO3_FIELD_WYRM_W", "YO3_FIELD_WYRM_H"),
    ("field-yokai.png", "yo3_field_yokai_png", "YO3_FIELD_YOKAI_W", "YO3_FIELD_YOKAI_H"),
]
TAG_HEADER = os.path.join(HERE, "tag-pictures.h")
TAG_PICTURES = [
    ("more-mark.png", "yo3_more_mark_png", "YO3_MORE_MARK_W", "YO3_MORE_MARK_H"),
]
# (header, its pictures, its include guard)
HEADERS = [(HEADER, PICTURES, "YO3_INFINITY_PICTURES_H"), (TYPE_HEADER, TYPE_PICTURES, "YO3_TYPE_PICTURES_H"),
           (TAG_HEADER, TAG_PICTURES, "YO3_TAG_PICTURES_H")]


def size(data):
    """(width, height, colour type) of a PNG, or ValueError."""
    if data[:8] != b"\x89PNG\r\n\x1a\n" or data[12:16] != b"IHDR":
        raise ValueError("not a PNG")
    width, height, depth, kind = struct.unpack(">IIBB", data[16:26])
    return width, height, kind


def header(pictures, spec=PICTURES, guard="YO3_INFINITY_PICTURES_H"):
    """The header for `pictures`: [(file name, bytes)] in `spec`'s order."""
    lines = ["/* Made by tools/mod/make-infinity-pictures.py from the PNGs in tools/mod/art/: do not edit. */",
             f"#ifndef {guard}", f"#define {guard}"]
    for (name, data), (_, array, w, h) in zip(pictures, spec):
        width, height, kind = size(data)
        if kind != 6:
            raise ValueError(f"{name} needs an alpha channel (PNG colour type 6, RGBA)")
        lines += [f"/* {name} */", f"#define {w} {width}", f"#define {h} {height}",
                  f"static const unsigned char {array}[{len(data)}] = {{"]
        for i in range(0, len(data), 24):
            lines.append("    " + ",".join("0x%02x" % b for b in data[i:i + 24]) + ",")
        lines.append("};")
    lines += ["#endif", ""]
    return "\n".join(lines)


def read(spec=PICTURES):
    out = []
    for name, *_ in spec:
        with open(os.path.join(ART, name), "rb") as f:
            out.append((name, f.read()))
    return out


def main(args):
    status = 0
    for path, spec, guard in HEADERS:
        text = header(read(spec), spec, guard)
        if "--check" in args:
            current = open(path).read() if os.path.exists(path) else ""
            if current != text:
                print(f"{os.path.basename(path)} is not made from tools/mod/art/: run tools/mod/make-infinity-pictures.py", file=sys.stderr)
                status = 1
            continue
        with open(path, "w") as f:
            f.write(text)
        for name, data in read(spec):
            width, height, _ = size(data)
            print(f"{name}: {width}x{height}, {len(data)} bytes")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
