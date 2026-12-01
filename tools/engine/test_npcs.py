#!/usr/bin/env python3
"""tools/engine/npcs.py: the NPC files (engine/added/npcs/) as they are pass their schemas, and the check finds what an
editor's mistake would be (a field misspelt, a wrong type, a file named for another slot, a slot used twice)."""
import json, os, shutil, sys, tempfile, unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import npcs

A = {'slot': 30, 'name': "Jim 'Crocodile' Cook", 'help': 'H', 'series': 1, 'body': 5, 'figure': 'mannequin',
     'ace': 'Sand Moth', 'levels': [{'title': 'T', 'deck': ['Sand Moth']}] * 3, 'lines': {'0': 'Hi'}}
G = {'slot': 1, 'name': 'Seto Kaiba', 'ace': 'Blue-Eyes White Dragon', 'levels': [{'anime_deck': ['Blue-Eyes White Dragon']}] * 3}


class Files(unittest.TestCase):
    def setUp(self):
        self.root = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.root)
        for kind, npc in (('custom', A), ('game', G)):
            os.makedirs(os.path.join(self.root, kind))
            self.write(kind, npc)

    def write(self, kind, npc, name=None):
        path = os.path.join(self.root, kind, name or npcs.file_name(npc))
        with open(path, 'w', encoding='utf-8') as f: f.write(npcs.dump(npc, kind))
        return path

    def test_the_repos_npc_files_pass(self):
        self.assertEqual(npcs.check(), [])
        doc = npcs.load()
        self.assertEqual([n['slot'] for n in doc['game_npcs']], list(range(25)))
        self.assertTrue(all('$schema' not in n for n in doc['npcs'] + doc['game_npcs']))

    def test_a_file_is_named_by_slot_and_name_and_points_at_its_schema(self):
        self.assertEqual(npcs.file_name(A), '30-jim-crocodile-cook.json')
        text = npcs.dump(A, 'custom')
        self.assertTrue(text.startswith('{\n "$schema": "../../schemas/npc.schema.json",\n "slot": 30,'))
        self.assertEqual(json.loads(npcs.dump(G, 'game'))['$schema'], '../../schemas/game-npc.schema.json')

    def test_load_and_find_read_them_without_the_schema_key(self):
        self.assertEqual(npcs.check(self.root), [])
        self.assertEqual(npcs.load(self.root), {'npcs': [A], 'game_npcs': [G]})
        n, path = npcs.find('JIM \'CROCODILE\' COOK', self.root)
        self.assertEqual((n, os.path.basename(path)), (A, '30-jim-crocodile-cook.json'))
        self.assertEqual(npcs.find('30', self.root)[0], A)
        with self.assertRaises(SystemExit): npcs.find('Seto Kaiba', self.root)     # the game's are not custom NPCs

    def test_the_check_names_each_mistake(self):
        self.write('custom', {**A, 'ace': 3, 'serie': 1, 'levels': A['levels'][:2], 'lines': {'x': 'Hi'}})
        bad = '\n'.join(npcs.check(self.root))
        self.assertIn('ace: 3 is not a string', bad)
        self.assertIn('`serie` is not a field here', bad)
        self.assertIn('levels: fewer than 3 items', bad)
        self.assertIn("lines.x (name): 'x' does not match", bad)
        self.write('game', {**G, 'slot': 30, 'levels': [{'deck': []}] * 3})
        bad = '\n'.join(npcs.check(self.root))
        self.assertIn('slot: 30 is above 24', bad)
        self.assertIn('levels[0]: `anime_deck` is missing', bad)

    def test_the_check_finds_a_wrong_name_a_shared_slot_and_a_stale_schema_path(self):
        self.write('custom', A, '31-someone.json')
        bad = '\n'.join(npcs.check(self.root))
        self.assertIn('31-someone.json: should be named 30-jim-crocodile-cook.json', bad)
        self.assertIn('slot 30 is', bad)
        path = self.write('game', G)
        with open(path, 'w', encoding='utf-8') as f: json.dump({'$schema': 'npc.schema.json', **G}, f)
        self.assertIn("`$schema` should be '../../schemas/game-npc.schema.json'", '\n'.join(npcs.check(self.root)))

    def test_the_avatar_items_file_passes_its_schema(self):
        path = os.path.join(npcs.ADDED, 'avatar-items.json')
        with open(path, encoding='utf-8') as f: doc = json.load(f)
        self.assertEqual(npcs.problems(doc, npcs.schema('avatar-items.schema.json'), 'avatar-items.schema.json'), [])
        self.assertEqual(doc.get('$schema'), 'schemas/avatar-items.schema.json')
        broken = {'character_sets': [{'name': 'Dartz', 'parts': [{'slot': 'cape', 'id': 1, 'from_model': 'x', 'from_texture': 'mh0400'}]}]}
        bad = '\n'.join(npcs.problems(broken, npcs.schema('avatar-items.schema.json'), 'avatar-items.schema.json'))
        self.assertIn("character_sets[0].name: 'Dartz' does not match", bad)
        self.assertIn("character_sets[0].parts[0].slot: 'cape' is not one of", bad)
        self.assertIn("from_model: 'x' does not match", bad)


if __name__ == '__main__':
    unittest.main()
