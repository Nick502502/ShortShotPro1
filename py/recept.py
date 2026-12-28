#!/usr/bin/env python3
"""Receptformaat X-Pro 1, versie 2: leesbaar bronbestand <-> binaire bank.

Gebruik: recept.py maak BRON.txt UIT.bin [--blad N]     recept.py toon BANK.bin     recept.py formaat

Instellingen en waarden mogen in het Engels (color = +2, wb = daylight, iso = keep) of in het Nederlands (kleur, daglicht, laat).
Bank = kop van 64 bytes + 64 plaatsen van 64 bytes = 4160 bytes. Alles little-endian.
Versie 2 (kaart versie 4): byte 8-11 van de kop = CRC-32 van alles achter de kop, zodat het HELE bestand gecontroleerd wordt; verder gelijk aan versie 1, met Classic Chrome als film erbij (opslagcode 13, uit lineup()); een kaart zonder Classic Chrome slaat zo'n recept over.
De grenzen hieronder staan ook in crate/src/recept.rs; proef/formaat.py vergelijkt beide.
"""
import re, struct, sys, zlib
VERSIE = 2; RECVERSIE = 1; REC = 64; MAXN = 64; KOP = 64; BANK = KOP + REC * MAXN; PERBLAD = 7
LAAT = 0x7f                                   # "laat staan wat de camera nu heeft"
TITEL = 20
# naam -> (byte-offset, soort). Soort: enum-tabel, of (laag, hoog) voor een getal met teken.
FILM = {'provia': 0, 'astia': 1, 'velvia': 2, 'mono+r': 3, 'mono+ye': 4, 'mono+g': 5, 'mono': 6, 'sepia': 7, 'proneg std': 0xb, 'proneg hi': 0xc, 'classic chrome': 0xd}
FILM_X = {'classic neg': 1, 'nostalgic neg': 2, 'eterna': 3, 'bleach bypass': 4, 'reala ace': 5, 'acros': 6, 'acros+ye': 7, 'acros+r': 8, 'acros+g': 9}      # onze extra films (onze/films.py): op byte 24 staat de film van de camera waarop ze steunen, op byte 37 dit nummer; een kaart die ze niet kent, neemt dus die film
FILM_STEUN = {1: 0, 2: 0, 3: 0, 4: 0, 5: 0, 6: 6, 7: 4, 8: 3, 9: 5}; FILM_NR = 37; FILM.update({n: 0x20 + v for n, v in FILM_X.items()})
DR = {'auto': 0, '100': 1, '200': 2, '400': 3}
WB = {'auto': 0, 'daglicht': 1, 'schaduw': 2, 'tl1': 3, 'tl2': 4, 'tl3': 5, 'gloeilamp': 6, 'onderwater': 7, 'kelvin': 8, 'eigen meting': 9}
KELVIN = [2500, 2550, 2650, 2700, 2800, 2850, 2950, 3000, 3100, 3200, 3300, 3400, 3600, 3700, 3800, 4000, 4200, 4300, 4500, 4800, 5000, 5300, 5600, 5900, 6300, 6700, 7100, 7700, 8300, 9100, 10000]
ISO = {str(v): k for k, v in enumerate((200, 250, 320, 400, 500, 640, 800, 1000, 1250, 1600, 2000, 2500, 3200, 4000, 5000, 6400))}
EFFECT = {'laat': 0, 'zwak': 1, 'sterk': 2, 'uit': 3}            # halation en grain: laat = de keuze op de pagina Extra; 1 en 2 zijn de codes van de rekenkern
VELDEN = {  # bestandsnaam: (offset, tabel of grenzen)
    'film': (24, FILM), 'dr': (25, DR), 'wb': (26, WB), 'kelvin': (27, 'kelvin'), 'wb_rood': (28, (-9, 9)), 'wb_blauw': (29, (-9, 9)),
    'kleur': (30, (-2, 2)), 'scherpte': (31, (-2, 2)), 'lichten': (32, (-2, 2)), 'schaduwen': (33, (-2, 2)), 'ruis': (34, (-2, 2)), 'iso': (35, ISO),
    # gereserveerd voor latere firmware: worden bewaard, de camera doet er nu niets mee
    'look': (40, (0, 126)), 'look_sterkte': (41, (0, 100)), 'halation': (42, EFFECT), 'halation_straal': (43, (0, 3)), 'grain': (44, EFFECT), 'grain_grootte': (45, (0, 3))}
ENGELS = {'film simulation': 'film', 'dynamic range': 'dr', 'white balance': 'wb', 'wb red': 'wb_rood', 'wb blue': 'wb_blauw', 'color': 'kleur', 'colour': 'kleur', 'sharpness': 'scherpte',
          'grain effect': 'grain', 'highlight': 'lichten', 'shadow': 'schaduwen', 'noise reduction': 'ruis', 'nr': 'ruis'}
