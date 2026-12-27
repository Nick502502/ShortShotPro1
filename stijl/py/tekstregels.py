"""Weergaveregels voor bankteksten (de taalbank zelf blijft ongemoeid): Python-tweeling van de ARM-code in patch/code.rs.
1. waarde-icoon -> gewone letters (alleen in talen met ons dunne font); 2. icoontje voor een tekst weg; 3. zinskapitalen (alleen talen in ZIN)."""
import os,sys; W=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))+'/'; sys.path[:0]=[W+'py',W+'ref']
from tekens import BT,teksten,bank,FT
import struct
MAXT=49                                                  # de fontengine van de firmware bewaart hoogstens 50 tekens per tekst
WOORD={0xf2b9:'\x80\x81\x82\x83\x84\x85',0xf049:'Auto 400',0xf04a:'Auto 800',0xf04b:'Auto 1600',0xf04c:'Auto 3200',0xf26e:'Auto 6400',0xf056:'L',0xf057:'M',0xf058:'S',0xf059:'Auto',0xf05a:'RAW',
 0xf060:'16:9',0xf061:'4:3',0xf062:'3:2',0xf1f3:'1:1',0xf163:'16:9',0xf164:'4:3',0xf165:'3:2',0xf1f4:'1:1',0xf065:'DR 100',0xf066:'DR 200',0xf067:'DR 400',0xf068:'DR 800',0xf181:'DR 1600',
 0xf06a:'Provia',0xf06b:'Velvia',0xf06c:'Astia',0xf201:'Neg H',0xf202:'Neg S',0xf06d:'Mono',0xf1b4:'M+Ye',0xf1b3:'M+R',0xf1b5:'M+G',0xf06e:'Sepia',0xf06f:'Provia',0xf070:'Velvia',0xf071:'Astia',
 0xf1c4:'K',0xf09a:'HD ',0xf1b2:'Full HD ',0xf10c:'Auto',0xf130:'±',0xf1af:'+',0xf1b0:'-',0xf131:'1/3',0xf132:'2/3',0xf1ad:'1',0xf1ae:'2',0xf1c3:'0',0xf1d0:'3',0xf1ca:' ',0xf1db:' ',
 0xf704:'English',0xf705:'Français',0xf706:'Deutsch',0xf707:'Español',0xf708:'Italiano',0xf70b:'Nederlands',0xf70c:'Português',0xf70d:'Русский',0xf70f:'Türkçe',0xf711:'Česky',0xf712:'Magyar',0xf713:'Polski',0xf714:'Svenska',0xf715:'Slovenčina',0xf716:'Dansk',0xf717:'Norsk',0xf718:'Suomi',0xf71a:'Ελληνικά',0xf71b:'Lietuviškai',0xf71c:'Українська',0xf71e:'BHS Indo',0xf71f:'Română',0xf720:'Tiếng Việt',0xf722:'Latviski',0xf723:'Български',0xf724:'Srpski',0xf725:'Қазақ'}
HOUD={*range(0xf000,0xf00c),0xf02c,0xf05a,0xf057,0xf058,0xf0bb,0xf127,0xf129,0xf12a,0xf1a6,0xf178,0xf200,0xf22f,0xf1fb,0xf1fc,0xf107,*range(0xf06f,0xf072)}      # icoon draagt betekenis: blijft staan
AFK={1:'AC CCW CW ACE AE AEB AEL AF AFL AM AWB BKT DD DOF DPOF DR EV EVF EXR FN GPS HD HDMI HH II III IR ISO JPEG LCD LED LMO MF MM NR NTSC OK OVF PAL PB PC PM PRO PTP RAW RGB SD SET-UP SP SR USB WB YY'.split(),
     9:'AC AE BKT HF TL AF AFL AEL AM AWB DD DPOF DR EV EVF EXR FN GPS HD HDMI II III IR ISO JJ JPEG LCD LED LMO MF MM NR NTSC OK OVF PAL PC PM PRO PTP RAW RGB SD SP SR USB WB YY'.split()}
