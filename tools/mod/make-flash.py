#!/usr/bin/env python3
"""Revival's own Flash movies, which the connection DLL loads into the game's screens (ActionScript 2, our code: no
Konami data). Each movie is a folder of scripts in tools/mod/flash/ laid out as ffdec exports them (frame_1/DoAction.as),
compiled into a one-frame SWF, kept beside it (tools/mod/flash/NAME.swf), and carried inside the DLL as the C header
flash-movies.h:

  tag-hall     the Tag Duel Hall's tile on the map (#97, tools/mod/tag-hall.h), carried by the DLL
  tag-team     the Hall's team screen's script (#97): yo3-data puts it on the game's kaiba_main.swf on the player's
               machine (yo3_data::swf::with_timeline), so only our script is in the repo
  kaiba-tag    Kaiba Corporation's start of the Hall's tag duel (#97): yo3-data adds it after the game's own script
               in a copy of kaiba_main.swf (yo3_data::swf::with_script)
  type-list    the declare-a-Type dialog's rows of the Types the game never had (tools/mod/new-types.h), carried by
               the DLL
  type-filter  Edit Deck's Filter by Type with those Types' buttons (tools/mod/new-types.h), carried by the DLL
  card-order   a card list that is an order (cards put back on the Deck, chain links): its cards dragged into
               their order and a Confirm (tools/mod/card-places.h), carried by the DLL
  controller-pad  the anime Enemy Controller's commands pressed on a pad over the number dialog
               (tools/mod/card-places.h), carried by the DLL
  card-tags    Edit Deck's card tags: each trunk row's pills (copies of the game's own) and its right-click to the game's
               Tag dialog (tools/mod/card-tags.h), carried by the DLL
  tag-filter   Edit Deck's Filter by Tag with the server's Destiny, Ace and Trump (tools/mod/card-tags.h), carried by
               the DLL
  deck-tags    Edit Deck's Main, Extra and Side Deck cards: their tags as small pills in the game's colours, the game's
               right-click hint, and a right-click to the Tag dialog (tools/mod/card-tags.h), carried by the DLL
  info-tags    the card info panel's tags: pills with their names above the card's ATK/DEF line (tools/mod/card-tags.h),
               carried by the DLL
  card-places  the duel's card list: each card's place (Hand, Deck, Graveyard) above it (tools/mod/card-places.h),
               carried by the DLL
  chain-banner the banner over a chain answered on the field: the Ritual banner without its empty star box
               (tools/mod/card-places.h), carried by the DLL
  name-search  the duel's card name search (The True Name): the list follows the text as it is typed, a Fuzzy switch
               left of the reset button, and the cards' ATK/DEF in a font the window has (tools/mod/card-places.h),
               carried by the DLL
  present-send Send a Present (#136): a button in the Player Information window and the present's screen over it
               (tools/mod/present-send.h), carried by the DLL
  kit          the game's own windows and buttons in pieces for our dialogs and the lobby (flash_kit.py makes it, no
               script): yo3-data serves it and puts it into the lobby's movie
  destiny-draw Destiny Draw's moment: the duel fades to black and the card comes up in a gold glow, turns over and goes
               to its hand (tools/mod/destiny-draw.h), carried by the DLL
  tag-think    a tag duel's thinking bubble beside the partner's head, in place of "Now Thinking" (#97,
               tools/mod/tag-duel.h), carried by the DLL
  deck-desk    Edit Deck's Import, Export and Problems buttons and their dialogs (#154, tools/mod/deck-desk.h), carried by
               the DLL
  delete-name  Select Player's Delete asking for the player's name instead of the password (tools/mod/delete-name.h),
               carried by the DLL
  janken-watch a tag duel partner's janken: the leaders' throws live, its own hands only to look at (tools/mod/tag-hall.h),
               carried by the DLL

Usage:
  make-flash.py [NAME...]  compile every movie (or the NAMEs) (needs ffdec: JPEXS Free Flash Decompiler, -importScript) and write the
                           header
  make-flash.py --check    exit 1 when the header is not made from the SWFs kept in tools/mod/flash/ (no ffdec)

A script may share code with others: a line `#include "shared/FILE.as"` (a path under tools/mod/flash/) is replaced by
that file's text before compiling (shared/npc-list.as: the game's character list, in kaiba-tag and tag-team).

A script that shows words says them with tr("...") (shared/words.as): its rows of crates/yo3-proto/src/words.txt, the
same in the game's seven languages, are put in it (words.py).

The SWF before compiling: version 8 (AS2), 1024x768, 30 fps, one frame with an empty DoAction that ffdec fills."""
import sys as _sys
if _sys.argv[1:2] in (["-h"], ["--help"]):
    print(__doc__); raise SystemExit(0)
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import flash_kit  # noqa: E402
import words as word_table  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
FLASH = os.path.join(HERE, "flash")
HEADER = os.path.join(HERE, "flash-movies.h")
# (folder and SWF name in flash/, the C name of its bytes)
MOVIES = [("tag-hall", "yo3_tag_hall_swf"), ("tag-team", None), ("kaiba-tag", None), ("duel-menu", None), ("kit", None), ("type-list", "yo3_type_list_swf"),
          ("type-filter", "yo3_type_filter_swf"), ("card-tags", "yo3_card_tags_swf"), ("tag-filter", "yo3_tag_filter_swf"),
          ("deck-tags", "yo3_deck_tags_swf"), ("info-tags", "yo3_info_tags_swf"),
          ("card-places", "yo3_card_places_swf"), ("chain-banner", "yo3_chain_banner_swf"),
          ("card-order", "yo3_card_order_swf"),
          ("controller-pad", "yo3_controller_pad_swf"), ("name-search", "yo3_name_search_swf"),
          ("destiny-draw", "yo3_destiny_draw_swf"), ("present-send", "yo3_present_send_swf"),
          ("tag-think", "yo3_tag_think_swf"), ("deck-desk", "yo3_deck_desk_swf"),
          ("delete-name", "yo3_delete_name_swf"),
          ("janken-watch", "yo3_janken_watch_swf")]


