#!/usr/bin/env python3
"""The character file: what a .blend must hold for `task models:character` to make a character from it. Blender is the source of
truth and the tool changes nothing in the design: it checks the file against these rules, and any FAIL stops it with what to
fix in Blender (by hand, or with one of tools/models/helpers.blender.py's steps, which the designer runs and saves). This module
is the one list of rules, used by the check inside Blender (the starter's `yo3_check.py`) and by tools/models/character.py;
docs/3d/character-file.md, "The character file", says the same in words.

It reads a summary of the file (tools/models/charfile.blender.py writes it) and gives rows (level, rule, text, fix), as
part_check does for a .glb. Positions are in game units: x out along the figure's left arm, y up, z forward.

    python3 tools/models/charspec.py SUMMARY.json        the rows of a summary"""
import json, re, sys

# The part collections, in export order, and the name each part gets: own:PREFIX_SUFFIX.
COLLECTIONS = ('face', 'hair', 'outfit', 'cape', 'accessory', 'disk', 'hands')
SUFFIX = {'face': 'face', 'hair': 'hair', 'outfit': 'outfit', 'cape': 'cape', 'accessory': 'acc', 'disk': 'disk', 'hands': 'hands'}
PREFIX_MAX = 16 - len('_outfit')          # part names are at most 16 characters
# A material's name prefix is the game's material kind, by collection.
MATERIAL = {'face': ('flesh', 'eye'), 'hair': ('hair',), 'outfit': ('body',), 'cape': ('body',), 'accessory': ('accessory', 'glass'),
            'disk': ('ddisk',), 'hands': ('body', 'flesh')}
# The game's janken hands by the names its animations show and hide them by: fist, scissors, open; left, right.
WOMEN = (3,)      # the game bodies a new character starts on with a woman's outline (3: Mai Valentine's, all six of our women stand on it)
HANDS = {'opt11_goo_L': 'L', 'opt12_goo_R': 'R', 'opt13_choki_L': 'L', 'opt14_choki_R': 'R', 'opt15_par_L': 'L', 'opt16_par_R': 'R'}
EXPRESSIONS = ('smile', 'angry', 'shocked', 'closed')
EXPRESSION_IMAGE = re.compile(r'^(?:.*_)?face_(smile|angry|shocked|closed)(?:\.png)?(?:\.\d{3})?$')
FACE_DETAIL = ('L_eye', 'R_eye', 'mabuta_upper', 'mabuta_lower', 'mayu_inner', 'mayu_outer', 'ago', 'matuge', 'mejiri',
               'lip_up_cent_s', 'lip_low_cent_s', 'lip_up_mid_L_s', 'lip_up_mid_R_s', 'lip_low_mid_L_s', 'lip_low_mid_R_s',
               'lip_end_L_s', 'lip_end_R_s')
# Scene properties (Scene > Custom Properties): name -> (required, meaning).
SCENE = {
    'yo3_npc': (True, "the character's name in engine/added/npcs/ (Dartz)"),
    'yo3_prefix': (True, "the parts' name prefix, lowercase letters, digits and _ (dz: own:dz_hair...)"),
    'yo3_donor': (True, 'the game body it stands on (its skeleton, animations and cameras): the starter\'s'),
    'yo3_scale': (False, 'height against the donor, 0.6 to 1.3 (the figure line\'s scale=); absent: the figure\'s stays'),
    'yo3_width': (False, 'build, 0.7 to 1.4 (width=); absent: the figure\'s stays'),
}
# The one object property: a face whose eyes and lids are modelled as pieces of their own says so, and keeps its face-joint
# weights. A face without it is painted, and moves with the head alone.
RIGGED_FACE = 'yo3_face'
WRIST_X = 64.5                       # the game's wrist joint (REF_wrist_L/R): an outfit ends here
WRIST_OVERLAP = 2.0                  # how far past it an arm may reach: the janken hands begin at 63.8 and cover a bare
                                     # forearm's end (the doll's ends at 66)
