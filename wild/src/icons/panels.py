"""vlak2.py: vensterdelen, balken, kaders, schalen en schuiven in onze vlakke stijl. auto(n): enkel plaats en maat van de vlakken worden gemeten; vorm = rechthoeken, kleuren = de onze
(paneel .067, balk .24, lijn .4, wit .93, accent oranje). met de hand: alles met een eigen vorm."""
import sys, math; sys.path.insert(0,sys.path[0])
from basis import *
sys.path[:0]=[ST+'iconen',ST+'py',ST+'ref']
import kunst as Q; from kunst import *; from beknopt import Gv; from gvf import teken, parse
s_,_=sec2()
OR=(14/15,10/15,4/15,1); PAN=(1/15,1/15,1/15,1); BAR=(.24,.24,.24,1); LN=(.4,.4,.4,1); WIT=(.93,.93,.93,1); GR=(.7,.7,.7,1); ZW=(0,0,0,1)
VOOR,ACHTER,RAND,VL=(0,0,0,1),(1,1,1,1),(1,0,0,1),(0,0,0,.6); V={}
def zet_(n,wat,*lagen,groep='vlak',soort=None):
    w,h,s,_=rij(s_,n); g=Gv(w,h)
    for v,k in lagen: g.vormen(v,g.kleur(*k))
    V[n]=(g,w,h,soort or s,groep,wat)
def klasse2(r,g,b,a):
    if a<80: return None
    r,g,b=r/255,g/255,b/255; m,l=max(r,g,b),(r+g+b)/3
    if m-min(r,g,b)>.2 and m>.3: return 'BAR'
    if a<235: return 'T' if l<.35 else 'WIT'
    return 'ZW' if l<.045 else 'PAN' if l<.15 else 'BAR' if l<.33 else 'LN' if l<.58 else 'GR' if l<.8 else 'WIT'
def klasse1(r,g,b,a):
    if a<100: return None
    if max(r,g,b)<60: return 'VL' if a<235 else None
    return min((abs(r-u)+abs(g-v)+abs(b-w),k) for k,(u,v,w) in dict(VOOR=(0,255,255),ACHTER=(255,0,255),RAND=(255,255,0)).items())[1]
def klasse1v(r,g,b,a):
    q=klasse1(r,g,b,a); return q if q in(None,'VL') or min(abs(r-u)+abs(g-v)+abs(b-w) for u,v,w in((0,255,255),(255,0,255),(255,255,0)))<60 else 'BAR' if max(r,g,b)-min(r,g,b)>30 else klasse2(r,g,b,a)
def klasse_t(r,g,b,a):
    q=klasse2(r,g,b,a); return q if q in(None,'ZW','PAN') else 'BAR'
# auto(n): see ../../windows.py
def r_(v): return [(schuif(v,1,1),RAND),(v,VOOR)]
def mid(s,px,cx,y,g='R'): v,b=Q.letters(s,px,gew=g); return schuif(v,cx-b/2,y)
def zr(v,x,y): return schuif(v,x,y)
def hoeken_(x,y,X,Y,l,d): return [k for a,b,s,t in ((x,y,1,1),(X,y,-1,1),(x,Y,1,-1),(X,Y,-1,-1)) for k in (rect(min(a,a+s*l),b if t>0 else b-d,l,d),rect(a if s>0 else a-d,min(b,b+t*l),d,l))]
def raam(x,y,w,h,d): return [rect(x,y,w,d),rect(x,y+h-d,w,d),rect(x,y+d,d,h-2*d),rect(x+w-d,y+d,d,h-2*d)]
def half(cx,cy,r,links):
    a=[(cx+(-1 if links else 1)*r*math.sin(math.pi*i/14),cy-r*math.cos(math.pi*i/14)) for i in range(15)]; return [poly(*a)]
