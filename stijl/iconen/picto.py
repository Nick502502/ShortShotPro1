"""Eigen pictogrammen voor V4.3: dunne lijnen, vak van 24 x 20 px, basislijn op y = 0, bovenkant op y = -20. Zelf getekend; letters uit Lato (OFL-1.1).
De tekening schaalt mee (K), de lijndikte nauwelijks (D): zo blijft een groot of klein icoon dun. Zelfde vormen als stijl/py/kunst.py, dus bouwbaar met Gv."""
import os, sys, math, types; W=os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))+'/'; sys.path[:0]=[W+'stijl/py',W+'stijl/ref']
import kunst as Q
from kunst import kader, schuif
K=1.0; D=1.0; N=globals()
# Rechte strepen en kaders beginnen op hele beeldpunten: V4.2 zag een streep van 1 px tussen twee punten verdwijnen in de GPU.
def lijn(a,b,c,d,w=1.4):
    t=w*D
    if abs(a-c)<1e-6: x=round(a*K-t/2); y,Y=sorted((b*K,d*K)); return Q.rect(x,y,t,Y-y)
    if abs(b-d)<1e-6: y=round(b*K-t/2); x,X=sorted((a*K,c*K)); return Q.rect(x,y,X-x,t)
    return Q.lijn(a*K,b*K,c*K,d*K,t)
def rect(x,y,w,h):
    """dunne rechthoek = streep: dikte schaalt niet mee"""
    f=lambda v: v*D if v<=2.7 and min(w,h)==v else v*K
    a,b=f(w),f(h); return Q.rect(round((x+w/2)*K-a/2),round((y+h/2)*K-b/2),a,b)
def poly(*P): return Q.poly(*[(x*K,y*K) for x,y in P])
def ring(x,y,r,d=1.4): return Q.ring(x*K,y*K,r*K,d*D)
def schijf(x,y,r): return Q.schijf(x*K,y*K,r*K)
def boog(x,y,r,a,b,d=1.4): return Q.boog(x*K,y*K,r*K,a,b,d*D)
def kaderrond(x,y,w,h,r=2.5,d=1.3): a,b,c,e=round(x*K),round(y*K),round((x+w)*K),round((y+h)*K); return Q.kaderrond(a,b,max(4,c-a),max(4,e-b),min(r*K,(c-a)/2-.1,(e-b)/2-.1),d*D)
def letters(s,px,x=0.0,y=0.0,gew=None,**k): p=max(px*K,11); return Q.letters(s,p,x*K,y*K,gew or ('L' if p>=20 else 'R'))
def tk(s,px,cx,y): 
    """tekst met het midden op cx"""
    v,b=letters(s,px); return schuif(v,cx*K-b/2,y*K)
for n in 'camera film speel sleutel zon wolk schaduw lamp tl water eigenwb wekker huis vliegtuig luidspreker rondpijl'.split(): N[n]=types.FunctionType(getattr(Q,n).__code__,N,n,getattr(Q,n).__defaults__)
def keten(*P,d=1.4,dicht=False): return [lijn(*a,*b,d) for a,b in zip(P,P[1:]+(P[:1] if dicht else ()))]
def spiegel(v,b=24): return [[[((b*K-q[0],q[1]),m and (b*K-m[0],m[1]),(b*K-p[0],p[1])) for p,m,q in c[::-1]] for c in k] for k in v]
def dal(v,dx,dy): return schuif(v,round(dx*K),round(dy*K))
# --- tekens ---
def uitroep(): return [poly((10.6,-20),(13.4,-20),(12.8,-7),(11.2,-7)),schijf(12,-2.2,1.7)]
def vraag(): return tk('?',26,12,-.6)
def vink(): return keten((3,-9),(9.5,-2.5),(21,-17),d=1.8)
def kruis(): return [lijn(4,-18,20,-2,1.6),lijn(20,-18,4,-2,1.6)]
def plus(): return [rect(2,-10.75,20,1.5),rect(11.25,-20,1.5,20)]
def min_(): return [rect(3,-10.75,18,1.5)]
def oog(): return [boog(12,-3,13,213,327),boog(12,-17,13,33,147),ring(12,-10,3.6),schijf(12,-10,1.3)]
def bliksem(): return keten((14.5,-20),(5.5,-9),(11.5,-9),(9,0),(18.5,-12),(12.4,-12),dicht=True)
def geen(f): return lambda: [ring(12,-10,9.6),lijn(5.4,-16.6,18.6,-3.4)]+f()
def klein(f,s=.6,x=4.8,y=-4): 
    def g():
        global K; k=K; K=k*s
        try: v=f()
        finally: K=k
        return dal(v,x,y)
    return g
