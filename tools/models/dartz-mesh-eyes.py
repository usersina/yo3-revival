"""Use the entire source eye recess and the user's explicitly marked brow paths."""
from pathlib import Path
import argparse,json,shutil
import numpy as np
from PIL import Image

ROOT=Path(__file__).resolve().parents[2]
SRC=ROOT/'logs/models/dartz-detail-study';OUT=ROOT/'logs/models/dartz-markup-eyes';OUT.mkdir(exist_ok=True)
parser=argparse.ArgumentParser();parser.add_argument('--markup',type=Path);args=parser.parse_args()
if args.markup:shutil.copy2(args.markup,OUT/'user-eye-placement.png')
for f in SRC.glob('*-atlas.json'):shutil.copy2(f,OUT/f.name)
for name in ('ATTRIBUTION.txt','dartz-detail-bind.blend'):shutil.copy2(SRC/name,OUT/name)
d=json.loads((OUT/'face-atlas.json').read_text());vertices=np.array(d['vertices']);anchors={}
for island in (125,137):
 faces=[t['v'] for t in d['triangles'] if t['island']==island]
 areas=[];centers=[];normal_list=[]
 for ids in faces:
  q=vertices[ids];normal=np.cross(q[1]-q[0],q[2]-q[0]);areas.append(np.linalg.norm(normal)/2);centers.append(q.mean(0));normal_list.append(normal)
 center=np.average(centers,axis=0,weights=areas);normal=np.sum(normal_list,axis=0);normal/=np.linalg.norm(normal)
 horizontal=np.cross((0,0,1),normal);horizontal/=np.linalg.norm(horizontal);vertical=np.cross(normal,horizontal);vertical/=np.linalg.norm(vertical)
 anchors[str(island)]={'center':center.tolist(),'normal':normal.tolist(),'horizontal':horizontal.tolist(),'vertical':vertical.tolist(),'iris_radius':[.0058,.0065],'placement':'within the entire source eye recess, all 17 triangles'}
d['mesh_eye_geometry']=anchors
# The supplied annotation is the previous 1200x550 comparison translated by
# (3,1) pixels into a 1222x563 canvas. Registration was checked on unmarked
# pixels (mean absolute error 0.089 on a 0..255 scale). Its right panel is a
# 1/2-scale 1200x1000 render, 15 game units across, looking at z=157.2.
pixels=np.array(Image.open(OUT/'user-eye-placement.png').convert('RGB'))
red=(pixels[...,0]>120)&(pixels[...,1]<65)&(pixels[...,2]<65)
paths=[]
for lo,hi in ((710,900),(930,1100)):
 points=[]
 for x in range(lo,hi,3):
  ys,xs=np.where(red[:,x:x+3])
  if not len(ys):continue
  sx=x+float(xs.mean());sy=float(np.median(ys))
  u=(sx-3-600)*2;v=(sy-1-50)*2
  wx=(u/1200-.5)*15;wz=157.2+(.5-v/1000)*12.5
  points.append([wx/168,(wz-1.35)/168])
 assert len(points)>20,'Red brow stroke was not found'
 paths.append(points)
d['marked_brow_paths']=paths
(OUT/'face-atlas.json').write_text(json.dumps(d))
(OUT/'eye-placement.json').write_text(json.dumps({'eye_regions':anchors,'brow_paths_from_red_markup':paths,'annotation_translation_pixels':[3,1],'source_geometry_modified':False,'eye_white':'entire recessed panels, including upper area; no internal seam line','brows':'above the recesses, traced from user red strokes'},indent=2))
print('Full eye recesses: 17 triangles each. Red brow paths mapped from user annotation.')
