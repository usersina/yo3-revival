"""Assemble original cel face variants and patched inner hair; static review only."""
import bpy,json,shutil
from pathlib import Path
from mathutils import Vector
from bpy_extras.object_utils import world_to_camera_view

ROOT=Path(__file__).resolve().parents[2];SRC=ROOT/'logs/models/dartz-final-eye-corner';OUT=ROOT/'logs/models/dartz-polished'
for f in SRC.glob('*.png'):
    if ('albedo' in f.name or 'baked' in f.name) and not f.name.startswith('dartz_sf_face-'):shutil.copy2(f,OUT/f.name)
for name in ['ATTRIBUTION.txt','face-atlas.json','markup-measurements.json']:shutil.copy2(SRC/name,OUT/name)
looks=['neutral','smile','angry','shocked','closed']
for mode in ['studio','unlit']:
    bpy.ops.wm.open_mainfile(filepath=str(OUT/f'geometry-{mode}.blend'));bpy.context.preferences.filepaths.save_version=0
    face=bpy.data.objects['dartz_sf_face'];mat=face.data.materials[0];output=next(n for n in mat.node_tree.nodes if n.type=='OUTPUT_MATERIAL');shader=output.inputs['Surface'].links[0].from_node;tex=shader.inputs['Color' if mode=='unlit' else 'Base Color'].links[0].from_node
    variants={}
    for look in looks:
        name='dartz_face'+('' if look=='neutral' else '_'+look)+'.png';im=bpy.data.images.load(str(OUT/name),check_existing=False);im.pack();im.use_fake_user=True;variants[look]=im
    tex.image=variants['neutral'];face['Dartz expressions']='Packed images: dartz_face, dartz_face_smile, angry, shocked, closed. Neutral is active; static review renders show the others.'
    for im in bpy.data.images:
        path=OUT/Path(im.filepath).name
        if path.is_file():im.filepath=str(path)
    path=OUT/f'dartz-polished-{mode}.blend';bpy.ops.wm.save_as_mainfile(filepath=str(path))
    if mode=='studio':continue
    scene=bpy.context.scene;scene.cycles.samples=8;cam=scene.camera;cam.data.clip_end=2000
    def render(name,location,target,scale,size=(1000,1000)):
        scene.render.resolution_x,scene.render.resolution_y=size;scene.render.resolution_percentage=100;cam.location=location;cam.rotation_euler=(Vector(target)-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=scale;scene.render.filepath=str(OUT/(name+'.png'));bpy.ops.render.render(write_still=True)
    for name,location,target,scale in [
        ('after-face-front',(0,-170,158),(0,-2,157.5),32),
        ('after-face-quarter',(60,-170,160),(0,-2,157.5),32),
        ('after-face-opposite',(-65,-170,160),(0,-2,157.5),32),
        ('after-face-high',(55,-145,190),(0,-2,160),37),
        ('after-face-profile',(145,-75,160),(0,-2,157.5),32),
        ('after-eyes',(0,-170,157.5),(0,-2,157.5),18),
        ('after-bust',(65,-185,148),(0,-1,139),78)]:render(name,location,target,scale)
    for look in looks:
        tex.image=variants[look];render('expression-'+look,(0,-170,158),(0,-2,157.5),32,(800,800))
        if look in ['shocked','closed']:render('expression-'+look+'-quarter',(60,-170,160),(0,-2,157.5),32,(800,800))
    tex.image=variants['neutral']
    obs=[o for o in bpy.data.objects if o.type=='MESH' and o.name.startswith('dartz_') and not o.hide_render];points=[o.matrix_world@Vector(v) for o in obs for v in o.bound_box];lo=Vector([min(p[i] for p in points) for i in range(3)]);hi=Vector([max(p[i] for p in points) for i in range(3)]);target=(lo+hi)/2
    for name,direction in [('full-model-quarter',(.4,-1,.025)),('full-model-rear',(.35,1,.07))]:
        cam.location=target+Vector(direction).normalized()*600;cam.rotation_euler=(target-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=200;scene.render.resolution_x=1400;scene.render.resolution_y=1200;bpy.context.view_layer.update();projection=[world_to_camera_view(scene,cam,p) for p in points];cam.data.ortho_scale*=max(max(abs(p.x-.5)*2,abs(p.y-.5)*2) for p in projection)*1.10;scene.render.filepath=str(OUT/(name+'.png'));bpy.ops.render.render(write_still=True)
        if name=='full-model-quarter':bpy.ops.wm.save_as_mainfile(filepath=str(OUT/'dartz-full-model-review.blend'))
    cam.location=(0,-170,158);cam.rotation_euler=(Vector((0,-2,157.5))-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=32;scene.render.resolution_x=1000;scene.render.resolution_y=1000;bpy.ops.wm.save_as_mainfile(filepath=str(path))
(OUT/'static-render-provenance.json').write_text(json.dumps({'source':'geometry-unlit.blend / geometry-studio.blend','game_duel_animation_pose_install_tests':False,'static_bind_geometry':True,'neutral_eye_design':'approved source pigments retained','expressions':looks,'full_model':'all six visible Dartz meshes, neutral expression'},indent=2))
print('PASS: packed static review models, extra angles and all five expressions saved.')
