"""module.py van module ovf14: manueel scherpstellen in de optische zoeker. Toepassen NA wild-start en NA playknop (adressen van wild-13). Uitleg:.
loep    het instelwiel vasthouden = loep zolang je drukt. Loslaten tijdens het wisselen gaat niet meer verloren; de volgende wissel wacht tot het zoekergordijn stilstaat.
hulp    rustiger scherptehulp: kadertje groen als je terug bent bij het hoogste contrast, geel als de meting vol loopt; eronder een balk die volloopt, met een streep zodra de top gekend is. In STANDARD, CUSTOM en INFO.
hulp_evf hetzelfde op lcd en EVF (niet in de loep).
kader   het lichtkader (en het scherpstelveld) voor een gekozen afstand bij een lens zonder contacten; 0 = zoals Fujifilm. Instelling: byte 0x8ebc04.
helder  automatische helderheid van de aanduidingen in de optische zoeker, ook zonder contacten.
Alles uit = niets gewijzigd. De code komt uit crate/ (ovf.elf, gelinkt op 0x8e9c40)."""
import struct, os
from keystone import Ks, KS_ARCH_ARM, KS_MODE_ARM
HIER = os.path.dirname(os.path.abspath(__file__)) + '/'
AAN = {'loep': 1, 'hulp': 1, 'hulp_evf': 1, 'kader': 1, 'helder': 1}
BAS = {4: 0x774000, 5: 0xe0ec80, 6: 0x1420000}
CODE, CODE_E, WERK, STAND, EIND = 0x8e9c40, 0x8eba00, 0x8eba00, 0x8ebc00, 0x8ebc40
OUD, OUD_E = 0x8e8f80, 0x8e9274                       # zoekercode van 4.6 (onze/zoekermf.py)
DOOD = 0xe7f000f0
BL = lambda van, naar: 0xeb000000 | (naar - van - 8) >> 2 & 0xffffff
DOEL = lambda van, w: van + 8 + (((w & 0xffffff) ^ 0x800000) - 0x800000 << 2)
# haak: (adres, wat er nu geroepen wordt, onze ingang)
HAAK = {'loep': [(0x859d84, 0x8e8f80, 'toets'), (0x85a8b0, None, 'tik')], 'hulp': [(0x10e87f8, 0x8e8f84, 'meting')],
        'kader': [(0x14620d8, 0x1432658, 'dichtbij'), (0x1462174, 0x1432658, 'licht')],
        'helder': [(0x899678, 0x885a9c, 'helder_mag'), (0x8999f4, 0x885a9c, 'helder_mag'), (0x899690, 0x975634, 'helder_stand'), (0x899a20, 0x975634, 'helder_stand')]}
VELD = (0x1455300, 0x8e8f88, 'veld')                  # tekent de hulp en schuift mee met kader
# functies die wij roepen: eerste woord nagekeken
ROEP = {0x859a74: 0xe92d4830, 0x11111e0: 0xe92d4810, 0x14339b8: 0xe92d4830, 0xfa45f8: 0xe92d4810, 0x1432658: None, 0x885a9c: 0xe52db004, 0x975634: None}
WISSEL = {4: [(OUD, OUD_E), (CODE, EIND), (0x859d84, 0x859d88), (0x85a8b0, 0x85a8b4), (0x899678, 0x89967c), (0x899690, 0x899694), (0x8999f4, 0x8999f8), (0x899a20, 0x899a24)],
          5: [(0x10e87f8, 0x10e87fc)], 6: [(0x1455300, 0x1455304), (0x14620d8, 0x14620dc), (0x1462174, 0x1462178)]}
def elf():
    d = open(HIER + 'ovf.elf', 'rb').read(); ph, sh, _, _, pe, pn, se, sn, sx = struct.unpack_from('<IIIHHHHHH', d, 28); uit = None; sym = {}
    for i in range(pn):
        t, off, va, _, fs, ms, *_ = struct.unpack_from('<8I', d, ph + i * pe)
        if t == 1 and ms: assert va == CODE and uit is None and fs == ms, (hex(va), fs, ms); uit = d[off:off + fs]
    S = [struct.unpack_from('<10I', d, sh + i * se) for i in range(sn)]
    for s in S:
        if s[1] == 2:
            n0 = S[s[6]][4]
            for o in range(s[4], s[4] + s[5], 16): n, v = struct.unpack_from('<II', d, o); e = d.index(b'\0', n0 + n); sym[d[n0 + n:e].decode()] = v
    assert CODE + len(uit) <= CODE_E; return uit, sym
def pas_toe(m, sym=None):
    if not any(AAN.values()): return
    plek = lambda a: next((m[k], a - b) for k, b in sorted(BAS.items(), reverse=True) if a >= b)
    def u(a): d, o = plek(a); return struct.unpack_from('<I', d, o)[0]
    def zet(a, w): d, o = plek(a); struct.pack_into('<I', d, o, w)
    code, s = elf(); d, o = plek(CODE)
    assert bytes(d[o:o + EIND - CODE]).replace(struct.pack('<I', DOOD), b'') == b'', 'ovf14: plaats 0x8e9c40 is niet vrij'
    for a, w in ROEP.items(): assert u(a) != DOOD and (w is None or u(a) == w), f'ovf14: functie {a:#x} is anders ({u(a):#x})'
    lijst = [h for k in HAAK if AAN[k] or k == 'hulp' and AAN['hulp_evf'] for h in HAAK[k]]; vorige = DOEL(0x85a8b0, u(0x85a8b0))
    if AAN['hulp'] or AAN['hulp_evf']: lijst.append(VELD)                # kader zonder hulp: het veld schuift niet mee, de balk van wild-13 blijft
    for a, oud, _ in lijst:
        w = u(a); assert w >> 24 == 0xeb, f'ovf14: geen bl op {a:#x}'
        assert DOEL(a, w) == oud if oud else vorige in (0x8f3200, 0x859d8c), f'ovf14: {a:#x} roept {DOEL(a, w):#x}'
    d[o:o + EIND - CODE] = code + bytes(EIND - CODE - len(code))
    struct.pack_into('<IBBB', d, STAND - BAS[4], 0x4649564f, 0, 1 if AAN['hulp'] or AAN['hulp_evf'] else 0, 0 if not AAN['hulp_evf'] else 1 if AAN['hulp'] else 2); struct.pack_into('<I', d, STAND - BAS[4] + 12, vorige)
    for a, _, n in lijst: zet(a, BL(a, s[n]))
    if AAN['loep'] and (AAN['hulp'] or AAN['hulp_evf']):                   # de zoekercode van 4.6 roept nu niemand meer
        d, o = plek(OUD); d[o:o + OUD_E - OUD] = struct.pack('<I', DOOD) * ((OUD_E - OUD) // 4)