def bliksemuit(): return [ring(12,-10,9.8),lijn(5.2,-16.8,18.8,-3.2)]+klein(bliksem,.62,4.6,-3.8)()
def macro(): return keten((5,-19),(5,-13),(8,-9.5),(12,-8.4),(16,-9.5),(19,-13),(19,-19),(15.5,-15),(12,-20),(8.5,-15),dicht=True)+[lijn(12,-8.4,12,0),boog(6.5,-5.2,5.6,20,88),boog(17.5,-5.2,5.6,92,160)]
def berg(): return keten((0,-1),(8,-16),(12.5,-7.6),(15.5,-12),(23.5,-1),dicht=True)
def maan(): return [boog(12,-10,9,40,320),boog(17.2,-10,7.1,118,242)]
def zonwolk(): return schaduw()
def gezicht(): return [ring(12,-12,5.2),boog(12,2.6,9.4,212,328)]
def hoeken(x=0,y=-20,w=24,h=20,l=5,d=1.4): return [z for a,b,s,t in ((x,y,1,1),(x+w,y,-1,1),(x,y+h,1,-1),(x+w,y+h,-1,-1)) for z in (lijn(a,b,a+s*l,b,d),lijn(a,b,a,b+t*l,d))]
def gezichtkader(): return hoeken()+klein(gezicht,.72,3.4,-3.2)()
def slot(open=0): return [kaderrond(4,-11.5,16,11.5,1.8),rect(11.3,-7.6,1.4,4)]+([boog(12,-14.2,4.6,180,360),lijn(7.4,-14.4,7.4,-11.2),lijn(16.6,-14.4,16.6,-11.2)] if not open else [boog(19,-15,4.4,180,360),lijn(14.6,-15.2,14.6,-11.2),lijn(23.4,-15.2,23.4,-12)])
def slotopen(): return slot(1)
def sleuteltje(): return [ring(6,-10,4.8),lijn(10.8,-10,23.5,-10),lijn(22.5,-10,22.5,-5.4),lijn(18,-10,18,-6.4)]
def bak(): return [kaderrond(7.6,-20,8.8,3.4,.8),lijn(3.4,-16.4,20.6,-16.4),lijn(5.2,-16.2,6.6,-.6),lijn(18.8,-16.2,17.4,-.6),lijn(6.4,-.7,17.6,-.7),lijn(10,-13.2,10.4,-3.6),lijn(14,-13.2,13.6,-3.6)]
def pijl(r='>'):
    P={'>':(3,-10,21,-10,14,-16.6,14,-3.4,21,-10),'<':(21,-10,3,-10,10,-16.6,10,-3.4,3,-10),'^':(12,-1,12,-19,5.4,-12,18.6,-12,12,-19),'v':(12,-19,12,-1,5.4,-8,18.6,-8,12,-1),'\\':(4,-2,20,-18,10.6,-18,20,-8.6,20,-18),'/':(20,-2,4,-18,13.4,-18,4,-8.6,4,-18),'J':(20,-18,4,-2,13.4,-2,4,-11.4,4,-2),'L':(4,-18,20,-2,10.6,-2,20,-11.4,20,-2)}[r]
    a,b,c,d,e,f,g,h,i,j=P; return [lijn(a,b,c,d,1.6),lijn(e,f,i,j,1.6),lijn(g,h,i,j,1.6)]
def bochtpijl(l=0): v=[lijn(3,-15,13,-15),boog(13,-9,6,270,360),lijn(19,-9.2,19,-2),lijn(14.6,-6.4,19,-1.6),lijn(23.4,-6.4,19,-1.6)]; return spiegel(v) if l else v
def driehoek(r='>',n=1):
    q=[]
    for i in range(n):
        o=i*8; P={'>':((7,-17),(17,-10),(7,-3)),'<':((17,-17),(7,-10),(17,-3)),'^':((5,-5),(12,-15),(19,-5)),'v':((5,-15),(12,-5),(19,-15))}[r]; q.append(poly(*[(x+o,y) for x,y in P]))
    return q