def tag(code, body):
    if len(body) < 63:
        return struct.pack("<H", code << 6 | len(body)) + body
    return struct.pack("<HI", code << 6 | 0x3F, len(body)) + body


def rect(xmin, xmax, ymin, ymax, nbits=16):
    bits = format(nbits, "05b") + "".join(format(v, "0%db" % nbits) for v in (xmin, xmax, ymin, ymax))
    bits += "0" * ((8 - len(bits) % 8) % 8)
    return int(bits, 2).to_bytes(len(bits) // 8, "big")


def blank():
    """A one-frame AS2 SWF whose DoAction is empty."""
    body = rect(0, 1024 * 20, 0, 768 * 20) + struct.pack("<HH", 30 << 8, 1)
    body += tag(69, struct.pack("<I", 0))  # FileAttributes: AS1/2
    body += tag(12, b"\x00")  # DoAction: ActionEnd only
    body += tag(1, b"")  # ShowFrame
    body += tag(0, b"")  # End
    return b"FWS" + bytes([8]) + struct.pack("<I", 8 + len(body)) + body


INCLUDE = re.compile(r'^#include "([^"]+)"[ \t]*$', re.M)


def expand(text, root=FLASH, seen=()):
    """The script with each `#include "PATH"` line replaced by the file at root/PATH (itself expanded)."""
    def one(match):
        path = os.path.normpath(os.path.join(root, match.group(1)))
        if not path.startswith(os.path.normpath(root) + os.sep) or not os.path.isfile(path):
            sys.exit("make-flash.py: #include %s: no such file under %s" % (match.group(1), root))
        if path in seen:
            sys.exit("make-flash.py: #include %s includes itself" % match.group(1))
        with open(path, encoding="utf-8") as f:
            return expand(f.read(), root, seen + (path,)).rstrip("\n")
    return INCLUDE.sub(one, text)


def with_words(text):
    """The script with the rows of words.txt its tr("...") calls name in place of shared/words.as' `#words` line, as
    ActionScript, its text escaped."""
    def literal(s):
        return '"' + "".join("\\n" if c == "\n" else "\\" + c if c in '"\\' else c if " " <= c <= "~" else "\\u%04X" % ord(c) for c in s) + '"'
    keys = word_table.called(text, "tr")
    if "#words\n" not in text:
        if keys:
            sys.exit('make-flash.py: a script with tr("...") needs #include "shared/words.as"')
        return text
    table = word_table.table()
    rows = ["yo3Words[%s] = [%s];" % (literal(k), ", ".join(literal(t) for t in word_table.row(k, table))) for k in keys]
    return text.replace("#words\n", "\n".join(rows) + "\n", 1)


def compile_movie(name):
    if name == "kit":
        with open(os.path.join(FLASH, "kit.swf"), "wb") as f:
            f.write(flash_kit.movie())
        return
    ffdec = shutil.which("ffdec")
    if not ffdec:
        sys.exit("make-flash.py: ffdec (JPEXS Free Flash Decompiler) is needed to compile; --check needs none")
    with tempfile.TemporaryDirectory() as tmp:
        empty = os.path.join(tmp, "blank.swf")
        with open(empty, "wb") as f:
            f.write(blank())
        out = os.path.join(FLASH, name + ".swf")
        scripts = os.path.join(tmp, name)
        shutil.copytree(os.path.join(FLASH, name), scripts)
        for folder, _, files in os.walk(scripts):
            for file in files:
                if file.endswith(".as"):
                    path = os.path.join(folder, file)
                    with open(path, encoding="utf-8") as f:
                        text = f.read()
                    with open(path, "w", encoding="utf-8") as f:
                        f.write(with_words(expand(text)))
        run = subprocess.run([ffdec, "-importScript", empty, out, scripts], capture_output=True, text=True)
        if run.returncode != 0 or not os.path.isfile(out):
            sys.exit("make-flash.py: ffdec could not compile %s:\n%s%s" % (name, run.stdout, run.stderr))


def header():
    lines = ["/* Made by tools/mod/make-flash.py from the SWFs in tools/mod/flash/ (our own ActionScript): do not edit. */",
             "#ifndef YO3_FLASH_MOVIES_H", "#define YO3_FLASH_MOVIES_H"]
    for name, symbol in MOVIES:
        if not symbol:
            continue
        with open(os.path.join(FLASH, name + ".swf"), "rb") as f:
            data = f.read()
        if data[:3] not in (b"FWS", b"CWS"):
            sys.exit("make-flash.py: %s.swf is not a SWF" % name)
        lines.append("static const unsigned char %s[%d] = {" % (symbol, len(data)))
        for i in range(0, len(data), 24):
            lines.append("    " + ",".join("0x%02x" % b for b in data[i:i + 24]) + ",")
        lines.append("};")
    lines.append("#endif")
    return "\n".join(lines) + "\n"


def main():
    if sys.argv[1:] == ["--check"]:
        made = header()
        have = open(HEADER).read() if os.path.isfile(HEADER) else ""
        if made != have:
            print("make-flash.py: flash-movies.h is not made from tools/mod/flash/*.swf; run tools/mod/make-flash.py")
            return 1
        return 0
    for name, _ in MOVIES:
        if not sys.argv[1:] or name in sys.argv[1:]:
            compile_movie(name)
    with open(HEADER, "w") as f:
        f.write(header())
    return 0


if __name__ == "__main__":
    sys.exit(main())
