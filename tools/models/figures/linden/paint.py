"""Linden Vesper's pictures: moss wool, honey silk, straw, linen. Light from her right."""
import json,math,sys,numpy as np
from clothpaint import Canvas,rgb
C=json.load(open('cells.json')); H=json.load(open('holes.json')); X=np.linspace; F=(0,0)
M0,M1,M2=map(rgb,('5d7a52','425a3e','2d402d')); Y0,Y1,Y2,YH=map(rgb,('e8ad42','b87a25','7c4c16','fbe08e')); L0,L1,L2=map(rgb,('f5ecd6','cfc0a0','9f9074')); A0,A1,A2=map(rgb,('d6b87a','a98750','7a5d34')); P0,P1=map(rgb,('5a3860','3a2342')); R0,R1,R2,RH=map(rgb,('a94f2b','7a321c','521f14','d98549')); S0,S1,S2=map(rgb,('f6d3b4','d9a283','a86c55')); B0,B1,B2=map(rgb,('6b4630','4a2e20','2f1c14')); INK=rgb('241a1e')
def hexes(s,u0,u1,v,r,rv,col,w=1.4):      # a row of honeycomb cells, drawn as lines
    n=int(round((u1-u0)/(r*math.sqrt(3))))
    for i in range(n):
        x=u0+(i+.5)*(u1-u0)/n; q=[(x+(u1-u0)/n/2*1.1547*math.sin(k*math.pi/3),v+rv*math.cos(k*math.pi/3)) for k in range(7)]; s.ink(q,w,col,taper=F,smooth=False)
c=Canvas(C['clothes'],1024)
with c.cell('bodice') as s:                 # 0 the middle of the front, 36 the middle of the back
    s.fill(M0); s.poly([(37,149),(21,149),(20,138),(17.5,130),(19.5,120),(16.5,112),(18,103),(37,103)],M1); s.poly([(37,149),(33,149),(31.5,130),(33.5,115),(32,103),(37,103)],M2)
    s.poly([(0,143.2),(6,142.6),(12,141.4),(18,141.8),(24,143),(37,143),(37,149),(0,149)],M1)
    for u,w,h,b in((1.2,2.2,9,.05),(5.2,2.6,13,-.05),(9.6,2.2,8,.04),(13.2,2.8,12,-.05),(18.4,2.6,8,.04),(23.6,2.8,11,-.04),(29,2.4,8,.04)): s.fold((u,114.6),(u+w,114.6),(u+w*.3,114.6+h),M2 if u>16 else M1,b,1.5)
    s.fold((18.6,133),(19,128),(7.5,125.2),M1,-.06,1.6); s.fold((19,126.6),(19,122.5),(11,121),M2,-.05,1.3)
    s.poly([(0,103),(.62,103),(.62,149),(0,149)],L1); s.ink([(.75,147),(.75,104)],1.5,taper=F)
    for z in(139,133,127,121): s.disc((0,z),(1.15,1.15),Y0,edge=1.8)
with c.cell('sleeve') as s:                 # round: 0 below, .25 front, .5 above
    s.fill(M0); s.poly([(11,-.1),(11,.20),(18,.13),(25,.21),(31,.13),(37,.18),(45,.12),(53,.19),(60,.13),(67,.17),(67,-.1)],M1); s.poly([(11,1.1),(11,.78),(19,.84),(27,.77),(36,.83),(46,.78),(56,.83),(67,.79),(67,1.1)],M1); s.poly([(11,1.1),(11,.93),(30,.95),(48,.92),(67,.94),(67,1.1)],M2)
    for x,w,v,d in((35.2,1.8,.42,-1.5),(37.2,1.8,.36,1.4),(39.6,1.5,.30,2.2),(33.2,1.4,.33,-2.4)): s.fold((x,0),(x+w,0),(x+d,v),M2,.04,1.4); s.fold((x,1),(x+w,1),(x+d,1.02-v*.62),M2,-.04,1.3)
    for x,v in((57.4,.38),(59.6,.62),(58.6,.85),(60.4,.16)): s.fold((66,v-.035),(66,v+.035),(x-3,v+.02),M1,.03,1.4)
    for v in(.3,.44,.58,.7): s.fold((12,v-.03),(12,v+.03),(19.5,v+.01),M1,.03,1.3)
