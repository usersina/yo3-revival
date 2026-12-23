"""Juno Halyard, an airship rigger (an original character): shape."""
import sys,math,json,numpy as np
from garment import Garment; from animehead import Head
from PIL import Image,ImageDraw
Z=np.load('cut.npz',allow_pickle=True); BONES=[str(b) for b in Z['rig']]; pi=math.pi
sm=lambda t:(lambda t:t*t*(3-2*t))(min(max(t,0),1)); ip=np.interp; one={'neck_face':1}
CL={'suit':(0,0,420,420,0,36,82,148),'leg':(424,0,420,420,0,1,30,100),'jacket':(0,424,420,260,0,38,114,148),'sleeve':(424,424,500,260,12,66,0,1),'boot':(0,688,300,330,0,1,0,44),'fur':(304,688,300,120,0,1,0,1),'rib':(304,812,300,70,0,1,0,1),'cuff':(304,886,300,60,0,1,0,1),'strap':(608,688,200,60,0,1,0,1),'wrist':(820,688,60,60,0,1,0,1)}
AC={'rope':(0,0,256,60,0,1,0,1),'metal':(0,64,80,80,0,1,0,1),'lens':(84,64,80,80,-1,1,-1,1),'band':(0,148,256,50,0,1,0,1),'bag':(168,64,88,80,0,1,0,1)}
HR={'cap':(0,0,256,256,0,1,0,1),'lock':(260,0,250,256,0,1,0,1)}
FA={'skin':(0,0,512,400,-13,13,143,168),'iris':(4,408,96,96,-1,1,-1,1),'mouth':(108,408,60,60,-1,1,-1,1),'lid':(176,408,40,40,0,1,0,1)}
COL=dict(wrist='f0c9a8',suit='2f4366',leg='2f4366',jacket='e0705a',sleeve='e0705a',boot='4a3a34',fur='f2e9da',rib='2a3350',cuff='2a3350',strap='6b4a36',rope='d8c08a',metal='b8c0c8',lens='4fb0a8',band='6b4a36',bag='6b4a36',cap='dcd3b4',lock='dcd3b4',skin='d49a72',iris='3f9c94',mouth='5a2a2a',lid='2a1a1a')
g=Garment(BONES,1024,CL); h=Garment(BONES,256,AC); r=Garment(BONES,512,HR); f=Garment(BONES,512,FA); bb=[str(b) for b in Z['bones']]
def tidy(n): c=Z[n+'_co'].copy(); c[abs(c[:,0])<1e-3,0]=0; return c
def nearer(n):
    c,W=tidy(n),Z[n+'_W']
    def near(p):
        p=np.array(p,float); i=int(np.argmin(((c-np.array([abs(p[0]),p[1],p[2]]))**2).sum(1))); return {(b.replace('L_','R_',1) if p[0]<0 and b.startswith('L_') else b):w for b,w in zip(bb,W[i]) if w>0}
    return near
onjack,onsuit,onboot=nearer('jack'),nearer('suit'),nearer('boot'); N=26; A=[2*pi*j/N for j in range(N)]; U=[j/N for j in range(N+1)]
def half(p,k=11.4): return float(np.clip(abs(math.atan2(p[0],-(p[1]+2.6)))*k,0,38))
LX,LY=7.4,lambda z:float(ip(z,[12,56,100],[3,-2.2,-3.4]))
def legu(p,m):
    k=lambda q:(.5+math.atan2(q[0]-LX,-(q[1]-LY(q[2])))/(2*pi))%1; a,b=k(p),k(m); a+=(b-a>.5)-(a-b>.5); return (float(np.clip(a,0,1)),float(np.clip(p[2],30,100)))