RUIS_UIT = -3; RUIS_VLAG = 36           # ruis = off: op byte 34 blijft -2 staan en op byte 36 komt 1, zodat een kaart zonder Off gewoon -2 neemt
WAARDEN = {'keep': 'laat', 'weak': 'zwak', 'strong': 'sterk', 'off': 'uit', 'daylight': 'daglicht', 'shade': 'schaduw', 'fluorescent1': 'tl1', 'fluorescent2': 'tl2', 'fluorescent3': 'tl3', 'incandescent': 'gloeilamp', 'underwater': 'onderwater', 'custom': 'eigen meting',
           'pro neg. std': 'proneg std', 'pro neg. hi': 'proneg hi', 'monochrome': 'mono', 'classic neg.': 'classic neg', 'classic negative': 'classic neg', 'nostalgic neg.': 'nostalgic neg', 'eterna bleach bypass': 'bleach bypass'}
RESERVE = ('look', 'look_sterkte', 'halation_straal', 'grain_grootte')
NUL = RESERVE + ('halation', 'grain', 'wb_rood', 'wb_blauw')          # niet ingevuld = 0
class Fout(ValueError): pass

def waarde(veld, s):
    o, t = VELDEN[veld]; s = s.strip().lower(); s = WAARDEN.get(s, s)
    if s == 'laat' and veld not in NUL: return LAAT
    if s == 'uit' and veld == 'ruis': return RUIS_UIT
    if t == 'kelvin':
        s = s.rstrip('k').strip()
        if not s.isdigit() or int(s) not in KELVIN: raise Fout(f'kelvin "{s}" kan niet; kies uit {", ".join(map(str, KELVIN))}')
        return 30 - KELVIN.index(int(s))
    if isinstance(t, dict):
        if s.startswith('dr') and veld == 'dr': s = s[2:].strip()
        if s not in t: raise Fout(f'{veld} "{s}" kan niet; kies uit {", ".join(t)}, laat' )
        return t[s]
    if not re.fullmatch(r'[+-]?\d{1,3}', s): raise Fout(f'{veld} "{s}" is geen heel getal')
    v = int(s)
    if not t[0] <= v <= t[1]: raise Fout(f'{veld} = {v} valt buiten {t[0]}..{t[1]}')
    return v

def pak(titel, **v):
    """Recept -> 64 bytes. Waarden zijn al opslagcodes/getallen (zie waarde())."""
    b = bytearray(REC); b[0:4] = bytes([0x52, RECVERSIE, 1, 0])
    try: t = titel.encode('latin-1')
    except UnicodeEncodeError: raise Fout(f'titel "{titel}" bevat een teken dat niet kan')
    if not 1 <= len(t) <= TITEL: raise Fout(f'titel "{titel}": 1 tot {TITEL} tekens, dit zijn er {len(t)}')
    if any(c < 0x20 or 0x7f <= c < 0xa0 for c in t): raise Fout('titel bevat een stuurteken')
    b[4:4 + len(t)] = t
    for n, (o, _) in VELDEN.items():
        b[o] = v.get(n, 0 if n in NUL else LAAT) & 0xff
    if v.get('ruis') == RUIS_UIT: b[34], b[RUIS_VLAG] = 0xfe, 1
    if 0x20 < b[24] < 0x2a: b[FILM_NR] = b[24] - 0x20; b[24] = FILM_STEUN[b[FILM_NR]]
    if b[26] == 8 and b[27] == LAAT: raise Fout(f'"{titel}": wb = kelvin vraagt ook een regel kelvin = ...')
    if b[26] == LAAT and (b[28] or b[29]): raise Fout(f'"{titel}": wb_rood/wb_blauw vraagt ook een wb')
    struct.pack_into('<I', b, 60, zlib.crc32(bytes(b[:60])))
    return bytes(b)

def bank(recs, blad=0):
    if len(recs) > MAXN: raise Fout(f'{len(recs)} recepten, hoogstens {MAXN}')
    bladen = (len(recs) + PERBLAD - 1) // PERBLAD
    if not 0 <= blad <= bladen: raise Fout(f'startblad {blad} bestaat niet (0-{bladen})')
    k = bytearray(KOP); k[0:4] = b'XPRB'; struct.pack_into('<BBBB', k, 4, VERSIE, REC, len(recs), blad)
    r = b''.join(recs) + bytes(REC * (MAXN - len(recs)))
    struct.pack_into('<I', k, 8, zlib.crc32(r)); struct.pack_into('<I', k, 60, zlib.crc32(bytes(k[:60])))
    return bytes(k) + r

