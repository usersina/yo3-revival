"""Original filled lid silhouettes and fading eye borders for Dartz.

Only the eye islands and narrow existing lid strokes may change. No source-game
pixels are sampled. Approved iris/pupil ellipse fits and all geometry stay fixed.
"""
import json
import os
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / 'logs/models/dartz-face-proportions'
OUT = Path(os.environ.get('DARTZ_EYE_DIR', ROOT / 'logs/models/dartz-eye-contours'))
OUT.mkdir(parents=True, exist_ok=True)
d = json.loads((SRC / 'face-atlas.json').read_text())
pos = np.array(d['paint_vertices'])
size = d['size']
n = size * 3
canvas = np.zeros((n, n, 3), np.uint8)
support = np.zeros((n, n), np.uint8)
eye_surface = np.zeros((n, n), np.uint8)
valid = np.zeros((n, n), bool)
upper = d['feature_landmarks']['upper']
lower = d['feature_landmarks']['lower']
DARK = (20, 29, 34)


def cross(a, b):
    return a[..., 0] * b[..., 1] - a[..., 1] * b[..., 0]


def blend(c, mask, pigment):
    w = np.clip(mask, 0, 1)[..., None]
    c[:] = c * (1 - w) + np.array(pigment) * w


def stroke(x, z, points):
    q = np.stack((x, z), -1)
    out = np.full(x.shape, 10.)
    for A, B in zip(points, points[1:]):
        a = np.array(A)
        v = np.array(B) - a
        t = np.clip(((q - a) @ v) / (v @ v), 0, 1)
        out = np.minimum(out, np.linalg.norm(q - a - t[..., None] * v, axis=-1))
    return out


def ribbon(x, z, points, widths, opacity):
    """Interpolated tapered brush, with no round constant-width end caps."""
    q = np.stack((x, z), -1)
    out = np.zeros(x.shape)
    for i, (A, B) in enumerate(zip(points, points[1:])):
        a = np.array(A); v = np.array(B)-a
        t = np.clip(((q-a) @ v)/(v @ v),0,1)
        distance = np.linalg.norm(q-a-t[...,None]*v,axis=-1)
        radius = widths[i]*(1-t)+widths[i+1]*t
        strength = opacity[i]*(1-t)+opacity[i+1]*t
        out = np.maximum(out,np.clip((radius-distance)/.00012+.5,0,1)*strength)
    return out


def silhouette(x, z, points):
    """Antialiased filled vector outline; reference pixels are never sampled."""
    q = np.stack((x, z), -1)
    sign = np.zeros(x.shape,bool)
    distance = np.full(x.shape,10.)
    for A,B in zip(points,points[1:]+points[:1]):
        a=np.array(A);b=np.array(B);v=b-a
        t=np.clip(((q-a)@v)/(v@v),0,1)
        distance=np.minimum(distance,np.linalg.norm(q-a-t[...,None]*v,axis=-1))
        sign ^= ((z>a[1])!=(z>b[1])) & (x < (b[0]-a[0])*(z-a[1])/(b[1]-a[1]+1e-20)+a[0])
    return np.clip(np.where(sign,distance,-distance)/.00013+.5,0,1)


# Draw a designed upper-lid ribbon in tangent/normal coordinates around the
# approved upper edge. Its thin inner tip and fuller outer third join one wing.
A=np.array(upper[0]);B=np.array(upper[-1]);T=(B-A)/np.linalg.norm(B-A)
N=np.array([-T[1],T[0]]);L=np.linalg.norm(B-A)
upper_shape=[list(A+s*T+v*N) for s,v in [
    (-.0003,-.00010),(.0025,-.00030),(.010,-.00055),
    (.020,-.00072),(L-.003,-.00058),(L+.00075,.00015),
    (L-.0012,.00076),(.019,.00095),(.010,.00055),(.002,.00004)]]
corner_flicks=[
    [[.03320,.92525],[.03605,.92595],[.03295,.92450]],
    [[.03255,.92310],[.03535,.92375],[.03225,.92245]],
    [[.03183,.92125],[.03405,.92170],[.03155,.92078]]]