HAND_BASE = 7.0                      # an open end narrower than this each way is covered by the hand's base (about 5 by 4)
ARM_FROM_Y = 126.0                   # above this the outfit's far ends are arms (below, a coat's hem)
ARM_REGION_X = 16.0                  # past this the shoulder's top and the arm
HAND_REACH = (58.0, 85.0)            # where a janken hand lies, |x|
# The game's arm line (Blender's height and depth, game units): np005's sleeves and janken hands are centred 139.8 high and 1.5
# deep, about the joints' line (141.3, 2.1). A sleeve off it comes round the hand off-centre, and an elbow off it pinches.
ARM_LINE = (139.8, 1.5)
ARM_SLICES = (24.0, 64.0, 4.0)       # the arm is measured in slices from here out to the wrist, this wide
ARM_LINE_OFF = 1.5                   # a slice whose centre is further off the line than this fails
HELPERS = 'tools/models/helpers.blender.py'
NOSE_AHEAD = 1.3                     # the nose tip ahead of the eye line under which a face reads flat in profile (the game's: 1.6, 2.0)


def nose_ahead(points):
    """How far a face's nose tip stands ahead of its eye line (x, up, depth with the face towards smaller depth): the front-most point at the eyes'
    height (157-159) less the front-most point of the face (above the chin, 147)."""
    eyes = [p[2] for p in points if 157 <= p[1] <= 159]
    face = [p[2] for p in points if p[1] > 147]
    return (min(eyes) - min(face)) if eyes and face else None


def open_ends(edges, at, wide=HAND_BASE):
    """The open loops at the sleeves' ends: `edges` are the mesh's open edges (vertex pairs), `at(i)` a vertex's game position.
    A loop (a connected run of open edges) is a sleeve's end when one of its vertices is out at the wrist, above the arm's
    underside, and it is wider than `wide` up or across (a bare wrist's ring is covered by the hand's base); an opening deeper
    in the sleeve, behind a closed end, is not. Returns the loops as lists of edges."""
    adj = {}
    for a, b in edges:
        adj.setdefault(a, []).append((a, b)); adj.setdefault(b, []).append((a, b))
    seen, loops = set(), []
    for e in edges:
        if e in seen: continue
        loop, todo = [], [e]
        while todo:
            x = todo.pop()
            if x in seen: continue
            seen.add(x); loop.append(x)
            for v in x: todo += [y for y in adj[v] if y not in seen]
        verts = {v for x in loop for v in x}
        span = lambda k: max(at(v)[k] for v in verts) - min(at(v)[k] for v in verts)
        if any(abs(at(v)[0]) > WRIST_X - 1 and at(v)[1] > ARM_FROM_Y for v in verts) and max(span(1), span(2)) > wide: loops.append(loop)
    return loops


def arm_slices(points):
    """{|x|: (height, depth) of its centre} of the arm's slices, from game-axes `points` (x, up, forward): the middle of each
    slice's extent, above the arm's underside; slices too sparse to measure (under 6 points) are left out."""
    lo, hi, step = ARM_SLICES
    out = {}
    x = lo
    while x <= hi + 1e-6:
        for sign in (1, -1):
            pts = [p for p in points if abs(p[0] * sign - x) < step / 2 and p[0] * sign > 0 and 120 < p[1] < 155]
            if len(pts) >= 6:
                ys, zs = [p[1] for p in pts], [p[2] for p in pts]
                out[sign * x] = ((min(ys) + max(ys)) / 2, (min(zs) + max(zs)) / 2)
        x += step
    return out


def part_name(prefix, collection):
    return '%s_%s' % (prefix, SUFFIX[collection])


def settings(summary):
    """{npc, prefix, donor, scale, width} as the file says them (None when absent)."""
    s = summary.get('scene', {})
    get = lambda k: s.get(k) if s.get(k) not in ('', None) else None
    return dict(npc=get('yo3_npc'), prefix=get('yo3_prefix'), donor=get('yo3_donor'), scale=get('yo3_scale'), width=get('yo3_width'))


def expressions(summary):
    """{expression: image name} of the face's expression pictures in the file."""
    out = {}
    for im in summary.get('images', []):
        m = EXPRESSION_IMAGE.match(im['name'])
        if m and m.group(1) not in out: out[m.group(1)] = im['name']
    return out


def validate(summary):
    """The rows of the file's rules: (level, rule, text, fix). A rule broken by one of the game's own meshes (object property
    yo3_game: a file started from a game body) is a WARN: the game shows it so, and such a mesh is never installed."""
    rows = _validate(summary)
    game = {o['name'] for o in summary.get('objects', []) if o.get('props', {}).get('yo3_game')}
    return [('WARN', r[1], r[2] + " (the game's own mesh: so in the game too)", r[3]) if r[0] == 'FAIL' and any(r[2].startswith(n + ':') or r[2].startswith(n + ' ') for n in game) else r
            for r in rows]


