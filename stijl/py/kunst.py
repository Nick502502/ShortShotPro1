"""Eigen, dunne tekeningen (vormen in pixels, y omlaag). Een tekening = lijst vormen; een vorm = lijst contouren (kwadratisch, zie omtrek.py).
Bron van alle letters: Lato (OFL-1.1). Geen beeldmateriaal van Fujifilm."""
import os,sys,json,math; W=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))+'/'; sys.path[:0]=[W+'py',W+'ref']
from omtrek import *; from omtrek import vereenvoudig
import font as _f
G={'L':_f.LICHT,'R':_f.NORM}; _cache={}
def letters(s,px,x=0.0,y=0.0,gew='L',sx=1.0,tol=0.16):
    """-> (vormen, breedte); basislijn op y"""
    r=[]; x0=x
    for ch in s:
        a,q=G[gew][ord(ch)]; k=(gew,ch,round(px,2),round(sx,3),tol)
        if k not in _cache: _cache[k]=vereenvoudig(zet(kwad(q),px*sx,px,0,0),tol)
        if _cache[k]: r.append(zet(_cache[k],1,1,x,y))
        x+=a*px*sx
    return r,x-x0
def poly(*P): return [[(tuple(a),None,tuple(b)) for a,b in zip(P,P[1:]+P[:1])]]
def rect(x,y,w,h): return poly((x,y),(x+w,y),(x+w,y+h),(x,y+h))
def lijn(x0,y0,x1,y1,d=1.4):
    l=math.hypot(x1-x0,y1-y0); a,b=(x1-x0)/l*d/2,(y1-y0)/l*d/2; return poly((x0+b,y0-a),(x1+b,y1-a),(x1-b,y1+a),(x0-b,y0+a))
def _cirkel(cx,cy,r,om=False,n=8,a0=0.0,a1=2*math.pi):
    k=[]; s=(a1-a0)/n; R=r/math.cos(s/2)
    for i in range(n):
        a,b=a0+i*s,a0+(i+1)*s; m=(a+b)/2; k.append(((cx+r*math.cos(a),cy+r*math.sin(a)),(cx+R*math.cos(m),cy+R*math.sin(m)),(cx+r*math.cos(b),cy+r*math.sin(b))))
    return [(q,m,p) for p,m,q in k[::-1]] if om else k
def schijf(cx,cy,r): return [_cirkel(cx,cy,r)]
def ring(cx,cy,r,d=1.4): return [_cirkel(cx,cy,r+d/2),_cirkel(cx,cy,r-d/2,True)]
def boog(cx,cy,r,a0,a1,d=1.4):
    a0,a1=math.radians(a0),math.radians(a1); n=max(2,round(abs(a1-a0)/0.8)); A=_cirkel(cx,cy,r+d/2,n=n,a0=a0,a1=a1); B=_cirkel(cx,cy,r-d/2,True,n=n,a0=a0,a1=a1)
    return [A+[(A[-1][2],None,B[0][0])]+B+[(B[-1][2],None,A[0][0])]]
def _rr(x,y,w,h,r,om=False):
    P=[]; q=[((x+w-r,y),(x+w,y),(x+w,y+r)),((x+w,y+h-r),(x+w,y+h),(x+w-r,y+h)),((x+r,y+h),(x,y+h),(x,y+h-r)),((x,y+r),(x,y),(x+r,y))]
    for i,c in enumerate(q):
        P.append(c if r>0 else (c[0],None,c[0])); P.append((c[2],None,q[(i+1)%4][0]))
    return [(b,m,a) for a,m,b in P[::-1]] if om else P
def kaderrond(x,y,w,h,r=3,d=1.3): return [_rr(x,y,w,h,r),_rr(x+d,y+d,w-2*d,h-2*d,max(0.5,r-d),True)]
def tekst(s,px=25.9,gew='L',sx=1.0,mx=None,**k):
    """tekst vanaf x=0; mx = grootste breedte: daarboven smaller zetten"""
    r,b=letters(s,px,gew=gew,sx=sx,**k)
    if mx and b>mx: r,b=letters(s,px,gew=gew,sx=sx*mx/b,**k)
    return r,b
def schuif(v,dx,dy): return [zet(k,1,1,dx,dy) for k in v]
def schaal(v,s): return [zet(k,s,s,0,0) for k in v]
def tweeregels(a,b,pa=12.5,pb=22,mx=None,dy=17):
    """klein woord boven een getal, rechts gelijk; basislijn van het getal op y=0"""
    v,w=tekst(b,pb,mx=mx); u,x=tekst(a,pa,'R'); W_=max(w,x); return schuif(u,W_-x,-dy-4)+schuif(v,W_-w,0),W_