def nog_(*n): return [k for k in n if k in NOG]
def hand():
    for n in NOG_VLAK:
        w,h,s,_=rij(s_,n)
        if n in(0,1): x=5 if n else 14; t=1 if n else -1; zet_(n,'pijl opzij',([lijn(x,17,x+t*7,24,2),lijn(x+t*7,24,x,31,2)],GR))
        elif n==0x15: zet_(n,'gekozen',(raam(11,5,38,38,2),OR),([lijn(20,24,28,32,3),lijn(27.6,32,42,14,3)],WIT))
        elif n in(0x1b,0x2d): 
            a,b=((.3,.5,1),(.95,.85,.3)) if n==0x1b else ((.95,.35,.3),(.3,.85,.9)); zet_(n,'kleurschaal witbalans',*[([rect(6,12*i,4,12)],(*[p+(q-p)*i/11 for p,q in zip(a,b)],1)) for i in range(12)])
        elif 0x1c<=n<=0x2a: zet_(n,'keuzekader',(raam(1,1,58,46,2),LN if n in(0x1c,0x20,0x24) else OR))
        elif n in(0x2b,0x2c): zet_(n,'min' if n==0x2b else 'plus',([rect(8,12,24,24)],BAR),([rect(13,23,14,2)]+([rect(19,17,2,14)] if n==0x2c else []),WIT))
        elif 0x2e<=n<=0x3f:
            d='rechts' if n<0x34 else 'beide' if n<0x3a else 'links'; x,b={'rechts':(9,11),'beide':(0,20),'links':(0,11)}[d]
            zet_(n,'verbinding tussen tabbladen',([rect(x,4,b,40)],BAR),((half(20,24,6,1) if d!='links' else [])+(half(0,24,6,0) if d!='rechts' else []),WIT))
        elif 0x40<=n<=0x4b: zet_(n,'pijl op' if n<0x46 else 'pijl neer',([poly((14,18),(20,8),(26,18)) if n<0x46 else poly((14,8),(26,8),(20,18))],OR))
        elif n in(0x98,0x99,0x9a,0x9b): 
            q={0x98:((2,46),(2,22),(26,46)),0x99:((2,2),(26,2),(2,26)),0x9a:((38,46),(14,46),(38,22)),0x9b:((14,2),(38,2),(38,26))}[n]; zet_(n,'gevouwen hoek',([poly(*q)],WIT))
        elif n==0x17b: zet_(n,'instelwiel',([schijf(300,240,250)],PAN),([boog(300,240,250,110,250,2)],LN)) if 0 else zet_(n,'instelwiel',([poly(*[(180,0),(180,480)]+[(20+160*(1-math.cos(math.asin((y-240)/240))),y) for y in range(480,-1,-24)])],PAN),([lijn(20+160*(1-math.cos(math.asin((y-240)/240))),y,20+160*(1-math.cos(math.asin((y-216)/240))),y+24,2) for y in range(24,456,24)],LN))
        elif n in(0x24e,0x24f): k=(.95,.2,.2,1) if n==0x24e else (.95,.85,.3,1); zet_(n,'waterpas',([ring(60,48,37,1.6)],k if n==0x24e else WIT),([boog(60,48,45,140,220,3),boog(60,48,45,-40,40,3),rect(47,47.2,26,1.6),rect(59.2,35,1.6,26)],k))
        elif n==0x250: zet_(n,'waterpas groot',([boog(80,72,38,145,215,1.6),boog(80,72,38,-35,35,1.6),rect(67,71.3,26,1.4),rect(79.3,59,1.4,26),rect(2,71.3,38,1.4),rect(120,71.3,38,1.4)],WIT),([boog(80,72,77,137,223,2),boog(80,72,77,-43,43,2)],(.95,.85,.3,1)))
        elif n==0x2bd: zet_(n,'pijl neer',*r_([poly((13,6),(27,6),(20,18))]))
        elif n==0x820: zet_(n,'pijl op',*r_([poly((20,5),(27,17),(13,17))]))
        elif n in(0x2e8,0x2ea): zet_(n,'pijltje',([poly((16,3),(24,3),(20,10)) if n==0x2e8 else poly((20,13),(24,20),(16,20))],VOOR))
        elif n in(0x2e3,0x2e4): o=n==0x2e3; w1=9; zet_(n,'lijn naar een vlak',([rect(18,0 if o else 10,4,14),poly((18,10),(22,10),(28,24),(12,24)) if o else poly((12,0),(28,0),(22,14),(18,14))],VOOR))
        elif n in(0x2e5,0x2e6,0x2e7): zet_(n,'halve punt',((half(20,24,6,1) if n<0x2e7 else [])+(half(0,24,6,0) if n>0x2e5 else []),VOOR))
        elif n==0x570: zet_(n,'pijl links',*r_([poly((13,17),(13,31),(6,24))]))
        elif n==0x32b: zet_(n,'wijzer',*r_([poly((9,5),(22,5),(30,12),(22,19),(9,19))]))
        elif n==0x7bc: zet_(n,'wijzer',*r_([poly((5,5),(15,5),(15,12),(10,18),(5,12))]))
        elif n in(0x7bd,0x7be): zet_(n,'min' if n==0x7bd else 'plus',*r_([rect(5,23.2,10,1.6)]+([rect(9.2,19,1.6,10)] if n==0x7be else [])))
        elif n==0x734: zet_(n,'punt',([schijf(10,12,4.4)],VOOR))
        elif n==0x7b9: zet_(n,'vulling keuzeknop',([kaderrond(6,10,68,28,14,1.4)],RAND),([rect(18,12,44,24),schijf(19,24,12),schijf(61,24,12)],VOOR))
        elif n in(0x58c,0x58e): zet_(n,'kader',*r_(raam(6,4,108,40,1.6)+([ring(60,24,14,1.6)] if n==0x58c else [])))
        elif n in(0x432,0x433,0x434,0x436,0x437,0x438): 
            b={2:40,3:80,4:110}[n&15] if n<0x436 else {6:40,7:80,8:110}[n&15]; op=n>=0x436; m=60 if w==120 else w/2; m=w/2; b=min(b,w-10); q=[(m-b/2+b*i/12,(1 if op else -1)*(7*(2*i/12-1)**2-3.5)+h/2) for i in range(13)]; zet_(n,'boog',([lijn(*u,*z,2) for u,z in zip(q,q[1:])],VOOR))
        elif n in(0x435,0x439): t=1 if n==0x435 else -1; zet_(n,'punthaak',([lijn(2,12-6*t,20,12+5*t,2),lijn(20,12+5*t,38,12-6*t,2)],VOOR))
        elif n==0x3db: zet_(n,'raster van scherpstelpunten',(raam(2,14,336,224,1.4),VOOR),([k for i in range(9) for j in range(9) for x,y in ((38+33.2*i,38+22.1*j),) for k in (rect(round(x)-5,round(y),11,1),rect(round(x),round(y)-5,1,11))],VOOR))
        elif n==0x805: zet_(n,'scherpstelkader',*r_(hoeken_(17,28,103,114,22,1.6)+raam(26,37,68,68,1.4)))
        elif n==0x806: zet_(n,'scherpstelkader',*r_(hoeken_(15,3,105,92,20,1.8)))
        elif n==0x807: zet_(n,'kruis',*r_([rect(4,47,72,2),rect(39,10,2,76)]))
        elif n in(0x809,0x80a): zet_(n,'haken',*r_([k for x,t in ((3,1),(w-3,-1)) for k in (rect(x if t>0 else x-1.6,5,1.6,39),rect(min(x,x+t*14),5,14,1.6),rect(min(x,x+t*14),42.4,14,1.6))]))
        elif n in(0x80b,0x80c): t=1 if n==0x80b else -1; x=3 if t>0 else 17; zet_(n,'haak',*r_([rect(x if t>0 else x-1.6,5,1.6,39),rect(min(x,x+t*14),5,14,1.6),rect(min(x,x+t*14),42.4,14,1.6)]))
        elif n==0x80d: zet_(n,'scherpstelkader met kruis',*r_(hoeken_(17,29,103,115,22,1.4)+hoeken_(24,36,96,108,14,1.4)+[rect(42,71.3,36,1.4),rect(59.3,54,1.4,36)]))
        elif n in(0x49d,0x49e,0x4a0,0x631,0x633):
            ft=[('4"',10),('2',72),('3',117),('5',207),('7',291),('10',353),('15',402),('30',444)]; m=[('0.1',10),('0.5',59),('1.0',134),('1.5',207),('2.0',279),('3.0',352),('5.0',410),('10',452)]
            f=ft if n in(0x49d,0x49e,0x631) else m; k=560/520 if n in(0x631,0x633) else 1; e='ft' if f is ft else 'm'; z=(505 if k==1 else 548) if n not in(0x49e,0x4a0) else 489
            v=[q for t,x in f for q in mid(t,17,x*k,33)]+[ring(z-4.2,27,3.6,1.4),ring(z+4.2,27,3.6,1.4)]+mid(e,12.5,545 if n in(0x49e,0x4a0) else 474*k+(4 if k>1 else 6),37 if n in(0x49e,0x4a0) else 33)
            zet_(n,'afstandsschaal '+('voet' if e=='ft' else 'meter'),*([(v,WIT)] if s==2 else r_(v)),groep='schaal')
        elif n==0x495:
            v=[rect(4,12,1.4,145)]+[rect(4,12+36*i,8,1.4) for i in range(5)]+[q for i,t in enumerate(('+2','+1','0','−1','−2')) for q in Q.letters(t,14,15,12+36*i+5.4,'R')[0]]; zet_(n,'belichtingscorrectie',*r_(v),groep='schaal')
        elif n==0x329:
            v=[rect(72,12,1.4,288)]+[rect(60 if i%3==0 else 65,round(12+24*i),13 if i%3==0 else 8,1.4) for i in range(13)]+[q for i,t in enumerate(('+2','+1','0','−1','−2')) for q in zr(Q.letters(t,20,gew='R')[0],54-Q.letters(t,20,gew='R')[1],12+72*i+7+(5 if i==0 else -3 if i==4 else 0))]; zet_(n,'belichtingscorrectie',*r_(v),groep='schaal')
        elif n==0x5cf: zet_(n,'schaal',*r_([rect(18,2,2,20),rect(338,2,2,20)]+[rect(18+20*i,17 if i%2 else 14,1.4,5 if i%2 else 8) for i in range(1,16)]),groep='schaal')
        elif n in(0x87e,0x87f): zet_(n,'toetsenbord',(raam(12,2,536,332,1),LN),([rect(13,3,534,330)],PAN),([rect(32+38.6*i,96+48*j,36,45) for j in range(3) for i in range(13 if j<2 else 10)]+[rect(32,270,48,45),rect(82,270,48,45),rect(132,270,76,45),rect(210,270,338-10,45)],BAR),([rect(180 if n==0x87e else 160,28,60 if n==0x87e else 80,42)],WIT),(Q.letters('0000.JPG',30,244,60,'R')[0],WIT))
        elif n==0x6d1: zet_(n,'schaal, ver uit elkaar',*r_([rect(20,16,12,1.6),rect(20,870,12,1.6)]))
        elif 0x1c2<=n<=0x1cd or n in(0x1cf,0x1d0,0x213,0x214):
            br=n<=0x1cd; hoog=n<=0x1c7 or n in(0x1cf,0x213); y=48 if hoog else 196; x=62 if br else 52; y=52 if hoog else 200; b=54 if br else 44; u=[rect(x+(4 if br else 4),8,12,368)]
            zet_(n,'schuif aan de rand',(u,PAN),([rect(x+4,8,1,368)],LN),([rect(x-b+2,y,b+4,124)],BAR),([rect(x-b+10,y+18,b-14,88)],GR if n in(0x213,0x214) else WIT))
        elif n in(0x1ce,0x1d1): zet_(n,'greep',([rect(20,4,40,88)],WIT if n==0x1ce else BAR))
        elif n==0x7e2: zet_(n,'effen vlak (de firmware rekt en kleurt het)',([rect(0,0,w,h)],ACHTER))
        elif n==0x7fa: zet_(n,'lijn',([rect(0,0,w,h)],VOOR))
        else: auto(n); continue
        import maak as M_
        if s==1 and n!=0x7e2 and M_.plaat(n): M_.voeg_plaat(V[n][:4])
if __name__!='__main__': 
    NOG=[n for n in json.load(open(H+'tmp/nog.json')) if n<0x881]; NOG_VLAK=[n for n in json.load(open(H+'tmp/rest.json')) if n not in(0x25d,0x26e,0x813,0x814)]