def _validate(summary):
    rows = []
    add = lambda level, rule, text, fix=None: rows.append((level, rule, text, fix))
    st = settings(summary)
    missing = [k for k, (req, _) in SCENE.items() if req and st[k[4:]] is None]
    if missing:
        add('FAIL', 'scene', 'the file does not say %s' % ', '.join(missing),
            'Scene > Custom Properties: ' + '; '.join('%s (%s)' % (k, SCENE[k][1]) for k in missing))
    elif not re.fullmatch(r'[a-z0-9_]{1,%d}' % PREFIX_MAX, str(st['prefix'])):
        add('FAIL', 'scene', 'yo3_prefix %r: lowercase letters, digits and _, at most %d' % (st['prefix'], PREFIX_MAX), 'e.g. `dz`')
    else:
        add('PASS', 'scene', '%s, parts own:%s_*, on body %s%s' % (st['npc'], st['prefix'], st['donor'],
            ''.join(', %s %s' % (k, st[k]) for k in ('scale', 'width') if st[k] is not None)))
    for k, lo, hi in (('scale', 0.6, 1.3), ('width', 0.7, 1.4)):
        v = st[k]
        if v is not None and not (isinstance(v, (int, float)) and lo <= v <= hi):
            add('FAIL', 'scene', 'yo3_%s %r: a number from %g to %g' % (k, v, lo, hi), 'fix the property, or remove it to keep the figure\'s')
    if isinstance(st['width'], (int, float)) and abs(st['width'] - 1.0) > 1e-6:
        add('WARN', 'scene', 'yo3_width %g: the game widens the skeleton before it poses it, so Blender\'s game view (which widens '
            'the posed figure) is off by a few pixels where a limb bends far from the body (a disk, a cuff)' % st['width'],
            'model the build in the mesh and set yo3_width to 1.0: then the game view is exact (task models:match proves it)')

    objs = [o for o in summary.get('objects', []) if o['type'] == 'MESH' and not o['name'].startswith('REF_')]
    by = {c: [o for o in objs if o['collection'] == c] for c in COLLECTIONS}
    loose = [o['name'] for o in objs if o['collection'] not in COLLECTIONS]
    if loose:
        add('FAIL', 'collections', 'meshes outside the part collections: %s' % ', '.join(sorted(loose)),
            'move each into one of %s, delete it, or name it REF_* if it is a reference' % ', '.join(COLLECTIONS))
    if not any(by.values()):
        add('FAIL', 'collections', 'no mesh in any part collection', 'model in the collections %s' % ', '.join(COLLECTIONS))
    for c, os_ in by.items():
        for o in os_:
            bad, fix = [], []
            if not o.get('armature'): bad.append('no Armature modifier on `rig`')
            if not o.get('groups'): bad.append('no vertex groups')
            if not o.get('uv'): bad.append('no UV map')
            if not o.get('base_image'):
                bad.append('no Image Texture on Principled BSDF > Base Color%s' % (' (its look is on Emission)' if o.get('emission_image') else ''))
                if o.get('emission_image'): fix.append('%s --do wire' % HELPERS)
            mats = [m for m in o.get('materials', []) if m]
            wrong = [m for m in mats if not m.lower().replace('alpha_', '').startswith(MATERIAL[c])]
            if wrong: bad.append('material %s: in %s a name starts %s' % (', '.join(wrong), c, ' or '.join(MATERIAL[c])))
            if bad: add('FAIL', c, '%s: %s' % (o['name'], '; '.join(bad)), '; '.join(fix) or 'docs/3d/character-file.md, "The character file"')

    # the face
    if len(by['face']) > 1:
        add('FAIL', 'face', 'one face mesh, not %d (%s)' % (len(by['face']), ', '.join(o['name'] for o in by['face'])), 'join them (Ctrl+J)')
    for o in by['face']:
        rigged = o.get('props', {}).get(RIGGED_FACE) == 'rigged'
        moving = sorted(set(o.get('groups', [])) & set(FACE_DETAIL))
        if moving and not rigged:
            add('FAIL', 'face', '%s follows %s: the animations turn the eyes and blink the lids, and paint on the skin is dragged into slits'
                % (o['name'], ', '.join(moving)),
                'a painted face moves with the head alone: weight it all to neck_face (%s --do face); a face with eyes and lids modelled '
                'as pieces says so with the object property yo3_face = "rigged"' % HELPERS)
        else:
            ahead = o.get('nose_ahead')
            if ahead is not None and ahead < NOSE_AHEAD:
                add('WARN', 'face', '%s: the nose stands %.1f ahead of the eyes, so the face reads flat in profile (the game\'s: 1.6 to 2.0)' % (o['name'], ahead),
                    'push the nose tip and bridge forward (depth only: the front view and the paint stay as they are); see "How to build a face"')
            have = expressions(summary)
            lack = [] if rigged else [e for e in EXPRESSIONS if e not in have]   # a rigged face poses the ones it has no picture for
            add('WARN' if lack else 'PASS', 'face', '%s: %s%s' % (o['name'], 'rigged (its eyes and lids move)' if rigged else 'painted, moves with the head',
                '; no picture for %s: those duel faces show the neutral one' % ', '.join(lack) if lack else '; expressions ' + ', '.join(have.get(e, e + ' posed') for e in EXPRESSIONS)),
                'pack images named face_smile, face_angry, face_shocked, face_closed (the face\'s UVs and size)' if lack else None)

    # the outfit: ends closed at the wrists, arms weighted as the game's
    for o in by['outfit'] + by['cape']:
        far = o.get('reach', 0.0) - WRIST_X
        if far > WRIST_OVERLAP:
            add('FAIL', 'wrists', '%s reaches %.1f units past the wrist (x = +-%g): the game\'s hands are separate meshes and would show '
                'beside or inside it' % (o['name'], far, WRIST_X),
                'end the sleeves at REF_wrist_L/R and close them (%s --do wrists cuts and caps them)' % HELPERS)
        elif o.get('open_cuffs'):
            add('FAIL', 'wrists', '%s: the sleeves are open at the wrist (%d open edges): their hollow inside shows around the hand' % (o['name'], o['open_cuffs']),
                'close each sleeve\'s end with a face in its cloth (select the open loop, F) or %s --do wrists' % HELPERS)
        elif o['collection'] == 'outfit':
            add('PASS', 'wrists', '%s ends closed at the wrists' % o['name'])
        if o['collection'] == 'outfit' and o.get('arm_slices'):
            off = max(((abs(h - ARM_LINE[0]) ** 2 + abs(d - ARM_LINE[1]) ** 2) ** 0.5, float(x), h, d) for x, (h, d) in o['arm_slices'].items())
            if off[0] > ARM_LINE_OFF:
                add('FAIL', 'arm line', '%s: the arm at x = %g is centred %.1f high and %.1f deep, %.1f off the game\'s arm line (%g high, %g deep): '
                    'the hands come out of the sleeve off-centre and the elbow pinches' % ((o['name'], off[1], off[2], off[3], off[0]) + ARM_LINE),
                    'move the arms onto the line, as REF_body\'s lie (%s --do armline moves each slice, and the disk with it)' % HELPERS)
            else:
                add('PASS', 'arm line', '%s: the arms lie on the game\'s arm line (within %.1f)' % (o['name'], off[0]))
        if o['collection'] == 'outfit':
            if o.get('arm_on_neck'):
                add('FAIL', 'arms', '%s: %d vertices of the shoulders\' top or the arms follow the neck or head: a raised arm leaves them '
                    'behind and stretches the sleeve into a tube' % (o['name'], o['arm_on_neck']),
                    'weight the shoulders and arms as the game does (%s --do arms: shoulder and shoulder_exp to 18 units out, arm_01 to the '
                    'elbow, arm_02 to the wrist)' % HELPERS)
            elif o.get('arm_joints') and not o.get('shoulder_joints'):
                add('WARN', 'arms', '%s: the arms are weighted but not the shoulder joints (L_shoulder, L_shoulder_exp): the shoulder pinches '
                    'when the arm moves' % o['name'], '%s --do arms' % HELPERS)
            else:
                add('PASS', 'arms', '%s: shoulders and arms on their own joints' % o['name'])

    # the hands
    hands = by['hands']
    if by['outfit'] and not hands:
        add('FAIL', 'hands', 'no hands: the game shows six janken hand meshes at the wrists, and without them the body has none of its own',
            'model them in the `hands` collection over REF_opt1N_* (or %s --do hands: the doll\'s game-shaped hands in the face\'s skin '
            'tones, to keep or reshape)' % HELPERS)
    if hands:
        names = {o['name'] for o in hands}
        lack, extra = sorted(set(HANDS) - names), sorted(names - set(HANDS))
        if lack or extra:
            add('FAIL', 'hands', 'the hands collection holds the six janken hands by the game\'s names%s%s' % (
                '; missing ' + ', '.join(lack) if lack else '', '; not a hand name: ' + ', '.join(extra) if extra else ''),
                'opt11_goo_L, opt12_goo_R (fists), opt13_choki_L, opt14_choki_R (scissors), opt15_par_L, opt16_par_R (open)')
        bad = False
        for o in hands:
            side = HANDS.get(o['name'])
            if not side: continue
            joints = set(o.get('groups', []))
            if not (side + '_hand' in joints and joints <= {side + '_hand', side + '_hand_exp'}):     # the game's own hands use _exp too
                bad = True
                add('FAIL', 'hands', '%s: weighted to %s; a janken hand is rigid on %s_hand' % (o['name'], ', '.join(sorted(joints)) or 'nothing', side),
                    'one vertex group, %s_hand, weight 1 everywhere' % side)
            lo, hi = o.get('box', [[0] * 3, [0] * 3])
            x = (lo[0] + hi[0]) / 2
            if (side == 'L' and not HAND_REACH[0] <= x <= HAND_REACH[1]) or (side == 'R' and not -HAND_REACH[1] <= x <= -HAND_REACH[0]):
                bad = True
                add('FAIL', 'hands', '%s: its middle is at x = %.0f, not at the %s wrist' % (o['name'], x, 'left (+x)' if side == 'L' else 'right (-x)'),
                    'model it over REF_%s (the cards in hand are placed for the game\'s hands)' % o['name'])
        if not lack and not extra and not bad:
            add('PASS', 'hands', 'the six janken hands')
    return rows


