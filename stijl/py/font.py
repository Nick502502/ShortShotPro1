"""Bouwt ons hoofdfont (vervangt FONT_LATIN voor talen waarvan alle tekens gedekt zijn). Tekens zonder dunne vorm krijgen de stockglyph."""
import os,sys,json,struct; W=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))+'/'; sys.path[:0]=[W+'py',W+'ref']
import fdl; from omtrek import *
KAP,BASIS,VERH,K0=132,200,36/30,0.7165
TOL=0.8; SPATIE=-50          # de firmware telt zelf ongeveer 2,4 px per letter bij; zonder correctie staat Lato te wijd
LICHT={int(k):v for k,v in json.load(open(W+'letters/outline_light.json')).items()}
NORM={int(k):v for k,v in json.load(open(W+'letters/outline_regular.json')).items()}
SMAL={0x80+i:ch for i,ch in enumerate('Chrome')}; SMALX,SMALE=0.84,-70      # 'Chrome' in smalle letters op vrije codes: past in dezelfde vakken als 'Provia'
def glyf(c,kap=KAP,sx=1.0,bron=LICHT,extra=0.0):
    """dunne glyph -> (bytes, breedte in 1/1000 em)"""
    a,segs=bron[c]; s=kap/K0; K=zet(kwad(segs),s*VERH*sx,s,0,BASIS); d=0
    if K: K=vereenvoudig(K,TOL); d=max(0.0,-kader(K)[0])
    K=zet(K,1,1,d,0); adv=(a*s*VERH*sx+d)/256*1000+extra; return fdl_glyph(K,adv),round(adv)
def hoofd(dun,verslag=None,basis=0x360000):
    """basis = RAM-adres van dit font. Tekens buiten 'dun' verwijzen naar het stockfont dat de firmware zelf op 0x5b0000 laadt."""
    F=fdl.load('LATIN'); st=F.d; n=max(c for c in range(F.n-1) if F.entry(c))+1; data=b''; tab=[]; T=dict(dun=0,stock=0)
    n=max(n,max(dun)+1)
    for c in range(n):
        o=len(data); e=F.entry(c) if c<F.n-1 else None; k=0
        if c in SMAL: data+=glyf(ord(SMAL[c]),sx=SMALX,extra=SMALE)[0]; k=1; T['dun']+=1
        elif c in dun: data+=glyf(c,extra=SPATIE)[0]; k=1; T['dun']+=1
        elif e: k=e[0]; o=None; T['stock']+=1
        tab.append((o,k,c))
    tab.append((len(data),0,n)); kop=bytearray(st[:F.table]); struct.pack_into('<H',kop,0x1c,n+1); d0=F.table+4*len(tab)
    SO=struct.unpack_from(f'<{F.n}I',st,F.table); tab=[(o if o is not None else (0x5b0000+F.data0+(SO[c]&0xffffff))-(basis+d0))|k<<24 for o,k,c in tab]
    for o in (0x22,0x28,0x2e): pass
    oud=struct.pack('<I',F.data0); i=0
    while (i:=kop.find(oud,i))>=0: kop[i:i+4]=struct.pack('<I',d0); i+=4      # alle verwijzingen naar het begin van de glyphdata
    if verslag is not None: verslag.update(T,bytes=d0+len(data),codes=n)
    return bytes(kop)+struct.pack(f'<{len(tab)}I',*tab)+data
def keuze():
    J=json.load(open(W+'letters/tekens.json'))
    return {c for c in J['latin'] if c in LICHT}|{c for c in [*range(0x20,0x7f),*range(0xa0,0x100)] if c in LICHT}
if __name__=='__main__':
    v={}; f=hoofd(keuze(),v); print(v); open(W+'out/font_dun.fdl','wb').write(f)
