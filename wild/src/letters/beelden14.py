"""beelden14.py: tekent alle nieuwe letterbeelden in Lato Regular -> module/beelden.json. Sleutel = nummer | variant (0x8000 STANDARD/CUSTOM, 0xc000 enkel CUSTOM) uit de keuzelijst XUI1.
Vorm wijzigen = hier px, basislijn of tekst wijzigen, daarna ./maak.sh. Basislijn van de strook: 36 in een beeld van 48 hoog (y = 432 -> 468)."""
import sys; sys.path.insert(0,sys.path[0])
import json,base64; from glief import *; import glief
KN,LIVE=0xc000,0x8000; K={}; GROOT,KLEIN,BASIS=38,21,36
Q32=lambda v: round(v*32)/32
def zet_(n,g): assert n not in K,hex(n); K[n]=g
# rand rond wat los op het livebeeld staat (bovenaan in CUSTOM, teller, correctie, batterij): dun en zacht, zodat de letters open blijven. Gekozen op zicht uit drie (varianten.png)
import os
LOS={'A':[(1.0,.55)],'B':[(1.7,.25),(.8,.5)],'C':[(1.0,.8)]}[os.environ.get('RANDVAR','B')]; RUIM=float(os.environ.get('RUIM','1.0')); WPX=float(os.environ.get('WPX','21'))
def vast(t,px,basis,b,h,x=1,tol=.16,dik=1.0):          # links op x in een beeld van b x h
    V,w=letters(t,px,x,basis,GEW,tol=tol); assert x+w<=b+2.5,(t,x+w,b); return gv(V,b,h,dik) if not isinstance(dik,list) else zacht(V,b,h,dik)
def rechts(t,px,basis,b,h,mx=None):
    V,w=letters(t,px,0,basis,GEW,tol=.16); 
    if mx and w>mx: V,w=letters(t,px,0,basis,GEW,sx=mx/w,tol=.16)
    return gv(schuif(V,Q32(b-1.5-w),0),b,h)
def mid(t,px,basis,b,h): V,w=letters(t,px,0,basis,GEW,tol=.16); return gv(schuif(V,Q32((b-w)/2),0),b,h)
# cijfers van de strook: 0-9, punt tijd, punt diafragma, seconden, F (STANDARD en CUSTOM)
CIJ=[0x694,0x695,0x696,0x697,0x698,0x699,0x69b,0x69f,0x6b0,0x6b1,0x287,0x2a3,0x2a7,0x2a9]
for n,t in zip(CIJ,[*'0123456789','.','.','"','F']): zet_(n,vast(t,GROOT,BASIS,28,48))
for n,t in zip((0x2aa,0x2ab,0x2af,0x5ca),'AMPS'): zet_(n,mid(t,34,BASIS,60,48)); zet_(n|KN,mid(t,32,BASIS,60,48))
zet_(0x4a7,vast('BULB',GROOT-4,BASIS,100,48)); zet_(0x4aa,vast('----',GROOT,BASIS,100,48))
zet_(0x7f1,gv(letters('F',GROOT,1,BASIS,GEW,tol=.16)[0]+[rect(27+13*i,BASIS-13,9,2.6) for i in range(3)],80,48))
# ISO in STANDARD: woord boven, getal eronder, rechts tegen dezelfde lijn als vroeger
from gvffkunst import ISOS,ISOA,ISOB
def tweer(a,b_,w,px2=23.5,mx=None):
    A,wa=letters(a,13,0,18,GEW,tol=.16); B,wb=letters(b_,px2,0,39,GEW,tol=.16)
    if wb>w-3: B,wb=letters(b_,px2,0,39,GEW,sx=(w-3)/wb,tol=.16)
    m=max(wa,wb); return gv(schuif(A,Q32(w-1.5-m/2-wa/2),0)+schuif(B,Q32(w-1.5-m/2-wb/2),0),w,48)
for n,s in ISOS.items(): zet_(n|LIVE,tweer('ISO',s,60))
for n,s in ISOA.items(): zet_(n|LIVE,tweer('Auto',s,60))
for n,s in ISOB.items(): zet_(n|LIVE,tweer('ISO Auto',s,80))
# CUSTOM: losse delen
zet_(676|KN,vast('f/',GROOT,BASIS,40,48)); W_ISO=0
zet_(0x7f1|KN,gv([schijf(8,BASIS-9.5,2.3)],16,48))          # punt tussen de waarden
vrij=sorted([*ISOS,*ISOA,*ISOB]); X={}
def nieuw(naam,g): X[naam]=vrij.pop(0); zet_(X[naam]|KN,g)
# acht beelden die STANDARD en CUSTOM delen, op ISO-nummers die het opnamescherm nooit vraagt (ze staan niet in ISO[] van onderbalk.rs): 100, 12800, 25600, 64 en vier van AUTO
for naam,n,t,b in (('STREEP',0x4ca,'--',34),('AUTO',0x4d2,'Auto',84),('ISO',0x4f7,'ISO',76),('EEN',0x4f9,'1/',40),('PLUS',0x4fb,'+',28),('MIN',0x4fe,'\u2212',28)):
    X[naam]=n; del K[n|LIVE]; zet_(n|LIVE,vast(t,GROOT,BASIS,b,48)); vrij.remove(n)
