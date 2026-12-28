"""Eigen vectorbeelden voor de icoontabel (0x20e190). -> {nummer: (gvff, w, h, soort)}. Alleen vullingen, geen lijnen: hangt niet af van de lijnstijl van de GPU."""
import os,sys,struct,json; W=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))+'/'; sys.path[:0]=[W+'py',W+'ref',W+'iconen']
from kunst import *; from beknopt import Gv; import punten
OR=(14/15,10/15,4/15); TL=(5/15,12/15,11/15); BL=(7/15,11/15,1.0); PAN=1/15; BAR=.24; LN=6/15
LEEG=(None,)
def leeg(w,h): g=Gv(w,h); g.rechthoek(0,0,.01,.01,g.kleur(0,0,0,0)); return g.bytes(),w,h,2
def mono(w,h,V,rol='voor',rand=False):
    """soort 1: firmware kleurt zwart = voorgrond, wit = achtergrond, rood = rand"""
    g=Gv(w,h); 
    if rand:
        r=g.kleur(1,0,0)
        for dx,dy in ((-1,0),(1,0),(0,1),(0,-1)): pass
        g.vormen([zet(k,1,1,1,1) for k in V],r)            # schaduw van 1 px rechtsonder, zoals in het ontwerp
    g.vormen(V,g.kleur(*((0,0,0) if rol=='voor' else (1,1,1)))); return g.bytes(),w,h,1
def midden(vb,w,y,mx=None): v,b=vb; return schuif(v,(w-b)/2,y)
def schuiven():
    """drie schuifregelaars: eigen instellingen (tab Extra)"""
    return [x for y,k in ((-16,16),(-9.5,7),(-3,13)) for x in (rect(0,y-.7,k-3.2,1.4),rect(k+3.2,y-.7,24-k-3.2,1.4),ring(k,y,2.9,1.4))]
def tab(soort,nr,stand):
    """stand: 0 niet gekozen, 1 gekozen (keuze in de rijen), 2 gekozen (keuze op de tabs), 3 gekozen met open keuzelijst"""
    g=Gv(100,48); kl={'rec':OR,'film':OR,'set':TL,'play':BL,'fuji':OR}[soort]; v={0:.52,1:.94,2:1.0,3:.60}[stand]
    if stand==2: g.rechthoek(0,2,80,44,g.kleur(BAR,BAR,BAR))
    if stand: g.rechthoek(0,8,4,32,g.kleur(*(kl if stand<3 else [x*.55 for x in kl])))
    k={'rec':camera,'film':film,'play':speel,'set':sleutel,'fuji':schuiven}[soort](); V=schuif(schaal(k,.92),14,31)
    if nr: V+=letters(str(nr),23,44,31.5)[0]
    g.vormen(V,g.kleur(v,v,v)); return g.bytes(),100,48,2
