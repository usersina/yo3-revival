#!/usr/bin/env python3
"""tools/engine/added-cards.py (#75): the committed engine/added-cards.json is what the table and the pinned data build,
and the table's rules hold. Needs engine/fetch.sh's data and the game (skipped without them)."""
import importlib.util
import os
import re
import contextlib
import io
import json
import tempfile
import unittest
from unittest import mock
from pathlib import Path

SPEC = importlib.util.spec_from_file_location('added', Path(__file__).with_name('added-cards.py'))
added = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(added)
HAVE = os.path.exists(os.path.join(added.ENGINE, 'vendor', 'BabelCDB', 'cards.cdb')) and os.path.isdir(os.path.join(added.game_dir(), 'package'))


def copy_tables(tmp, edit=lambda text: text, extra=None):
    """The four group files copied into `tmp`, each text through `edit`; `extra` (GROUP, LINE) appended to one: the folder
    to patch in as added.TABLE."""
    for group in added.GROUPS:
        with open(added.group_file(group), encoding='utf-8') as a:
            text = edit(a.read())
        if extra and extra[0] == group:
            text += extra[1] + '\n'
        with open(os.path.join(tmp, f'{group}.tsv'), 'w', encoding='utf-8') as b:
            b.write(text)
    return tmp


@contextlib.contextmanager
def example_not_added(*konami_ids):
    """The tables without the given cards (Crystal Wing Synchro Dragon, Konami id 12321, by default), the tests' examples of
    cards that fit: batches added them, and a card that stays unadded would be another batch's someday."""
    drops = konami_ids or ('12321',)
    def drop(column):
        return lambda text: '\n'.join(l for l in text.split('\n') if (l.split('\t') + [''])[column] not in drops)
    with tempfile.TemporaryDirectory() as tmp:
        table, anime = copy_tables(tmp, drop(1)), os.path.join(tmp, 'anime.tsv')
        with open(added.ANIME_TABLE, encoding='utf-8') as a, open(anime, 'w', encoding='utf-8') as b:
            b.write(drop(0)(a.read()))
        with mock.patch.object(added, 'TABLE', table), mock.patch.object(added, 'ANIME_TABLE', anime):
            yield


def waiting_anime_card(test):
    """`anime:PASSCODE` of a card of the anime-only batches not added yet (the batches add them one by one); the test is
    skipped once every batch is in."""
    have = {l['anime'] for l in added.table()}
    with open(os.path.join(added.ENGINE, 'added', 'anime-batches.tsv'), encoding='utf-8') as f:
        rows = [l.split('\t') for l in f.read().splitlines()[1:]]
    candidates = [f'anime:{r[3]}' for r in rows if r[3] not in have and not r[5].strip()][-40:]
    waiting = [c for c, (_, line, _) in zip(candidates, added.find(candidates)) if line]
    if not waiting:
        test.skipTest('every anime-only batch is added')
    return waiting[-1]


class AvatarSets(unittest.TestCase):
    """expand_avatar: a character set's parts become items with the next free text and style, and the set names them."""

    def set(self, **extra):
        parts = [{'slot': 'hair', 'id': 56, 'from_model': 'mh040', 'from_texture': 'mh0400', 'hue': 160},
                 {'slot': 'clothes', 'id': 57, 'from_model': 'mb012', 'from_texture': 'mb0120'},
                 {'slot': 'disk', 'id': 58, 'from_model': 'dd004', 'from_texture': 'dd0040', 'sub': 1}]
        return {'name': 'dartz', 'title': 'Dartz', 'kind': 1, 'face': 'mf041', 'parts': parts, **extra}

    def test_the_parts_become_items_and_the_set_names_them(self):
        items, sets = added.expand_avatar({'avatar_items': [], 'character_sets': [self.set()]})
        self.assertEqual([i['name'] for i in items], ['Dartz Hair', 'Dartz Clothes', 'Dartz Duel Disk'])
        self.assertEqual([(i['category'], i['style'], i['text_id']) for i in items], [(1, 21, 26700), (6, 109, 26701), (8, 108, 26702)])
        self.assertEqual((items[0]['model'], items[0]['texture'], items[0]['sub'], items[2]['sub']), ('mh1056', 'mh10560', 0, 1))
        self.assertEqual(sets, [{'name': 'dartz', 'title': 'Dartz', 'kind': 1, 'items': [56, 57, 58], 'face': 'mf041'}])

    def test_styles_and_texts_continue_after_the_files_own_items(self):
        own = {'id': 50, 'name': 'A', 'text_id': 26900, 'category': 1, 'style': 21, 'sub': 1, 'model': 'a', 'texture': 'b', 'from_model': 'c', 'from_texture': 'd'}
        items, _ = added.expand_avatar({'avatar_items': [own], 'character_sets': [self.set()]})
        self.assertEqual((items[1]['style'], items[1]['text_id']), (64, 26700), "21 is taken: the first new men's hair")

    def test_a_womens_set_takes_the_womens_ranges_and_marks_its_items(self):
        items, _ = added.expand_avatar({'character_sets': [self.set(kind=2)]})
        self.assertEqual([(i['style'], i.get('kind')) for i in items], [(128, 2), (173, 2), (108, 2)])

    def test_every_slot_has_its_own_ranges(self):
        parts = [{'slot': slot, 'id': 60 + i, 'from_model': 'mf050', 'from_texture': 'mf050'} for i, slot in enumerate(
            ['hair', 'hairback', 'eyes', 'mouth', 'accessory', 'glasses', 'clothes', 'disk'])]
        for kind, expected in ((1, [21, 7, 17, 5, 55, 119, 109, 108]), (2, [128, 39, 56, 26, 87, 151, 173, 108])):
            items, sets = added.expand_avatar({'character_sets': [self.set(kind=kind, parts=parts)]})
            self.assertEqual([i['style'] for i in items], expected)
            self.assertEqual([i['category'] for i in items], [1, 7, 4, 5, 2, 9, 6, 8])
            self.assertEqual(sets[0]['items'], [60 + i for i in range(8)])

    def test_a_set_that_is_not_right_is_refused(self):
        for bad in [self.set(name='Dartz'), self.set(parts=[]), self.set(kind=3), self.set(colour='red'),
                    self.set(parts=[{'slot': 'cape', 'id': 1, 'from_model': 'a', 'from_texture': 'b'}]),
                    self.set(parts=[{'slot': 'hair', 'id': 1, 'style': 5, 'from_model': 'mh040', 'from_texture': 'mh0400'}])]:
            with self.assertRaises(ValueError, msg=str(bad)):
                added.expand_avatar({'character_sets': [bad]})
        with self.assertRaises(ValueError):
            added.expand_avatar({'character_sets': [self.set(), self.set()]})


