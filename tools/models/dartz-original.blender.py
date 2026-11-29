#!/usr/bin/env python3
"""Original Dartz study, modelled from the official character illustration, never game surfaces.

Paint: python3 tools/models/dartz-original.blender.py --paint --out logs/models/dartz-original
Build: blender --background --python tools/models/dartz-original.blender.py -- --out logs/models/dartz-original
Uses the designer starter's unchanged donor-5 rig. All surfaces below are constructed afresh.
The reference artwork is viewing material only; no pixels are sampled or incorporated.
"""
import math
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import blender_part as bp

PI = math.pi
SKIN = (232, 201, 161)
INK = (37, 43, 49)


def face_point(t, s):
    # An angular jaw rather than an ellipsoid: cheek, mouth and chin have distinct planes.
    a = PI * (.30 * t + .70 * t ** 3)
    lat = PI / 2 * (.50 * s + .50 * s ** 3)
    y = 157.5 + 13.0 * math.sin(lat)
    sections = [(144.5, 0, -6.7), (147, 2.3, -8.7), (151, 5.3, -10.0),
                (155, 7.1, -10.7), (160, 7.8, -10.8), (165, 7.5, -10.0),
                (168.5, 5.4, -7.2), (170.5, 0, -2.2)]
    for lo, hi in zip(sections, sections[1:]):
        if lo[0] <= y <= hi[0] + .00001:
            f = (y - lo[0]) / (hi[0] - lo[0])
            r, front = (lo[k] * (1-f) + hi[k] * f for k in (1, 2))
            break
    x = r * math.sin(a)
    c = math.cos(a)
    z = -1.8 + (front + 1.8) * max(c, 0) ** .42 if c >= 0 else -1.8 - 8.5 * c * math.cos(lat)
    if c > 0:
        # Long sharp bridge and tip, with a small mouth/muzzle plane below it.
        z -= 3.0 * max(0, 1-abs(x)/1.1) * max(0, 1-abs(y-155.1)/4.5)
        z -= .35 * max(0, 1-abs(x)/2.3) * max(0, 1-abs(y-151.7)/1.5)
    return x, y, z


def bump(x, centre, radius):
    return 1 - bp.smooth(0, radius, abs(x - centre))


def face_weights(p):
    x, y, z = p
    side, ax = ('L' if x >= 0 else 'R'), abs(x)
    front = bp.smooth(-5.5, -9.0, z)
    eyes = front * bump(ax, 3.65, 2.7)
    upper = eyes * bump(y, 160.0, 1.15)
    lower = eyes * bump(y, 157.2, .85)
    eye = eyes * bump(y, 158.65, 1.35) * (1 - max(upper, lower))
    brow = front * bump(y, 161.35, .9) * bump(ax, 3.7, 3.0)
    mouth = front * bump(ax, 0, 3.2) * bump(y, 152.55, 1.8)
    up = bp.smooth(152.3, 152.9, y)
    cent = 1 - bp.smooth(.2, 1.1, ax)
    end = bp.smooth(1.1, 2.1, ax)
    mid = max(0, 1 - cent - end)
    jaw = front * bump(ax, 0, 6) * (1 - bp.smooth(148, 151.3, y)) * (1 - mouth)
    parts = [(eye, {side + '_eye': 1}), (upper, {'mabuta_upper': 1}),
             (lower, {'mabuta_lower': 1}),
             (brow, {'mayu_inner': 1 - bp.smooth(2, 5, ax), 'mayu_outer': bp.smooth(2, 5, ax)}),
             (mouth * up, {'lip_up_cent_s': cent, 'lip_up_mid_' + side + '_s': mid, 'lip_end_' + side + '_s': end}),
             (mouth * (1 - up), {'lip_low_cent_s': cent, 'lip_low_mid_' + side + '_s': mid, 'lip_end_' + side + '_s': end}),
             (jaw, {'ago': 1})]
    # The donor's eyelid arcs are meant for a broad avatar face. Keep their influence
    # modest on Dartz's narrow eye openings, while retaining all of the moving regions.
    w = bp.mix(*[(factor * (.06 if i < 3 else .18), joints) for i, (factor, joints) in enumerate(parts)])
    w['neck_face'] = max(0, 1 - sum(w.values()))
    w = dict(sorted(w.items(), key=lambda it: -it[1])[:4])
    total = sum(w.values())
    return {k: v / total for k, v in w.items() if v > .0001}