def lees(tekst):
    """Bronbestand -> lijst (titel, {veld: code}). Fouten noemen het regelnummer."""
    uit = []; cur = None; eerder = {}
    for n, r in enumerate(tekst.lstrip('﻿').splitlines(), 1):
        r = r.split('#', 1)[0].strip()
        if not r: continue
        try:
            if r.startswith('['):
                if not r.endswith(']'): raise Fout('] ontbreekt')
                t = r[1:-1].strip()
                if t.lower() in eerder: raise Fout(f'titel "{t}" bestaat al op regel {eerder[t.lower()]}')
                eerder[t.lower()] = n; cur = {}; uit.append((t, cur)); pak(t)
            else:
                if cur is None: raise Fout('eerst een titel tussen [ ]')
                k, s, v = r.partition('='); k = ' '.join(k.lower().replace('_', ' ').split()); k = ENGELS.get(k, k).replace(' ', '_')
                if not s: raise Fout('= ontbreekt')
                if k not in VELDEN: raise Fout(f'onbekende instelling "{k}"; bekend: {", ".join(VELDEN)}')
                if k in cur: raise Fout(f'{k} staat er twee keer')
                cur[k] = waarde(k, v)
        except Fout as e: raise Fout(f'regel {n}: {e}') from None
    if not uit: raise Fout('geen recepten gevonden')
    for t, v in uit:
        if all(v.get(k, LAAT) == LAAT for k in list(VELDEN)[:12] if not k.startswith('wb_')) and not v.get('halation') and not v.get('grain'): raise Fout(f'"{t}" is leeg')
    return uit

GRENZEN = {24: {v for v in FILM.values() if v < 16}, 25: set(range(4)), 26: set(range(10)), 27: set(range(31)), 28: range(-9, 10), 29: range(-9, 10),
           30: range(-2, 3), 31: range(-2, 3), 32: range(-2, 3), 33: range(-2, 3), 34: range(-2, 3), 35: set(range(16)), 42: range(4), 44: range(4)}
def geldig(b):
    """Zelfde oordeel als de cameracode (recept.rs: lees)."""
    if len(b) != REC or b[0] != 0x52 or b[1] != RECVERSIE or b[2] != 1 or b[3] != 0 or b[4] == 0: return False
    if struct.unpack_from('<I', b, 60)[0] != zlib.crc32(b[:60]): return False
    for o, g in GRENZEN.items():
        v = struct.unpack_from('b', b, o)[0]
        if v == LAAT and o not in (28, 29, 42, 44): continue
        if v not in g: return False
    if b[FILM_NR] and FILM_STEUN.get(b[FILM_NR]) != b[24]: return False
    if b[26] == 8 and b[27] == LAAT: return False
    if b[26] == LAAT and (b[28] or b[29]): return False
    return any(b[o] != LAAT for o in range(24, 36) if o not in (28, 29)) or b[42] != 0 or b[44] != 0

def uitpak(b):
    r = {'titel': b[4:24].split(b'\0')[0].decode('latin-1')}
    for n, (o, t) in VELDEN.items():
        v = struct.unpack_from('b', b, o)[0]
        if v == LAAT: v = 'laat'
        elif isinstance(t, dict): v = next(k for k, x in t.items() if x == v)
        elif t == 'kelvin': v = KELVIN[30 - v]
        r[n] = v
    if b[FILM_NR]: r['film'] = next((n for n, v in FILM_X.items() if v == b[FILM_NR]), r['film'])
    if r['ruis'] == -2 and b[RUIS_VLAG] == 1: r['ruis'] = 'uit'
    return r

def main(a):
    if len(a) >= 3 and a[0] == 'maak':
        L = lees(open(a[1], encoding='utf-8').read()); R = [pak(t, **v) for t, v in L]
        for (t, v), r in zip(L, R):
            if not geldig(r): raise Fout(f'"{t}": interne controle afgekeurd')
            if any(v.get(k) for k in RESERVE): print(f'LET OP "{t}": look of de maat van halation/grain wordt bewaard, maar doet op de camera nog niets')
        b = bank(R, int(a[a.index('--blad') + 1]) if '--blad' in a else 0); open(a[2], 'wb').write(b)
        print(f'{len(R)} recepten, {(len(R) + 6) // 7} bladen, {len(b)} bytes -> {a[2]}')
    elif len(a) == 2 and a[0] == 'toon':
        b = open(a[1], 'rb').read()
        if len(b) != BANK or b[:4] != b'XPRB' or struct.unpack_from('<I', b, 60)[0] != zlib.crc32(b[:60]): raise Fout('geen geldige bank')
        if b[4] != VERSIE: raise Fout(f'bank van versie {b[4]}, hier versie {VERSIE}: opnieuw maken uit RECIPES.TXT')
        if struct.unpack_from('<I', b, 8)[0] != zlib.crc32(b[KOP:]): raise Fout('controlesom van het bestand klopt niet')
        for i in range(b[6]):
            r = b[KOP + i * REC:][:REC]; print(i + 1, uitpak(r) if geldig(r) else 'ONGELDIG')
    else: sys.exit(__doc__)
if __name__ == '__main__':
    try: main(sys.argv[1:])
    except Fout as e: sys.exit('FOUT: ' + str(e))
