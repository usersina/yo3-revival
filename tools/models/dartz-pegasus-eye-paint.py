"""Original Dartz eye pigment study, inspired by the game's graphic eye treatment.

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
OUT = Path(os.environ.get('DARTZ_EYE_DIR', ROOT / 'logs/models/dartz-pegasus-eyes'))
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


for tri in d['triangles']:
    is_eye = tri['island'] in [125, 137]
    if not is_eye and tri['kind'] != 'eyelid':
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

    # Taper line weight along the approved contour; no contour point moves.
    u = np.clip((ax-upper[0][0])/(upper[-1][0]-upper[0][0]), 0, 1)
    top_width = .00040 + .00034*np.sin(np.pi*u)**.7
    blend(colour, np.clip((top_width-top)/.00018, 0, 1), DARK)
    # Keep a much finer lower edge, with slightly more ink at the corners.
    bottom_width = .00024 + .00007*(abs(2*u-1)**2)
    blend(colour, np.clip((bottom_width-bottom)/.00014, 0, 1), (35, 42, 43))
    blend(colour, np.clip((.00030-inner)/.00015, 0, 1), (35, 42, 43))
    if not is_eye:
        blend(colour, np.clip((.00023-accent)/.00015, 0, 1), DARK)
    mask = np.ones_like(x) if is_eye else np.clip((.00105-np.minimum.reduce([top, bottom, inner, accent]))/.00022, 0, 1)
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
    'treatment':['tapered upper lid','fine lower border','cool upper sclera','two iris pigment zones','single small visible catchlight'],
    'changed_texture_pixels':int(np.count_nonzero(mask))
},indent=2))
print('Painted original eye-only candidate; approved fits and non-eye face retained.')