ISOS={0x4ca:'100',0x4cc:'1000',0x4d0:'1250',0x4d2:'12800',0x4d5:'1600',0x4d7:'200',0x4d9:'2000',0x4db:'250',0x4dd:'2500',0x4df:'25600',0x4e1:'320',0x4e3:'3200',0x4e5:'400',0x4e7:'4000',0x4e9:'500',0x4eb:'5000',0x4ed:'64',0x4ef:'640',0x4f1:'6400',0x4f3:'800',0x501:'H12800',0x503:'H25600',0x505:'L100'}
ISOA={0x4f7:'1600',0x4f9:'3200',0x4fb:'400',0x4fe:'800'}
ISOB={0x4f6:'1600',0x4f8:'3200',0x4fa:'400',0x4fc:'6400',0x4fd:'800'}
QISO={0x758:'L100',0x759:'1000',0x75a:'10000',0x75b:'125',0x75c:'1250',0x75d:'H12800',0x75e:'160',0x75f:'1600',0x760:'200',0x761:'2000',0x762:'250',0x763:'2500',0x764:'H25600',0x765:'320',0x766:'3200',0x767:'400',0x768:'4000',0x769:'500',0x76a:'5000',0x76b:'64',0x76c:'640',0x76d:'6400',0x76e:'800',0x76f:'8000'}
QISOA={0x770:'1600',0x771:'3200',0x772:'400',0x773:'6400',0x774:'800'}
HFILM={0x7a9:'Chrome',0x363:'Astia',0x364:'Neg H',0x365:'Neg S',0x366:'Sepia',0x367:'Provia',0x368:'Velvia',0x32e:'Mono',0x32f:'M+G',0x330:'M+R',0x331:'M+Ye'}
QFILM={0x744:'Astia',0x745:'M+G',0x746:'M+R',0x747:'M+Ye',0x748:'Mono',0x749:'Neg H',0x74a:'Neg S',0x74b:'Sepia',0x74c:'Provia',0x74d:'Velvia'}
QMAAT={0x778:'L',0x779:'L 1:1',0x77a:'L 16:9',0x77b:'L 3:2',0x77c:'L 4:3',0x77d:'M',0x77e:'M 1:1',0x77f:'M 16:9',0x780:'M 3:2',0x781:'M 4:3',0x782:'S',0x783:'S 1:1',0x784:'S 16:9',0x785:'S 3:2',0x786:'S 4:3',0x787:'Fine',0x788:'Normal',0x789:'RAW',0x78a:'RAW+F',0x78b:'RAW+N',0x79b:'RAW',0x79c:'RAW',0x733:'Basic',0x73f:'DR Auto',0x740:'DR 100',0x741:'DR 200',0x742:'DR 400',0x743:'DR 800',0x796:'K'}
QLAB={0x735:('Color',),0x757:('High','tone'),0x78f:('Shad.','tone'),0x78d:('Sharp',),0x777:('NR',)}
KLEIN={0x321:'DR',0x359:'Film',0x6fa:'Size',0x730:'Qual.',0x7af:'BKT',0x441:'ISO',0x832:'WB',0x2c8:'Color',0x303:'LE NR',0x39e:'H tone',0x7ca:'S tone',0x7cb:'Sharp',0x609:'NR',0x263:'AF',0x26d:'AF',0x36b:'Fn',0x571:'Adapt.',0x604:'Lens',0x7c6:'C',0x2c3:'C',0x260:'AE/AF',0x261:'AE-L',0x268:'AF',0x281:'Rot.',0x316:'Disp.',0x5f6:'Multi',0x26a:'A+M',0x275:'Eye',0x278:'Apert.',0x3a1:'Org.',0x5ce:'MF',0x811:'IS',0x7f6:'Flash'}
# 0x7a9: nummer dat de firmware nergens noemt (py/vrij_icoon.py); stijl_aan() zet het in het lege vak van Classic Chrome
HMAAT={0x702:'Auto',0x706:'L',0x70a:'M',0x712:'RAW',0x714:'S'}
CIJFER,CBASIS=38,66
# Eigen nummers: beelden 0x694-0x6b1 zijn hele sluitertijden (125, 13, 500, ...) die 3.82 nergens meer noemt (ze zet losse cijfers); proef/vrijnummers.py kijkt dat na
TELLER=[0x6a0,0x6a1,0x6a2,0x6a3,0x6a5,0x6a6,0x6a7,0x6a9,0x6aa,0x6ab]; TELLERPX=24; TABS=[0x6ac,0x6ad,0x6ae,0x6af]; VRIJ={*TELLER,*TABS}
# Extra filmsimulaties (onze/films.py, crate/src/film.rs HUD en QB): nummers die 3.82 nergens noemt (proef/vrijnummers.py). FILMX = opnamescherm, FILMQ = vak in Q, FILMK = opnamescherm van K3
if __import__('os').environ.get('FILMS_EXTRA','1')!='0':
    FILMX={0x718:'Cl.Neg',0x7a6:'Nostal',0x7ab:'Eterna',0x7bf:'Bleach',0x7c4:'Reala',0x7c9:'Acros',0x4f5:'A+Ye',0x658:'A+R',0x6d7:'A+G'}
    FILMQ={0x7eb:'Cl.Neg',0x5f3:'Nostal',0x7cd:'Eterna',0x7d7:'Bleach',0x49b:'Reala',0x49f:'Acros',0x467:'A+Ye',0x46b:'A+R',0x47b:'A+G'}
    FILMK=['CLASSIC NEG.','NOSTALGIC NEG.','ETERNA','BLEACH BYPASS','REALA ACE','ACROS','ACROS+YE','ACROS+R','ACROS+G']
    def heel(s,px,gew='L',sp=0,tol=.16):
        """letters elk op een heel punt: dan is elke letter maar een keer een vorm. Er past nog 6 KB aan vormen bij (grens 256 KB, r16 * 4 in code.rs)"""
        V=[]; x=0
        for c in s: v,b=tekst(c,px,gew,tol=tol); V+=schuif(v,x,0); x+=round(b+sp)
        return V,x-sp
    HFILM.update(FILMX); QFILM.update(FILMQ); VRIJ|={*FILMX,*FILMQ}