su=tidy('suit'); r0=np.hypot(su[:,0],su[:,1]+.4); t0=np.clip((13-r0)/3,0,1)*np.clip((su[:,2]-138)/3,0,1); su[:,2]-=3.2*t0; su[:,1]+=1.4*t0*(su[:,1]<0)
with g.mirrored(): g.mesh(su,Z['suit_t'],Z['suit_W'],Z['bones'],lambda p,m:legu(p,m) if m[2]<96 else (min(36,half(p)),float(np.clip(p[2],82,148))),lambda m:'leg' if m[2]<96 else 'suit','suit')
ja=tidy('jack'); low=np.clip((124-ja[:,2])/7,0,1)*(ja[:,0]<16); ja[:,0]*=1+.05*low; ja[:,1]=-2.6+(ja[:,1]+2.6)*(1+.10*low)
rr=np.hypot(ja[:,0],ja[:,1]+.4); tk=np.clip((11.5-rr)/3,0,1)*np.clip((ja[:,2]-139)/3,0,1); ja[:,2]-=1.0*tk; ja[:,1]+=.5*tk*(ja[:,1]<0); fr=np.clip((7.5-np.hypot(ja[:,0],ja[:,1]+.4))/2,0,1)*(ja[:,2]>142); ja[:,2]-=2.2*fr
def ju(p,m):
    if m[0]<14.5: return (half(p),float(np.clip(p[2],114,148)))
    k=lambda q:(math.atan2(-(q[1]-1.5),-(q[2]-139.8))/(2*pi))%1; a,b=k(p),k(m); a+=(b-a>.5)-(a-b>.5); return (float(np.clip(p[0],12,66)),float(np.clip(a,0,1)))
JW=np.array(Z['jack_W'],float); hid=(np.clip((9.0-np.hypot(ja[:,0],ja[:,1]+.4))/1.5,0,1)*(ja[:,2]>139))[:,None]; bn=[str(b) for b in Z['bones']]; col=np.zeros(JW.shape[1]); col[bn.index('upper_02')]=.8; col[bn.index('neck')]=.2; JW=JW*(1-hid)+col*hid      # under the collar the jacket moves as the collar does
ja[:,1]+=.5*hid[:,0]*(ja[:,1]<0)
with g.mirrored(): g.mesh(ja,Z['jack_t'],JW,Z['bones'],ju,lambda m:'jacket' if m[0]<14.5 else 'sleeve','jacket')
bo=tidy('boot')
with g.mirrored(): g.mesh(bo,Z['boot_t'],Z['boot_W'],Z['bones'],lambda p,m:(float(np.clip((p[1]+12)/22,0,1)) if m[2]<11 else float(np.clip((p[1]+8)/17,0,1)),float(np.clip(p[2],0,44))),'boot','boot')
def cast(co,tri,a,z,cx,cy):         # how far a cut surface is from an axis, at an angle
    d=np.array([math.sin(a),-math.cos(a),0]); o=np.array([cx,cy,z]); p=co[tri]; e1=p[:,1]-p[:,0]; e2=p[:,2]-p[:,0]; q=np.cross(d,e2); det=(e1*q).sum(1); ok=abs(det)>1e-9; det=np.where(ok,det,1); s=o-p[:,0]; u=(s*q).sum(1)/det; w=np.cross(s,e1); v=(w@d)/det; t=(e2*w).sum(1)/det; t=t[ok&(u>=-1e-6)&(v>=-1e-6)&(u+v<=1+1e-6)&(t>0)]; return t.max() if len(t) else None
both=lambda c,t:(np.r_[c,c*(-1,1,1)],np.r_[t,t[:,::-1]+len(c)]); JB=both(ja,Z['jack_t']); SB=both(su,Z['suit_t'])
def loop(S,rows,cell,near,tag,v,cy=-2.6,cx=0,lo=None):     # a band that follows a cut surface: rows of (height, how far out)
    z0,z1=rows[0][0],rows[-1][0]; R=np.array([[ (cast(S[0],S[1],a,z if lo is None else np.clip(z,*lo),cx,cy) or 9)+o for a in A] for z,o in rows]); R=(np.roll(R,1,1)+2*R+np.roll(R,-1,1))/4
    P=[[np.array([cx+R[i][j]*math.sin(a),cy-R[i][j]*math.cos(a),z]) for j,a in enumerate(A)] for i,(z,_) in enumerate(rows)]; g_=g if cell in CL else h; ins=sorted((z0,z1)); return g_.grid(P,[[near(p) for p in t] for t in P],cell,U,v,tag,lambda m:(cx,cy,np.clip(m[2],ins[0]+.8,ins[1]-.8)),closed=True)