with c.cell('dress') as s:                  # round: 0 in front, then her left (shade), .5 behind; 0 the hem
    s.fill(M0); s.poly([(.09,1.1),(.11,.7),(.085,.4),(.115,-.1),(.60,-.1),(.575,.4),(.605,.7),(.58,1.1)],M1); s.poly([(.27,1.1),(.29,.6),(.265,.3),(.29,-.1),(.46,-.1),(.44,.5),(.46,1.1)],M2)
    for i,u in enumerate(X(.015,.985,26)):
        w=.017+.006*(i%3); h=(.62,.88,.5,.74)[i%4]; sh=.09<u<.6; s.fold((u,.0),(u+w,.0),(u+w*.4,h),M2 if sh else M1,.03*(-1)**i,1.7)
        s.fold((u+.018,1),(u+.03,1),(u+.022,1-(.34,.22,.42)[i%3]),M2 if sh else M1,.02,1.3)
    s.poly([(0,.99),(1,.99),(1,1.05),(0,1.05)],M2)
    s.poly([(0,.0),(1,.0),(1,.125),(0,.125)],Y0); s.poly([(.095,0),(.6,0),(.6,.125),(.095,.125)],Y1); hexes(s,0,1,.063,.0125,.05,Y2,1.5)
    s.ink([(0,.127),(1,.127)],2,taper=F); s.ink([(0,.006),(1,.006)],3,taper=F)
with c.cell('dressin') as s: s.fill(M2); s.poly([(0,.86),(1,.86),(1,1),(0,1)],Y2)
with c.cell('sash') as s:
    s.fill(Y0); s.poly([(.10,0),(.12,.5),(.09,1),(.6,1),(.57,.5),(.6,0)],Y1)
    for v,b in((.2,.03),(.42,-.03),(.63,.03),(.82,-.02)):
        for u in(.02,.2,.37,.55,.73,.9): s.fold((u,v-.045),(u,v+.045),(u+.15,v+.05*(1 if b>0 else -1)),Y2 if .09<u<.55 else Y1,b,1.5)
    for u in(.68,.80,.93): s.poly([(u,.70),(u+.05,.72),(u+.045,.78),(u,.76)],YH)
    for v in(.02,.98): s.ink([(0,v),(1,v)],2.6,taper=F)
with c.cell('boot') as s:                   # 0 the toe, 1 the heel
    s.fill(B0); s.poly([(.62,.2),(.66,1.05),(1.05,1.05),(1.05,0),(.5,0)],B1); s.poly([(-.1,-.1),(1.1,-.1),(1.1,.085),(-.1,.085)],B2); s.ink([(0,.09),(1,.09)],2,taper=F)
    for v in(.42,.54,.66,.78): s.ink([(.42,v),(.60,v+.045)],2,L1,taper=F)
    s.ink([(.30,.36),(.42,.42),(.44,.9)],1.8,taper=F); s.poly([(-.1,.90),(1.1,.90),(1.1,1.1),(-.1,1.1)],B1); s.ink([(0,.9),(1,.9)],1.8,taper=F)
with c.cell('collar') as s:
    s.fill(L0); s.poly([(.12,0),(.10,1),(.58,1),(.6,0)],L1); s.poly([(-.1,.72),(1.1,.72),(1.1,1.1),(-.1,1.1)],L1)
    hexes(s,0,1,.16,.026,.09,Y1,1.5); s.ink([(0,.30),(1,.30)],1.4,L2,taper=F); s.ink([(0,.02),(1,.02)],3,taper=F)
    for a in(-1,1): u=.5+a*.5; s.ink([(u,0),(u,.75)],2.2,taper=F)
