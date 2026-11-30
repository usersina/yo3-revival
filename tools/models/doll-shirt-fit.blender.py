"""Fits the doll's shirt (docs/custom-npcs.md, "The doll"): a T-shirt ending straight across the hips, its sleeves straight
halfway down the upper arm, the doll's own tones below and beyond. The shirt as first baked ran down to the crotch and read as a
leotard.

    blender --background FILE.blend --python tools/models/doll-shirt-fit.blender.py -- [--out PICTURE.png] [--hem 105] [--sleeve 26]

FILE.blend wears the doll in `outfit` (`task models:new -- --npc Sartorius`). Each texel's place on the doll in the bind pose is
found from the mesh's UVs; a shirt texel below the hem or past the sleeve's end takes the doll's tone, lit or shade as the shirt
was there, and a doll texel on the sleeve the shirt's; the texels around the UV islands follow (the game's filtering reads them).
The file's picture is changed and packed (saved in place); `--out` also writes it (crates/yo3-data/assets/parts/doll.png)."""
import os, sys
import bpy
import numpy as np

argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
opt = lambda k, d: argv[argv.index(k) + 1] if k in argv else d
HEM, SLEEVE, OUT = float(opt('--hem', 105)), float(opt('--sleeve', 26)), opt('--out', None)
SKIN = (np.array((186, 188, 194)), np.array((238, 238, 234)))       # the doll's shade and lit tones
BLUE = (np.array((28, 48, 150)), np.array((40, 70, 200)))           # the shirt's

doll = next(o for o in bpy.data.collections['outfit'].all_objects if o.type == 'MESH')
img = next(n.image for n in doll.data.materials[0].node_tree.nodes if n.type == 'TEX_IMAGE' and n.image)
W, H = img.size
pix = np.array(img.pixels[:], np.float32).reshape(H, W, 4)
rgb = pix[:, :, :3] * 255

# each texel's place on the doll
pos = np.full((H, W, 3), np.nan, np.float32)
me = doll.data; me.calc_loop_triangles(); uv = me.uv_layers.active.data
for t in me.loop_triangles:
    P = np.array([me.vertices[i].co[:] for i in t.vertices]); U = np.array([uv[l].uv[:] for l in t.loops]) * (W, H) - 0.5
    x0, y0 = np.maximum(np.floor(U.min(0)).astype(int), 0); x1, y1 = np.minimum(np.ceil(U.max(0)).astype(int), (W - 1, H - 1))
    if x1 < x0 or y1 < y0: continue
    gx, gy = np.meshgrid(np.arange(x0, x1 + 1), np.arange(y0, y1 + 1))
    (ax, ay), (bx, by), (cx, cy) = U
    det = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy)
    if abs(det) < 1e-9: continue
    l0 = ((by - cy) * (gx - cx) + (cx - bx) * (gy - cy)) / det
    l1 = ((cy - ay) * (gx - cx) + (ax - cx) * (gy - cy)) / det
    l2 = 1 - l0 - l1
    inside = (l0 >= -0.02) & (l1 >= -0.02) & (l2 >= -0.02)
    pos[gy[inside], gx[inside]] = l0[inside, None] * P[0] + l1[inside, None] * P[1] + l2[inside, None] * P[2]

on = ~np.isnan(pos[:, :, 0])
x, z = np.nan_to_num(pos[:, :, 0]), np.nan_to_num(pos[:, :, 2])
arm = on & (np.abs(x) > 17) & (z > 125)
blue = rgb[:, :, 2] > rgb[:, :, 0] + 60
grey = (np.abs(rgb[:, :, 0] - rgb[:, :, 1]) < 12) & (np.abs(rgb[:, :, 1] - rgb[:, :, 2]) < 12) & (rgb[:, :, 0] >= 170)
to_skin = blue & on & (((~arm) & (z < HEM)) | (arm & (np.abs(x) >= SLEEVE)))
to_blue = grey & arm & (np.abs(x) < SLEEVE)
near = lambda m: np.roll(m, 1, 0) | np.roll(m, -1, 0) | np.roll(m, 1, 1) | np.roll(m, -1, 1)
for _ in range(4):
    to_skin |= ~on & blue & near(to_skin)
    to_blue |= ~on & grey & near(to_blue)
t_blue = np.clip((rgb[:, :, 2] - 150) / 50, 0, 1)[:, :, None]
t_grey = np.clip((rgb[:, :, 0] - 186) / 52, 0, 1)[:, :, None]
rgb[to_skin] = (SKIN[0] + t_blue * (SKIN[1] - SKIN[0]))[to_skin]
rgb[to_blue] = (BLUE[0] + t_grey * (BLUE[1] - BLUE[0]))[to_blue]
pix[:, :, :3] = rgb / 255
img.pixels.foreach_set(pix.ravel()); img.pack()
print('SHIRT hem at %.0f, sleeves to %.0f: %d texels to the doll\'s tones, %d to the shirt\'s' % (HEM, SLEEVE, to_skin.sum(), to_blue.sum()))
if OUT:
    from PIL import Image
    Image.fromarray(np.flipud(np.clip(rgb, 0, 255).round().astype(np.uint8))).save(os.path.abspath(OUT), optimize=True)
    print('wrote', os.path.abspath(OUT))
bpy.ops.wm.save_mainfile()
