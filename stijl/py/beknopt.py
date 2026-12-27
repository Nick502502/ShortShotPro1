"""Beknopte vorm van onze vectorbeelden: gedeelde vormenlijst (16 bits, 1/32 px) + per beeld een lijst plaatsingen. De ARM-code maakt er GVFF van."""
import struct
from omtrek import gvff_segs
class Gv:
    """zelfde interface als gvffw.Gvff, maar onthoudt verven en vormen; .bytes() geeft het echte GVFF (tweeling van de ARM-code)"""
    VORM={}; LIJST=[]                                   # bytes -> index in LIJST
    def __init__(s,w,h): s.w,s.h=w,h; s.verven=[]; s.paden=[]
    def kleur(s,r,g,b,a=1.0): s.verven.append(tuple(min(255,max(0,round(v*255))) for v in (r,g,b,a))); return len(s.verven)-1
    def _vorm(s,segs):
        op={'M':2,'L':4,'Q':10,'Z':0}; b=bytes(op[t[0]] for t in segs); co=[]
        for t in segs: co+=[round(v*32) for v in t[1:]]
        x0,y0=min(co[0::2]),min(co[1::2]); co=[v-(x0 if i%2==0 else y0) for i,v in enumerate(co)]
        k=struct.pack('<2H',len(b),len(co))+b+b'\0'*(len(b)&1)+struct.pack(f'<{len(co)}h',*co); k+=bytes(-len(k)%4)
        if k not in Gv.VORM: Gv.VORM[k]=len(Gv.LIJST); Gv.LIJST.append(k)
        return Gv.VORM[k],x0,y0
    def pad(s,segs,vul): s.paden.append((vul,[s._vorm(segs)]))
    def rechthoek(s,x,y,w,h,v): s.pad([('M',x,y),('L',x+w,y),('L',x+w,y+h),('L',x,y+h),('Z',)],v)
    def vormen(s,V,verf):
        S=[]
        for k in V:
            opp=sum((a[0]*b[1]-b[0]*a[1]) for a,_,b in k[0]); k=k if opp>0 else [[(q,m,p) for p,m,q in c[::-1]] for c in k]; S.append(s._vorm(gvff_segs(k)))
        if S: s.paden.append((verf,S))
    def bytes(s): return s                               # kunst() geeft het object zelf door
    def spec(s,plek):
        """plek = offsets (in bytes, veelvoud van 4) van de vormen t.o.v. het begin van de vormenlijst"""
        b=b'XVG1'+struct.pack('<2B3H',len(s.verven),len(s.paden),s.w,s.h,0)+b''.join(bytes(v) for v in s.verven)
        for v,L in s.paden:
            assert len(L)<256; b+=struct.pack('<2BH',v,len(L),0)+b''.join(struct.pack('<Hhh',plek[i]//4,x,y) for i,x,y in L); b+=bytes(-len(b)%4)
        return b
    def gvff(s):
        F=struct.pack; b=b'GVFF'+F('<9I4f',0,0x10002,0,0x38,len(s.paden),len(s.verven),0,0,0,0.0,s.h,s.w,0.0)
        for v in s.verven: b+=F('<II4fII I'.replace(' ',''),0,0x1b00,*(x/255 for x in v),0,0,0)
        for v,L in s.paden:
            sg=b''; co=[]
            for i,x,y in L:
                k=Gv.LIJST[i]; ns,nc=struct.unpack_from('<2H',k); sg+=k[4:4+ns]; c=struct.unpack_from(f'<{nc}h',k,4+(ns+1&~1)); co+=[(q+x)/32 if j%2==0 else (s.h*32-(q+y))/32 for j,q in enumerate(c)]
            n=len(sg); b+=F('<9I2f2I',2,0,1,0,v,0x29a,0x1901,0x1800,0x1700,1.0,4.0,n,4*len(co))+sg+b'\0'*((n&~3)+4-n)+F(f'<{len(co)}f',*co)
        return b