NAAM={1:'FACEBOOK FUJIFILM YOUTUBE'.split(),9:'FACEBOOK FUJIFILM YOUTUBE'.split()}      # eigennamen: altijd een hoofdletter
ZIN=(1,9)
def hoofdletter(c): return 0x41<=c<=0x5a or 0xc0<=c<=0xde and c!=0xd7
def letter(c): return 0x41<=c<=0x5a or 0x61<=c<=0x7a or 0xc0<=c<0x250 and c not in(0xd7,0xf7) or 0x370<=c<0x2000 or 0x3041<=c<0xd800 or 0xfb1d<=c<0xff00
def dun(t): return FT[t['font_type']]=='LATIN'
def vervolg(t):
    """offsets (in de bank) van tekstdelen die een zin voortzetten: geen hoofdletter aan het begin"""
    b=bank(t); T=int(t['table_bank_offset'],16); r=set(); eerste=set()
    for i in range(1,0x69d):
        _,n,p=struct.unpack_from('<HHI',b,T+i*8); vorig=''
        for k in range(n):
            q=struct.unpack_from('<I',b,p-0x4f0000+12*k)[0]-0x4f0000; e=q
            while b[e:e+2]!=b'\0\0': e+=2
            s=b[q:e].decode('utf-16le','replace').strip()
            if k and vorig and vorig[-1] not in '.!?:' and s[:1].isalpha(): r.add(q)
            else: eerste.add(q)
            vorig=s
    return sorted(r-eerste)
def alnum(c): return letter(c) or 0x30<=c<=0x39
def regel(s,taal,is_dun,verv=False,vanbank=True,staart=False):
    """s = str (letterlijk uit de bank); geeft de weer te geven str"""
    c=[ord(x) for x in s]; vast=0x10000                       # bit 16: teken uit de woordenlijst, hoofdletters blijven
    if vanbank and len(c)>=2 and 0xf000<=c[0]<0xf700 and c[0] not in HOUD and (letter(c[1]) or c[1]>>8==0xf7): c=c[1:]
    if is_dun:
        o=[]; w=False                                         # w: vorige stuk kwam uit de woordenlijst
        for i,x in enumerate(c):
            if 0xe120<=x<0xe200 and x!=0xe180: q=[x-0xe100]; n=False
            elif 0xf06a<=x<=0xf06c and i+1<len(c) and c[i+1]==x+5: continue         # filmicoon gevolgd door dezelfde filmnaam
            elif x in WOORD: q=[ord(y)|vast for y in WOORD[x]]; n=True
            else: q=[x]; n=False
            if w and o and alnum(o[-1]&0xffff) and alnum(q[0]&0xffff): o.append(0x20)
            o+=q; w=n
        if len(o)>MAXT: return s
        c=o
    if taal in ZIN and vanbank:
        A=AFK[taal]; i=0; begin=staart or not verv
        while i<len(c):
            x=c[i]
            if x&vast: begin=False; i+=1; continue
            if not letter(x):
                if 0x30<=x<=0x39: begin=False
                elif (x==0x29 or 0xf000<=x<0xf800) and i+1<len(c) and letter(c[i+1]): begin=True      # vlak na ')' of een knopicoon
                elif x in (0x21,0x3f): begin=True
                i+=1; continue
            j=i
            while j<len(c) and letter(c[j]) and not c[j]&vast: j+=1
            w=''.join(map(chr,c[i:j])); n=j-i; caps=all(hoofdletter(y) for y in c[i:j]); na=c[j]&0xffff if j<len(c) else 0
            houd=w in A or w=='DISP' and na!=0x2e or w=='IS' and c[j:j+5]==[0x20,0x4d,0x4f,0x44,0x45]
            if caps and not houd and (n>=2 or not begin and (w=='A' and (i==0 or c[i-1]==0x20) and na in (0,0x20) or i and c[i-1]==0x27)):
                for k in range(i+(1 if begin or w in NAAM[taal] else 0),j): c[k]+=0x20
            begin=staart or taal==1 and na==0x2e and n>=5 and j+1<len(c) and c[j+1]==0x20; i=j
    return ''.join(chr(x&0xffff) for x in c)
if __name__=='__main__':
    t=BT[int(sys.argv[1])]; V=set(vervolg(t)); b=bank(t); T=int(t['table_bank_offset'],16); u={}
    print('vervolgdelen',len(V))
    for i in range(1,0x69d):
        _,n,p=struct.unpack_from('<HHI',b,T+i*8); r=[]
        for k in range(n):
            q=struct.unpack_from('<I',b,p-0x4f0000+12*k)[0]-0x4f0000; e=q
            while b[e:e+2]!=b'\0\0': e+=2
            r.append(regel(b[q:e].decode('utf-16le','replace'),t['lang_index'],dun(t),q in V))
        x=' / '.join(r); x=''.join(ch if not 0xe000<=ord(ch)<0xf900 else f'<{ord(ch):x}>' for ch in x)
        if x.strip(): u.setdefault(x,i)
    print(' | '.join(u))