else: FILMX,FILMQ,FILMK={},{},[]
TELLERSTAP=round(tekst('0',TELLERPX)[1])
# Weergavestand STANDARD (en de elektronische zoeker in STANDARD). De firmware gebruikt daar dezelfde beelden als in CUSTOM, dus de haken zetten er per tekenmoment
# eigen nummers voor in de plaats. (beeld van de firmware, eigen nummer): eerst de 14 cijfertekens (volgorde van STAP, dan F). Eigen nummers: hele sluitertijden die 3.82
# niet meer noemt en plaatshouders ("??") die nergens genoemd worden; proef/vrijnummers.py kijkt dat na.
STDCIJFER=list(zip([*range(0x547,0x551),0x551,0x552,0x553,0x4be],[0x694,0x695,0x696,0x697,0x698,0x699,0x69b,0x69f,0x6b0,0x6b1,0x287,0x2a3,0x2a7,0x2a9]))
STDLETTER=[(0x50f,0x2aa),(0x510,0x2ab),(0x511,0x2af),(0x512,0x5ca)]; STDREST=[(0x87,0x5d3),(0x520,0x6fb),(0x496,0x6fd),(0x521,0x79a),(0x80f,0x7ef),(0x810,0x7f0),(0x4b9,0x7f1),(0x50e,0x7f2),(0x50c,0x7f3)]
BAND,VELD=0x7fd,0x7aa          # strook onderaan (zwart, 80 %) en scherptediepte op de afstandsschaal; haken hook_strook en hook_teller
LIVE=0x8000          # nummer + LIVE = variant die de haak enkel in STANDARD en CUSTOM kiest (lcd en elektronische zoeker, geen Movie); overal elders blijft het beeld wat het was
STD=STDCIJFER+STDLETTER+STDREST; import drive; DRIVE=sorted(drive.NR.items()); WOORDEN=[0x4a7,0x4aa]; VRIJ|={n for _,n in STD}|{BAND,VELD}|{n for _,n in DRIVE}|{*WOORDEN}; SBASIS=36          # basislijn in de balk van 48 px: y = 432 + 36 = 468
OPSTROOK={0x523,0x524,0x525,0x497,0x498,0x499,0x322}          # lichtmeting en batterij staan zelf in de strook
# Nieuw opnamescherm in CUSTOM (K3). NR = nummers die de firmware in CUSTOM nooit tekent (t/k3-nummers.py, proef/vrijnummers_k3.py, en gekeurd in proef/opname_nieuw.py);
# met de vlag KN (nummer|KN) erbij gelden ze enkel op dit scherm (patch/dunne-ui/opname.rs). K3BEELD = lijst van die nummers, K3_... = plaats in die lijst.
NIEUW=__import__('os').environ.get('OPNAME','1')!='0'; KN=0xC000; GRIJS=.80; KPX=17          # KN = LIVE en ZOEK samen: die twee sluiten elkaar uit, dus deze vlag is vrij
NR=[0x25b,0x2a2,0x2a4,0x2a5,0x2a6,0x2a8,0x305,0x332,0x371,0x578,0x5c5,0x5d1,0x5d2,0x5d4,0x5d5,0x5d6,0x5fc,0x6fc,0x6fe,0x701,0x709,0x7f4,0x7fe,0x7ff,0x800,0x801,0x802,  # plaatshouders "??"
    0x65b,0x65d,0x65e,0x660,0x661,0x670,  # nergens genoemd
    *range(0x40d,0x41a),0x42c,0x3c0]      # grote cijfers, '1/' en F van INFO DISPLAY: enkel getekend bij DISP-stand 4
KDEEL=dict(LEEG=1,BOVEN=1,S=1,EEN=1,EV=4,KWAL=5,MAAT=11,FILM=13,WB=11); K3={}
for _k,_n in KDEEL.items(): K3['K3_'+_k]=sum(KDEEL[q] for q in list(KDEEL)[:list(KDEEL).index(_k)])
assert sum(KDEEL.values())<=len(NR),(sum(KDEEL.values()),len(NR))
KFILM=['PROVIA','ASTIA',None,'VELVIA',None,'SEPIA','CLASSIC CHROME','MONO','MONO+R','MONO+YE','MONO+G','PRO NEG. STD','PRO NEG. HI']; KWB=['AWB','DAYLIGHT','SHADE','FLUOR. 1','FLUOR. 2','FLUOR. 3','INCAND.','UNDERW.','CUSTOM','CUSTOM 2','KELVIN']
KMAAT=[a+' '+b for a in 'LMS' for b in ('3:2','16:9','1:1')]+['L 4:3','L XPAN']
def klein(s,px=KPX,sp=1.0,gew='R',**k):
    """kleine kapitalen met 1 punt letterspatie, zoals in het ontwerp -> (vormen, breedte)"""
    V=[]; x=0
    for c in s: v,b=letters(c,px,gew=gew,**k); V+=schuif(v,x,0); x+=b+sp
    return V,x-sp
