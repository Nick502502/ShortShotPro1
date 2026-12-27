"""Groep 4: eigen varianten voor de OPTISCHE zoeker. Daar zet de firmware dezelfde beelden vaak in een vak van 40x19 in plaats van 40x48 (platgedrukt) en ligt alles over het echte
beeld. Daarom: letters Regular in plaats van Light, dikkere lijnen, en getekend op de uiteindelijke maat (dus vooraf in de hoogte uitgerekt, zodat liggende strepen niet verdwijnen).
zoeker.py -> zoeker.json (nummers zoals set.json). zoeker.py --keur: past zoeker.json bij de tekeningen? zoeker.py --blad UIT.png: stock naast ons, op ware maat x2.
De haak hook_icoon kiest een variant (nummer + 0x4000) enkel bij opname met uitvoer 2 (optische zoeker); lcd en elektronische zoeker merken er niets van."""
import os,sys,json,base64; W=os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))+'/'; sys.path[:0]=[W+'stijl/iconen']
import maak as M, lijst as L, passen as A, picto as P, kunst as Q, vlakken as X; from maak import *; from kunst import rect,schuif
H=W+'stijl/iconen/'; DIK=1.4; VOOR=(0,0,0,1)
# --- alles Regular, lijnen dikker (enkel in dit proces) ---
_l=Q.letters
def zwaar(s,px,x=0.0,y=0.0,gew='R',sx=1.0,tol=.12): return _l(s,px,x,y,'R',sx,tol)
def op(f,k):
    P.K=k; P.D=DIK
    try: return f()
    finally: P.K=P.D=1.0
def rek(m,sx,sy):
    """tekening op de uiteindelijke maat, daarna uitgerekt tot het vak van het stockbeeld"""
    def g(b,h): V,w,q=m(b*sx,h*sy); return [Q.zet(k,1/sx,1/sy,0,0) for k in V],w/sx,q/sy
    if getattr(m,'vast',0): g.vast=True
    return g
def regel(s,px): 
    def g(b,h): v,w=Q.letters(s,px); return A.nul(Q.letters(s,px,sx=min(1,b/w))[0])
    return g
def accu(n):
    """batterij op vaste maat: vol en leeg moeten ook platgedrukt uit elkaar te houden zijn"""
    def g(b,h): return [Q.kaderrond(4,0,27,14,1.5,1.7),rect(1,4,3,6)]+[rect(23-7*i,3.6,5.4,6.8) for i in range(n)],31,14
    g.vast=True; return g
def reeksvak(s,px=10.6):
    """reeks met verschillende ISO, DR, film of belichting: vak met het woord, een tweede vak erachter"""
    def g(b,h): h=17; v,w=Q.letters(s,px,sx=min(1,24/Q.letters(s,px)[1])); m=max(20,round(w+6)); return [Q.kaderrond(0,3,m,h-3,1.2,1.3),rect(3,0,m,1.3),rect(m+1.7,0,1.3,h-4)]+schuif(v,(m-w)/2,3+(h-3)/2+px*.36),m+3,h
    g.vast=True; return g
VERV={0x4ff:reeksvak('ISO'),0x51e:reeksvak('DR'),0x51f:reeksvak('Film'),0x51d:reeksvak('AE'),0x519:regel('RAW',11),0x518:regel('HD',13),0x4c2:regel('Sepia',13.4),0x4a2:regel('DR100',13.4),0x4a3:regel('DR200',13.4),0x4a4:regel('DR400',13.4),0x497:accu(1),0x498:accu(2),0x499:accu(3)}
def breed(s,cap,sx):
    """letter of cijfer, iets breder gezet: de cellen van 20 punten zijn op de brede cijfers van Fujifilm gemaakt"""
    def g(b,h): return A.nul(Q.letters(s,cap/.72,sx=sx)[0])
    g.vast=True; return g
VERV.update({0x6b3+i:breed(str(i),21,1.14) for i in range(10)}); VERV[0x64c]=breed('F',21,1.05); VERV.update({n:breed(s,18,1.3) for n,s in zip(range(0x50f,0x513),'AMPS')})
def lagen(n,w,h,*L_): 
    g=Gv(w,h)
    for v,k in L_: g.vormen(v,g.kleur(*k))
    return g,w,h,1
def ev():
    v=[rect(26,23,2,98)]+[rect(18.6,72+8*i-1,8,2) if i%3==0 else rect(22.4,72+8*i-.7,4,1.4) for i in range(-6,7)]
    for i,t in enumerate(('+2','+1','0','−1','−2')): b=Q.letters(t,13.5)[1]; v+=Q.letters(t,13.5,17-b,24+24*i+4.9)[0]
    return v