@unittest.skipUnless(HAVE, 'needs engine/fetch.sh and the game')
class AddedCards(unittest.TestCase):
    def test_the_committed_file_is_current(self):
        self.assertEqual(added.main(['--check']), 0)

    def test_quasar_is_the_games_kind_of_synchro(self):
        doc = added.build()
        self.assertEqual(doc['first_row'], 4834)
        quasar = doc['cards'][0]
        a, b = quasar['a'], quasar['b']
        self.assertEqual((a & 0x3FFF, (a >> 14 & 0x1FF) * 10, (a >> 23 & 0x1FF) * 10), (9709, 4000, 4000))
        f = added.fields(b)
        self.assertEqual((f['kind'], f['level'], f['art']), (18, 12, 1), 'a Synchro Effect monster, level 12, first artwork')
        self.assertNotIn('\n', quasar['desc'], "the game's line break is \\r")

    def test_an_xyz_monster_has_no_kind_the_client_shows(self):
        import sqlite3
        db = sqlite3.connect(os.path.join(added.ENGINE, 'vendor', 'BabelCDB', 'cards.cdb'))
        alias = {r[0]: r[1] for r in db.execute('select id, alias from datas')}
        data = {r[0]: {'type': r[1], 'attribute': r[2], 'race': r[3]} for r in db.execute('select id, type, attribute, race from datas')}
        learned = added.learn(added.client_rows(), data, added.passcodes(alias))
        self.assertIn(0x2021, learned['kind'], 'a Synchro Effect Monster is a kind the game shows')
        self.assertFalse([t for t in learned['kind'] if t & 0x800000], 'no Xyz kind in the client')

    def test_find_says_which_cards_fit_and_gives_their_lines(self):
        with example_not_added():
            found = {name: (line, why) for name, line, why in added.find(
                ['crystal wing synchro dragon', 'Number 39: Utopia', 'Stardust Dragon', 'Shooting Quasar Dragon', 'Nope Nope'])}
            line, why = found['Crystal Wing Synchro Dragon']
            nxt = str(added.FIRST_ROW + len(added.table()))
            self.assertEqual((line.split('\t')[:7], why), ([nxt, '12321', '', '', '', '', 'Crystal Wing Synchro Dragon'], []), 'the next row, its Konami id')
            self.assertIn("can't show it", found['Number 39: Utopia'][1][0])
            self.assertEqual(found['Stardust Dragon'][1], ['the game already has it'])
            self.assertEqual(found['Shooting Quasar Dragon'][1], ['engine/added already has it'])
            self.assertIn('check the spelling', found['Nope Nope'][1][0])

    def test_spells_and_traps_are_the_games_kinds(self):
        ctx = added.load()
        st = ctx['learned']['spell_trap']
        # (kind, attribute, race, subtype): 13 Spell / 14 Trap with attribute 8/9 and race 23/24, as every game card has.
        self.assertEqual(st[0x2], (13, 8, 23, 0))
        self.assertEqual(st[0x80002], (13, 8, 23, 2), 'Field')
        self.assertEqual(st[0x10002], (13, 8, 23, 5), 'Quick-Play')
        self.assertEqual(st[0x100004], (14, 9, 24, 1), 'Counter Trap')
        advanced_dark = ctx['data'][12644061]
        a, b, why = added.encode(advanced_dark, 10214, ctx['learned'])
        f = added.fields(b)
        self.assertEqual((why, a, f['kind'], f['attribute'], f['race'], f['subtype'], f['level']), ([], 10214, 13, 8, 23, 2, 0))

    def test_a_newer_card_gets_a_stand_in_id_the_client_can_hold(self):
        ctx = added.load()
        (name, line, why), = added.find(['15443125'], ctx)  # Spright Starter, Konami id 17457
        self.assertEqual((name, why), ('Spright Starter', []))
        _, cid, sid, _, _, _, _, _ = line.split('\t')
        sid = int(sid)
        self.assertEqual(cid, '17457')
        self.assertTrue(1 <= sid <= 0x3FFF and sid not in ctx['in_game'] and sid not in ctx['konami'])
        self.assertEqual(added.find(['cid:17457'], ctx)[0][0], name, 'by Konami id too')
        self.assertEqual(added.find(['Spright Starter', 'Steel-Stringed Sacrifice'], ctx)[1][1].split('\t')[2],
                         str(added.next_stand_in(ctx, {sid} | {int(l['stand_in']) for l in added.table() if l['stand_in']})), 'each card of a batch its own stand-in')
        # The table takes it: the client's id is the stand-in, the real one is kept.
        with tempfile.TemporaryDirectory() as tmp:
            table = copy_tables(tmp, extra=('future-boosters', line + 'test'))
            with mock.patch.object(added, 'TABLE', table):
                card = added.build()['cards'][-1]
            self.assertEqual((card['cid'], card['konami_id'], card['a'] & 0x3FFF, card['passcode']), (sid, 17457, sid, 15443125))
            self.assertEqual(card['group'], 'future-boosters', 'the file it is in')
            for wrong, says, group in ((line.replace(f'\t{sid}\t', '\t\t'), 'give it a stand-in', 'future-boosters'),
                                       (line.replace(f'\t{sid}\t', '\t3900\t'), 'is a card of the game', 'future-boosters'),
                                       (line.replace(f'\t{sid}\t', '\t9709\t'), "already a card's Konami id", 'future-boosters'),
                                       (line, 'a printed card goes in a Boosters file', 'future-episodes')):
                copy_tables(tmp, extra=(group, wrong + 'test'))
                with mock.patch.object(added, 'TABLE', table), self.assertRaises(SystemExit) as e:
                    added.build()
                self.assertIn(says, str(e.exception))

    def test_a_newer_card_is_refused_when_no_stand_in_is_left(self):
        # About 1,200 ids are free: when they run out, --find says so instead of failing.
        ctx = added.load()
        with mock.patch.object(added, 'stand_in_problem', lambda *a: 'taken'):
            (name, line, why), = added.find(['18847598'], ctx)
        self.assertIsNone(line)
        self.assertTrue(any('no stand-in id is left' in w for w in why), why)

    def test_genre_bits_follow_the_games_own_cards(self):
        # Edit Deck's search by effect: the learned rules mark the game's cards as the game does, nearly always.
        ctx = added.load()
        tp = fp = 0
        for (a, _), genre in zip(ctx['rows'], ctx['genres']):
            code = ctx['passcode'].get(a & 0x3FFF)
            if a & 0x3FFF and code in ctx['data']:
                guess = added.genre_of(added.features(ctx['data'][code], code), ctx['genre'])
                tp += (guess & genre).bit_count()
                fp += (guess & ~genre).bit_count()
        self.assertGreater(tp / (tp + fp), 0.93, 'the bits an added card gets are the game\'s for such a card')
        self.assertIn(22, ctx['genre'], 'Flip Effect (texts 1101 + bit)')
        quasar = added.build()['cards'][0]['genre']
        for bit, what in ((3, 'Special Summon'), (18, 'Multiple Attack'), (10, 'Destroy monster')):
            self.assertTrue(quasar >> bit & 1, f'Shooting Quasar Dragon is found under {what}')

    def test_a_rarity_sets_the_reveals_glow_bits(self):
        ctx = added.load()
        # Any card not added yet, from eras far from the project's (the example used to be one it then added).
        later = ['Tearlaments Scheiren', 'Snake-Eye Ash', 'Sky Striker Ace - Raye', 'Mermail Abyssmegalo']
        line = next(line for _, line, _ in added.find(later, ctx) if line)
        with tempfile.TemporaryDirectory() as tmp:
            def with_rarity(rarity):
                parts = line.split('\t')
                parts[3] = rarity
                return '\t'.join(parts)
            for rarity, bits in (('', 0), ('ultra', 2), ('Rare', 4)):
                table = copy_tables(tmp, extra=('future-boosters', with_rarity(rarity) + 'test'))
                with mock.patch.object(added, 'TABLE', table):
                    self.assertEqual(added.build()['cards'][-1]['b'] >> 24 & 7, bits, rarity)
            table = copy_tables(tmp, extra=('future-boosters', with_rarity('shiny') + 'test'))
            with mock.patch.object(added, 'TABLE', table), self.assertRaises(SystemExit):
                added.build()

    def test_an_anime_only_card_is_marked_and_tagged(self):
        # Orichalcos Gigas (#75's first anime-only card): no Konami id, a stand-in, the unofficial database's data, the
        # [Anime] line first, genre bits from its script (it Special Summons itself and gains ATK).
        gigas = next(c for c in added.build()['cards'] if c['name'] == 'Orichalcos Gigas')
        self.assertEqual((gigas['anime_only'], gigas['passcode'], gigas['cid']), (True, 170000171, 3968))
        self.assertTrue(gigas['desc'].startswith('[Anime]\r'))
        self.assertEqual((gigas['a'] >> 14 & 0x1FF, gigas['a'] >> 23 & 0x1FF, added.fields(gigas['b'])['level']), (40, 150, 4))
        self.assertTrue(gigas['genre'] >> 3 & 1 and gigas['genre'] >> 7 & 1, 'Special Summon, Increase/Decrease ATK/DEF')
        ctx = added.load()
        card = waiting_anime_card(self)
        found = added.find(['Orichalcos Gigas', card, 'Orichalcos Shunoros (Anime)'], ctx)
        self.assertEqual(found[0][2], ['engine/added already has it'])
        line = found[1][1].split('\t')
        self.assertEqual((line[1], line[4]), ('', card[len('anime:'):]), 'no Konami id, its anime passcode')
        found = {n: (l, w) for n, l, w in found}
        self.assertIn('check the spelling', found['Orichalcos Shunoros (Anime)'][1][0], 'an anime version of a printed card is no anime-only card')
        with tempfile.TemporaryDirectory() as tmp:
            table = copy_tables(tmp, lambda text: re.sub(r'\t\t3968\t(\w*)\t170000171', r'\t4007\t3968\t\1\t170000171', text))
            with mock.patch.object(added, 'TABLE', table), self.assertRaises(SystemExit) as e:
                added.build()
            self.assertIn('has no Konami id', str(e.exception))
            self.assertEqual(gigas['group'], 'legacy-episodes')

    def test_an_armor_monster_is_an_effect_monster_to_the_client(self):
        # Psychic Armor Head (Valon's, TYPE_ARMOR 0x80000000 on an Effect Monster): the client's row is an Effect
        # Monster's, the engine plays the Armor rules from the database.
        ctx = added.load()
        found = {n: (l, w) for n, l, w in added.find(['anime:110000104', 'anime:170000196'], ctx)}
        armor = found['Psychic Armor Head']
        self.assertTrue(armor[0] or 'engine/added already has it' in armor[1], armor[1])
        d = ctx['anime'][110000104]
        a, b, why = added.encode(d, 7022, ctx['learned'])
        self.assertEqual(why, [])
        effect = dict(d, type=d['type'] & ~added.TYPE_ARMOR)
        self.assertEqual(b, added.encode(effect, 7022, ctx['learned'])[1], 'the same row as an Effect Monster')

    def test_a_kind_the_client_lacks_is_shown_as_one_it_has(self):
        # A Toon Fusion is a Fusion's row, a Tuner Token a Token's, a Fusion Spell (the anime's Hermos Fusions) a Fusion
        # Effect Monster's, LIGHT Warrior Level 1 with ATK and DEF "?"; the engine plays each as the database has it.
        ctx = added.load()
        learned = ctx['learned']
        toon = ctx['data'][71808988]  # Blue-Eyes Toon Ultimate Dragon
        fusion = dict(toon, type=toon['type'] & ~added.TYPE_TOON)
        self.assertEqual(added.encode(toon, 13080, learned), added.encode(fusion, 13080, learned))
        self.assertEqual(added.encode(toon, 13080, learned)[2], [])
        token = ctx['tokens'][70465811]  # Blackwing - Sudri the Phantom Glimmer's Phantom Glimmer Token
        plain = dict(token, type=token['type'] & ~added.TYPE_TUNER)
        self.assertEqual(added.encode(token, 13054, learned), added.encode(plain, 13054, learned))
        a, b, why = added.encode(ctx['anime'][170000196], 13082, learned)  # Big Bang Dragon Blow
        self.assertEqual(why, [])
        shown = added.encode(dict(ctx['anime'][170000196], **added.FUSION_SPELL_SHOWN), 13082, learned)
        self.assertEqual((a, b), shown[:2])
        self.assertEqual((a >> 14 & 0x1FF, a >> 23 & 0x1FF, b >> 12 & 0xF), (0x1FF, 0x1FF, 1), 'ATK and DEF "?", Level 1')
        self.assertEqual(b >> 3 & 0x1F, added.encode(ctx['data'][10960419], 13082, learned)[1] >> 3 & 0x1F, "Time Magic Hammer's kind")
        # The hidden kind is the first line of the card's text, as "[Anime]" is an anime card's.
        self.assertEqual(added.hidden_kinds(token['type']), ['[Tuner]'])
        self.assertEqual(added.hidden_kinds(toon['type']), ['[Toon]'])
        self.assertEqual(added.hidden_kinds(ctx['data'][70465810]['type']), [], 'Sudri shows all it is')
        self.assertEqual(added.hidden_kinds(ctx['data'][71808988]['type'] & ~added.TYPE_FUSION), [], 'a Toon monster says Toon')
        self.assertEqual(added.hidden_kinds(ctx['anime'][170000196]['type']), [], 'a Spell')
        cards = {c['name']: c['desc'] for c in json.load(open(os.path.join(added.ENGINE, 'added-cards.json')))['cards']}
        self.assertTrue(cards['Phantom Glimmer Token'].startswith('[Tuner]\r'))
        self.assertTrue(cards['Blue-Eyes Toon Ultimate Dragon'].startswith('[Toon]\r'))

    def test_an_equip_trap_is_a_continuous_trap_to_the_client(self):
        # Fit of Rage (the manga's Equip Trap, 0x40004): the client has no such kind, so its row is a Continuous Trap's and
        # its text starts with "[Equip Trap]"; the engine plays the Equip from the database.
        ctx = added.load()
        rage = ctx['anime'][511002767]
        shown = added.encode(dict(rage, type=added.TYPE_TRAP | added.TYPE_CONTINUOUS), 13928, ctx['learned'])
        self.assertEqual(added.encode(rage, 13928, ctx['learned']), shown)
        self.assertEqual(shown[2], [])
        self.assertEqual(added.hidden_kinds(rage['type']), ['[Equip Trap]'])
        cards = {c['name']: c['desc'] for c in json.load(open(os.path.join(added.ENGINE, 'added-cards.json')))['cards']}
        self.assertTrue(cards['Fit of Rage'].startswith('[Anime]\r[Equip Trap]\r'), 'after the anime tag')

    def test_a_boss_duel_card_takes_its_corrected_record(self):
        # EDOPro's Boss Duel monsters have no Level, Attribute or Type in the pinned row: engine/anime/records.json gives each
        # the card it stands for (Toon Summoned Skull: Level 6 DARK Fiend), and its text says "[Boss Duel]".
        ctx = added.load()
        skull = ctx['anime'][95000011]
        self.assertEqual((skull['level'], skull['attribute'], skull['race']), (6, 0x20, 0x8))
        self.assertEqual(added.encode(skull, 13760, ctx['learned'])[2], [])
        token = ctx['tokens'][95000018]  # Number 1 Token: shown and played as a Normal Token
        self.assertEqual((token['type'], token['level']), (0x4011, 1))
        cards = {c['name']: c['desc'] for c in json.load(open(os.path.join(added.ENGINE, 'added-cards.json')))['cards']}
        self.assertTrue(cards['Pegasus/Monster C'].startswith(added.BOSS_TAG + '\r'))
        self.assertNotIn('Boss Duel', cards, 'the rule card is a duel mode, not a card')
        # Numerronius' 10,000 ATK is beyond the row's nine bits of tens: "?" (0x1FF) in the row, the engine's on the field.
        a, _, why = added.encode(ctx['anime'][95000025], 13860, ctx['learned'])
        self.assertEqual((why, a >> 14 & 0x1FF), ([], 0x1FF))

    def test_a_token_named_by_a_constant_is_found(self):
        # Volcanic Mine makes its Bomb Token by ProjectIgnis' TOKEN_BOMB (card_counter_constants.lua), not by a number.
        self.assertIn(22411610, added.made_tokens(511004114, added.load()))

    def test_a_printed_card_kept_needs_no_token_of_its_anime_version(self):
        # Nine-Tailed Fox's anime version makes a Fox Token of a Type the client has no card of. Marked Kept in
        # engine/anime/cards.tsv (it plays its printed effect with anime cards on too), only its printed Token counts.
        # The manga Fox Token has had its own row since 2026-12-10 (row 8108): the table is read without it here, as
        # before it was added, so the gate is still tested.
        ctx = added.load()
        rows = [r for r in added.table() if (r.get('token') or '').strip() != '100001007']
        anime_token = lambda why: any("anime version's Token Fox Token" in w for w in why)
        with mock.patch.object(added, 'table', lambda: rows):
            (_, _, why), = added.find(['Nine-Tailed Fox'], dict(ctx, kept=set()))
            self.assertTrue(anime_token(why), why)
            (_, _, why), = added.find(['Nine-Tailed Fox'], dict(ctx, kept={7363}))
            self.assertFalse(anime_token(why), why)

    def test_an_anime_only_normal_monster_needs_no_script(self):
        # Ninja Soldier Katana is a vanilla anime monster with no script upstream (Ninja Master Shogun's Summon needs it):
        # it can be added; an Effect Monster without a script can't.
        (name, line, why), = added.find(['anime:511001319'], added.load())
        self.assertTrue(line or 'engine/added already has it' in why, why)
        self.assertIsNone(added.anime_problem(511001319, {'type': 0x11}))
        self.assertIn('no script', added.anime_problem(511001319, {'type': 0x21}))

    def test_an_anime_card_aliasing_an_anime_only_one_is_anime_only(self):
        # The anime's Scab Scar Knight (513000140) aliases the video game's (100000224), never printed: an anime-only card.
        # Dark Renewal (Anime) aliases the printed Dark Renewal: that card's anime version, not one to add.
        ctx = added.load()
        self.assertTrue(added.anime_only_alias(ctx['anime'][513000140], ctx))
        self.assertFalse(added.anime_only_alias(ctx['anime'][100000073], ctx))

    def test_a_card_needing_speed_counters_waits(self):
        # Speed Spell - Defense Buster counts Speed World's Speed Counters, a Riding Duel's: the game never had them.
        self.assertIn('Speed Counters', added.anime_problem(511000093, {'type': 0x2}))

    def test_an_anime_version_of_a_printed_card_is_no_anime_only_card_to_add(self):
        # Rainbow Bridge Bifrost (id 5115) plays 100000539 as its anime version: adding that passcode again as an
        # anime-only card would give the engine two client ids for one passcode (batch 4's fuzz found the drift).
        found = {n: (l, w) for n, l, w in added.find(['anime:100000539'], added.load())}
        (line, why), = found.values()
        self.assertIsNone(line)
        self.assertTrue(any('already the anime version of Rainbow Bridge Bifrost' in w for w in why), why)

    def test_find_gives_the_anime_table_line_and_what_the_anime_map_would_make_of_it(self):
        with example_not_added():
            # A printed card needs a line in engine/anime/cards.tsv too: --find writes it and runs the anime map's own rules
            # on it. Crystal Wing Synchro Dragon's anime version is mapped; an anime-only card gets no line.
            ctx = added.load()
            results = added.find(['Crystal Wing Synchro Dragon', 'anime:170000172'], ctx)
            rows = added.anime_rows(results, ctx)
            self.assertEqual([r['line'] for r in rows], ['12321\tCrystal Wing Synchro Dragon\t50954680\t511003047\tAnime\tadded card (#75)'])
            self.assertEqual(added.anime_outcomes(rows)[12321][0], 'mapped')

    def test_an_anime_version_without_a_script_is_not_given(self):
        # Junk Armor (Manga) 511001638 aliases Junk Armor but has no script: the row gets no anime_id (the engine would
        # play nothing), as the anime map's check on mapped cards requires.
        ctx = added.load()
        code = 91215724
        self.assertIsNone(added.script_path(511001638))
        self.assertTrue(any(c == 511001638 for c, d in ctx['anime'].items() if d['alias'] == code))
        rows = added.anime_rows([('Junk Armor', '9999\t9999\t\t\t\t\t\tJunk Armor\t', [])], dict(ctx, passcode={9999: code}))
        self.assertEqual(rows[0]['anime'], None)


    def test_find_notes_mechanics_the_game_never_had(self):
        with example_not_added():
            # The client can show a Spell, but Pendulum Call works on Pendulum Zones, Xyz Reborn brings back an Xyz Monster
            # and Link Restart a Link Monster: --find names those lines to read. Crystal Wing Synchro Dragon and Crossout
            # Designator mention none.
            ctx = added.load()
            notes = {name: added.notes(line, ctx) for name, line, _ in added.find(
                ['Pendulum Call', 'Xyz Reborn', 'Link Restart', 'Crystal Wing Synchro Dragon', 'Crossout Designator'], ctx)}
            self.assertTrue(any('Pendulum' in n for n in notes['Pendulum Call']), notes)
            self.assertTrue(any('Xyz' in n for n in notes['Xyz Reborn']), notes)
            self.assertTrue(any('Link' in n for n in notes['Link Restart']), notes)
            self.assertEqual((notes['Crystal Wing Synchro Dragon'], notes['Crossout Designator']), ([], []))

    def test_find_points_out_what_plays_differently_at_infinity(self):
        # Without holding a card back, --find points out a script that sets LP (Super All In!), works an amount out
        # from LP and sets it (Lucky Punch's half), for a case at ∞; Crossout Designator touches neither and gets
        # none. The approved line and the blocking notes are unchanged. Batch 11 added Super All In!: held back here.
        with example_not_added('15388'):
            ctx = added.load()
            found = {name: (line, added.infinity_hints(line, ctx), added.notes(line, ctx)) for name, line, _ in added.find(
                ['Super All In!', 'Lucky Punch', 'Crossout Designator'], ctx)}
        self.assertTrue(all(line for line, _, _ in found.values()), found)
        self.assertTrue(any(h.startswith('sets LP') for h in found['Super All In!'][1]), found)
        self.assertTrue({'sets LP', 'works an amount out from LP'} <= {h.split(':')[0] for h in found['Lucky Punch'][1]}, found)
        self.assertTrue(any('infinite_lp.rs' in h for h in found['Lucky Punch'][1]), found)
        self.assertEqual(found['Crossout Designator'][1], [])
        self.assertEqual([n for _, _, n in found.values()], [[], [], []])

    def test_a_token_is_a_row_and_a_copy_token_stands_in_with_fiend_dark_level_1(self):
        # A Token has no Konami id: --find takes its name or token:PASSCODE and gives it a stand-in; the build marks it a
        # Token (kind 10, the game's Tokens' kind) and, when only the anime database has it, anime-only.
        ctx = added.load()
        self.assertEqual(added.made_tokens(9047460, ctx), [9047461], "Steam the Cloak's Steam Token (its passcode + 1)")
        # A Token that copies a monster (Spirit Illusion's Doppelganger Token) has no Type, Attribute or Level of its own:
        # its row is a Fiend, DARK, Level 1 one, which the engine's field report replaces as it is summoned.
        copy = {'type': added.TYPE_TOKEN | 0x11, 'attribute': 0, 'race': 0, 'level': 0, 'atk': -2, 'def': -2}
        plain = dict(copy, attribute=0x20, race=0x8, level=1)
        self.assertEqual(added.encode(copy, 6014, ctx['learned']), added.encode(plain, 6014, ctx['learned']))
        self.assertEqual(added.encode(copy, 6014, ctx['learned'])[2], [])
        # Spirit Illusion's Doppelganger Token is a row now: the card is found.
        (name, line, why), = added.find(['Spirit Illusion'], ctx)
        self.assertFalse(any('Doppelganger Token' in w for w in why), why)
        built = {c['name']: c for c in added.build()['cards']}
        steam, gadget = built['Steam Token'], built['Gadget Token']
        self.assertEqual((steam.get('token'), steam.get('anime_only'), steam['b'] >> 3 & 0x1F), (True, None, 10))
        self.assertEqual((gadget.get('token'), gadget.get('anime_only')), (True, True), 'only the anime database has it')
        self.assertNotIn('konami_id', steam)

    def test_stand_ins_go_below_the_games_lowest_id_before_the_unshown_ids(self):
        # From 3900 up first; then below 3900, highest first (the client's lookup grows down to the lowest added id,
        # docs/client-internals.md); the Konami ids of the Xyz, Link and Pendulum Monsters only last.
        ctx = added.load()
        free = added.free_stand_ins(ctx, set())
        below = [i for i in free if i < ctx['base']]
        self.assertEqual(below, list(range(ctx['base'] - 1, 0, -1)), 'no card has an id below 3900: all are free, highest first')
        at = free.index(below[0])
        self.assertTrue(all(i >= ctx['base'] and i not in ctx['unshown'] for i in free[:at]), 'the free ids from 3900 come first')
        self.assertTrue(all(i in ctx['unshown'] for i in free[at + len(below):]), 'the unshown Konami ids come last')
        self.assertIsNone(added.stand_in_problem(1, ctx, set()))
        self.assertIn('outside', added.stand_in_problem(0, ctx, set()))

    def test_stand_ins_stop_at_the_reserve_and_the_count_is_reported(self):
        # The client holds ids 1-16383; --find gives a stand-in only while more than STAND_IN_RESERVE are free, and its
        # report says how many are left.
        ctx = added.load()
        taken = {int(l['stand_in']) for l in added.table() if (l.get('stand_in') or '').strip()}
        free = len(added.free_stand_ins(ctx, taken))
        self.assertGreater(free, added.STAND_IN_RESERVE, 'the batches still have stand-ins to give')
        card = waiting_anime_card(self)
        with mock.patch.object(added, 'STAND_IN_RESERVE', free):
            (name, line, why), = added.find([card], ctx)
            self.assertIsNone(line)
            self.assertIn(added.NO_STAND_IN.split(':')[0], '; '.join(why))
        with mock.patch.object(added, 'STAND_IN_RESERVE', free - 1):
            (name, line, why), = added.find([card], ctx)
            self.assertTrue(line, why)
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                added.report([(name, line, why)], ctx)
            self.assertIn(f'Stand-in ids: {free - 1} free after these (0 to give, {free - 1} kept back)', out.getvalue())

    def test_two_anime_only_cards_are_not_given_twice(self):
        # Anime-only cards have no Konami id: the check for a card given twice tells them apart by their anime passcodes.
        have = {l['anime'] for l in added.table()}
        with open(os.path.join(added.ENGINE, 'added', 'anime-batches.tsv'), encoding='utf-8') as f:
            rows = [l.split('\t') for l in f.read().splitlines()[1:]]
        waiting = [f'anime:{r[3]}' for r in rows if r[3] not in have and not r[5].strip() and r[2] != '(reads Xyz, Pendulum or Link)']
        two = [c for c, (_, line, _) in zip(waiting[:20], added.find(waiting[:20])) if line][:2]
        if len(two) < 2:
            self.skipTest('every anime-only batch is added')
        with tempfile.TemporaryDirectory() as tmp:
            table, anime = copy_tables(tmp), os.path.join(tmp, 'anime.tsv')
            with open(added.ANIME_TABLE, encoding='utf-8') as a, open(anime, 'w', encoding='utf-8') as b:
                b.write(a.read())
            with mock.patch.object(added, 'TABLE', table), mock.patch.object(added, 'ANIME_TABLE', anime), \
                    mock.patch.object(added, 'regenerate', lambda: 0), contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(added.main(['--add', *two, '--group', 'legacy-boosters', '--note', 'test', '--checked']), 1,
                                 'an anime-only card is no Boosters card')
                self.assertEqual(added.main(['--add', *two, '--group', 'future-episodes', '--note', 'test', '--checked']), 0)
                self.assertEqual(added.main(['--add', two[0], two[0], '--group', 'future-episodes', '--note', 'test', '--checked']), 1)

    def test_add_writes_both_tables_and_rebuilds(self):
        with example_not_added():
            # --add: the line with its note at the end of its group file in engine/added, the anime table's line in id order, then the
            # three generators. A card that can't be added, one with notes not yet read (--checked), or one given twice, writes
            # nothing.
            with tempfile.TemporaryDirectory() as tmp:
                table, anime = copy_tables(tmp), os.path.join(tmp, 'anime.tsv')
                with open(added.ANIME_TABLE, encoding='utf-8') as a, open(anime, 'w', encoding='utf-8') as b:
                    b.write(a.read())
                future = os.path.join(tmp, 'future-boosters.tsv')
                before = [open(future).read(), open(anime).read()]
                ran = []
                with mock.patch.object(added, 'TABLE', table), mock.patch.object(added, 'ANIME_TABLE', anime), \
                        mock.patch.object(added, 'regenerate', lambda: ran.append(1) or 0):
                    g = ['--group', 'future-boosters']
                    self.assertEqual(added.main(['--add', 'Crystal Wing Synchro Dragon', 'Number 39: Utopia', *g, '--note', 'test']), 1)
                    self.assertEqual(added.main(['--add', 'Pendulum Call', *g, '--note', 'test']), 1)
                    self.assertEqual(added.main(['--add', 'Crystal Wing Synchro Dragon', 'Crystal Wing Synchro Dragon', *g, '--note', 'test']), 1)
                    self.assertEqual(added.main(['--add', 'Crystal Wing Synchro Dragon', '--group', 'future-episodes', '--note', 'test']), 1)
                    self.assertEqual(([open(future).read(), open(anime).read()], ran), (before, []), 'nothing written')
                    self.assertEqual(added.main(['--add', 'Crystal Wing Synchro Dragon', *g, '--note', 'asked by test']), 0)
                last = open(future).read().rstrip('\n').split('\n')[-1].split('\t')
                self.assertEqual((last[1], last[6], last[7]), ('12321', 'Crystal Wing Synchro Dragon', 'asked by test'))
                ids = [int(l.split('\t')[0]) for l in open(anime).read().rstrip('\n').split('\n')[1:]]
                self.assertIn(12321, ids)
                self.assertEqual(ids, sorted(ids), 'the anime table stays in id order')
                self.assertEqual(ran, [1])