def k3maten(): return dict(K3EEN=round(tekst('1/',CIJFER)[1]),K3F=round(klein('F')[1])+4,K3CIJFER=round(klein('0')[1]+1))
def opname(K):
    # V4.3: strook en bovenbalk 40 % zwart met een donkere rand om elk teken (iconen/strook.py), geen vlak achter schaal en histogram. Alles begint een punt rechts van de rand van het beeld: plaats voor die rand.
    import groepen,strook; G2=2 in groepen.aan(); R1=1 if G2 else 0; GR=(round(GRIJS*255),)*3+(255,); OG=tuple(round(v*255) for v in OR)+(255,)
    r=lambda k: strook.rand(k,verf=((0,0,0,255),GR,OG)) if G2 else k
    nr=lambda d,i=0: NR[K3['K3_'+d]+i]|KN
    def mk(w,h,*delen):          # delen: (vormen, dekking of None): wit = kleurstijl van de firmware, anders vast grijs
        g=Gv(w,h)
        for V,gr in delen: g.vormen(V,g.kleur(0,0,0) if gr is None else g.kleur(gr,gr,gr))
        return r((g.bytes(),w,h,1))
    B=19; G0=GRIJS
    K[nr('LEEG')]=leeg(20,24); g=Gv(640,28); g.rechthoek(0,0,640,28,g.kleur(0,0,0,strook.DEKKING if G2 else .72)); K[nr('BOVEN')]=(g.bytes(),640,28,2)
    K[nr('S')]=mk(20,48,(schuif(klein('S')[0],R1,SBASIS),G0)); K[nr('EEN')]=mk(40,48,(schuif(tekst('1/',CIJFER,y=SBASIS,tol=.12)[0],R1,0),None))
    K[0x2a9|KN]=mk(20,48,(schuif(klein('F')[0],R1,SBASIS),G0))
    K[0x7f1|KN]=mk(80,48,(schuif(klein('F')[0],R1,SBASIS),G0),([rect(16+14*i,SBASIS-12.5,10,1.8) for i in range(3)],None))
    for i,t in enumerate(('EV','.','+','\u2212')): K[nr('EV',i)]=mk(26 if t=='EV' else 14,36,(schuif(klein(t)[0],R1,27),None))
    for i,t in enumerate(('FINE','NORMAL','FINE + RAW','NORMAL + RAW','RAW')): K[nr('KWAL',i)]=mk(160,48,(schuif(klein(t)[0],R1,B),None))
    for i in range(11): v,b=klein(KMAAT[i]); K[nr('MAAT',i)]=mk(102,48,(schuif(v,100-b,B),None))
    for i,t in enumerate(KFILM):
        if t: K[nr('FILM',i)]=mk(160,48,(schuif(klein(t,tol=.2)[0],R1,B),None))
    for n,t in zip(FILMX,FILMK): K[n|KN]=mk(160,48,(schuif(heel(t,KPX,'R',1,.2)[0],R1,B),None))
    for i,t in enumerate(KWB): v,b=klein(t); K[nr('WB',i)]=mk(120,48,(schuif(v,(120-b)/2,B),None))
    for n,t in ((0x4a2,'DR100'),(0x4a3,'DR200'),(0x4a4,'DR400')): K[n|KN]=mk(60,48,(schuif(klein(t)[0],R1,B),None))
    for i,n in enumerate(TELLER): K[n|KN]=mk(20,36,(schuif(klein(str(i))[0],R1,27),None))
    # ISO: label met H, L of AUTO eronder, waarde in Light 38
    for D,soort in ((ISOS,''),(ISOA,'AUTO'),(ISOB,'AUTO')):
        for n,s in D.items():
            z=s[0] if s[0] in 'HL' else soort; s=s.lstrip('HL'); L=klein('ISO',13,.6)[0] if z else klein('ISO')[0]
            K[n|KN]=mk(160,48,(schuif(L,4,SBASIS-(13 if z else 0))+(schuif(klein(z,12 if z=='AUTO' else 13,.2)[0],4,SBASIS) if z else []),G0),(tekst(s,CIJFER,x=41,y=SBASIS,tol=.12)[0],None))
    for (_,n),t in zip(STDLETTER,'AMPS'): K[n|KN]=mk(60,48,(midden(tekst(t,32),60,SBASIS),None))
    # batterij rechtsonder: 30x12, balkjes volgens de stand
    for n,i in ((0x499,3),(0x498,2),(0x497,1)): w,h=K[n|LIVE][1:3]; K[n|KN]=mk(w,h,([kaderrond(8,23,28,13,1.5,1.3),rect(36.4,26.5,2,6)]+[rect(10.6+7.8*(j),25.6,6.4,7.8) for j in range(i)],None))
    K[0x322|KN]=mk(60,48,(schuif(klein('AE-L',13,.4)[0],4,38),None))
    # pijlen van de sluitertijd: links en rechts van de waarde
    K[0x7ef|KN]=mk(20,48,([poly((17,18.4),(17,27.6),(12,23))],None)); K[0x7f0|KN]=mk(20,48,([poly((5,18.4),(10,23),(5,27.6))],None))
    # EV-schaal: 240 punten voor -2 tot +2, streepje per derde stop
    V=[rect(20-.5,33,241,1.2)]+[rect(140+20*i-(1 if i==0 else .5),25 if i==0 else 28 if i%3==0 else 30.5,2 if i==0 else 1,8.5 if i==0 else 5.5 if i%3==0 else 3) for i in range(-6,7)]
    g=Gv(280,40)
    if not G2: g.rechthoek(8,0,264,40,g.kleur(0,0,0,.72))
    g.vormen(V,g.kleur(0,0,0)); K[0x6fd|KN]=r((g.bytes(),280,40,1))
    g=Gv(40,40); g.vormen([poly((14,10),(26,10),(20,18))],g.kleur(*OR)); K[0x79a|KN]=r((g.bytes(),40,40,2))
def stdstap(): return round(tekst('F',CIJFER)[1])
def cijferstap(): return [round(tekst(s,CIJFER)[1]) for s in '0123456789.."']
def _velden():
    """middelpunten van de 49 kruisjes uit het stockbeeld 0x3aa (alleen plaatsen)"""
    from gvff import parse
    b=open(W+'ref/stock-ffuser.bin','rb').read(); p=struct.unpack_from('<I',b,0x20e190+12*0x3aa+8)[0]; g=parse(b[p:p+60000]); r=[]
    for q in g['paths']:
        if len(q['segs'])==13: x,y=q['co'][0::2],q['co'][1::2]; r.append(((min(x)+max(x))/2-g['box'][0],g['box'][1]-(min(y)+max(y))/2))
    return r,g['box']