def pauze(): return [rect(6.4,-18,2.4,16),rect(15.2,-18,2.4,16)]
def stop(): return [kaderrond(4,-18,16,16,1)]
def opnamepunt(): return [schijf(12,-10,7)]
def kring(): return [ring(12,-10,8.6)]
def boek(): return [lijn(12,-15.4,12,-.6)]+keten((12,-15.4),(8,-18),(1,-18),(1,-3),(8,-3),(12,-.6),(16,-3),(23,-3),(23,-18),(16,-18),(12,-15.4))
def album(): return [kaderrond(3,-20,18,20,1.5),lijn(7,-19.4,7,-.6)]+klein(gezicht,.5,8.2,-4.6)()
def verrekijker(): return [ring(6,-5,4.6),ring(18,-5,4.6),lijn(1.6,-6.6,5,-17.4),lijn(22.4,-6.6,19,-17.4),lijn(5,-18,9,-18),lijn(15,-18,19,-18),lijn(9.4,-18,10.4,-5),lijn(14.6,-18,13.6,-5),lijn(9.8,-10.6,14.2,-10.6)]
def printer(): return [kaderrond(1,-12,22,8.6,1.6),*keten((5.6,-12),(5.6,-19.4),(18.4,-19.4),(18.4,-12)),kaderrond(5.6,-6.4,12.8,6.4,.6)]
def sd(): return keten((4,-.7),(4,-19.3),(15,-19.3),(20,-14.6),(20,-.7),dicht=True)+[lijn(8,-16.6,8,-13),lijn(11,-16.6,11,-13),lijn(14,-16.6,14,-13)]
def klok(): return [ring(12,-10,9.2),lijn(12,-16,12,-10),lijn(12,-10,16.2,-7.6)]
def reisklok(): return klein(vliegtuig,.62,-1,-8)()+[ring(16.6,-6.6,6),lijn(16.6,-10.4,16.6,-6.6),lijn(16.6,-6.6,19.4,-5.2)]
def datum(): return [kaderrond(0,-19,17,13,1.2),ring(17.6,-6,5.6),lijn(17.6,-9.6,17.6,-6),lijn(17.6,-6,20.2,-4.6)]
def usb(): return [lijn(2.6,-10,21,-10),schijf(3,-10,2.2),poly((19.6,-12.6),(24,-10),(19.6,-7.4)),*keten((7,-10),(11,-15.6),(15,-15.6)),schijf(16.2,-15.6,1.7),*keten((10,-10),(14,-4.4),(17,-4.4)),Q.rect(16.6*K,-6.1*K,3.4*K,3.4*K)]
def tv(): return [kaderrond(1,-19,22,15,1.6),lijn(7,-.8,17,-.8),lijn(12,-4,12,-.8)]
def microfoon(): return [kaderrond(8.6,-20,6.8,12,3.4),boog(12,-10.4,6.6,0,180),lijn(12,-3.8,12,-.8),lijn(8,-.8,16,-.8)]
def noot(): return [ring(6.4,-3.4,3),lijn(9.4,-3.6,9.4,-19),*keten((9.4,-19),(15.6,-15.6),(15.6,-10.8))]
def filmcamera(): return [kaderrond(0,-11.5,16,11,2),ring(4.4,-15.8,3.5),ring(11.8,-15.8,3.5),*keten((16.4,-6),(23.2,-10.6),(23.2,-1.4),dicht=True)]
def stapel(f=None,n=2): return [kaderrond(0,-14,18-n,14,1.2)]+[z for i in range(1,n+1) for z in (lijn(3*i,-14-3*i,17-n+3*i,-14-3*i),lijn(17-n+3*i,-14-3*i,17-n+3*i,-3*i+(-1)))]+(klein(f,.52,(18-n)/2-6.3,-1.8)() if f else [])
def stapelt(s,n=2): return stapel(None,n)+tk(s,{1:12,2:11,3:8.6}.get(len(s),8),(18-n)/2,-3)
def stapelg(f):
    """reeks, groot: voor de tekens van de DRIVE-lijst. Daar is het vak 45 breed; de kleine stapel met ISO, DR of een filmrol erin was er niet te lezen. f: tekening of tekst"""
    return [kaderrond(0,-17,29,18,1.6),lijn(3.4,-20.6,32.4,-20.6),lijn(32.4,-20.6,32.4,-2.6)]+(tk(f,13.5 if len(f)>2 else 14.5,14.5,-3.2) if isinstance(f,str) else klein(f,.72,5.8,-.8)())