# The doll's paint and how the hands helper moves it to a skin: shared with helpers.blender.py so it is tested without Blender.
DOLL = {'line': 104, 'shade': 186, 'lit': 238}      # tools/models/doll.blender.py LIT, SHADE, LINE (their red channel)


def skin_tones(counts):
    """(lit, shade) of a face texture from its {colour: pixel count}: the most common warm colour, and the most common one 65 to
    90% as bright."""
    warm = sorted(((n, c) for c, n in counts.items() if c[0] > c[1] > c[2] and c[0] - c[2] > 30), reverse=True)
    if not warm: raise ValueError('the face texture has no skin-coloured pixels')
    lit = warm[0][1]
    bright = lambda c: sum(c) / 3
    shade = next((c for _, c in warm if 0.65 <= bright(c) / bright(lit) <= 0.9), tuple(round(v * 0.82) for v in lit))
    return lit, shade


def skin_ramp(lit, shade, line=None):
    """256 colours: the colour each red level of the doll's paint becomes (line, shade and lit at the doll's levels)."""
    line = line or tuple(round(v * 0.55) for v in shade)
    dark = tuple(round(v * 0.45) for v in line)
    bright = tuple(min(255, round(v * 1.04)) for v in lit)
    anchors = [(0, dark), (DOLL['line'], line), (DOLL['shade'], shade), (DOLL['lit'], lit), (255, bright)]
    out = []
    for v in range(256):
        for (a, ca), (b, cb) in zip(anchors, anchors[1:]):
            if v <= b:
                t = (v - a) / (b - a) if b > a else 0
                out.append(tuple(round(x + (y - x) * t) for x, y in zip(ca, cb))); break
    return out


def render(rows):
    out = []
    for level, rule, text, fix in rows:
        out.append('%-5s %-11s %s' % (level, rule, text))
        if fix and level != 'PASS': out.append('      fix: ' + fix)
    n = lambda l: sum(1 for r in rows if r[0] == l)
    out.append('%d FAIL, %d WARN' % (n('FAIL'), n('WARN')))
    return '\n'.join(out)


if __name__ == '__main__':
    if len(sys.argv) != 2 or sys.argv[1] in ('-h', '--help'):
        print(__doc__); sys.exit(0 if len(sys.argv) == 2 else 2)
    rows = validate(json.load(open(sys.argv[1])))
    print(render(rows))
    sys.exit(1 if any(r[0] == 'FAIL' for r in rows) else 0)