class Pure(unittest.TestCase):
    def test_the_databases_unofficial_text_note_is_left_out(self):
        desc = 'Cannot attack.\r\n\r\n* The above text is unofficial and describes the card\'s functionality in the OCG.'
        self.assertEqual(added.card_text(desc), 'Cannot attack.')
        self.assertEqual(added.card_text('Line one.\nLine two.'), 'Line one.\rLine two.')

    def test_fields_read_the_rows_second_word(self):
        f = added.fields(18 << 3 | 1 << 8 | 12 << 12 | 1 << 19 | 1 << 27)
        self.assertEqual((f['kind'], f['attribute'], f['level'], f['race'], f['art']), (18, 1, 12, 1, 1))

    def test_stand_ins_take_an_unshown_cards_konami_id_after_the_free_ones(self):
        # 3900-3909: 3900 is the game's, 3902 a printed card's, 3901 and 3905 an Xyz Monster's (unshown), 3903 taken.
        ctx = {'base': 3900, 'in_game': {3900}, 'konami': {3902}, 'unshown': {3901, 3905}}
        free = added.free_stand_ins(ctx, {3903})
        self.assertEqual(free[:3], [3904, 3906, 3907])
        self.assertEqual(free[-2:], [3901, 3905], 'an unshown card\'s id comes last')
        self.assertIsNone(added.stand_in_problem(3905, ctx, set()))
        self.assertIsNotNone(added.stand_in_problem(3902, ctx, set()))

    def test_mechanics_name_their_lines_and_leave_material_rules_alone(self):
        lua = 'local s,id=GetID()\nfunction s.filter(c) return c:IsType(TYPE_XYZ) end\n' \
              'e1:SetCode(EFFECT_CANNOT_BE_XYZ_MATERIAL)\nDuel.GetFieldGroup(tp,LOCATION_PZONE,0)\n'
        self.assertEqual(added.mechanics(lua), [('Xyz', [2]), ('Pendulum', [4])])
        self.assertEqual(added.mechanics('e1:SetCode(EFFECT_CANNOT_BE_LINK_MATERIAL)\n'), [])

