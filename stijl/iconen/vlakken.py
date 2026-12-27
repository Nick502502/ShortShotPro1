"""Beelden die geen icoon zijn: schalen, kruisen, hulplijnen, keuzevakjes, kaders. Plaatsen van strepen en getallen volgen uit het stockbeeld (de wijzer van de firmware moet kloppen), de tekening is van ons."""
import os,sys,math; W=os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))+'/'; sys.path[:0]=[W+'stijl/iconen',W+'stijl/py',W+'stijl/ref']
import kunst as Q; from kunst import *; from beknopt import Gv
OR=(14/15,10/15,4/15); PAN=1/15; BAR=.24; LN=6/15; V={}
def zet_(n,groep,wat,w,h,s,*lagen):
    """lagen: (vormen, (r,g,b,a)); bij soort 1 is (0,0,0,1) de kleur van de firmware, (1,0,0,1) haar rand en (0,0,0,a) een donker vlak"""
    g=Gv(w,h)
    for v,k in lagen: g.vormen(v,g.kleur(*k))
    V[n]=((g,w,h,s),(groep,wat))
VOOR,RAND,VL=(0,0,0,1),(1,0,0,1),(0,0,0,.6); WIT=(.93,.93,.93,1)
def r_(v): return [(schuif(v,1,1),RAND),(v,VOOR)]
def mid(s,px,cx,y,g='R'): v,b=Q.letters(s,px,gew=g); return schuif(v,cx-b/2,y)
# verticale schaal van de belichtingscorrectie in INFO DISPLAY: 0 op y=144, 1 EV = 60,4 px
# INFO DISPLAY tekent dit beeld op 75 x 81 %: een streep smaller dan 1,35 (staand) of 1,25 (liggend) kan tussen twee beeldpunten wegvallen. Zo verdwenen eerst de lijn zelf en de staande
# streep van het plusteken (+2 werd -2, gezien in de emulator). Plus en min zijn daarom eigen strepen.
def evlabel(t,x,y,px):
    """getal met eigen plus of min; y = midden"""
    v=[]; n=t.lstrip('+−')
    if t!=n: v=[rect(x,y-.85,7.4,1.7)]+([rect(x+2.8,y-4.4,1.8,8.8)] if t[0]=='+' else [])
    return v+Q.letters(n,px,x+(8.6 if t!=n else 0),y+px*.36,'R')[0]
def evschaal():
    v=[rect(4,23,1.8,243)]
    for i in range(-6,7): y=144.5+20.14*i; v.append(rect(0,y-.8,9.8,1.6) if i%3==0 else rect(2,y-.7,5.8,1.4))
    for i,t in enumerate(('+2','+1','0','−1','−2')): v+=evlabel(t,13 if t!='0' else 21.6,23.7+60.4*i,16)
    return v
zet_(0x629,'schaal','belichtingscorrectie -2 tot +2 (INFO)',40,288,1,*r_(evschaal()))
def evschaal3():
    v=[rect(3.4,23.2,1.2,242.6)]
    for i in range(-9,10): y=144.5+13.48*i; v.append(rect(1,y-.6,7,1.2) if i%3==0 else rect(2.4,y-.5,3.6,1))
    for i,t in enumerate(('+3','+2','+1','0','−1','−2','−3')): v+=Q.letters(t,12.5,11,23.2+40.4*i+4.5,'R')[0]
    return v