with c.cell('cuff') as s: s.fill(L0); s.poly([(0,0),(.42,0),(.38,1),(0,1)],L1); s.ink([(0,.1),(1,.1)],2,taper=F); s.ink([(0,.9),(1,.9)],2,taper=F); s.ink([(0,.26),(1,.26)],1.3,Y1,taper=F); s.ink([(0,.74),(1,.74)],1.3,Y1,taper=F)
with c.cell('wrist') as s: s.fill(rgb('f6d3b4')); s.poly([(.5,0),(1,0),(1,1),(.5,1)],rgb('d9a283'))
c.save('paint_clothes.png')
c=Canvas(C['hat'],512)
def straw(s,rows,shade=True):
    s.fill(A0)
    if shade: s.poly([(.10,-.1),(.13,.5),(.10,1.1),(.60,1.1),(.57,.5),(.6,-.1)],A1)
    for i,v in enumerate(X(.06,.94,rows)):
        s.ink([(0,v),(1,v)],1.0,A1 if not shade else A2,taper=F)
        for u in X(0,1,30): s.ink([(u+.017*(i%2),v),(u+.017*(i%2)+.012,v+.9/rows)],.8,A1,taper=F)
with c.cell('brim') as s: straw(s,9); s.ink([(0,.06),(1,.06)],3.2,taper=F)
with c.cell('crown') as s: straw(s,9); s.poly([(0,0),(1,0),(1,.10),(0,.10)],A2)
with c.cell('under') as s: s.fill(A1); s.poly([(0,.55),(1,.55),(1,1.1),(0,1.1)],A2); [s.ink([(0,v),(1,v)],1,A2,taper=F) for v in X(.05,.5,6)]; s.ink([(0,.02),(1,.02)],2.6,taper=F)
with c.cell('band') as s: s.fill(P0); s.poly([(.1,0),(.1,1),(.6,1),(.6,0)],P1); s.poly([(.66,.62),(.92,.62),(.92,.76),(.66,.76)],rgb('8a5f92')); s.ink([(0,.04),(1,.04)],3,taper=F); s.ink([(0,.96),(1,.96)],3,taper=F)
with c.cell('comb') as s:
    s.fill(Y0); s.poly([(.5,.5),(1.1,.9),(1.1,-.1),(.3,-.1)],Y1); s.poly([(.2,.62),(.34,.82),(.46,.80),(.3,.6)],YH)
    q=[(.5+1.9/4.2*math.cos(math.pi/6+k*math.pi/3),.5+1.9/4.2*math.sin(math.pi/6+k*math.pi/3)) for k in range(7)]; s.ink(q,6,taper=F,smooth=False); s.ink([(.5+(u-.5)*.55,.5+(v-.5)*.55) for u,v in q],2.4,Y2,taper=F,smooth=False)
for n,(a,b,d) in(('veil',(L0,L1,L2)),('veilin',(L1,L2,rgb('786b55')))):
    with c.cell(n) as s:
        s.fill(a)
        for i,u in enumerate(X(.01,.95,13)): s.fold((u,-.02),(u+.035+.012*(i%2),-.02),(u+.02,(.62,.86,.5)[i%3]),b,.03*(-1)**i,1.6); s.fold((u+.04,1.0),(u+.052,1.0),(u+.045,.72),b,.02,1.2)
        s.poly([(.62,1.1),(.66,.5),(.62,-.1),(1.1,-.1),(1.1,1.1)],b) if n=='veil' else None
        if n=='veil':
            for i,u in enumerate(X(.66,.95,5)): s.fold((u,-.02),(u+.03,-.02),(u+.015,(.6,.8)[i%2]),d,.03,1.5)
        hexes(s,0,1,.10,.022,.035,Y1,1.3); s.ink([(0,.015),(1,.015)],3,taper=F)
        for u in(.006,.994): s.ink([(u,0),(u,1)],3,taper=F)