if __name__ == '__main__':
    unittest.main()


class WithoutMore(unittest.TestCase):
    """#146: each deck's More-off version (added-cards.py's More), hermetic: a table of stand-ins and limits made here."""

    def more(self):
        m = added.More.__new__(added.More)
        m.leaving = {'More A', 'More B', 'More Fusion'}
        m.stand_ins = {'More A': ['Native A', 'Native B'], 'More B': ['Native B'], 'More Fusion': ['Native Fusion']}
        m.limit = {'Native A': 1}
        return m

    def test_a_deck_without_more_cards_is_left_alone(self):
        self.assertIsNone(self.more().resolve(['Native A'] * 3, []))

    def test_each_more_card_takes_its_best_stand_in_within_the_limits(self):
        main = ['Filler'] * 37 + ['More A', 'More A', 'More B']
        got = self.more().resolve(main, ['More Fusion'])
        self.assertEqual(got[0][37:], ['Native A', 'Native B', 'Native B'], 'Native A is limited to one, Native B next')
        self.assertEqual(got[1], ['Native Fusion'])
        self.assertEqual(len(got[0]), 40)

    def test_half_more_cards_or_no_stand_in_left_retires(self):
        self.assertEqual(self.more().resolve(['Filler'] * 20 + ['More B'] * 20, []), 'retired')
        self.assertEqual(self.more().resolve(['Filler'] * 36 + ['More B'] * 4, []), 'retired', 'Native B runs out at three')

    @unittest.skipUnless(HAVE, 'needs the game and engine/fetch.sh')
    def test_the_committed_file_carries_the_decks_without_more(self):
        with open(added.OUT, encoding='utf-8') as f:
            doc = json.load(f)
        leaving = {c['name'] for c in doc['cards'] if not c.get('token') and (not c.get('anime_only') or c.get('needs_more'))}
        levels = [l for n in doc.get('npcs', []) + doc.get('game_npcs', []) for l in n['levels']]
        self.assertTrue(any(l.get('retired') for l in levels))
        for level in levels:
            for key in ('native_deck', 'native_extra', 'native_anime_deck', 'native_anime_extra'):
                self.assertFalse(leaving & set(level.get(key, [])), key)