def facial_colour(look, x, y, z):
    ax = abs(x)
    base = (230, 199, 157)
    if ax > 6.3: base = (188, 158, 122)
    elif x > .6 and 153 < y < 158.8 and x < 3.7-(y-153)*.28: base = (211, 178, 136)
    elif y < 150.8 and x > 2.5: base = (216, 183, 141)
    if z > -5: return base
    # Straight upper lids and angular lower lids, not round cartoon eyes.
    dx = ax-3.9
    inner, outer = 1.25, 6.8
    if inner < ax < outer:
        f = (ax-inner)/(outer-inner)
        upper = 157.65 + 3.15*f
        lower = 157.65 - .5*math.sin(PI*f) + 3.15*f*f
        if look == 'angry': upper -= .35*(1-f); lower -= .12
        if look == 'shocked': upper += .8*math.sin(PI*f); lower -= .7*math.sin(PI*f)
        if look == 'smile': lower += .15*math.sin(PI*f)
        if look == 'closed':
            if abs(y-(158.0+2.5*f-.45*math.sin(PI*f)))<.16: return INK
        elif lower-.11 < y < upper+.16:
            if y > upper-.18 or y < lower+.11: return (30, 37, 41)
            radius = .55 if look == 'shocked' else .9
            r = (dx/radius)**2 + ((y-159.05)/(radius*1.32))**2
            if r < .19: return (27, 38, 37)
            if (dx+.24)**2+(y-159.55)**2 < .045: return (255, 255, 238)
            if r < .80: return (206, 191, 75) if x > 0 else (74, 159, 144)
            if r < 1.13: return (76, 83, 55) if x > 0 else (39, 80, 76)
            return (249, 247, 231)
        # Upper crease reinforces the sharp eye shape.
        if .5 < f < .98 and abs(y-(upper+.65)) < .09: return (147, 118, 90)
    by = 159.7 + .55*(ax-1.5)
    if look == 'angry': by -= .32
    if look == 'shocked': by += .65
    if 1.35 < ax < 6.65 and abs(y-by)<.17: return (58, 73, 78)
    # A teardrop gem suspended from a dotted forehead chain.
    if 161.3 < y < 164.1 and ax < .59*(1-abs(y-162.3)/1.8):
        return (101, 121, 133) if x < -.14 else (38, 44, 55)
    if .65 < ax < 5.7 and abs(y-(164.5+.24*ax)) < .095 and int(ax*3.1)%2 == 0: return (67, 70, 72)
    # Nose side and nostril are hand-painted; geometry supplies the profile.
    if 154.8 < y < 157.4 and abs(x-(.48-.2*(y-154.8))) < .10: return (122, 102, 80)
    if 153.8 < y < 154.8 and abs(x-(.48+.85*(154.8-y))) < .10: return (122, 102, 80)
    if ax < 2.05:
        if look == 'shocked':
            if (x/.95)**2+((y-151.6)/1.25)**2 < 1: return (76, 49, 47)
        else:
            bow = {'neutral': -.16, 'smile': -.43, 'angry': .24, 'closed': -.12}[look]
            my = 151.7+bow*(1-(x/2.05)**2)+(.08*x if look=='smile' else .025*x)
            if look == 'smile' and ax < 1.8 and my < y < my+.35*(1-(x/1.8)**2): return (252, 246, 223)
            if look == 'angry' and ax<1.5 and abs(y-151.2)<.18: return (247,235,209)
            if abs(y-my)<.12: return (78,64,53)
    if ax < .6 and abs(y-150.25)<.10: return (192,154,117)
    return base