def zoeker():
    Q.letters,A.Q.letters=zwaar,zwaar; A.op=op; P.letters=lambda s,px,x=0.,y=0.,gew=None,**k: zwaar(s,max(px*P.K,11),x*P.K,y*P.K); K={}; I={}
    maker={n:(m,(g,w)) for g,nrs,m,w in L.G for n in nrs}
    top='48b 490 492 493 494 509 50b 50d 51b 51c 564 565 566 567 568 569 49a 4ff 513 514 51d 51e 51f 523 524 525 497 498 499 4a2 4a3 4a4 4ba 4bb 4bc 4bd 4bf 4c0 4c1 4c2 4c3 4c5 4c6 506 507 508 50a 56a 56b 56c 5e0 5e1 369 50c 50e'
    T={int(x,16):40 for x in top.split()}; T.update({int(x,16):20 for x in '515 516 518 519 51a'.split()})
    def doe(n,sx,sy):
        m,i=maker[n]; m=VERV.get(n,m); K[n]=een(n,m if isinstance(m,tuple) else rek(m,sx,sy)); I[n]=i
    for n,b in T.items():
        if n in maker: w,h=rij(n)[:2]; doe(n,b/w,19/h)
    for n in range(0x50f,0x513): doe(n,1,.5)                                   # standletter: 60x48 -> 60x24
    for n in (*range(0x6b3,0x6c0),0x64b,0x64c): doe(n,1,1)                    # cijfers, F
    for n,(m,i) in maker.items():
        if i[0]=='iso' and rij(n)[1]==24 and n!=0x68d: doe(n,1,1)
    doe(0x686,1,1)
    K[0x62a]=lagen(0x62a,40,144,*X.r_(ev())); I[0x62a]=('schaal','belichtingscorrectie, optische zoeker')
    K[0x687]=lagen(0x687,40,48,*X.r_([rect(28,20.8,11,6.4)])); I[0x687]=('schaal','wijzer, optische zoeker')
    K[0x2a0]=lagen(0x2a0,20,24,([rect(0,1,20,2)],VOOR)); K[0x2a1]=lagen(0x2a1,20,24,([rect(9,0,2,24)],VOOR)); I[0x2a0]=I[0x2a1]=('zoekervlak','hulplijn, optische zoeker')
    # F of N (beeldkwaliteit) is in de firmware een letter uit het lettertype; op 16x19 bleef er van onze Light niets over (N: 0 op 1 gemeten). hook_onderdeel vraagt daar deze beelden
    # (eigen nummers van STANDARD, die in de optische zoeker verder niet voorkomen).
    for n,t in ((0x2a9,'F'),(0x2aa,'N')): v,b=Q.letters(t,40); K[n]=lagen(n,32,38,([rect(0,0,32,38)],(1,1,1,1)),(schuif(v,(32-b)/2,33.5),VOOR)); I[n]=('beeld','beeldkwaliteit '+t+', optische zoeker')
    return K,I
def inhoud():
    K,I=zoeker(); nr={}; V=[]; B={}
    def ix(i):
        if i not in nr: nr[i]=len(V); V.append(base64.b64encode(Gv.LIJST[i]).decode())
        return nr[i]
    for n in sorted(K): g,w,h,s=K[n]; B[n]=dict(groep=4,naam=I[n][1],soortnaam=I[n][0],w=w,h=h,soort=s,verven=[list(v) for v in g.verven],paden=[[v,[[ix(i),x,y] for i,x,y in q]] for v,q in g.paden])
    return dict(_uitleg='gebakken door zoeker.py, niet met de hand wijzigen',vormen=V,beelden=B)
if __name__=='__main__':
    n=json.loads(json.dumps(inhoud()))
    if '--keur' in sys.argv: ok=n==json.load(open(H+'zoeker.json')); print('zoeker.json past bij de tekeningen:',ok); sys.exit(not ok)
    if '--blad' in sys.argv:
        K,_=zoeker(); from PIL import ImageDraw; S=2.5; c=[]; TOP={n:(40 if n not in(0x515,0x516,0x518,0x519,0x51a) else 20,19) for n in K if rij(n)[1]==48 and n not in(0x686,0x687)}
        for n in range(0x50f,0x513): TOP[n]=(60,24)
        for n in sorted(K):
            G_,w,h,s=K[n]; tw,th=TOP.get(n,(w,h)); q=[]
            for d in (ruw(n),G_): J=teken(d,w,h,((1,1,1,1),(0,0,0,1),(0,0,0,0)),4) if not(0x50f<=n<=0x512 or n in(0x64b,0x64c)) else teken(d,w,h,((0,0,0,1),(1,1,1,1),(0,0,0,0)),4); Z=Image.new('RGB',J.size,(40,60,50)); Z.paste(J,(0,0),J); q.append(Z.resize((round(tw*S),round(th*S)),Image.BOX))
            if n not in (0x62a,0x2a9,0x2aa): c.append((n,q))
        k=9; A_=Image.new('RGB',(k*210,(len(c)+k-1)//k*76),(20,20,24)); d=ImageDraw.Draw(A_)
        for i,(n,q) in enumerate(c): x,y=i%k*210,i//k*76; d.text((x+2,y),f'{n:x}',fill=(255,210,90)); A_.paste(q[0],(x+2,y+13)); A_.paste(q[1],(x+106,y+13))
        A_.save(sys.argv[sys.argv.index('--blad')+1]); print(A_.size); sys.exit(0)
    json.dump(n,open(H+'zoeker.json','w'),separators=(',',':'),ensure_ascii=False); print(len(n['beelden']),'beelden voor de optische zoeker,',len(n['vormen']),'vormen')