# afstandsschaal bij scherpstellen: getallen staan waar de firmware ze heeft
def afstand(L): return [k for s,x in L for k in (oneindig(x) if s=='∞' else mid(s,17,x,33))]+[rect(1,38.4,540,1)]
def oneindig(x): return [ring(x-4.2,27,3.6,1.4),ring(x+4.2,27,3.6,1.4)]
# soort 2 (eigen kleur): de firmware tekent deze getallen zwart op haar blauwe balk; op ons donkere vlak moeten ze wit zijn (gezien in de voorproef)
zet_(0x634,'schaal','afstand in meter',560,48,2,(afstand([('0.1',12.5),('0.5',65),('1.0',151),('1.5',231),('2.0',312),('3.0',395),('5.0',461),('10',510),('∞',540)])+mid('m',12.5,552.4,37),WIT))
zet_(0x632,'schaal','afstand in voet',560,48,2,(afstand([('4"',9),('2',83),('3',134),('5',234),('7',329),('10',396),('15',451),('30',505),('∞',540)])+mid('ft',12.5,552.4,37),WIT))
zet_(0x49c,'schaal','balk achter de afstandsschaal',560,48,1,([rect(0,11,560,32)],VL))
zet_(0x4a5,'vlak','balk onderaan (reeds halfdoorzichtig)',540,48,1,([rect(0,0,540,48)],VL))
def ev144():
    v=[rect(26.4,24-.6,1.2,96+1.2)]+[rect(19.5,72+8*i-.6,7,1.2) if i%3==0 else rect(23.4,72+8*i-.5,3.1,1) for i in range(-6,7)]
    for i,t in enumerate(('+2','+1','0','−1','−2')): b=Q.letters(t,11.5,gew='R')[1]; v+=Q.letters(t,11.5,17-b,24+24*i+4.1,'R')[0]
    return v
zet_(0x496,'schaal','belichtingscorrectie, kleine schaal (zoeker en CUSTOM)',40,144,1,([rect(0,0,40,144)],VL),(ev144(),VOOR))
zet_(0x62a,'schaal','belichtingscorrectie, kleine schaal zonder vlak',40,144,1,*r_(ev144()))
for n in (0x521,0x687): zet_(n,'schaal','wijzer op de schaal',40,48,1,*r_([rect(28.6,21.6,9,4.6)]))
# zoekervlakken: AF-C-kader, middenkruis, hulplijnen, kruis bij panorama
L=22
def hk(x,y,X,Y,l=22,d=1.3): return [k for a,b,s,t in ((x,y,1,1),(X,y,-1,1),(x,Y,1,-1),(X,Y,-1,-1)) for k in (rect(min(a,a+s*l),b if t>0 else b-d,l,d),rect(a if s>0 else a-d,min(b,b+t*l),d,l))]
zet_(0x3a8,'zoekervlak','kader van het scherpstelgebied',340,240,1,(hk(2,14,338,240-.1),VOOR)); zet_(0x3a7,'zoekervlak','middenkruis (AF-C)',340,240,1,(lijn(170,87,170,167,1.3)and[rect(169.4,87,1.2,30),rect(169.4,137,1.2,30),rect(130,126.4,30,1.2),rect(180,126.4,30,1.2)],VOOR))
zet_(0x2a0,'zoekervlak','hulplijn liggend',20,24,1,([rect(0,1.4,20,1.2)],VOOR)); zet_(0x2a1,'zoekervlak','hulplijn staand',20,24,1,([rect(9.4,0,1.2,24)],VOOR))
for n in (0x808,): zet_(n,'zoekervlak','kruis',40,48,1,*r_([rect(19.4,6,1.2,36),rect(2,23.4,36,1.2)]))
for n,(w,h,(a,b,c,d),(x,y,X,Y)) in {0x17f:(120,24,(0,0,120,24),(1,1,118,22)),0x180:(120,24,(0,0,120,24),(31,1,58,22)),0x181:(360,96,(0,14,360,68),(2,16,356,64)),0x182:(360,96,(0,14,360,68),(95,16,170,64))}.items():
    zet_(n,'zoekervlak','panorama: opnamevak',w,h,2,([rect(a,b,c,d)],(0,0,0,.6)),([kaderrond(x+.4,y+.4,X-.8,Y-.8,1,1.3)],WIT))