for tri in d['triangles']:
    is_eye = tri['island'] in [125, 137]
    if not is_eye and tri['kind'] not in ['eyelid','skin']:
        continue
    if not is_eye:
        verts=pos[tri['v']]
        if min(abs(verts[:,0]))>.0405 or max(abs(verts[:,0]))<.008 or verts[:,2].max()<.917 or verts[:,2].min()>.9365 or verts[:,1].min()>-.031:
            continue
    q = np.array(tri['uv']) * [n, -n] + [0, n]
    lo = np.maximum(0, np.floor(q.min(0)).astype(int))
    hi = np.minimum(n - 1, np.ceil(q.max(0)).astype(int))
    yy, xx = np.mgrid[lo[1]:hi[1]+1, lo[0]:hi[0]+1]
    Q = np.stack((xx+.5, yy+.5), -1)
    den = cross(q[1]-q[0], q[2]-q[0])
    if abs(den) < 1e-9:
        continue
    b = cross(Q-q[0], q[2]-q[0]) / den
    c = cross(q[1]-q[0], Q-q[0]) / den
    a = 1-b-c
    inside = (a >= 0) & (b >= 0) & (c >= 0)
    surface = np.stack((a, b, c), -1) @ pos[tri['v']]
    x, depth, z = np.moveaxis(surface, -1, 0)
    ax = abs(x)
    top = stroke(ax, z, upper)
    bottom = stroke(ax, z, lower)
    inner = stroke(ax, z, [upper[0], lower[0]])
    accent = stroke(ax, z, [( .0337,.9245),(.0357,.9248),(.0364,.9253)])
    colour = np.empty((*x.shape, 3), float)
    colour[:] = (232, 199, 157)

    if is_eye:
        # A restrained cool lid shadow, with a clean brighter lower sclera.
        lid = np.interp(ax, *np.array(upper).T)
        gap = np.maximum(0, lid-z)
        colour[:] = (249, 249, 242)
        blend(colour, np.clip((.0022-gap)/.0011, 0, 1)*.66, (153, 168, 181))
        fit = d['traced_iris']
        dx, dz = ax-fit['center_head'][0], z-fit['center_head'][1]
        ellipse = np.stack((dx, dz), -1) @ np.array(fit['axes_head'])
        rx, rz = fit['radii_head']
        r = np.sqrt((ellipse[..., 0]/rx)**2 + (ellipse[..., 1]/rz)**2)
        rim = np.clip((1.012-r)*55, 0, 1)
        iris = np.clip((.955-r)*55, 0, 1)
        blend(colour, rim, DARK)
        gold = x.mean() > 0
        pigment = np.empty_like(colour)
        pigment[:] = (208, 179, 75) if gold else (66, 151, 131)
        # Two broad pigment zones, rather than a flat fill or fine noisy detail.
        inner_band = np.clip((.73-r)/.12, 0, 1)
        blend(pigment, inner_band, (151, 119, 48) if gold else (34, 101, 93))
        lower_arc = np.clip((r-.80)/.09, 0, 1)*np.clip((.0006-dz)/.004, 0, 1)*.35
        blend(pigment, lower_arc, (237, 207, 111) if gold else (106, 184, 157))
        blend(colour, iris, pigment)
        pupil_fit = d['traced_pupil']
        pq = np.stack((ax-pupil_fit['center_head'][0], z-pupil_fit['center_head'][1]), -1) @ np.array(pupil_fit['axes_head'])
        prx, prz = pupil_fit['radii_head']
        pupil = np.sqrt((pq[..., 0]/prx)**2 + (pq[..., 1]/prz)**2)
        blend(colour, np.clip((1.015-pupil)*45, 0, 1)*iris, DARK)
        # One small crisp reflection, below the lid, never a second pupil.
        # Same screen-side light on both eyes; vertical placement follows the lid.
        gx = fit['center_head'][0] + (.0019 if gold else -.0019)
        gz = np.interp(gx, *np.array(upper).T) - .00150
        glint = np.sqrt(((ax-gx)/.00090)**2 + ((z-gz)/.00047)**2)
        blend(colour, np.clip((1-glint)*7, 0, 1)*iris, (251, 255, 250))

    # A lower lid weighted toward the temple, fading toward the tear duct.
    # The original border vertices remain the path; only the ink weight varies.
    bottom_ink = ribbon(ax,z,lower,
        [.00010,.00012,.00020,.00038,.00036,.00010],
        [.30,.50,.80,1.,.95,.25])
    blend(colour,bottom_ink,(25,32,36))
    # Softer warm-grey inner canthus, joined to the sharp upper-lid tip.
    inner_ink = ribbon(ax,z,[lower[0],upper[0]],[.00012,.00023],[.55,.95])
    blend(colour,inner_ink,(67,64,57))
    upper_ink=silhouette(ax,z,upper_shape)
    blend(colour,upper_ink,DARK)
    flick=np.maximum.reduce([silhouette(ax,z,shape) for shape in corner_flicks])
    blend(colour,flick,DARK)
    # Erase the old closed frame and replace it with the shaped silhouette.
    # Include nearby skin triangles so the lash tips cross UV seams cleanly.
    old_border=np.clip((.00115-np.minimum.reduce([top,bottom,inner,accent]))/.00022,0,1)
    mask=np.ones_like(x) if is_eye else np.maximum.reduce([old_border,upper_ink,flick])*(depth<-.031)
    sl = np.s_[lo[1]:hi[1]+1, lo[0]:hi[0]+1]
    canvas[sl][inside] = np.uint8(np.clip(colour[inside], 0, 255))
    support[sl][inside] = np.uint8(mask[inside]*255)
    eye_surface[sl][inside] = 255 if is_eye else 0
    valid[sl] |= inside