for n in (0x4df,0x4ed): vrij.remove(n)
X['SCHAAL']=vrij.pop(0); X['WIJZER']=vrij.pop(0)          # verwijzingen, zie plaats14.py
# kleine cijfers en tekens: teller, belichtingscorrectie
for i,n in enumerate([0x6a0,0x6a1,0x6a2,0x6a3,0x6a5,0x6a6,0x6a7,0x6a9,0x6aa,0x6ab]): zet_(n|KN,vast(str(i),KLEIN,27,20,36,x=2,dik=LOS))
for n,t in ((678,'EV'),(680,'.'),(773,'+'),(818,'−')): zet_(n|KN,vast(t,KLEIN,27,28 if t=='EV' else 16,36,x=2,dik=LOS))
# woorden boven: beeld van 48 hoog, basislijn 21; links beginnend, breedte van het beeld = breedte van het woord (de code leest ze met breedte())
def w(t):
    V=[]; p=2.5
    for c in t: v,b=letters(c,WPX,Q32(p),21,GEW,tol=.2); V+=v; p+=b+RUIM
    return zacht(V,round(p-RUIM+3),32,LOS)
KFILM=['Provia','Astia',None,'Velvia',None,'Sepia','Classic Chrome','Mono','Mono+R','Mono+Ye','Mono+G','Pro Neg. Std','Pro Neg. Hi']; NR=[0x25b,0x2a2,0x2a4,0x2a5,0x2a6,0x2a8,0x305,0x332,0x371,0x578,0x5c5,0x5d1,0x5d2,0x5d4,0x5d5,0x5d6,0x5fc,0x6fc,0x6fe,0x701,0x709,0x7f4,0x7fe,0x7ff,0x800,0x801,0x802,0x65b,0x65d,0x65e,0x660,0x661,0x670,*range(0x40d,0x41a),0x42c,0x3c0]
I=dict(KWAL=8,MAAT=13,FILM=24,WB=37)
def woorden(d,L):
    for i,t in enumerate(L):
        if t: zet_(NR[I[d]+i]|KN,w(t))
woorden('KWAL',['Fine','Normal','Fine+RAW','Normal+RAW','RAW']); woorden('MAAT',[a+' '+b for a in 'LMS' for b in ('3:2','16:9','1:1')]+['L 4:3','L XPan']); woorden('FILM',KFILM)
woorden('WB',['AWB','Daylight','Shade','Fluor. 1','Fluor. 2','Fluor. 3','Incand.','Underw.','Custom','Custom 2','Kelvin'])
for n,t in zip((0x718,0x7a6,0x7ab,0x7bf,0x7c4,0x7c9,0x4f5,0x658,0x6d7),('Classic Neg.','Nostalgic Neg.','Eterna','Bleach Bypass','Reala Ace','Acros','Acros+Ye','Acros+R','Acros+G')): zet_(n|KN,w(t))
for n,t in ((0x4a2,'DR100'),(0x4a3,'DR200'),(0x4a4,'DR400')): zet_(n|KN,w(t))
zet_(0x322|KN,vast('AE-L',16,38,60,48,x=4))
# ---------- batterij : afgeronde omtrek, een doorlopende vulling, pooltje rechts. De camera kent vier standen: vol, minder, bijna leeg, leeg; dus vier vullingen
from kunst import _rr
VUL={3:1.0,2:.55,1:.2,0:0}
def bat(x,cy,i,b=29,h=15,d=1.5,r=4.2):
    y=cy-h/2; t=d+1.5*d/1.5; V=[kaderrond(x,y,b,h,r,d),[_rr(x+b+.8*d,cy-h*.17,1.3*d,h*.34,.6*d)]]
    if VUL[i]: w=(b-2*t)*VUL[i]; hh=h-2*t; V.append([_rr(x+t,y+t,w,hh,min(r-t*.75,w/2-.05,hh/2-.05))])
    return V
def rek(V,sx,sy): f=lambda q: q and (q[0]*sx,q[1]*sy); return [[[tuple(f(q) for q in z) for z in c] for c in k] for k in V]
def bvlak(V,b,h,plaat,schaduw=True):          # zoals de oude beelden buiten het livebeeld: plaat in de tweede kleur, schaduw in de randkleur van de camera
    g=Gv(b,h)
    if plaat: g.vormen([rect(0,0,b,h)],g.kleur(255,255,255))
    if schaduw: g.vormen(schuif(V,1,1),g.kleur(255,0,0))
    g.vormen(V,g.kleur(0,0,0)); return g
for n,i,w in ((0x499,3,40),(0x498,2,40),(0x497,1,60)):
    o=w-40          # de camera zet het beeld van bijna leeg 20 punten naar links en het is 20 breder
    zet_(n|LIVE,gv(bat(5.5+o,24.5,i),w,48)); zet_(n,bvlak(bat(4+o,24.5,i),w,48,True)); zet_(n|KN,zacht(bat(8,29.5,i,28,14),40,48,LOS))
    zet_(n|0x4000,bvlak(rek(bat(3,9.5,i,30,14,1.8),w/40,48/19),w,48,True,False))          # optische zoeker: de camera drukt dit vak samen tot 40 x 19
for n,i,w,x in ((0x295,3,60,6),(0x294,2,60,6),(0x293,1,80,16)): zet_(n,bvlak(bat(x,24,i,42,22,2,6),w,48,False))          # INFO en PLAY
for n,i in ((0x298,3),(0x297,2),(0x296,1)): zet_(n,bvlak(bat(9,48,i,94,52,3.6,13),120,96,True))
zet_(0x2ac,bvlak(bat(13,48,0,126,70,4.2,17),160,96,True))          # leeg, knippert midden in beeld
for n,i in ((0x62d,3),(0x62c,2),(0x62b,1),(0x62e,0)): zet_(n,bvlak(bat(3,12,i,30,14,1.6),40,24,True,False))