# keuzevakjes en kaders in weergave
def vinkje(x,y): return [lijn(x+8,y+20,x+17,y+29,1.8),lijn(x+16.4,y+29,x+32,y+11,1.8)]
for n,aan in ((0xe,1),(0xf,1),(0x12,1),(0x16,1),(0x17,1),(0x14,1)): zet_(n,'keuzevak','gekozen',60,48,2,([rect(11,4,40,40)],(0,0,0,.55)),([kaderrond(11,4,40,40,3,1.3)]+vinkje(11,4),WIT))
for n in (0x10,0x11,0x13,0x18,0x19,0x1a): zet_(n,'keuzevak','gekozen, onder de cursor',60,48,2,([rect(11,4,40,40)],(BAR,BAR,BAR,1)),([rect(11,41,40,3)],(*OR,1)),([kaderrond(11,4,40,40,3,1.3)]+vinkje(11,4),WIT))
for n in (0x312,0x313,0x314): zet_(n,'vlak','onderrand van een keuzestrook (recht in plaats van rond)',20,24,1,([rect(0,0,20,16)],VOOR))
zet_(0x87,'vlak','vlak achter de standletter (V4.2 doet dit al in STANDARD)',80,48,2,([rect(0,0,80,48)],(0,0,0,.6)))
# sterren: de firmware tekent 'geen favoriet' met hetzelfde beeld in donkergrijs (77,77,77 op 60 %) en zonder vlak: onleesbaar op een lichte lucht. Daarom in het beeld zelf een donker
# vlak en een lichte omtrek met eigen kleur; enkel de vulling volgt de kleur van de firmware (wit = gegeven, donker = leeg).
def sterv(cx,cy,r,k=.42): return poly(*[(cx+(r if i%2==0 else r*k)*math.sin(i*math.pi/5),cy-(r if i%2==0 else r*k)*math.cos(i*math.pi/5)) for i in range(10)])
def sterrand(cx,cy,r,q): a,b=sterv(cx,cy,r)[0],sterv(cx,cy,q)[0]; return [[a,[(z,m,y) for y,m,z in b[::-1]]]]
for n,w,cx in ((0x7e9,40,20),(0x7e8,60,30)): zet_(n,'weergave','favoriet (vulling: kleur van de firmware)' if n==0x7e9 else 'favoriet, breed vak',w,48,1,([rect(0,5,w,38)],(0,0,0,.7)),(sterrand(cx,25,15.5,12.4),(.8,.8,.8,1)),([sterv(cx,25,12.4)],VOOR))
for n in (0xc2,0xc6,0xd1,0x12b): zet_(n,'vlak','gekozen dag bij zoeken op datum',20,48,2,([rect(0,0,20,48)],(BAR,BAR,BAR,1)),([rect(0,45,20,3)],(*OR,1)))
# staande schuif bij uitsnijden en vergroten: dunne omtrek, zelfde buitenmaat; het donkere midden (0x846, 0x847, 0x84a) en het blokje (0x84c) blijven
D_=1.4; zet_(0x843,'schaal','schuif, bovenkant',40,24,1,([rect(6,10,28,D_),rect(6,10,D_,14),rect(34-D_,10,D_,14)],VOOR)); zet_(0x841,'schaal','schuif, zijkanten',40,24,1,([rect(6,0,D_,24),rect(34-D_,0,D_,24)],VOOR)); zet_(0x83e,'schaal','schuif, onderkant',40,24,1,([rect(6,0,D_,14),rect(34-D_,0,D_,14),rect(6,14-D_,28,D_)],VOOR))
# waarden over een foto (weergave): V4.1 haalde het zwarte vak van stock weg; op een lichte lucht bleef daar 2 op 1 over (gemeten met proef/zichtbaar.py). Terug een donker, doorschijnend vlak,
# zoals achter de schaal in STANDARD. INFO gebruikt een deel van deze beelden ook, maar daar zet de firmware de livelaag uit (0xfff27000 bit 0): de donkere rand ligt op zwart, geen beeldpunt anders. De plaat van stock volstaat bij weergave niet (gemeten: 1,8 op 1).
def waarde(n,t,w,px,y,rechts=0):
    """letters met een donkere rand van ruim 1 punt in plaats van een donker vakje: zo staan L, 4:3 en DR er net zo bij als de tekst ernaast (F, het nummer, de datum), en blijven ze leesbaar over een lichte foto"""
    from strook import rand; v,b=Q.tekst(t,px,mx=w-4); g=Gv(w,48); g.vormen(schuif(v,w-3-b if rechts else (w-b)/2,y),g.kleur(*VOOR)); V[n]=(rand((g,w,48,1),1.3),('weergave','waarde over een foto: '+t))