# Extend only through empty UV space; no other triangle may be overwritten.
occupied = np.zeros((n, n), bool)
for tri in d['triangles']:
    q = np.array(tri['uv'])*[n, -n]+[0, n]
    lo = np.maximum(0, np.floor(q.min(0)).astype(int)); hi = np.minimum(n-1, np.ceil(q.max(0)).astype(int))
    yy, xx = np.mgrid[lo[1]:hi[1]+1,lo[0]:hi[0]+1]
    Q = np.stack((xx+.5, yy+.5), -1); den = cross(q[1]-q[0],q[2]-q[0])
    if abs(den) < 1e-9: continue
    b = cross(Q-q[0],q[2]-q[0])/den; c = cross(q[1]-q[0],Q-q[0])/den
    occupied[lo[1]:hi[1]+1,lo[0]:hi[0]+1] |= (b>=0)&(c>=0)&(b+c<=1)
for _ in range(15):
    v = valid.copy()
    for axis, step in [(0,1),(0,-1),(1,1),(1,-1)]:
        take = ~v & ~occupied & np.roll(valid,step,axis)
        for array in [canvas, support, eye_surface]:
            array[take] = np.roll(array,step,axis)[take]
        v[take] = True
    valid = v

def down(array):
    return np.asarray(Image.fromarray(array).resize((size,size),Image.Resampling.LANCZOS), float)

paint = down(canvas)/255
mask = down(support)/255
eye = down(eye_surface)/255
albedo = np.asarray(Image.open(SRC/'dartz_sf_face-albedo.png'), float)/255
baked = np.asarray(Image.open(SRC/'dartz_sf_face-baked.png'), float)/255

def linear(x): return np.where(x<=.04045,x/12.92,((x+.055)/1.055)**2.4)
def srgb(x): return np.where(x<=.0031308,x*12.92,1.055*np.maximum(x,0)**(1/2.4)-.055)

lightfield = np.clip(linear(baked)/np.maximum(linear(albedo),.00001),0,1.5)
lit = srgb(linear(paint)*lightfield)
game_paint = lit*(1-eye[...,None])+paint*eye[...,None]
for name, base, target in [('albedo',albedo,paint),('baked',baked,game_paint)]:
    result = np.uint8(np.clip(base*(1-mask[...,None])+target*mask[...,None],0,1)*255+.5)
    original = np.uint8(base*255+.5)
    assert np.array_equal(result[mask==0], original[mask==0])
    Image.fromarray(result).save(OUT/f'dartz_sf_face-{name}.png')
Image.fromarray(np.uint8(mask*255)).save(OUT/'eye-edit-mask.png')
(OUT/'eye-pigment-changes.json').write_text(json.dumps({
    'scope':'eye islands and narrow existing lid strokes only',
    'geometry_changed':False, 'iris_fit':d['traced_iris'], 'pupil_fit':d['traced_pupil'],
    'non_eye_face_texels':'byte-identical outside eye-edit-mask.png',
    'reference_pixels_sampled':False,
    'treatment':['filled upper-lid silhouette, thin inner tip and weighted outer wing','lower rim fading toward inner canthus','three short tapered outer-corner accents','previous iris pigment and catchlight retained'],
    'changed_texture_pixels':int(np.count_nonzero(mask))
},indent=2))
print('Painted original eye-only candidate; approved fits and non-eye face retained.')
