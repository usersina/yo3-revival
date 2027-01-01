#!/usr/bin/env python3
"""make-flash.py's #include: a script's shared code (tools/mod/flash/shared/) put in place before ffdec compiles it, and
the scripts that share the game's character list do include it. Hermetic (no ffdec)."""
import importlib.util
import os
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("make_flash", os.path.join(HERE, "make-flash.py"))
make_flash = importlib.util.module_from_spec(spec)
spec.loader.exec_module(make_flash)


class Include(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = self.tmp.name
        os.makedirs(os.path.join(self.root, "shared"))

    def tearDown(self):
        self.tmp.cleanup()

    def write(self, name, text):
        with open(os.path.join(self.root, name), "w") as f:
            f.write(text)

    def test_an_include_line_becomes_the_file(self):
        self.write("shared/a.as", "function a() {\n}\n")
        self.assertEqual(make_flash.expand('var x = 1;\n#include "shared/a.as"\na();\n', self.root),
                         "var x = 1;\nfunction a() {\n}\na();\n")

    def test_the_words_line_becomes_the_rows_its_calls_name(self):
        out = make_flash.with_words('#words\nx = tr("Cancel");\n')
        self.assertTrue(out.startswith('yo3Words["Cancel"] = ["\\u30AD'), out)
        self.assertIn('"Cancel", "Abbrechen", "Annuler"', out)
        self.assertTrue(out.endswith(';\nx = tr("Cancel");\n'))

    def test_a_script_without_words_is_left(self):
        self.assertEqual(make_flash.with_words("var x;\n"), "var x;\n")

    def test_words_without_the_include_are_refused(self):
        with self.assertRaises(SystemExit):
            make_flash.with_words('x = tr("Cancel");\n')

    def test_a_word_not_in_the_table_is_refused(self):
        with self.assertRaises(SystemExit):
            make_flash.with_words('#words\nx = tr("No such words of ours");\n')

    def test_includes_nest(self):
        self.write("shared/a.as", '#include "shared/b.as"\nvar a;\n')
        self.write("shared/b.as", "var b;\n")
        self.assertEqual(make_flash.expand('#include "shared/a.as"\n', self.root), "var b;\nvar a;\n")

    def test_a_comment_mentioning_include_is_left(self):
        text = '// put in place of the #include line\nvar x;\n'
        self.assertEqual(make_flash.expand(text, self.root), text)

    def test_a_missing_file_or_a_path_outside_the_folder_stops(self):
        for line in ('#include "shared/none.as"\n', '#include "../make-flash.py"\n'):
            with self.assertRaises(SystemExit):
                make_flash.expand(line, self.root)

    def test_a_file_including_itself_stops(self):
        self.write("shared/a.as", '#include "shared/a.as"\n')
        with self.assertRaises(SystemExit):
            make_flash.expand('#include "shared/a.as"\n', self.root)

    def test_both_character_lists_share_one_keeper(self):
        # #135: Kaiba Corporation's list and the Tag Duel Hall's picker keep the rows' names and the scrollbar the same way.
        for movie in ("kaiba-tag", "tag-team"):
            with open(os.path.join(make_flash.FLASH, movie, "frame_1", "DoAction.as")) as f:
                text = f.read()
            self.assertIn('#include "shared/npc-list.as"', text, movie)
            self.assertIn("yo3KeepNpcList(", make_flash.expand(text), movie)


if __name__ == "__main__":
    unittest.main()
