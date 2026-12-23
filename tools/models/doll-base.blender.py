"""The mannequin's arms and hands as the game's own characters have them: what every character started from it keeps
(docs/3d/README.md, "Before the next character"). Run on a file that holds the doll:

    blender --background FILE.blend --python tools/models/doll-base.blender.py -- [--woman] --out OUT.blend

- **Arms** (`outfit`): weighted by the profile Mai (np003) and Pegasus (np005) share. The shoulder hands over to the upper arm between
  12 and 18 units out, with no `_exp` joint; the elbow within 4 units; the forearm is all `arm_02`. Blended over 13 units, as automatic
  weights do, the shoulder kept 57% of its thickness in the cut-ins and the elbow 61% (`sleeves.blender.py`); now 91 and 92.
- **Hands** (`hands`): bent up at the knuckles as Dartz's were (approved 2026-12-22): a held card floated 0.8 above the back of the
  scissors' fingers, and now lies under them.

- **A woman's outline** (`--woman`; `new-character.py` does it on the women's bodies): the same plain mannequin with the waist, ribs, hips
  and limbs of Mai's figure, for clothes to be cut on. Its head, hands, shoulders and arm line stay.

`doll.blender.py` runs the first two steps when it makes the doll from scratch. A hand already bent (`yo3_bent`) is left alone."""
import sys
import bpy

# Weight by distance from the middle, along the top of the shoulder and under it: u the chest, s the shoulder, a the upper arm
TOP = {8: dict(u=.45, s=.55), 12.5: dict(u=.12, s=.88), 15.5: dict(s=.45, a=.55), 18.5: dict(a=1)}
UNDER = {8: dict(u=1), 12.5: dict(u=.8, s=.15, a=.05), 15.5: dict(u=.12, s=.18, a=.7), 18.5: dict(a=1)}
ELBOW = 35.6, 39.4                      # from all upper arm to all forearm (the joint is at 37.5)
# Each gesture's bend, every 1.5 units from 65 out: how far out and up a point goes, and how much more per unit above 139.8
KNOTS = [65 + 1.5 * i for i in range(12)]
BEND = {   # out, out per unit up, up, up per unit up
    'goo': ((-0.0, -0.016, -0.033, -0.049, -0.066, -0.082, -0.099, -0.115, -0.0, -0.0, 0.0, 0.0),
            (-0.148, -0.148, -0.148, -0.148, -0.148, -0.148, -0.148, -0.148, 0.0, 0.0, 0.0, 0.0),
            (-0.0, 0.222, 0.443, 0.665, 0.887, 1.108, 1.331, 1.548, -0.0, -0.0, -0.0, -0.0),
            (-0.011, -0.011, -0.011, -0.011, -0.011, -0.011, -0.011, -0.013, 0.0, 0.0, 0.0, 0.0)),
    'choki': ((-0.0, -0.07, -0.138, -0.209, -0.269, -0.358, -0.323, -0.286, -0.31, -0.313, -0.321, -0.324),
            (-0.301, -0.301, -0.3, -0.301, -0.296, -0.307, -0.141, -0.076, -0.101, -0.095, -0.096, -0.098),
            (-0.0, 0.451, 0.901, 1.355, 1.784, 2.28, 2.665, 2.755, 2.915, 3.055, 3.201, 3.301),
            (-0.046, -0.046, -0.046, -0.047, -0.051, -0.042, -0.019, 0.002, -0.007, -0.004, -0.005, 0.03)),
    'par': ((-0.0, -0.039, -0.075, -0.117, -0.138, -0.216, -0.055, -0.022, -0.099, -0.146, -0.197, -0.244),
            (-0.225, -0.225, -0.222, -0.23, -0.207, -0.259, 0.083, 0.337, 0.232, 0.263, 0.258, 0.256),
            (-0.0, 0.338, 0.673, 1.017, 1.326, 1.757, 1.875, 1.361, 1.012, 0.61, 0.228, -0.164),
            (-0.026, -0.026, -0.026, -0.026, -0.029, -0.012, -0.031, -0.023, -0.044, -0.03, -0.036, -0.033))}

# A woman's outline: at each height, the trunk's width and depth against the mannequin's, and how far forward it moves
WOMAN = [(150, .86, .88, 0), (141, .92, .94, 0), (136, .90, .96, -.3), (131, .87, 1.0, -1.1), (127, .86, .97, -1.0), (122, .84, .90, -.2), (116, .84, .84, .2), (112, .84, .84, .2),
         (108, .93, .90, 0), (104, 1.04, .96, 0), (99, 1.09, .97, 0), (93, 1.09, .97, 0), (86, 1.02, .95, 0), (80, .96, .93, 0)]
WOMAN_LEG = [(80, .96), (70, .86), (57, .86), (40, .82), (20, .84), (10, .9), (0, .9)]     # each leg about its own middle, 7.6 out


def smooth(t):
    t = min(max(t, 0), 1); return t * t * (3 - 2 * t)


def between(table, x):
    ks = sorted(table); x = min(max(x, ks[0]), ks[-1]); i = max(j for j, k in enumerate(ks) if k <= x); j = min(i + 1, len(ks) - 1)
    t = 0 if i == j else (x - ks[i]) / (ks[j] - ks[i])
    return {n: table[ks[i]].get(n, 0) * (1 - t) + table[ks[j]].get(n, 0) * t for n in 'usa'}