for n,t in {0x255:'1:1',0x256:'16:9',0x25a:'3:2',0x25c:'4:3'}.items(): waarde(n,t,60,24,32.5)
for n,t in {0x31c:'DR 100',0x31d:'DR 1600',0x31e:'DR 200',0x31f:'DR 400',0x320:'DR 800'}.items(): waarde(n,t,80,20,31,1)
for n,t in {0x702:'Auto',0x706:'L',0x70a:'M',0x712:'RAW',0x714:'S'}.items(): waarde(n,t,60,26,33)
# randen en vulling van vensters: vlak donker met een dunne lijn, rechte hoeken. (vulling x,y,b,h; lijnen: l links, r rechts, t boven, b onder)
def tegel(n,wat,b,h,x,y,w,v,lijnen='',kl=PAN):
    L=[]
    for c in lijnen: L.append({'l':rect(x,y,1,v),'r':rect(x+w-1,y,1,v),'t':rect(x,y,w,1),'b':rect(x,y+v-1,w,1)}[c])
    zet_(n,'vlak',wat,b,h,2,([rect(x,y,w,v)],(kl,kl,kl,1)),*([(L,(LN,LN,LN,1))] if L else []))
for n,a in {0x119:(0,0,20,24,'lt'),0x116:(0,0,20,24,'l'),0x10e:(0,0,20,24,'lb'),0x117:(0,0,20,24,'t'),0x114:(0,0,20,24,'b')}.items(): tegel(n,'rand van een groot venster',20,24,*a)
for n,a in {0x124:(4,10,16,14,'lt'),0x122:(4,0,16,14,'lb'),0x11a:(0,10,20,14,'t'),0x10f:(0,0,20,14,'b'),0x123:(4,0,16,24,'l')}.items(): tegel(n,'rand van een keuzelijst',20,24,*a)
tegel(0xd6,'rij van een keuzelijst',20,48,0,0,20,48)
# kaders van vensters: kleur van de firmware (soort 1), want in andere vensters vult zij het midden met diezelfde kleur. In bevestigingsvensters maakt hook_kleur ze donker.
for n in (0x5ae,0x5af,0x5b1): zet_(n,'vlak','onderrand van een venster (recht in plaats van rond)',20,24,1,([rect(0,0,20,20)],VOOR))
for n in (0x5b3,0x5b4,0x5b6): zet_(n,'vlak','bovenrand van een venster (recht in plaats van rond)',20,24,1,([rect(0,4,20,20)],VOOR))
for n in (0xf0,0xf6,0xf7,0xf8): zet_(n,'vlak','gekozen rij in een bevestigingsvenster',20,48,2,([rect(0,0,20,48)],(BAR,BAR,BAR,1)))
for i in range(6):          # gekozen vak bij datum en tijd: links, midden, rechts; zes keer, een per achtergrondkleur van het menu
    for j,(x,w) in enumerate(((10,10),(0,20),(0,10))): zet_(0x5e+3*i+j,'vlak','gekozen vak bij datum en tijd',20,72,2,([rect(x,0,w,72)],(BAR,BAR,BAR,1)),([rect(x,69,w,3)],(*OR,1)))
if __name__=='__main__': print(len(V),'vlakken')