loop(JB,[(115.8,-1.6),(115.9,.5),(117.6,.75),(120.0,.5),(120.1,-.4)],'rib',onjack,'rib',[0,.05,.5,.95,1],lo=(118.2,121))
with g.mirrored(): loop((bo,Z['boot_t']),[(39.8,-.3),(40.0,.55),(43.6,.7),(43.9,.5),(43.2,-1.6)],'strap',onboot,'boot top',[0,.1,.8,.95,1],cy=LY(41),cx=LX,lo=(38,43.4))
with g.mirrored():
    P=lambda x,R:[np.array([x,1.5-R*math.cos(a),139.8+R*math.sin(a)]) for a in A[::2]]
    g.grid([P(x,R) for x,R in((57.8,3.0),(58.0,4.3),(63.0,4.0),(63.4,3.6))],{'L_arm_02':1},'cuff',[i/13 for i in range(14)],[0,.1,.9,1],'cuff',lambda m:(np.clip(m[0],59,62),1.5,139.8),closed=True)
    I=g.grid([P(63.3,3.6),P(61.8,3.2)],{'L_arm_02':1},'cuff',[i/13 for i in range(14)],[.05,0],'cuff inside',lambda m:np.array([m[0],1.5+(m[1]-1.5)*3,139.8+(m[2]-139.8)*3]),closed=True); g.cap(I[-1],'cuff',(.2,.03),'cuff inside',lambda m:m-np.array([5.,0,0]))
WR=[(60.6,.98,{'L_arm_02':1}),(63.0,1.0,{'L_arm_02':.65,'L_hand':.35}),(64.4,1.0,{'L_arm_02':.3,'L_hand':.7}),(65.9,.96,{'L_hand':1})]
with g.mirrored():      # the wrist: skin from inside the cuff to the hand, bending with it, or the cuff gapes when the hand turns
    g.grid([[np.array([x,1.58-2.26*k*math.cos(a),139.8+1.82*k*math.sin(a)]) for a in np.arange(12)*2*math.pi/12] for x,k,_ in WR],[r[2] for r in WR],'wrist',[i/12 for i in range(13)],[0,.35,.7,1],'wrist',lambda m:(np.clip(m[0],61,65),1.58,139.8),closed=True)
# the fleece collar: stands up behind, lies open in front
FC=[(0,3.4,3.2,147.2),(.25,5.9,6.3,148.8),(.55,8.2,7.4,148.0),(.8,10.4,9.3,144.6),(1,10.2,9.2,141.6)]
def fur(k,a):
    rx,ry,z=(ip(k,[t[0] for t in FC],[t[i] for t in FC]) for i in(1,2,3)); fr=max(0,math.cos(a)); wob=1+.035*math.cos(13*a)*(k>.3); return np.array([rx*wob*math.sin(a),-.2-ry*wob*math.cos(a),z-3.0*fr*sm(k*1.4)+1.1*(1-fr)*(.2<k<.9)])
