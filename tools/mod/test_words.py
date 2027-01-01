#!/usr/bin/env python3
"""The table of our windows' words (crates/yo3-proto/src/words.txt): each text a movie, the connection DLL, the launcher
or the server shows is in it, each row is one somebody shows, and every language fills the same {0}, {1}. Hermetic."""
import glob
import os
import re
import unittest

import words

ROOT = os.path.join(words.HERE, "..", "..")


def sources():
    """(path, the name its calls have) of every source that shows our words."""
    for path in glob.glob(os.path.join(words.HERE, "flash", "*", "frame_1", "DoAction.as")) + glob.glob(os.path.join(words.HERE, "flash", "shared", "*.as")):
        yield path, "tr"
    for path in glob.glob(os.path.join(words.HERE, "*.h")) + [os.path.join(words.HERE, "auth.c")]:
        yield path, "yo3_tr"
    for crate in ("yo3-launcher", "yo3-proto", "yo3-server"):
        for path in glob.glob(os.path.join(ROOT, "crates", crate, "src", "**", "*.rs"), recursive=True):
            yield path, "said!"


def shown():
    found = {}
    for path, name in sources():
        with open(path, encoding="utf-8") as f:
            for key in words.called(f.read(), name):
                found.setdefault(key, os.path.relpath(path, ROOT))
    return found


def holes(text):
    return sorted(set(re.findall(r"\{\d\}", text)))


class Table(unittest.TestCase):
    def setUp(self):
        self.table = words.table()

    def test_every_text_shown_is_in_the_table(self):
        self.assertEqual({k: p for k, p in shown().items() if k not in self.table}, {})

    def test_every_row_is_shown_somewhere(self):
        # said() of a key kept in a constant or a match arm is found by its text in quotes.
        found = shown()
        rest = [k for k in self.table if k not in found]
        if rest:
            text = ""
            for path, _ in sources():
                with open(path, encoding="utf-8") as f:
                    text += f.read()
            rest = [k for k in rest if '"%s"' % k.replace('"', '\\"').replace("\n", "\\n") not in text]
        self.assertEqual(rest, [])

    def test_each_language_fills_what_english_does(self):
        for key, row in self.table.items():
            for code, text in zip(words.CODES, row):
                self.assertEqual(holes(text), holes(key), "%s: %r" % (code, key))
                self.assertTrue(text.strip(), "%s: %r is empty" % (code, key))
                # A line break is the window's layout, not the language's.
                self.assertEqual(text.count("<br>"), key.count("<br>"), "%s: %r" % (code, key))

    def test_the_lobbys_lines_hold_no_bar(self):
        # The server's lines to the windows are split at "|".
        self.assertEqual([k for k, row in self.table.items() if any("|" in t for t in [k] + row)], [])

    def test_the_dlls_words_are_made_from_the_table(self):
        with open(words.HEADER, encoding="utf-8") as f:
            self.assertEqual(f.read(), words.header(), "run tools/mod/words.py")


class Called(unittest.TestCase):
    def test_keys_in_order_once_and_not_from_comments(self):
        text = '// tr("no")\nx = tr("a \\"b\\"", 1) + tr("c\\nd");\ntr("c\\nd"); str("e");\n'
        self.assertEqual(words.called(text, "tr"), ['a "b"', "c\nd"])

    def test_c_strings_end_an_escape(self):
        self.assertEqual(words.c_string('é1"?'), '"\\303\\2511\\"\\077"')


if __name__ == "__main__":
    unittest.main()
