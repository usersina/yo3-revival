#!/usr/bin/env python3
"""tools/release/game-check.py: what makes its record stale (no game)."""
import importlib.util
import subprocess
import tempfile
import unittest
from pathlib import Path

SPEC = importlib.util.spec_from_file_location('game_check', Path(__file__).with_name('game-check.py'))
check = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(check)


class GameCheck(unittest.TestCase):
    def test_a_changed_added_or_removed_input_makes_the_record_stale(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            subprocess.run(['git', 'init', '-q', tmp], check=True)
            (root / 'tools/mod').mkdir(parents=True)
            (root / 'tools/mod/a.h').write_text('1')
            (root / 'README.md').write_text('1')
            first = check.fingerprint(root)
            self.assertIsNone(check.problem({'inputs': first}, first))
            (root / 'README.md').write_text('2')
            self.assertEqual(check.fingerprint(root), first, 'other files don\'t matter')
            (root / 'tools/mod/b.h').write_text('1')
            added = check.fingerprint(root)
            self.assertIn('changed since', check.problem({'inputs': first, 'date': '2026-12-23'}, added))
            (root / 'tools/mod/b.h').unlink()
            self.assertEqual(check.fingerprint(root), first)
            (root / 'tools/mod/a.h').write_text('2')
            self.assertNotEqual(check.fingerprint(root), first)

    def test_no_record_is_a_problem(self):
        self.assertIn('no record', check.problem(None, 'x'))


if __name__ == '__main__':
    unittest.main()