def paint(out):
    from PIL import Image, ImageDraw
    out.mkdir(parents=True, exist_ok=True)
    # Face texture is evaluated in surface coordinates; no reference-image sampling.
    for look in ('neutral', 'smile', 'angry', 'shocked', 'closed'):
        n = 768
        im = Image.new('RGB', (n, n))
        px = im.load()
        for row in range(n):
            s = 1 - 2 * (row + .5) / n
            for col in range(n):
                p = face_point(2 * (col + .5) / n - 1, s)
                px[col, row] = facial_colour(look, *p)
        suffix = '' if look == 'neutral' else '_' + look
        im.resize((256, 256), Image.Resampling.LANCZOS).save(out / ('dartz_face' + suffix + '.png'))
    # Left half: the frontal fringe, UV-mapped to its actual silhouette. Right: broad cel planes for the back.
    im = Image.new('RGB', (768,768), (132,169,186)); d=ImageDraw.Draw(im)
    d.rectangle((384,0,767,767), fill=(131,167,183))
    d.rectangle((384,0,420,767), fill=(75,112,134))
    d.rectangle((421,0,443,767), fill=(205,232,232))
    d.rectangle((444,0,690,767), fill=(140,179,194))
    d.rectangle((691,0,720,767), fill=(187,218,225))
    d.rectangle((759,0,767,767), fill=(44,69,86))
    xy=lambda x,y: ((x+22)/44*384, (176-y)/42*768)
    for side in (-1,1):
        outline=[(side*x,y) for x,y,z in fringe_points()]
        d.polygon([xy(*p) for p in outline], fill=(130,166,183))
        d.line([xy(*p) for p in outline+[outline[0]]], fill=(35,53,66), width=9, joint='curve')
        line=[(0,174),(8.7,171.5),(7.6,165),(14,161.3),(17.5,155.5)]
        d.line([xy(side*x,y) for x,y in line], fill=(200,229,230), width=20, joint='curve')
        line=[(0,164.5),(3,166.2),(5.2,162.4),(12,161.1),(17.5,155.5)]
        d.line([xy(side*x,y) for x,y in line], fill=(214,237,235), width=17, joint='curve')
        d.line([xy(side*x,y) for x,y in [(0,173.5),(2.3,167.2),(0,164.5)]], fill=(101,142,161), width=9)
    im.resize((256,256), Image.Resampling.LANCZOS).save(out/'dartz_long_hair.png')
    # Outfit atlas. 2x2 tiles: white coat, trimmed panel, blue fabric, skin.
    im = Image.new('RGB', (768, 768), (237, 236, 230)); d = ImageDraw.Draw(im)
    for tx, ty in ((0, 0), (1, 0)):
        x, y = tx * 384, ty * 384
        d.rectangle((x, y, x + 383, y + 383), fill=(238, 239, 232))
        d.polygon([(x, y), (x + 48, y), (x + 91, y + 384), (x, y + 384)], fill=(170, 181, 186))
        d.polygon([(x + 295, y), (x + 384, y), (x + 384, y + 384), (x + 343, y + 384)], fill=(196, 204, 203))
        d.polygon([(x + 70, y + 115), (x + 180, y + 200), (x + 90, y + 181)], fill=(185, 195, 197))
        d.polygon([(x + 298, y + 232), (x + 218, y + 265), (x + 315, y + 251)], fill=(195, 202, 201))
    # Panel edges and the graphic lozenge/chevron motifs on the lower coat.
    for x in (388, 738):
        d.rectangle((x, 0, x + 24, 384), fill=(102, 137, 171))
        d.line([(x, 0), (x, 384)], fill=(52, 65, 84), width=6)
    d.ellipse((509, 185, 637, 249), fill=(58, 75, 98))
    d.ellipse((515, 188, 631, 246), fill=(107, 142, 178))
    d.line([(410, 325), (501, 296), (587, 327), (654, 296)], fill=(54, 69, 90), width=34)
    d.line([(410, 325), (501, 296), (587, 327), (654, 296)], fill=(109, 141, 175), width=24)
    d.rectangle((0, 384, 383, 767), fill=(99, 133, 168))
    d.polygon([(0, 384), (90, 384), (151, 768), (0, 768)], fill=(58, 80, 109))
    d.polygon([(282, 384), (320, 384), (355, 768), (305, 768)], fill=(156, 185, 206))
    d.rectangle((384, 384, 767, 767), fill=SKIN)
    d.polygon([(384, 384), (455, 384), (508, 768), (384, 768)], fill=(186, 153, 121))
    im.resize((256, 256), Image.Resampling.LANCZOS).save(out / 'dartz_coat.png')
    im = Image.new('RGB', (256, 256), (219, 200, 112)); d = ImageDraw.Draw(im)
    d.ellipse((7, 7, 249, 249), fill=(68, 69, 48), outline=(37, 50, 49), width=4)
    d.ellipse((15, 15, 241, 241), fill=(218, 205, 121))
    d.ellipse((29, 29, 227, 227), fill=(91, 136, 127), outline=(43, 62, 61), width=5)
    d.ellipse((40, 40, 216, 216), fill=(109, 185, 164), outline=(218, 205, 121), width=4)
    pts = [(128 + 80 * math.sin(2 * PI * i / 6), 128 - 80 * math.cos(2 * PI * i / 6)) for i in range(6)]
    for seq in ((0, 2, 4, 0), (1, 3, 5, 1)):
        d.line([pts[i] for i in seq], fill=(33, 67, 63), width=7)
    d.arc((19, 19, 237, 237), 200, 290, fill=(255, 241, 168), width=5)
    im.resize((128, 128), Image.Resampling.LANCZOS).save(out / 'dartz_pendant.png')