def dubbelbeeld(): return [kaderrond(0,-20,17,13,1.2),kaderrond(7,-13,17,13,1.2)]
def histogram(): return [*keten((1,-19.4),(1,-.7),(23.4,-.7)),*keten((3,-1),(6,-6),(8.6,-15),(11,-11),(13.6,-17),(17,-8),(22,-1.4))]
def info(): return [ring(12,-10,9.6),schijf(12,-14.8,1.2),rect(11.3,-11.8,1.4,8)]
def cadeau(): return [kaderrond(3,-9,18,9,.8),kaderrond(1.4,-13.4,21.2,4.6,.8),lijn(12,-13.4,12,-.6),ring(8.8,-16.4,2.8),ring(15.2,-16.4,2.8)]
def helder(): return zon()
def vakhelder(): return [kaderrond(0,-20,28,20,2)]+dal(klein(zon,.78,4.6,-2.6)(),0,0)
def diafragma(): return [ring(12,-10,9.6)]+[lijn(12+9.4*math.cos(a),-10+9.4*math.sin(a),12+4.6*math.cos(a+1.75),-10+4.6*math.sin(a+1.75)) for a in [i*math.pi/3 for i in range(6)]]
def ster(vol=0): 
    P=[(12+(10 if i%2==0 else 4.2)*math.sin(i*math.pi/5),-10-(10 if i%2==0 else 4.2)*math.cos(i*math.pi/5)) for i in range(10)]; return [poly(*P)] if vol else keten(*P,dicht=True)