c.save('paint_hat.png')
c=Canvas(C['hair'],512)
with c.cell('cap') as s:                    # across, .5 behind; 1 the crown
    s.fill(R0)
    for i,u in enumerate(X(.0,.97,23)): s.fold((u,-.05),(u+.026,-.05),(u*.92+.04,(.8,.55,.92)[i%3]),R1,.05*(-1)**i,1.5,R2)
    for u,v in((.05,.44),(.09,.52),(.86,.5),(.91,.42)): s.poly([(u,v),(u+.022,v+.02),(u+.03,v+.17),(u+.012,v+.19)],RH)
    s.poly([(-.1,.80),(1.1,.80),(1.1,1.1),(-.1,1.1)],R2)
    for u in(.004,.996): s.ink([(u,0),(u,.8)],3,taper=F)
with c.cell('braid') as s:
    s.fill(R0); n=13
    for i in range(-1,n+1):
        v=i/n; d=1/n
        for a in(0,.5): s.poly([(a,v+d*.95),(a+.25,v),(a+.25,v+d*.42),(a+.02,v+d*1.32)],R1); s.poly([(a+.33,v+d*.55),(a+.42,v+d*.95),(a+.40,v+d*1.08),(a+.31,v+d*.72)],RH if a else R0); s.ink([(a,v+d),(a+.25,v),(a+.5,v+d)],2.4,R2,taper=F,smooth=False)