# --- pictogrammen in een vak van 24x24 px, basislijn op y=0, bovenkant op y=-20 ---
def camera():  return [kaderrond(0,-15,24,15,2.5),ring(12,-7.5,4.2),rect(7,-18,10,1.4),lijn(4.6,-14.6,7.4,-17.6),lijn(16.6,-17.6,19.4,-14.6)]
def film():    return [kaderrond(0,-14,16,13,2.5),*[lijn(16.5,-7.5,23,-12.5)],lijn(23,-12.8,23,-2.2),lijn(23,-2.5,16.5,-7.5)]
def speel():   return [kaderrond(0,-16,24,16,2.5),poly((9,-12.5),(17,-8),(9,-3.5))]
def sleutel(): return [boog(17,-14,4.6,-10,280),lijn(13.6,-10.6,3.2,-1.2,1.5),lijn(17.4,-18.6,15.6,-14.8),lijn(21.5,-13.6,17.6,-12.8),lijn(15.6,-15,17.8,-12.7)]
def zon():
    return [ring(12,-9.5,4)]+[lijn(12+6.6*math.cos(a),-9.5+6.6*math.sin(a),12+9.6*math.cos(a),-9.5+9.6*math.sin(a)) for a in [i*math.pi/4 for i in range(8)]]
def wolk():    return [boog(8,-6,5,90,275),boog(14,-10,6,185,345),boog(19.5,-6,4.6,-60,90),rect(8,-1.7,11.5,1.4)]
def schaduw(): return [boog(8,-14,3.4,120,350),lijn(8,-20.5,8,-22.5),lijn(2.6,-14,.6,-14),lijn(4.2,-17.8,2.8,-19.2),lijn(11.8,-17.8,13.2,-19.2)]+wolk()
def lamp():    return [boog(12,-13,6.2,-230,50),lijn(8,-8.2,9.3,-5),lijn(16,-8.2,14.7,-5),rect(9,-5,6,1.3),rect(9.5,-2.4,5,1.3)]
def tl(n):     return [kaderrond(0,-12,17,5,1.5),lijn(3,-15.4,3,-18),lijn(8.5,-15.4,8.5,-18),lijn(14,-15.4,14,-18),lijn(3,-4,3,-1.5),lijn(8.5,-4,8.5,-1.5),lijn(14,-4,14,-1.5)]+letters(str(n),20,20,0)[0]
def water():   return [boog(4+8*i,-13+6*j,4.4,205,335) for i in range(3) for j in range(3)]
def eigenwb(n):return [lijn(2,-1,8,-7),lijn(22,-1,16,-7),kaderrond(5,-18,14,11,2)]+(letters(str(n),14,24,0)[0] if n else [])
def wekker():  return [boog(11,-9,8,-60,215),lijn(11,-9,6.6,-13.8),rect(8.4,-20,5.2,1.4),rect(10.3,-19.5,1.4,3)]
def huis():    return [lijn(1.5,-10,12,-19.4),lijn(12,-19.4,22.5,-10),lijn(5,-11.5,5,0),lijn(19,-11.5,19,0),rect(5,-1.3,14,1.3)]
def vliegtuig():return [lijn(2,-9,22,-9,1.8),lijn(14,-9,8.5,-18,1.6),lijn(14,-9,8.5,0,1.6),lijn(4.5,-9,2.4,-13,1.4),lijn(4.5,-9,2.4,-5,1.4)]
def luidspreker(n): return [kaderrond(0,-12,5,7,.6),lijn(4.8,-11.6,11,-17),lijn(4.8,-5.6,11,0),lijn(11,-17.4,11,.4)]+[boog(11,-8.5,4+3.6*i,-42,42) for i in range(1,n+1)]
def pil(s,b=54):
    v,w=tekst(s,15.5,'R',mx=b-14); return [kaderrond(0,-18.5,b,22,10.9)]+schuif(v,(b-w)/2,-2),b
def pilpijl(*r,b=40):
    v=[kaderrond(0,-18.5,b,22,10.9)]; m=b/2
    for q in r: v.append({'v':poly((m-5,-10.5),(m+5,-10.5),(m,-4)),'^':poly((m-5,-4.5),(m,-11),(m+5,-4.5)),'<':poly((m-3-6*(len(r)>1),-7.5),(m+3-6*(len(r)>1),-12),(m+3-6*(len(r)>1),-3)),'>':poly((m-3+6*(len(r)>1),-12),(m+3+6*(len(r)>1),-7.5),(m-3+6*(len(r)>1),-3))}[q])
    return v,b
def vlak(d,k): return [kaderrond(0,-19,28,19,1.5)]+k
def rondpijl(cw=True):
    v=[boog(11,-9.5,7.6,-40,230),poly((13.6,-16.6),(20.4,-17.4),(18.2,-10.6))]
    return v if cw else [[[((22-q[0],q[1]),m and (22-m[0],m[1]),(22-p_[0],p_[1])) for p_,m,q in c[::-1]] for c in k] for k in v]