def stervol(): return ster(1)
def panorama(): return [boog(13,18,30,250.5,289.5)]+[boog(13,-38,30,70.5,109.5)]+[lijn(3,-10.4,3,-9.6)] and keten((1,-17),(7,-15.4),(17,-15.4),(23,-17),(23,-3),(17,-4.6),(7,-4.6),(1,-3),dicht=True)+[lijn(8.4,-15.4,8.4,-4.6),lijn(15.6,-15.4,15.6,-4.6)]
def accu(n): return [kaderrond(3,-16,29,16,2,1.7),rect(.2,-10.8,2.4,5.8)]+[Q.rect((23.2-8*i)*K,-13*K,6.4*K,10*K) for i in range(n)]          # ruim gevuld: de optische zoeker zet dit teken op een kwart van de hoogte
def rooster(n=3,m=3): return [kaderrond(0,-20,28,20,1)]+[lijn(28*i/n,-20,28*i/n,0,1.1) for i in range(1,n)]+[lijn(0,-20+20*i/m,28,-20+20*i/m,1.1) for i in range(1,m)]
def meet(s): return [*[z for x,t in ((1,1),(27,-1)) for z in (lijn(x,-19.3,x,-.7),lijn(x,-19.3,x+4*t,-19.3),lijn(x,-.7,x+4*t,-.7))]]+({'m':[ring(14,-10,6.6),schijf(14,-10,2.4)],'s':[schijf(14,-10,3)],'g':[]}[s])
def schudden(): return [kaderrond(8,-16,9,12,2.4),boog(7,-10,5.4,125,235),boog(5,-10,6.4,130,230),boog(18,-10,5.4,-55,55),boog(20,-10,6.4,-50,50)]
def afweg(): return [rect(1.4,-18,2,11),schijf(2.4,-3.4,1.4)]+dal(klein(camera,.82,0,0)(),6,-1)
def thermometer(): return [rect(1.4,-18,2,11),schijf(2.4,-3.4,1.4),kaderrond(12.4,-20,5.2,13.4,2.6),ring(15,-4,3.6),lijn(15,-14,15,-5,1.6),lijn(20,-17,22.6,-17),lijn(20,-13,22.6,-13)]
def draadloos(): return [ring(9,-8,7.4),lijn(1.8,-8,16.2,-8,1.1),boog(3.6,-8,6.4,-42,42,1.1),boog(14.4,-8,6.4,138,222,1.1),*keten((13,-19),(20.6,-19),(23,-15.6),(23,-12)),lijn(16.4,-22.6+1,13,-19),lijn(16.4,-15.6,13,-19)]
def ev(): return [kaderrond(0,-20,28,20,2),lijn(5.6,-2.6,22.4,-17.4,1.2),rect(4,-15.2,7,1.4),rect(6.8,-18,1.4,7),rect(17,-5.6,7,1.4)]
def eigenwb2(): return [*keten((4,-18),(20,-18),(22.6,-7),(1.4,-7),dicht=True),lijn(1.4,-.8,8,-7),lijn(22.6,-.8,16,-7)]
def steeksleutel(): return sleutel()
def sleutelpunt(): return [boog(6,-15,4.6,20,290),lijn(9.4,-11.6,20,-2,1.6)]
def scherptevak(): return [kaderrond(0,-20,30,20,1.5),kaderrond(10,-14.5,10,9,.8),poly((5,-10),(7.6,-12.4),(7.6,-7.6)),poly((25,-10),(22.4,-12.4),(22.4,-7.6))]
def scherpstelvelden(): return [*hoeken(8,-15,8,10,3),poly((3,-10),(5.6,-12.2),(5.6,-7.8)),poly((21,-10),(18.4,-12.2),(18.4,-7.8)),poly((12,-20),(14.2,-17.4),(9.8,-17.4)),poly((12,0),(14.2,-2.6),(9.8,-2.6))]
def pixels(): return [*keten((15,-19.4),(1.6,-10),(15,-.6))]+[Q.rect(x*K,y*K,3*K,3*K) for x,y in ((17,-18),(17,-11.5),(17,-5),(21.4,-14.6),(21.4,-8.2))]
def verdelen(): return [lijn(12,-20,12,-11),lijn(8,-14.6,12,-10.6),lijn(16,-14.6,12,-10.6),*[kaderrond(x,-7,6.6,7,.8) for x in (0,8.7,17.4)]]
def golven(n=3): return [boog(-3,-10,7+4.6*i,-38,38) for i in range(n)]
def ir(): return [schijf(3,-10,2)]+[boog(3,-10,6+4.8*i,-42,42) for i in range(3)]
def spreek(): return [*keten((1,-19),(12,-19),(12,-10),(7,-10),(4,-6.4),(4,-10),(1,-10),dicht=True),boog(17,-7,6,-150,120),lijn(3.6,-15.8,9.4,-15.8,1.1),lijn(3.6,-13,9.4,-13,1.1)]
def sterretje(x,y,r=3.4): return [lijn(x-r*math.cos(a),y-r*math.sin(a),x+r*math.cos(a),y+r*math.sin(a),1.1) for a in (0,math.pi/4,math.pi/2,3*math.pi/4)]
def camerareset(): return dal(klein(camera,.8,0,0)(),0,-4)+sterretje(21,-4)
def formaat(): return keten((1,-.7),(1,-19.3),(10,-19.3),(14.6,-15),(14.6,-10))+[lijn(1,-.7,12,-.7)]+sterretje(20,-5)
def beeldvink(): return [kaderrond(0,-20,26,20,2)]+klein(vink,.62,5.6,-3.8)()
def fotofout(): return [kaderrond(0,-20,26,20,2)]+klein(vraag,.66,5,-3.4)()
def kwast(): return [lijn(4,-3,18,-17,1.6),*keten((14,-19),(21,-12)),*keten((1,-.8),(6,-5.4))]
def sensor(): return [kaderrond(0,-20,26,20,2)]+sterretje(9.5,-9,5)+sterretje(19,-14.4,2.6)+[schijf(18.4,-5,1)]
def lens(): return [ring(12,-10,9.6),ring(12,-10,5.4),boog(12,-10,3,180,270)]
def ringpijl(): return [boog(12,-13,10,20,160),boog(12,-9,10,20,160),lijn(2.6,-9.6,2.6,-5.6),lijn(21.4,-9.6,21.4,-5.6),poly((12,-20),(15.4,-15.6),(8.6,-15.6))]
def objring(): return [boog(12,-12,9.4,0,180),boog(12,-18,9.4,0,180),boog(12,-11.4,9.4,190,350),lijn(2.6,-14,2.6,-11),lijn(21.4,-14,21.4,-11)]
def pagina(): return [kaderrond(8,-20,16,20,1),lijn(0,-10,14,-10,1.6),lijn(10,-14,14,-10,1.6),lijn(10,-6,14,-10,1.6)]
def eigenstand(): return [kaderrond(11,-20,19,20,2),lijn(0,-10,8.6,-10,1.5),lijn(4.8,-13.8,8.6,-10,1.5),lijn(4.8,-6.2,8.6,-10,1.5)]+tk('C',17,20.5,-4)          # eigen instelling kiezen: pijl naar C
def verklein(): return [kaderrond(0,-20,25,18,1.8),kaderrond(14,-9,14,9,1.2),lijn(4.4,-16,10.6,-11,1.4),lijn(10.8,-15.4,10.8,-10.6,1.3),lijn(6.4,-10.8,11,-10.8,1.3)]
def omslaan(): return [kaderrond(0,-20,26,20,2),*keten((5,-4.6),(21,-4.6),(21,-15.6),dicht=True,d=1.2)]
def kaderleeg(): return [kaderrond(0,-20,26,20,1.5,1.9),kaderrond(4,-16,18,12,.6,1.3)]
def kaderf(f,s=.72,b=28): return lambda: [kaderrond(0,-20,b,20,2)]+klein(f,s,(b-24*s)/2,-10+10*s)()
def kadert(s,b=28,px=None):
    def g():
        p=px or {1:17,2:14.5,3:12.5,4:10.6}.get(len(s),9); v,w=letters(s,p); m=round(max(b*K,w+7*max(1,K))); return [Q.kaderrond(0,-round(20*K),m,round(20*K),2*K,1.3*D)]+schuif(v,(m-w)/2,-10*K+max(p*K,11)*.36)
    return g