with c.cell('tie') as s: s.fill(Y0); s.poly([(0,0),(.45,0),(.45,1),(0,1)],Y1); s.ink([(0,.1),(1,.1)],5,taper=F); s.ink([(0,.9),(1,.9)],5,taper=F)
c.save('paint_hair.png')
CX,CZ,IR=3.7, 157.5, 2.7
EX0,EX1=min(p[0] for p in H[0]),max(p[0] for p in H[0]); ARC=[(EX0-.25+(EX1-EX0+.6)*k,157.0-.95*math.sin(math.pi*k)+.1*k) for k in X(0,1,15)]       # a closed eye's lashes
for LOOK in('','smile','angry','closed'):
    c=Canvas(C['face'],512)
    with c.cell('skin') as s:                   # round the head in units, 0 in front
        s.fill(S0); s.poly([(14,142),(14,169),(8.6,169),(7.6,163),(8.2,159),(7.3,155.5),(6.2,152.6),(4.2,150.2),(3.4,149.2),(3.4,142)],S1); s.poly([(-14,142),(-14,169),(-9.6,169),(-9.2,160),(-8.2,154),(-6.4,150.8),(-5,149.4),(-5,142)],S1)
        s.poly([(-14,149.5),(-3.6,149.35),(0,149.3),(3.6,149.35),(14,149.5),(14,142),(-14,142)],S1); s.poly([(1.6,149.3),(14,149.5),(14,142),(3.0,142),(2.2,146)],S2)
        s.poly([(-14,163.0),(-8,162.5),(-4,161.9),(0,161.7),(4,162.0),(8,162.7),(14,163.2),(14,169),(-14,169)],S1)      # the brim's shadow
        s.poly([(.05,157.2),(.05,154.45),(.55,154.02),(1.05,154.05),(.72,155.2),(.4,156.4)],S1); s.ink([(-.35,153.95),(.05,153.8),(.55,153.95)],1.6,S2)
        for a,sx in((H[0],1),(H[1],-1)):
            q=[(sx*u,v) for u,v in a]; q=sorted(q,key=lambda p:math.atan2(p[1]-157.5,p[0]-3.9)); up=sorted([p for p in q if p[1]>157.6]); lo=sorted([p for p in q if p[1]<=157.6]); m=lambda Q:[(sx*u,v) for u,v in Q]; x1=max(p[0] for p in q); x0=min(p[0] for p in q)
            if LOOK=='closed': s.ink(m(ARC),4.2,INK); s.ink(m([(x1+.1,156.75),(x1+1.0,157.35)]),3.2,INK); s.ink(m([(x0+.7,158.5),(x0+2,158.95),(x1-.4,158.75)]),1.4,S2)
            else:
                s.poly(m([(x0-.35,157.3)]+[(u,v+.52+.22*(u-x0)/(x1-x0)) for u,v in up]+[(x1+1.05,158.75),(x1+.35,157.7),(x1+.05,157.0)]+[(u,v+.02) for u,v in up[::-1]]+[(x0+.1,157.0)]),INK); s.poly(m(q),INK)
                s.poly(m([(x1+.0,157.6),(x1+.95,157.75),(x1+.1,157.05)]),INK); s.ink(m([(u,v-.14) for u,v in lo]),1.7,S2,taper=(1,1)); s.ink(m([(x0+.7,159.55),(x0+2,160.0),(x1-.4,159.9)]),1.2,S2)
            s.ink(m({'smile':[(x0-.1,161.15),(x0+1.6,161.95),(x1-.6,161.8),(x1+.5,161.0)],'angry':[(x0-.5,159.35),(x0+1.4,160.35),(x1-.6,161.35),(x1+.6,161.3)]}.get(LOOK,[(x0-.1,160.75),(x0+1.6,161.35),(x1-.6,161.25),(x1+.5,160.6)])),4.4 if LOOK=='angry' else 3.8,R2)
            for u,v in((3.0,154.5),(3.9,154.9),(4.7,154.4),(3.6,153.9),(4.4,155.3)): s.disc((sx*u,v),(.13,.12),S2)       # freckles
        if LOOK=='smile': s.poly([(-1.75,152.95),(-1.0,152.35),(0,152.12),(1.0,152.35),(1.75,152.95),(.9,151.85),(0,151.55),(-.9,151.85)],rgb('7a2c30')); s.poly([(-1.35,152.62),(-.8,152.33),(0,152.15),(.8,152.33),(1.35,152.62),(.8,152.12),(0,151.95),(-.8,152.12)],rgb('f6efe8')); s.ink([(-2.1,153.2),(-1.1,152.42),(0,152.16),(1.1,152.42),(2.1,153.2)],2.6,rgb('6d2f30'))
        elif LOOK=='angry': s.ink([(-2.0,151.45),(-1.0,152.2),(0,152.4),(1.0,152.2),(2.0,151.45)],4.0,rgb('6d2f30')); s.ink([(-.5,161.6),(-.25,160.4)],1.6,S2); s.ink([(.5,161.6),(.25,160.4)],1.6,S2)
        else: s.ink([(-1.5,152.42),(-.6,152.28),(0,152.34),(.6,152.28),(1.5,152.42)],2.1,rgb('6d2f30')); s.poly([(-.6,151.55),(.6,151.55),(.3,151.25),(-.3,151.25)],S1)
    with c.cell('iris') as s:
        s.fill(rgb('f6f4f2')); s.poly([(-1.1,1.1),(1.1,1.1),(1.1,.26),(.3,.34),(-1.1,.22)],rgb('c3bccb')); V=lambda a,b,k=1.:[(.37*k*math.cos(t),-.02+.47*k*math.sin(t)) for t in X(a,b,24)]
        s.disc((0,-.02),(.42,.53),INK); s.disc((0,-.02),(.37,.47),rgb('7d5aa6')); s.poly(V(math.pi*1.05,math.pi*1.95)+[(.2,-.12),(0,-.18),(-.2,-.12)],rgb('c39be0')); s.poly(V(.05,math.pi-.05)+[(-.2,.14),(0,.08),(.2,.14)],rgb('47306b')); s.disc((0,-.02),(.16,.22),INK); s.disc((-.16,.17),(.12,.14),rgb('ffffff')); s.disc((.17,-.24),(.06,.07),rgb('f3e6ff'))
    with c.cell('mouth') as s: s.fill(rgb('5a2024')); s.poly([(-.6,-1),(.6,-1),(.4,-.45),(-.4,-.45)],rgb('b9606a'))
    with c.cell('lid') as s: s.fill(INK)
    if LOOK=='closed':          # skin over the eyeball and the lid's wall, and the lash line across
        with c.cell('iris') as s: s.fill(S0); s.ink([((u-CX)/IR,(v-CZ)/IR) for u,v in ARC],8.0,INK,taper=(0,0))
        with c.cell('lid') as s: s.fill(S0)
    c.save('paint_face%s.png'%('_'+LOOK if LOOK else ''))