class Surface:
    def __init__(self): self.v, self.f, self.uv, self.w = [], [], [], []

    def vertex(self, p, uv, weights):
        self.v.append((p[0], p[2], p[1])); self.uv.append(uv); self.w.append(weights)
        return len(self.v) - 1

    def grid(self, nu, nv, point, weights, tile=None, reverse=False, caps=False):
        start = len(self.v)
        for j in range(nv + 1):
            for i in range(nu + 1):
                u, v = i / nu, j / nv
                p = point(u, v)
                tex = (u, v)
                if tile is not None:
                    tx, ty = tile
                    tex = ((tx + .035 + .93 * u) / 2, 1 - (ty + .035 + .93 * (1 - v)) / 2)
                self.vertex(p, tex, weights(p))
        at = lambda i, j: start + j * (nu + 1) + i
        for j in range(nv):
            for i in range(nu):
                q = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1))
                self.f.append(q[::-1] if reverse else q)
        if caps:
            self.f.append(tuple(at(i, 0) for i in range(nu))[::-1])
            self.f.append(tuple(at(i, nv) for i in range(nu)))

    def tube(self, rings, weight, tile=(0, 0), sides=12, axis='y'):
        # Rings: axial position, x radius, depth radius, centre x, centre depth.
        def point(u, v):
            j = min(len(rings) - 2, int(v * (len(rings) - 1)))
            t = v * (len(rings) - 1) - j
            a = [rings[j][k] * (1 - t) + rings[j + 1][k] * t for k in range(5)]
            h, r, d, cx, cz = a
            if axis == 'y': return cx + r * math.sin(2 * PI * u - PI), h, cz - d * math.cos(2 * PI * u - PI)
            return h, cx + r * math.sin(2 * PI * u), cz - d * math.cos(2 * PI * u)
        self.grid(sides, len(rings) - 1, point, weight, tile, caps=True)

    def make(self, name, collection, texture, material):
        import bpy, bmesh
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.v, [], self.f); mesh.update()
        uv = mesh.uv_layers.new(name='UVMap')
        for poly in mesh.polygons:
            for li in poly.loop_indices: uv.data[li].uv = self.uv[mesh.loops[li].vertex_index]
        bm = bmesh.new(); bm.from_mesh(mesh)
        bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces)); bm.to_mesh(mesh); bm.free()
        obj = bpy.data.objects.new(name, mesh); bpy.data.collections[collection].objects.link(obj)
        rig = bpy.data.objects['rig']; obj.parent = rig
        obj.modifiers.new('Rig', 'ARMATURE').object = rig
        for i, weights in enumerate(self.w):
            weights = dict(sorted(weights.items(), key=lambda it: -it[1])[:4]); total = sum(weights.values())
            for bn, w in weights.items():
                if w > 0: (obj.vertex_groups.get(bn) or obj.vertex_groups.new(name=bn)).add([i], w / total, 'REPLACE')
        mat = bpy.data.materials.new(material)
        if bpy.app.version < (5, 0, 0): mat.use_nodes = True
        shader = next(n for n in mat.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
        tex = mat.node_tree.nodes.new('ShaderNodeTexImage'); tex.image = bpy.data.images.load(str(texture), check_existing=True)
        tex.image.pack(); mat.node_tree.links.new(tex.outputs['Color'], shader.inputs['Base Color'])
        shader.inputs['Roughness'].default_value = 1
        mesh.materials.append(mat)
        return obj


def fringe_points():
    return [(0,174,-3),(8.7,171.5,-6),(7.6,165,-12.2),(14,161.3,-11),
            (17.5,155.5,-5),(12,161.1,-12),(5.2,162.4,-13),(3,166.2,-13.2),(0,164.5,-12)]


def hair(out):
    s=Surface()
    rigid=lambda p: {'neck_face':1}
    def crown(u,v):
        a=2*PI*u
        bottom=153+max(0,math.cos(a))**3*12
        y=173.7*(1-v)+bottom*v
        r=math.sqrt(max(.00001,1-((y-158)/15.7)**2))
        return 9.6*r*math.sin(a),y,-.2-9.7*r*math.cos(a)
    start=len(s.v); s.grid(24,7,crown,rigid)
    for i in range(start,len(s.uv)):
        u,v=s.uv[i]; s.uv[i]=(.56+.34*u,v)
    # Each fringe panel is a single deliberately shaped polygon, with a matching painted contour.
    for side in (-1,1):
        ids=[]
        for x,y,z in fringe_points():
            x*=side
            ids.append(s.vertex((x,y,z),((x+22)/88,(y-134)/42),rigid(None)))
        s.f.append(tuple(ids))
        ids2=[s.vertex((s.v[i][0],s.v[i][2],s.v[i][1]+.5),s.uv[i],rigid(None)) for i in ids]
        s.f.append(tuple(ids2)[::-1])
        for i in range(len(ids)): s.f.append((ids[i],ids2[i],ids2[(i+1)%len(ids)],ids[(i+1)%len(ids)]))
    # Close the temple between the projecting fringe and the round rear crown.
    for side in (-1,1):
        pts=[(side*x,y,z) for x,y,z in [(8.7,171.5,-6),(7.6,165,-12.2),(9,156,-7),(10.3,156,2),(8,170,3)]]
        s.f.append(tuple(s.vertex(p,(.79,.5),rigid(p)) for p in pts))
    def lock(path,widths,depth,weight):
        start=len(s.v)
        for j,(x,y,z) in enumerate(path):
            # Wide front face, narrow bevels and a curved back, not a four-sided spike.
            for k,(dx,dz) in enumerate(((-1,0),(-.75,-.7),(.55,-1),(1,0),(.5,1),(-.5,1))):
                s.vertex((x+dx*widths[j],y,z+dz*depth),(.5+.5*k/5,1-j/(len(path)-1)),weight((x,y,z)))
        for j in range(len(path)-1):
            for k in range(6):s.f.append((start+j*6+k,start+j*6+(k+1)%6,start+(j+1)*6+(k+1)%6,start+(j+1)*6+k))
        s.f.append(tuple(start+i for i in reversed(range(6))))
        s.f.append(tuple(start+(len(path)-1)*6+i for i in range(6)))
    for side in (-1,1):
        lock([(side*7.5,164,-9),(side*7.5,157,-11.6),(side*7.7,150,-11.3),(side*9.3,144,-7)],
             [1.9,1.55,1.3,.03],.8,
             lambda p,side=side: bp.chain_weights(p[1],[('neck_face',162),('hair_L02' if side>0 else 'hair_R02',151),('hair_Lrim' if side>0 else 'hair_Rrim',138)]))
    # One full, rounded curtain, gathered at the hip. The separate tips begin only below the tie.
    hairw=lambda p:bp.chain_weights(p[1],[('neck_face',164),('hair02',155),('hair03',140),('hair4',120)])
    start=len(s.v)
    s.tube([(166,7,4.5,0,5),(156,10,6,0,6),(140,13.5,6,0,10),
            (122,17,6,0,15),(108,16,6,0,19),(99,10,5,0,21),(95,3.7,3.5,0,22)],hairw,tile=None,sides=20)
    for i in range(start,len(s.uv)):
        u,v=s.uv[i];s.uv[i]=(.54+.40*u,v)
    for k in range(5):
        x=(k-2)
        lock([(x*1.3,95,22),(x*2.8+2,86,24),(x*4.2+6,75,26),(x*5+10,61+abs(k-2)*4,26)],
             [1.4,3.5,3,.03],1.7,hairw)
    start=len(s.v)
    s.tube([(97,4.2,3.8,0,22),(95,4.2,3.8,0,22)],lambda p:{'hair4':1},tile=None)
    for i in range(start,len(s.uv)):s.uv[i]=(.51,.5)
    return s.make('dartz_long_hair','hair',out/'dartz_long_hair.png','hairDartzOriginal')


def face(out):
    s = Surface()
    s.grid(32, 16, lambda u, v: face_point(2 * u - 1, 2 * v - 1), face_weights)
    s.f[:32] = [(q[0], q[2], q[3]) for q in s.f[:32]]
    s.f[-32:] = [(q[0], q[1], q[2]) for q in s.f[-32:]]
    return s.make('dartz_face', 'face', out / 'dartz_face.png', 'fleshDartzOriginal')


def outfit(out):
    s = Surface()
    torso = lambda p: bp.chain_weights(p[1], [('neck', 146), ('upper_02', 135), ('upper_01', 120), ('under', 110)])
    s.tube([(100, 11.7, 8, 0, -3), (110, 12.3, 7.8, 0, -3), (122, 13.4, 8.5, 0, -3), (134, 16.1, 9.6, 0, -2), (142, 16.8, 8, 0, 0), (146.6, 5, 5.3, 0, .2)], torso, sides=24)
    # Skin neck and tall blue-edged standing collar.
    s.tube([(144.5, 4.0, 4.0, 0, .0), (150.4, 3.8, 3.7, 0, -.2)], lambda p: {'neck': 1}, (1, 1), sides=16)
    s.tube([(143.5, 5.6, 6.2, 0, -.8), (149.4, 5.8, 6.7, 0, -.8)], lambda p: {'neck': 1}, (0, 1), sides=16)
    # Rectangular white collar tabs with inset blue centres and a narrow dark border.
    for side in (-1,1):
        for inset,uv in ((0,(.39,.62)),(.22,(.28,.80)),(.53,(.11,.25))):
            pts=[(side*(2.1+inset),144.1+inset,-7.9-inset*.1),(side*(5.5-inset),144.1+inset,-7.4-inset*.1),
                 (side*(5.5-inset),148.7-inset,-7.6-inset*.1),(side*(2.1+inset),148.7-inset,-8.1-inset*.1)]
            s.f.append(tuple(s.vertex(p,uv,{'neck':1}) for p in pts))
    # T-pose sleeves, blue cuffs, own hands with individually modelled fingers.
    for side in (-1, 1):
        bn = 'L' if side > 0 else 'R'
        def armw(p, side=side, bn=bn):
            x = abs(p[0])
            if x < 20: return bp.mix((1 - bp.smooth(13, 20, x), {'upper_02': 1}), (bp.smooth(13, 20, x), {bn + '_arm_01': 1}))
            return bp.mix((1 - bp.smooth(33, 42, x), {bn + '_arm_01': 1}), (bp.smooth(33, 42, x), {bn + '_arm_02': 1}))
        rings = [(side * x, r, d, 141.3, 2.1) for x, r, d in ((14, 7, 7.3), (22, 6.5, 6.6), (31, 5.5, 5.8), (37.3, 5.4, 5.4), (42, 5.7, 5.5), (53, 5.0, 5), (61.5, 5.2, 5.1))]
        s.tube(rings, armw, sides=14, axis='x')
        s.tube([(side * 57.5, 6.15, 6.0, 141.3, 2.1), (side * 64, 6.15, 6.0, 141.3, 2.1)], lambda p, bn=bn: {bn + '_arm_02': 1}, (0, 0), axis='x')
        patch=[(side*x,y,-4.05) for x,y in ((58.8,138.8),(62.5,138.8),(62.5,143.7),(58.8,143.7))]
        s.f.append(tuple(s.vertex(p,(.24,.30),{bn+'_arm_02':1}) for p in patch))
        s.tube([(side * 62.5, 3.0, 2.1, 141.3, 2.1), (side * 67, 3.0, 2.1, 141.3, 2.1), (side * 69.3, 2.6, 1.7, 141.3, 2.1)], lambda p, bn=bn: {bn + '_hand': 1}, (1, 1), sides=8, axis='x')
        for finger in range(4):
            cy = 139.1 + finger * 1.5
            length = (4.0, 5.7, 5.0, 3.6)[finger]
            s.tube([(side * 68.4, .68, .8, cy, 2.1), (side * (68.4 + length), .5, .55, cy, 2.1)], lambda p, bn=bn: {bn + '_hand': 1}, (1, 1), sides=6, axis='x')
        s.tube([(side * 65, .95, 1, 138.3, 2.1), (side * 68, .7, .7, 136.4, 2.1)], lambda p, bn=bn: {bn + '_hand': 1}, (1, 1), sides=6, axis='x')
        # Trouser leg and blue-grey boot, original surfaces throughout.
        legw = lambda p, bn=bn: bp.chain_weights(p[1], [(bn + '_leg_01', 90), (bn + '_leg_03', 57), (bn + '_foot_01', 16)])
        s.tube([(101, 6.6, 6.6, side * 7.5, -3), (80, 5.7, 5.8, side * 7.5, -2.7), (57, 4.6, 4.8, side * 7.5, -2.2), (34, 4.1, 4.4, side * 7.5, .2), (12, 3.7, 4, side * 7.5, 2)], legw, (0, 1))
        s.tube([(25, 4.4, 4.6, side * 7.5, 1), (12, 4.4, 5.3, side * 7.5, 1), (4, 4.7, 9.0, side * 7.5, -3), (1.5, 4.7, 9.0, side * 7.5, -3)], lambda p, bn=bn: {bn + '_foot_01': 1}, (0, 1))
    # Six overlapping coat gores. Each has its own chain and broad falloff at the hip.
    for k in range(6):
        angle = 2 * PI * (k + .5) / 6
        side = 'L' if math.sin(angle + .01) >= 0 else 'R'
        front = math.cos(angle)
        stem = '1' if front > .5 else ('3' if front < -.5 else '2')
        first = 'skirt_' + side + stem + '_01'
        if first == 'skirt_R3_01': first = 'skirt_R3'
        second = 'skirt_' + side + stem + '_02'
        if stem == '3': second = first
        def panel(u, v, angle=angle):
            a = angle + (u - .5) * (PI / 3 + .045)
            y = 107 - v * (93 + 3 * math.sin(PI * u))
            radius = 13 + 22 * v ** 1.55 + 2.0 * math.sin(PI * u) * v
            return radius * math.sin(a), y, -2 - radius * .67 * math.cos(a)
        def panelw(p, first=first, second=second):
            return bp.chain_weights(p[1], [('under', 112), (first, 99), (second, 76)])
        outer_start=len(s.v)
        s.grid(6, 10, panel, panelw, (0,0))
        # A thin reverse surface keeps the open hem visibly lined from below.
        inner_start=len(s.v)
        s.grid(6, 10, lambda u, v, panel=panel: (lambda p: (p[0] * .993, p[1], -2 + (p[2] + 2) * .993))(panel(u, v)), panelw, (0, 1), reverse=True)
        # Join the lining around its perimeter so normal orientation is unambiguous.
        boundary=list(range(7))+[j*7+6 for j in range(1,11)]+[70+i for i in range(5,-1,-1)]+[j*7 for j in range(9,0,-1)]
        for a,b in zip(boundary,boundary[1:]+boundary[:1]):
            s.f.append((outer_start+a,outer_start+b,inner_start+b,inner_start+a))

    # A distinct, narrow decorated front panel lies over the white flared coat.
    def frontpanel(u,v):
        width=7.8+5.2*v
        x=(2*u-1)*width
        y=107-94*v
        z=-2-(13+22*v**1.55)*.67-.75+(x/35)**2*8
        return x,y,z
    def frontw(p):
        side='L' if p[0]>=0 else 'R'
        return bp.chain_weights(p[1],[('under',112),('skirt_'+side+'1_01',99),('skirt_'+side+'1_02',76)])
    start=len(s.v);s.grid(8,12,frontpanel,frontw,(1,0))
    for i in range(start,len(s.uv)):
        u,v=s.uv[i];s.uv[i]=(u,1.5-v)
    # Narrow pointed blue lapels rise along the outside of the shoulder; they are not broad fins.
    for side in (-1,1):
        pts=[(side*12.7,135,-10.6),(side*14.2,140.2,-8.5),(side*21.3,151.5,1.0),(side*17.4,139.3,-4.0)]
        s.f.append(tuple(s.vertex(p,(.18,.27),{'upper_02':1}) for p in pts))
        back=[(x,y,z+.5) for x,y,z in pts]
        s.f.append(tuple(s.vertex(p,(.33,.78),{'upper_02':1}) for p in back)[::-1])
        edge=[pts[0],pts[1],pts[2],(side*20.4,150.1,.5),(side*13.65,139.5,-8.7)]
        s.f.append(tuple(s.vertex((x,y,z-.1),(.10,.28),{'upper_02':1}) for x,y,z in edge))
    return s.make('dartz_coat', 'outfit', out / 'dartz_coat.png', 'bodyDartzOriginal')


def pendant(out):
    s = Surface()
    # Flattened gold medallion, local circular UV carrying a hand-drawn six-point seal.
    n = 32
    front, back = [], []
    for z, target in ((-12.3, front), (-11.4, back)):
        for i in range(n):
            a = 2 * PI * i / n
            target.append(s.vertex((3.15 * math.sin(a), 132.6 + 3.15 * math.cos(a), z), (.5 + .48 * math.sin(a), .5 + .48 * math.cos(a)), {'upper_02': 1}))
    s.f.append(tuple(front)); s.f.append(tuple(back)[::-1])
    for i in range(n): s.f.append((front[i], back[i], back[(i + 1) % n], front[(i + 1) % n]))
    # Chain follows the coat's chest, not a freestanding hoop that would intersect the neck.
    for side in (-1, 1):
        for j in range(9):
            t = j / 8
            x, y = side * (4.0 - 3.4 * t), 146 - 10.2 * t
            z = -7.0 - 4.2 * t
            ids = [s.vertex((x + dx, y + dy, z - .2), (.05, .05), {'upper_02': 1}) for dx, dy in ((-.15, .45), (.15, .45), (.15, -.6), (-.15, -.6))]
            s.f.append(tuple(ids))
    return s.make('dartz_pendant', 'accessory', out / 'dartz_pendant.png', 'accessoryDartzOriginal')


def build(out):
    import bpy
    bpy.ops.wm.open_mainfile(filepath=str(ROOT / 'logs/models/starter/yo3-starter-np005.blend'))
    # New collection is supported by explicit --collection face, though absent from the starter.
    if 'face' not in bpy.data.collections:
        col = bpy.data.collections.new('face'); bpy.context.scene.collection.children.link(col)
    made = [hair(out), face(out), outfit(out), pendant(out)]
    # Deliver only our surfaces. The starter's game references have served their purpose.
    for ob in list(bpy.data.objects):
        if ob.name in ('REF_body', 'REF_face'):
            bpy.data.objects.remove(ob, do_unlink=True)
    bpy.ops.outliner.orphans_purge(do_recursive=True)
    bpy.context.scene.render.fps = 30
    bpy.ops.wm.save_as_mainfile(filepath=str(out / 'dartz_all.blend'))
    # The all-parts file is the editable master; each part file is isolated from it.
    master = out / 'dartz_all.blend'
    for name in [ob.name for ob in made]:
        bpy.ops.wm.open_mainfile(filepath=str(master))
        ob = bpy.data.objects[name]
        collection = next(c.name for c in ob.users_collection)
        # Each delivery .blend retains the starter, but only its own part is visible/exportable.
        for other in list(bpy.data.objects):
            if other.type == 'MESH' and other.name.startswith('dartz_') and other != ob:
                bpy.data.objects.remove(other, do_unlink=True)
        bpy.ops.outliner.orphans_purge(do_recursive=True)
        bpy.ops.wm.save_as_mainfile(filepath=str(out / (ob.name + '.blend')))
    print('Saved the master and four isolated original parts.')


if __name__ == '__main__':
    args = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else sys.argv[1:]
    out = Path(args[args.index('--out') + 1]).resolve()
    paint(out) if '--paint' in args else build(out)