P=[[fur(t[0],a) for a in A] for t in FC]; W=[[{'upper_02':.8,'neck':.2}]*N if i<3 else [onjack(p) for p in t] for i,t in enumerate(P)]; g.grid(P,W,'fur',U,[1-t[0] for t in FC],'fur',(0,-.2,140),closed=True)
print('clothes',g.save('clothes.npz'))
# head: narrower, a firm chin, eyes that tilt up
HD=[(144,4.2,-3.0,4.8),(147.2,3.9,-3.8,4.6),(148.6,4.1,-6.0,4.6),(149.2,3.0,-9.5,4.7),(150.1,4.3,-10.2,4.9),(151.4,5.7,-10.4,5.1),(152.8,6.7,-10.4,5.4),(154.2,7.2,-10.2,5.7),(155.6,7.5,-9.9,5.9),(157,7.6,-9.7,6.1),(158.4,7.6,-9.9,6.3),(160,7.7,-10.4,6.4),(161.6,7.6,-10.6,6.4),(163.2,7.2,-9.9,6.2),(164.6,6.3,-8.6,5.5)]
EYE=[(1.75,156.75),(2.05,157.5),(2.8,158.1),(3.8,158.45),(4.8,158.6),(5.6,158.5),(5.95,158.0),(5.65,157.2),(5.0,156.6),(4.0,156.2),(3.0,156.15),(2.2,156.35)]
HEAD=Head(HD,EYE,nose=2.35,nose_z=(153.5,154.4,158.6),mouth=(1.25,152.3)); HEAD.build(f); print('face',f.save('face.npz'))
# hair: a close cap, and locks swept to her left
CP=[(171.0,2.6,2.8),(169.6,6.4,7.4),(166.6,8.8,10.0),(163.0,9.2,10.4),(159.2,8.8,9.4),(155.4,8.3,8.4),(151.6,7.2,7.0),(148.8,6.0,5.8)]; reach=[180,180,180,142,114,106,100,96]; J=[-1+2*j/24 for j in range(25)]
P=[[np.array([w*math.sin(math.radians(q)*j),-1+d*math.cos(math.radians(q)*j),z]) for j in J] for (z,w,d),q in zip(CP,reach)]; r.grid(P,[one]*7+[{'neck_face':.75,'neck':.25}],'cap',[(j+1)/2 for j in J],[1-i/7 for i in range(8)],'cap',lambda m:(0,-1,min(m[2],162)),lined='cap')
t0=r.point((0,-1,171.6),one); e=[r.point(p,one) for p in P[0]]
for a,b in zip(e,e[1:]): r.face([a,b,t0],[(.5,1)]*3,'cap','cap',(0,-1,160))
def lock(pts,wide,thick,u0):        # a flat-sided blade of hair along a path; its broad side faces away from the head
    q=np.array(pts,float); t=np.linspace(0,len(q)-1,7); C=np.array([[ip(x,range(len(q)),q[:,k]) for k in range(3)] for x in t]); C[1:-1]=(C[:-2]+2*C[1:-1]+C[2:])/4; rows=[]
    for i,c in enumerate(C):
        d=C[min(i+1,6)]-C[max(i-1,0)]; d/=np.linalg.norm(d); n=c-np.array([0,-1,160.]); n-=d*(n@d); n/=np.linalg.norm(n); s=np.cross(d,n); k=[.55,.95,1,.88,.66,.36,.04][i]; rows.append([c+s*wide*k,c+n*thick*k,c-s*wide*k,c-n*thick*k*.6])
    r.grid(rows,one,'lock',[u0+x*.24 for x in(0,.3,.6,.8,1)],[1-i/6 for i in range(7)],'lock',lambda m:C[np.argmin(((C-m)**2).sum(1))],closed=True)
FR=[((-4.5,-7.6,169.0),(-1.0,-11.6,166.5),(2.6,-12.4,162.6),(5.6,-11.2,159.9),1.9),((-2.0,-7.0,170.2),(3.0,-10.8,167.4),(6.6,-10.4,163.0),(8.9,-8.0,157.8),2.1),((-6.4,-6.6,167.8),(-5.6,-10.8,165.0),(-3.0,-12.2,162.4),(.2,-12.2,160.9),1.6),((1.0,-4.4,171.2),(6.6,-7.4,168.4),(9.7,-6.0,162.4),(9.9,-4.2,154.4),2.2),((-7.4,-5.0,166.4),(-8.8,-7.8,162.6),(-8.9,-7.6,158.4),(-7.9,-6.8,154.8),1.5)]
for i,(a,b,c,d,w) in enumerate(FR): lock((a,b,c,d),w,.85,.25*(i%4))
Zs=[c[0] for c in CP[::-1]]; hx=lambda q,o:(ip(q,Zs,[c[1] for c in CP[::-1]])+o,ip(q,Zs,[c[2] for c in CP[::-1]])+o)
for row,(top,n,ln,out) in enumerate(((157,9,10,1.5),(163,9,10.5,2.3),(168.6,8,10,2.9))):
    for i in range(n):
        a=math.radians(-112+(i+.5*(row%2)+.25)*224/n); at=lambda q,o,da=0:np.array([hx(q,o)[0]*math.sin(a+da),-1+hx(q,o)[1]*math.cos(a+da),q]); e=(i*7%4)*.7
        lock((at(top+1.6,-.7),at(top-2.5,.35+.35*row),at(top-6.3,.7+.5*row),at(top-ln-e,out,.13)),2.5-.15*row,.75,.25*((i+row)%4))
print('hair',r.save('hair.npz'))
# goggles on the brow, a rope belt with a coil and a snap hook, a tool pouch
GZ=lambda z:166.2
def gp(a,z,o):      # the strap lies on the hair: its height falls behind, and its width is the cap's at that height
    zz=z-1.3*(1-math.cos(a)); Zs=[c[0] for c in CP[::-1]]; w,d=(float(ip(zz,Zs,[c[k] for c in CP[::-1]])) for k in(1,2)); return np.array([(w+1.35+o)*math.sin(a),-1-(d+1.35+o)*math.cos(a),zz])