def pilt(s): return lambda: Q.pil(s,max(30,Q.tekst(s,15.5,'R')[1]+16))[0]
def panty(): return []
def dia(): return stapel(speel_,2)
def speel_(): return [poly((7,-16),(18,-10),(7,-4))]
def speelkader(): return [kaderrond(0,-18,24,18,2.4),poly((9,-13.6),(17,-9),(9,-4.4))]
def loepmacro(): return [ring(9,-12,7.6),lijn(14.6,-6.6,22,-.6,1.8)]+klein(macro,.46,3.4,-7.6)()
def huisdier(): return hoeken()+[*keten((6,-15),(9,-12),(15,-12),(18,-15),(18,-7),(12,-3),(6,-7),dicht=True)]
def sneeuw(): return [ring(12,-15.4,3.6),ring(12,-6,5.6)]+[schijf(12,-7.6,.9),schijf(12,-4.4,.9)]
def helpen(f,g,s=.56): return lambda: klein(f,.62,-1,-8)()+klein(g,.62,10.4,0)()
def baan(): return [kaderrond(0,-17,34,14,1)]
def cameraachter(): return [kaderrond(0,-18,30,18,2),kaderrond(3,-15,17,12,.8,1.1),ring(25,-6.6,2.8,1.1),schijf(25,-13.4,1.3)]
def wbfijn(): return klein(sleutel,.74,0,-6)()+tk('WB',10.5,18,0)
def globe(): return draadloos()
def vakje(v=1,kl=0): return [kaderrond(2,-20,20,20,1.6)]+(klein(vink,.66,4.1,-3.6)() if v else [])
def filmrol(): return [kaderrond(1,-16.6,11,16,1.6),rect(4,-19.4,5,1.4),lijn(6.5,-19,6.5,-16.6),*keten((12,-13.6),(23.4,-13.6),(23.4,-3.6),(12,-3.6)),*[lijn(x,-11.2,x+1.6,-11.2,1.6) for x in (14.4,18.6)],*[lijn(x,-6,x+1.6,-6,1.6) for x in (14.4,18.6)]]
def lach(): return hoeken()+[ring(12,-10,6.4),boog(12,-10.4,3.2,20,160),schijf(9.6,-12,.9),schijf(14.4,-12,.9)]
def wiel(): return [ring(12,-6,6),lijn(12,-20,12,-14.4,1.5),lijn(9,-17,12,-13.8,1.5),lijn(15,-17,12,-13.8,1.5)]
def _golf(x,n=2): return [boog(x,-10,5+4.4*i,-42,42) for i in range(n)]
def knoptoon(): return [ring(6,-10,5.6),schijf(6,-10,2)]+_golf(10)
def kruistoon(): return [poly((6,-17.5),(8.6,-14.4),(3.4,-14.4)),poly((6,-2.5),(8.6,-5.6),(3.4,-5.6)),poly((-1.5,-10),(1.6,-12.6),(1.6,-7.4)),poly((13.5,-10),(10.4,-12.6),(10.4,-7.4))]+_golf(12)
def punttoon(): return [schijf(6,-10,3.6)]+_golf(8)
def streepkader(): return [z for i in range(4) for z in (lijn(2+6*i,-19,4.6+6*i,-19),lijn(2+6*i,-1,4.6+6*i,-1))]+[z for i in range(3) for z in (lijn(.8,-16.4+5.4*i,.8,-13.4+5.4*i),lijn(24.2,-16.4+5.4*i,24.2,-13.4+5.4*i))]