VELDEN,_=_velden()
def kunst():
    K={}
    for s,rijen in {'rec':((0x1d9,0x1f0,0x204),(0x221,),(0x226,),(0x22b,),5),'set':((0x1e3,0x1fa,0x209),(0x230,),(0x233,),(0x236,),3),'play':((0x1d3,0x1ea,0x201),(0x218,),(0x21b,),(0x21e,),3)}.items():
        for i in range(rijen[4]):
            for st in range(4):
                b=tab(s,i+1,st)
                for basis in rijen[st]: K[basis+i]=b
    for n,st in ((0x1d2,0),(0x1e9,0),(0x200,0),(0x215,1),(0x216,2),(0x217,3)): K[n]=tab('film',0,st)
    for a,b,s in ((0x1d6,3,'play'),(0x1de,5,'rec'),(0x1e6,3,'set'),(0x1ed,3,'play'),(0x1f5,5,'rec'),(0x1fd,3,'set')):    # grijze varianten: zelfde tekening
        for i in range(b): K[a+i]=tab(s,i+1,0)
    # panelen en balken
    def paneel(w,h,x0=0):
        g=Gv(w,h); l=g.kleur(LN,LN,LN); g.rechthoek(0,0,w,h,g.kleur(PAN,PAN,PAN)); g.rechthoek(x0,0,1,h,l); g.rechthoek(x0,0,w-x0,1,l); g.rechthoek(x0,h-1,w-x0,1,l); return g.bytes(),w,h,2
    K[0xaa]=K[0xa7]=K[0xb0]=paneel(580,384,20); K[0xa6]=K[0xa9]=K[0xaf]=paneel(540,384); K[0xbf]=paneel(420,408)
    def balk(w,h=48,streep=True):
        g=Gv(w,h); g.rechthoek(0,0,w,h,g.kleur(BAR,BAR,BAR))
        if streep: g.rechthoek(0,6,4,h-12,g.kleur(*OR))
        return g.bytes(),w,h,2
    b560,b400,b20=balk(560),balk(400,streep=False),balk(20,streep=False)
    for n in (0xe7,0xe8,0xe9,0xfc,0xfd,0xfe,0x143): K[n]=b560
    for n in (0x13a,0x13b,0x13c,0x13d,0x13e,0x13f,0x144): K[n]=b400
    g=Gv(560,48); g.rechthoek(0,0,560,48,g.kleur(.13,.13,.13)); K[0xca]=(g.bytes(),560,48,2)
    for n in (0xc8,0xcb,0xcc,0xcd,0xce,0xd3,0xf1,0xf2,0xf3,0xf9,0xfa,0xfb,0x140,0x141,0x142): K[n]=b20
    # titelvakken: stand als dunne letter in de accentkleur
    for n,s in ((0x9c,'A'),(0x9d,'M'),(0x9f,'P'),(0xa2,'S')):
        g=Gv(80,48); g.vormen(midden(tekst(s,25.9),80,33),g.kleur(*OR)); K[n]=(g.bytes(),80,48,2)
    for n,k,kl in ((0x9e,film,OR),(0xa0,None,OR),(0xa1,speel,BL),(0xa3,sleutel,TL)):
        g=Gv(80,48); V=schuif(k(),28,33) if k else [kaderrond(20,16,40,16,2)]; g.vormen(V,g.kleur(*kl)); K[n]=(g.bytes(),80,48,2)
    def pijl(w,h,*p): g=Gv(w,h); g.vormen([poly(*p)],g.kleur(*OR)); return g.bytes(),w,h,2
    K[0x58b]=pijl(40,24,(15,10),(25,10),(20,16)); K[0x5c9]=pijl(40,24,(15,16),(20,10),(25,16)); K[0x310]=pijl(20,48,(13,19),(13,29),(7,24)); K[0x311]=pijl(20,48,(7,19),(13,24),(7,29))
    for n,w,h in ((0x5a1,20,48),(0x5a2,20,48),(0x2f1,20,24),(0x2f8,20,24)): K[n]=leeg(w,h)
    # snelmenu
    for n in range(0x19b,0x1a3):
        g=Gv(20,480); g.rechthoek(0,0,20,480,g.kleur(0,0,0)); g.rechthoek(0,48,20,384,g.kleur(PAN,PAN,PAN)); l=g.kleur(.2,.2,.2)
        for y in (48,144,240,336,431): g.rechthoek(0,y,20,1,l)
        K[n]=(g.bytes(),20,480,2)
    g=Gv(160,96); g.rechthoek(1,1,158,94,g.kleur(BAR,BAR,BAR)); g.rechthoek(1,92,158,3,g.kleur(*OR)); q=(g.bytes(),160,96,2)
    for n in range(0x1a3,0x1af): K[n]=q
    for n,s in QISO.items(): v,b=tekst(s,25.9,mx=74); K[n]=mono(80,48,midden((v,b),80,33))
    for n,s in QISOA.items(): K[n]=mono(80,48,midden(tweeregels('Auto',s,12,22),80,38))
    for n,s in QFILM.items(): K[n]=mono(80,48,midden(heel(s,17.5) if n in FILMQ else tekst(s,22,mx=76),80,punten.QLIJN if n in FILMQ else 32))          # de extra films met de letters van het opnamescherm: er past nog 6 KB aan vormen (grens 256 KB)
    for n,s in QMAAT.items(): b=60 if n==0x79c else 80; K[n]=mono(b,48,midden(tekst(s,23,mx=b-4),b,32))
    for n,r in QLAB.items():
        V=[]
        for i,s in enumerate(r): V+=midden(tekst(s,13,'R',mx=39),40,(29 if len(r)==1 else 21+14*i))
        K[n]=mono(40,48,V)
    K[0x78c]=mono(40,48,schuif(wekker(),9,33)); K[0x78e]=mono(40,48,schuif(zon(),8,33)); K[0x790]=mono(80,48,midden(tweeregels('WB','Auto',12,22),80,38)); K[0x615]=mono(40,48,midden(tekst('Off',22,mx=38),40,32))
    for n,f in ((0x791,lambda:eigenwb(0)),(0x792,lamp),(0x793,lambda:tl(1)),(0x794,lambda:tl(2)),(0x795,lambda:tl(3)),(0x797,schaduw),(0x798,zon),(0x799,water)): K[n]=mono(80,48,schuif(schaal(f(),1.2),26,36))
    for i in range(20):
        n=0x60a+i; s={0:'0',1:'10',2:'2'}.get(i) or ('Off' if i==11 else f'−{i-2}' if i<11 else f'+{i-11}')
        if n!=0x615: K[n]=mono(40,48,midden(tekst(s,24,mx=38),40,32.5))
    for i in range(9): K[0x736+i]=mono(40,48,(lambda v,b:schuif(v,40-b-1,33) if i==0 else schuif(v,1,33))(*tekst('C' if i==0 else str(i-1),27)))
    # opnamescherm
    for n,s in ISOS.items(): K[n]=mono(60,48,schuif(tweeregels('ISO',s,12,23,mx=57)[0],58-tweeregels('ISO',s,12,23,mx=57)[1],39))
    for n,s in ISOA.items(): t=tweeregels('Auto',s,12,23,mx=57); K[n]=mono(60,48,schuif(t[0],58-t[1],39))
    for n,s in ISOB.items(): t=tweeregels('ISO Auto',s,12,23,mx=76); K[n]=mono(80,48,schuif(t[0],78-t[1],39))
    for n,s in {0x31c:'DR 100',0x31d:'DR 1600',0x31e:'DR 200',0x31f:'DR 400',0x320:'DR 800'}.items(): v,b=tekst(s,20,mx=74); K[n]=mono(80,48,schuif(v,77-b,31),rand=True)
    for n,s in HFILM.items(): K[n]=mono(60,48,midden(heel(s,17.5) if n in FILMX else tekst(s,17.5,mx=57),60,punten.FILMLIJN),rand=True)
    for n,s in {0x255:'1:1',0x256:'16:9',0x25a:'3:2',0x25c:'4:3'}.items(): K[n]=mono(60,48,midden(tekst(s,20,mx=56),60,31),rand=True)          # beeldverhouding bij weergave
    K[0x5f2]=mono(20,48,midden(tekst('x',20),20,31),rand=True)          # maalteken in de afmetingen van een panorama
    for n,s in HMAAT.items(): K[n]=mono(60,48,midden(tekst(s,26,mx=56),60,33),rand=True)
    for n,s in ((0x3a6,'AF-C'),(0x3a9,'AF-S'),(0x3ab,'Auto'),(0x3da,'MF')): K[n]=mono(60,24,midden(tekst(s,16,'R'),60,18),rand=True)
    for n,s in ((0x5d7,'A'),(0x5d9,'C'),(0x5da,'M'),(0x5dc,'P'),(0x5de,'S')): K[n]=mono(80,48,midden(tekst(s,36),80,37),rol='achter')
    # sluitertijd en diafragma: HUD-waarde uit ui-ontwerp-v3 (Light 38), links in het vak; hook_cijfer schuift de tekens tegen elkaar
    for i in range(10): K[0x40d+i]=mono(40,96,tekst(str(i),CIJFER,y=CBASIS,tol=.12)[0])
    K[0x417]=mono(40,96,tekst('.',CIJFER,y=CBASIS,tol=.12)[0]); K[0x418]=mono(20,96,tekst('.',CIJFER,y=CBASIS,tol=.12)[0]); K[0x419]=mono(40,96,tekst('"',CIJFER,y=CBASIS,tol=.12)[0])
    for n,s in KLEIN.items(): K[n]=mono(45,36,midden(tekst(s,15,'R',mx=43),45,24))
    K[0x81a]=mono(45,36,schuif(schaal(wekker(),.85),13,26)); K[0x361]=mono(45,36,[kaderrond(9,8,27,20,1,1.1)]+[rect(9+9*i,8,1.1,20) for i in (1,2)]+[rect(9,8+20/3*i,27,1.1) for i in (1,2)])
    # lichtmeting, belichtingscorrectie, batterij, diafragmaletter
    haak=lambda w: [rect(8,8,1.6,32),rect(8,8,8,1.6),rect(8,38.4,8,1.6),rect(w-9.6,8,1.6,32),rect(w-16,8,8,1.6),rect(w-16,38.4,8,1.6)]
    K[0x7d9]=mono(60,48,haak(60)+[ring(30,24,11.5,1.6),schijf(30,24,4.5)],rand=True); K[0x7da]=mono(60,48,haak(60)+[schijf(30,24,4.5)],rand=True); K[0x7dc]=mono(60,48,haak(60),rand=True)
    K[0x7bb]=mono(60,48,[kaderrond(10,8,40,32,2.5,1.5),lijn(15,36,45,12,1.2),rect(16,17,9,1.5),rect(19.75,13.25,1.5,9),rect(35,32,9,1.5)],rand=True)
    def accu(w,n): 
        x=w-52; return [kaderrond(x,12,46,24,2.5,1.5),rect(x-4,19,2.6,10)]+[rect(x+33-12*i,17,8,14) for i in range(n)]
    K[0x295]=mono(60,48,accu(60,3),rand=True); K[0x294]=mono(60,48,accu(60,2),rand=True); K[0x293]=mono(80,48,schuif(accu(60,1),10,0),rand=True)
    K[0x42c]=mono(40,48,schuif(tekst('1/',CIJFER,y=CBASIS-47,tol=.12)[0],40-tekst('1/',CIJFER)[1],0))          # vak '1/' begint op (105,395)
    K[0x3c0]=mono(20,72,tekst('F',CIJFER,x=0,y=CBASIS-23,tol=.12)[0])          # vak F begint op y=371, de cijfers op y=348
    # snelmenu: scherpstelveld en flits
    K[0x731]=mono(80,48,[kaderrond(18,8,44,32,1.5,1.4),kaderrond(33,18,14,12,1,1.3),poly((23,24),(28,20),(28,28)),poly((57,24),(52,20),(52,28)),poly((40,11),(44,15),(36,15)),poly((40,37),(44,33),(36,33))]); K[0x732]=mono(80,48,[kaderrond(18,8,44,32,1.5,1.4),rect(24,18,9,1.4),rect(27.8,14.2,1.4,9)])
    def bolt(x,y,s=1): P=((9,0),(0,17),(7,17),(3,32),(17,11),(9.5,11),(14,0)); return [lijn(x+a[0]*s,y+a[1]*s,x+b[0]*s,y+b[1]*s,1.5) for a,b in zip(P,P[1:]+P[:1])]
    K[0x752]=mono(80,48,bolt(31.5,8))
    for n,t in ((0x751,'Auto'),(0x754,'Rear'),(0x756,'Slow')): K[n]=mono(80,48,bolt(34,4,.75)+midden(tekst(t,13,'R'),80,42))
    # scherpstelvelden: zelfde plaatsen als de firmware, dunne kruisjes en hoeken
    g=Gv(340,240); V=[]
    for x,y in VELDEN: V+=[rect(x-3.5,y-.5,7,1),rect(x-.5,y-3.5,1,7)]
    for x,sx in ((2,1),(338,-1)):
        for y,sy in ((14,1),(240-.01,-1)): V+=[rect(min(x,x+sx*22),y if sy>0 else y-1.2,22,1.2),rect(x if sx>0 else x-1.2,min(y,y+sy*22),1.2,22)]
    g.vormen(V,g.kleur(0,0,0)); K[0x3aa]=(g,340,240,1)
    # beeldteller, tab van Extra, keuzestrook (DISP, AE, DRIVE)
    for i,n in enumerate(TELLER): K[n]=mono(20,36,tekst(str(i),TELLERPX,y=27,tol=.12)[0],rand=True)
    for i,n in enumerate(TABS): K[n]=tab('fuji',0,i)
    for n,lijn_ in ((0x598,True),(0x597,False)):
        g=Gv(20,24); g.rechthoek(0,0,20,24,g.kleur(PAN,PAN,PAN,.86))
        if lijn_: g.rechthoek(0,0,20,1,g.kleur(LN,LN,LN))
        K[n]=(g.bytes(),20,24,2)
    g=Gv(20,24); g.rechthoek(0,0,20,24,g.kleur(PAN,PAN,PAN,.86)); K[0x6e7]=(g.bytes(),20,24,2)          # kolom met standen van DRIVE
    g=Gv(20,48); g.rechthoek(0,1,20,47,g.kleur(BAR,BAR,BAR)); g.rechthoek(0,45,20,3,g.kleur(*OR)); q=(g.bytes(),20,48,2)
    for n in (0x75,0x7b,0x81): K[n]=q
    # STANDARD: letters en cijfers wit op de zwarte balk, schaal en tekens op een donker, doorschijnend vlak zodat ze ook op een licht livebeeld leesbaar zijn
    S=dict(STD); PN=(0,0,0,.6)
    def chip(w,h,V,*vak):
        g=Gv(w,h)
        if vak: g.rechthoek(*vak,g.kleur(*PN))
        if V: g.vormen(V,g.kleur(0,0,0))
        return g.bytes(),w,h,1
    for i,t in enumerate([*'0123456789','.','.','"','F']): K[STDCIJFER[i][1]]=mono(28,48,tekst(t,CIJFER,y=SBASIS,tol=.12)[0])
    for (_,n),t in zip(STDLETTER,'AMPS'): K[n]=mono(60,48,midden(tekst(t,36),60,SBASIS))
    K[S[0x87]]=leeg(60,48)          # geen eigen plaat meer: de strook loopt door
    K[S[0x520]]=chip(40,48,[kaderrond(7,12,27,22,2.5,1.4),lijn(11.5,31,29.5,15,1.2),rect(11.5,18,7,1.4),rect(14.3,15.2,1.4,7),rect(23.5,28,7,1.4)],0,4,40,44)
    V=[rect(26.4,24-.6,1.2,96+1.2)]
    for i in range(-6,7): y=72+8*i; V.append(rect(19.5,y-.6,7,1.2) if i%3==0 else rect(23.4,y-.5,3.1,1))
    for i,t in enumerate('21012'):          # het teken apart, op hele punten: een staande streep van 1 punt kan anders tussen twee beeldpunten vallen
        v,b=tekst(t,11.5,'R'); V+=schuif(v,17-b,24+24*i+4.1)
        if i!=2: V.append(rect(4,24+24*i-.6,5,1.2))
        if i<2: V.append(rect(5.9,24+24*i-2.5,1.2,5))
    K[S[0x496]]=chip(40,144,V,0,0,40,144)
    K[S[0x521]]=chip(40,48,[rect(28.6,21.6,9,4.8)])          # wijzer; het beeld van de firmware wist met een doorzichtig vlak de schaal eronder
    K[S[0x80f]]=chip(20,48,[poly((15,18.4),(15,27.6),(10,23))]); K[S[0x810]]=chip(20,48,[poly((12,18.4),(17,23),(12,27.6))])
    v,b=tekst('F',CIJFER,y=SBASIS,tol=.12); K[S[0x4b9]]=mono(80,48,v+[rect(b+2+14*i,SBASIS-12.5,10,1.8) for i in range(3)])
    K[S[0x50e]]=chip(60,48,midden(tekst('MF',18,'R'),52,31),4,10,44,28)
    K[S[0x50c]]=chip(40,48,[lijn(*a,*b,1.4) for a,b in (((13,11),(13,19)),((13,19),(20,25)),((20,25),(27,19)),((27,19),(27,11)),((27,11),(23.4,15.6)),((23.4,15.6),(20,10)),((20,10),(16.6,15.6)),((16.6,15.6),(13,11)),((20,25),(20,37)),((20,37),(12.5,29.5)),((20,37),(27.5,29.5)))],4,4,32,40)
    # strook over de volle breedte, y 426-480: het beeld begint op y 408 (cel 0x12); 80 % zwart, want bij 60 % is rood op een licht livebeeld niet leesbaar (1,4 op 1). V4.3 zet hem op 40 % met een rand om de tekens, zie onderaan
    g=Gv(640,72); g.rechthoek(0,18,640,54,g.kleur(0,0,0,.8)); K[BAND]=(g.bytes(),640,72,2)
    g=Gv(20,24); g.rechthoek(0,0,20,24,g.kleur(.93,.93,.93,.3)); K[VELD]=(g.bytes(),20,24,2)
    # HUD van CUSTOM: tekeningen uit de set van V4.3 (hud/hudset.json)
    for s,q in json.load(open(W+'hud/hudset.json')).items():
        n=int(s,16); g=Gv(q['w'],q['h']); g.verven=[tuple(x) for x in q['verven']]
        for v_,L in q['paden']:
            P=[]
            for b,x,y in L:
                b=bytes.fromhex(b)
                if b not in Gv.VORM: Gv.VORM[b]=len(Gv.LIJST); Gv.LIJST.append(b)
                P.append((Gv.VORM[b],x,y))
            if n in OPSTROOK and g.verven[v_][3]<255: continue          # geen tweede vlak op de strook
            g.paden.append((v_,P))
        K[n|LIVE]=(g.bytes(),q['w'],q['h'],q['soort'])
    for i,n in enumerate(TELLER): K[n|LIVE]=chip(20,36,tekst(str(i),TELLERPX,y=27,tol=.12)[0],0,0,TELLERSTAP,36)
    K[0x7a9|LIVE]=chip(40,48,midden(tekst('Chrome',12.5,'R',mx=37),40,29),0,4,40,40)
    # platen van het opnamescherm: donkere, doorschijnende band in plaats van grijze blokken
    g=Gv(640,96); g.rechthoek(0,0,640,96,g.kleur(0,0,0,.62)); K[0x8a]=(g.bytes(),640,96,2)
    g=Gv(180,312); g.rechthoek(0,0,84,276,g.kleur(0,0,0,.40)); K[0x89]=(g.bytes(),180,312,2)
    import groepen; K.update({n:v for n,v in groepen.beelden().items()})          # V4.3: iconenset, schakelaar per groep (stijl/iconen/groepen.py)
    if 1 in groepen.aan(): K.update(drive.beelden())          # V4.3: iconen van de DRIVE-lijst (stijl/iconen/drive.py)
    K.update(groepen.hudvarianten())
    K.update(groepen.zoekervarianten())          # schakelaar 4: optische zoeker
    if 2 in groepen.aan():          # V4.3: strook 40 % in plaats van 80 %, met een donkere rand om elk teken erin (stijl/iconen/strook.py)
        import strook; g=Gv(640,72); g.rechthoek(0,18,640,54,g.kleur(0,0,0,strook.DEKKING)); K[BAND]=(g.bytes(),640,72,2)
        for (_,n),t in zip(STDCIJFER,[*'0123456789','.','.','"','F']): K[n]=mono(28,48,schuif(tekst(t,CIJFER,y=SBASIS,tol=.12)[0],1,0))          # een punt ruimte links voor de rand; hook_cijfer zet het beeld een punt eerder
        for n in [n for _,n in STDCIJFER+STDLETTER]+[S[0x80f],S[0x810],S[0x4b9]]+[n|LIVE for n in sorted(OPSTROOK)]: K[n]=strook.rand(K[n])
        for n,t in zip(WOORDEN,('BULB','----')): K[n]=strook.rand(mono(100,48,tekst(t,CIJFER,y=SBASIS,mx=88,tol=.12)[0]))          # BULB en geen waarde: hook_bulb
        for n in [*ISOS,*ISOA,*ISOB]: K[n|LIVE]=strook.rand(K[n])
    if NIEUW: opname(K)          # nieuw opnamescherm in CUSTOM (K3)
    punten.zet(K)          # dunne strepen op hele beeldpunten (stijl/py/punten.py), PUNTEN=0 = uit
    return K
if __name__=='__main__':
    K=kunst(); print(len(K),'nummers',len({id(v[0]) for v in K.values()}),'beelden, als GVFF',sum(len(b.gvff()) for b in {id(v[0]):v[0] for v in K.values()}.values()),'bytes, grootste',max(len(v[0].gvff()) for v in K.values()),'vormen',len(Gv.LIJST),sum(map(len,Gv.LIJST)))