h.grid([[gp(a,z,o) for a in A] for z,o in((165.6,-1.2),(165.7,.3),(167.9,.3),(168.0,-1.2))],one,'band',U,[0,.1,.9,1],'strap',lambda m:(0,-1,np.clip(m[2],163.8,166.6)),closed=True)
for s in(1,-1):
    a0=s*.30; c=gp(a0,166.8,.2); n=np.array([math.sin(a0),-math.cos(a0),.10]); n/=np.linalg.norm(n); x=np.cross((0,0,1),n); x/=np.linalg.norm(x); y=np.cross(n,x); T=[2*pi*i/14 for i in range(14)]; Q=lambda R,l:[c+x*R*1.12*math.cos(t)+y*R*math.sin(t)+n*l for t in T]
    h.grid([Q(2.0,-.9),Q(2.3,.7),Q(2.1,1.2),Q(1.7,1.2)],one,'metal',[i/14 for i in range(15)],[0,.4,.6,.85],'goggles',lambda m,c=c,n=n:c+n*(.3 if (m-c)@n<1.0 else -3),closed=True); hub=h.point(c+n*1.45,one); e=[h.point(p,one) for p in Q(1.72,1.19)]
    for i in range(14): h.face([hub,e[i],e[(i+1)%14]],[(0,0),(math.cos(T[i]),math.sin(T[i])),(math.cos(T[(i+1)%14]),math.sin(T[(i+1)%14]))],'lens','lens',c-n*5)
def rope(C,rad,w,tag,closed=True):
    C=np.array(C); n=len(C); rows=[]
    for i,c in enumerate(C):
        d=C[(i+1)%n]-C[i-1]; d/=np.linalg.norm(d); e1=np.cross(d,(0,0,1) if abs(d[2])<.9 else (1,0,0)); e1/=np.linalg.norm(e1); e2=np.cross(d,e1); rows.append([c+(e1*math.cos(t)+e2*math.sin(t))*rad for t in np.arange(6)*pi/3])
    rows.append(rows[0]); ww=[w(c) if callable(w) else w for c in C]; ww.append(ww[0]); h.grid(rows,ww,'rope',[i/6 for i in range(7)],[i/n for i in range(n+1)],tag,lambda m:C[np.argmin(((C-m)**2).sum(1))],closed=True)
for z in(104.2,106.3):
    R=[(cast(*SB,a,z,0,-2.6) or 9)+.75 for a in A]; rope([(x*math.sin(a),-2.6-x*math.cos(a),z-.6*math.sin(a+.6)) for x,a in zip(R,A)],.98,lambda c:onsuit(c),'rope belt')
hip={'under':.55,'L_leg_01':.45}; o=np.array([12.6,-7.0,98.6]); q=np.array([.72,.69,0])
for k,(rad,l) in enumerate(((5.0,0),(4.3,.9),(5.2,1.7))): rope([o+q*rad*.55*math.cos(t)+np.array([.69,-.72,0])*l+np.array([0,0,1])*rad*math.sin(t) for t in np.arange(12)*2*pi/12],.62,hip,'coil')
bx={'under':.55,'R_leg_01':.45}
def box(c,ax,ay,az,cell,w,tag):
    c,ax,ay,az=(np.array(v,float) for v in(c,ax,ay,az)); 
    for u,v,n in((ax,ay,az),(ax,ay,-az),(ax,az,ay),(ax,az,-ay),(ay,az,ax),(ay,az,-ax)): h.face([h.point(c+n+u*i+v*j,w) for i,j in((-1,-1),(1,-1),(1,1),(-1,1))],[(0,0),(1,0),(1,1),(0,1)],cell,tag,c)
box((-13.9,-2.2,99.4),(0,2.6,0),(-.35,0,3.4),(1.1,0,.1),'bag',bx,'pouch'); print('gear',h.save('gear.npz'))
json.dump({'clothes':CL,'gear':AC,'hair':HR,'face':FA},open('cells.json','w')); json.dump(HEAD.openings(),open('holes.json','w'),default=float)
for n,c,s in(('clothes',CL,1024),('gear',AC,256),('hair',HR,512),('face',FA,512)):
    im=Image.new('RGB',(s,s),'#888888'); d=ImageDraw.Draw(im); [d.rectangle([x,y,x+w,y+hh],fill='#'+COL[k]) for k,(x,y,w,hh,*_) in c.items()]; im.save(f'flat_{n}.png')
