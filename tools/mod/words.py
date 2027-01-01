#!/usr/bin/env python3
"""The words of our windows in the game's seven languages (crates/yo3-proto/src/words.txt, one table for everything that
shows text in the game). make-flash.py gives each movie the rows its tr("...") calls name; this makes the connection
DLL's, tools/mod/words.h, from the yo3_tr("...") calls in tools/mod/*.h.

Usage:
  words.py            write words.h
  words.py --check    exit 1 when words.h is not what this makes

A key is the English text. Its languages come in the game's own order: Japanese, English, German, French, Italian,
Spanish, Korean (0 to 6)."""
import glob
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
TABLE = os.path.join(HERE, "..", "..", "crates", "yo3-proto", "src", "words.txt")
HEADER = os.path.join(HERE, "words.h")
CODES = ["ja", "de", "fr", "it", "es", "ko"]
# A whole string literal, its escapes with it: the languages of the sources spell \n and \" the same way.
LITERAL = r'"((?:[^"\\\n]|\\.)*)"'


def unescape(text):
    return text.replace("\\n", "\n").replace('\\"', '"').replace("\\\\", "\\")


def table(path=TABLE):
    """{key: [ja, de, fr, it, es, ko]}, in the file's order; stops at a row that isn't whole."""
    words, key = {}, None
    with open(path, encoding="utf-8") as f:
        for number, line in enumerate(f, 1):
            line = line.rstrip("\n")
            if line.startswith("#"):
                continue
            if not line:
                key = None
                continue
            text = line.replace("\\n", "\n")
            if key is None:
                key = text
                if key in words:
                    sys.exit("words.txt:%d: %r is there twice" % (number, key))
                words[key] = []
                continue
            at = len(words[key])
            if at >= len(CODES) or not text.startswith(CODES[at] + " "):
                sys.exit("words.txt:%d: expected %s" % (number, CODES[at] if at < len(CODES) else "an empty line"))
            words[key].append(text[3:])
    for key, row in words.items():
        if len(row) != len(CODES):
            sys.exit("words.txt: %r has no %s" % (key, CODES[len(row)]))
    return words


def english(key):
    return key.split("@")[0]


def row(key, words):
    """The key's seven texts, in the game's order."""
    if key not in words:
        sys.exit("words.txt has no %r" % key)
    said = words[key]
    return [said[0], english(key)] + said[1:]


def called(text, name):
    """The keys of the calls `name("...")` in a source, in order, each once; a comment's are none."""
    text = re.sub(r"(?m)^\s*(//|/?\*).*$", "", text)
    return list(dict.fromkeys(unescape(k) for k in re.findall(r"(?<![\w!])" + re.escape(name) + r"\(\s*" + LITERAL, text)))


def c_string(text):
    """UTF-8 bytes; an escape ends its piece, so a hex digit after it isn't read into it."""
    out = []
    for byte in text.encode("utf-8"):
        c = chr(byte)
        out.append("\\n" if c == "\n" else "\\" + c if c in '"\\' else c if 32 <= byte < 127 and c != "?" else "\\%03o" % byte)
    return '"' + "".join(out) + '"'


def header():
    words, keys = table(), []
    for path in sorted(glob.glob(os.path.join(HERE, "*.h")) + [os.path.join(HERE, "auth.c")]):
        if os.path.basename(path) in ("words.h", "flash-movies.h"):
            continue
        with open(path, encoding="utf-8") as f:
            keys += called(f.read(), "yo3_tr")
    lines = ["/* Made by tools/mod/words.py from crates/yo3-proto/src/words.txt: do not edit. */",
             "#ifndef YO3_WORDS_H", "#define YO3_WORDS_H",
             "static const struct { const char *key; const char *said[7]; } yo3_words[] = {"]
    for key in dict.fromkeys(keys):
        lines.append("    { %s, { %s } }," % (c_string(key), ", ".join(c_string(t) for t in row(key, words))))
    return "\n".join(lines + ["};", "#endif"]) + "\n"


def main():
    if sys.argv[1:2] in (["-h"], ["--help"]):
        print(__doc__)
        return 0
    made = header()
    if sys.argv[1:] == ["--check"]:
        have = open(HEADER, encoding="utf-8").read() if os.path.isfile(HEADER) else ""
        if made != have:
            print("words.py: words.h is not made from words.txt; run tools/mod/words.py")
            return 1
        return 0
    with open(HEADER, "w", encoding="utf-8") as f:
        f.write(made)
    return 0


if __name__ == "__main__":
    sys.exit(main())
