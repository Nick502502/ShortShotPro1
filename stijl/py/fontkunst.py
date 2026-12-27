"""Dunne pictogrammen voor codes in FONT_ICON (knoppen, witbalans, zelfontspanner, volume, scherpstelvelden). -> {code: bytes}; elke glyph met eigen breedte (soort 1).
Cijfers en waarden (DR 100, 3:2, Provia ...) staan hier niet in: die worden gewone letters, zie tekstregels.py."""
import os,sys,json,struct; W=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))+'/'; sys.path[:0]=[W+'py',W+'ref',W+'iconen']
from kunst import *
import fdl, font as _f
SX,SY=256/30,256/36                     # 1 px bij het gewone tekstformaat (30x36 per em) in glypheenheden
_I=fdl.load('ICON'); _lo,_hi,_x,_een=struct.unpack_from('<4H',_I.d,0x802de)
def stockbreedte(c):
    """celbreedte in px bij het gewone formaat; soort 0: 36 px hoog, breedte volgt uit de tabel in FONT_ICON"""
    return 36*_een/struct.unpack_from('<H',_I.d,0x802e6+2*(c-_lo))[0]
def glyph(v,adv,c):
    """-> (soort 1, bytes). Alle codes vanaf U+F000 krijgen hun em (vierkant, W px) uit de breedtetabel van FONT_ICON; een glyph moet daarin passen.
    Soort 1, want bij soort 0 leidt de firmware de lengte af uit de volgende tabelregel en die blijft stock. 16-bits krommen komen in de
    stockfonts niet voor en gaven rommel op het scherm, dus alles blijft binnen 0..255."""
    L=min(kader(k)[0] for k in v); R=max(kader(k)[2] for k in v); b=b''; w=stockbreedte(c); q=255/w; m=max(0,-L); assert R+m<=w,(hex(c),R+m,w)
    for k in v: b+=fdl_blok(zet(k,q,q,m*q,BASIS_/SY*q))[4:]
    b=b'\xfa\0'+struct.pack('<H',len(b))+b; return 1,struct.pack('<hHH',0,round((max(adv,R)+m)/w*1000),len(b))+b
BASIS_=_f.BASIS
def alles():
    R={}; V=1.5                          # kleine witruimte links en rechts
    P=lambda c,vw: R.__setitem__(c,glyph(schuif(vw[0],1,0),vw[1]+2,c))
    P(0xf000,pil('BACK')); P(0xf001,pil('OK',44)); P(0xf002,pil('MENU')); P(0xf003,pil('DISP')); P(0xf200,pil('Q',36)); P(0xf004,pilpijl('v')); P(0xf005,pilpijl('<')); P(0xf006,pilpijl('>')); P(0xf007,pilpijl('^')); P(0xf008,pilpijl('<','>'))
    P(0xf22f,([kaderrond(0,-14,26,8,3.9),lijn(4,-4,22,-4),lijn(8,-1,18,-1)],26))
    I=lambda c,v,b=26: R.__setitem__(c,glyph(schuif(v,1.5,-.5),b+3,c))
    I(0xf077,zon(),24); I(0xf078,schaduw(),26); I(0xf079,lamp(),24); I(0xf07a,tl(1),32); I(0xf07b,tl(2),32); I(0xf07c,tl(3),32); I(0xf07d,water(),26); I(0xf07e,eigenwb(0),26); I(0xf07f,eigenwb(1),33); I(0xf080,eigenwb(2),33)
    I(0xf035,wekker()+letters('2',18,21,0)[0],33); I(0xf036,wekker()+letters('10',17,21,0)[0],41); I(0xf0c5,huis(),24); I(0xf0c4,vliegtuig(),24); I(0xf1c2,rondpijl(),22); I(0xf1c5,rondpijl(False),22)
    for i,c in enumerate((0xf1d2,0xf1d3,0xf1d4),1): I(c,luidspreker(i),13+4*i)
    rooster=lambda n,m,b=27,h=18: [kaderrond(0,-19,b,h,1,1.2)]+[rect(b*i/n-.5,-19,1.1,h) for i in range(1,n)]+[rect(0,-19+h*i/m-.5,b,1.1) for i in range(1,m)]
    I(0xf166,rooster(3,3),27); I(0xf19f,rooster(6,4),27); I(0xf124,[kaderrond(0,-19,27,18,1,1.2),rect(0,-16,27,1.1),rect(0,-5.1,27,1.1)],27)
    import groepen; R.update(groepen.tekens())          # V4.3, zie stijl/iconen/groepen.py
    # scherpstelgebied: dunne kaders
    I(0xf102,[kaderrond(0,-20,30,20,1.5),kaderrond(10,-14.5,10,9,.8),poly((5,-10),(7.6,-12.4),(7.6,-7.6)),poly((25,-10),(22.4,-12.4),(22.4,-7.6))],30)
    I(0xf096,[kaderrond(0,-20,30,20,1.5),lijn(15,-14.5,15,-5.5),lijn(10.5,-10,19.5,-10)],30)
    return R
