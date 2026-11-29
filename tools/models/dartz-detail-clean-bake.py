"""Denoise irradiance only, preserving the sharp authored albedo details."""
from pathlib import Path
import os
import numpy as np
from PIL import Image,ImageFilter
OUT=Path(os.environ.get('DARTZ_DETAIL_DIR',Path(__file__).resolve().parents[2]/'logs/models/dartz-detail-study'))
def linear(x):return np.where(x<=.04045,x/12.92,((x+.055)/1.055)**2.4)
def srgb(x):return np.where(x<=.0031308,x*12.92,1.055*np.maximum(x,0)**(1/2.4)-.055)
def blur(x):
 # Pillow's float images do not support GaussianBlur. The lightfield is bounded
 # and encoded separately; pigment is never blurred.
 return np.array(Image.fromarray(np.uint8(np.clip(x,0,1)*255)).filter(ImageFilter.GaussianBlur(1.05)),float)/255
for part in os.environ.get('DARTZ_CLEAN_PARTS','face,hair,outfit,collar,pendant,disk').split(','):
 stem='dartz_sf_'+part
 albedo=linear(np.array(Image.open(OUT/(stem+'-albedo.png')).convert('RGB'),float)/255)
 path=OUT/(stem+'-baked.png');baked=linear(np.array(Image.open(path).convert('RGB'),float)/255)
 image=Image.open(path);image.save(OUT/(stem+'-baked-raw.png'))
 result=np.empty_like(albedo)
 for channel in range(3):
  pigment=albedo[...,channel];valid=pigment>.001
  light=np.clip(baked[...,channel]/np.maximum(pigment,.001),0,4)
  weight=blur(valid.astype(float));smooth=blur(light*valid/4)*4/np.maximum(weight,.001)
  result[...,channel]=pigment*smooth
 Image.fromarray(np.uint8(np.clip(srgb(result),0,1)*255+.5)).save(path)
 print('Cleaned irradiance:',part,flush=True)