def arms(ob):
    names = {g.index: g.name for g in ob.vertex_groups}
    for v in ob.data.vertices:
        p = ob.matrix_world @ v.co; x = abs(p.x); side = 'L_' if p.x > 0 else 'R_'
        if x < 8 or not 125 < p.z < 152: continue
        old = {names[g.group]: g.weight for g in v.groups}
        if x >= 20:
            e = smooth((x - ELBOW[0]) / (ELBOW[1] - ELBOW[0])); new = {side + 'arm_01': 1 - e, side + 'arm_02': e}
        else:
            h = smooth((p.z - 136) / 9); top, under = between(TOP, x), between(UNDER, x); m = {n: top[n] * h + under[n] * (1 - h) for n in 'usa'}
            m = {'upper_02': m['u'], side + 'shoulder': m['s'], side + 'arm_01': m['a']}
            f = smooth((x - 8) / 3) * smooth((p.z - 126) / 5) if x < 14 else 1          # into the chest's own weights
            new = {k: m.get(k, 0) * f + old.get(k, 0) * (1 - f) for k in {*m, *old}}
        for g in list(v.groups): ob.vertex_groups[g.group].remove([v.index])
        new = [(k, w) for k, w in sorted(new.items(), key=lambda q: -q[1])[:4] if w > .004]; total = sum(w for _, w in new)
        for k, w in new:
            group = ob.vertex_groups.get(k) or ob.vertex_groups.new(name=k); names[group.index] = k; group.add([v.index], w / total, 'REPLACE')


def woman(ob):
    def row(table, z, k): return next((a[k] + (b[k] - a[k]) * (a[0] - z) / (a[0] - b[0]) for a, b in zip(table, table[1:]) if a[0] >= z >= b[0]), table[0 if z > table[0][0] else -1][k])
    there = ob.matrix_world; back = there.inverted()
    for v in ob.data.vertices:
        p = there @ v.co; x = abs(p.x); s = 1 if p.x > 0 else -1
        if p.z > 153: continue                                              # the head
        if x > 18 and p.z > 126:                                            # the arms slimmer about their own line, the wrist as it is
            k = 1 - .14 * smooth((x - 18) / 6) * smooth((65 - x) / 6); p.y = 1.5 + (p.y - 1.5) * k; p.z = 139.8 + (p.z - 139.8) * k; v.co = back @ p; continue
        if p.z >= 80:
            k = 1 - smooth((x - 11) / 7) if p.z > 126 else 1                # the arms and shoulders stay on their joints
            w, d, f = (row(WOMAN, p.z, i) for i in (1, 2, 3)); k *= smooth((153 - p.z) / 4)
            p.x *= 1 + (w - 1) * k; p.y = -2.8 + (p.y + 2.8) * (1 + (d - 1) * k) + f * k * smooth((2 - p.y) / 6)
        else:
            w = row(WOMAN_LEG, p.z, 1); t = smooth((80 - p.z) / 10)          # from the hips' scale into each leg's own
            mid = bone_y(p.z); p.x = s * ((x * .96) * (1 - t) + (7.6 + (x - 7.6) * w) * t); p.y = mid + (p.y - mid) * (.93 * (1 - t) + w * t) if p.z > 9 else p.y
        v.co = back @ p
    ob.data.update()


def bone_y(z):      # the leg's middle, front to back, at a height (hip, knee, ankle joints)
    pts = [(12.4, 3.5), (56.5, -2.2), (100.3, -3.7)]; z = min(max(z, 12.4), 100.3); a, b = (pts[0], pts[1]) if z < 56.5 else (pts[1], pts[2])
    return a[1] + (b[1] - a[1]) * (z - a[0]) / (b[0] - a[0])


def bend(hand):
    if hand.get('yo3_bent'): return
    rows = next((r for k, r in BEND.items() if '_%s_' % k in hand.name), None)
    if not rows: return
    s = 1 if hand.name.endswith('L') else -1; there = hand.matrix_world; back = there.inverted()
    def at(row, x):
        i = min(max((x - KNOTS[0]) / 1.5, 0), len(KNOTS) - 1.001); j = int(i); return row[j] * (1 - i + j) + row[j + 1] * (i - j)
    for v in hand.data.vertices:
        p = there @ v.co; x, h = p.x * s, p.z - 139.8
        p.x += s * (at(rows[0], x) + at(rows[1], x) * h); p.z += at(rows[2], x) + at(rows[3], x) * h; v.co = back @ p
    hand.data.update(); hand['yo3_bent'] = True


def main():
    argv = sys.argv[sys.argv.index('--') + 1:]
    for ob in bpy.data.objects:
        if ob.type != 'MESH' or ob.name.startswith('REF_'): continue
        kinds = {c.name for c in ob.users_collection}
        if 'outfit' in kinds and not ob.name.startswith('opt'):
            arms(ob)
            if '--woman' in argv: woman(ob)
        elif ob.name.startswith('opt1'): bend(ob)
    bpy.ops.wm.save_as_mainfile(filepath=argv[argv.index('--out') + 1], copy=True); print('doll-base: arms weighted, hands bent')


if __name__ == '__main__': main()
