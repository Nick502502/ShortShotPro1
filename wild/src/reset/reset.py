"""module.py van module reset15: RESET in het menu zet ook onze eigen instellingen terug. Uitleg:.
Toepassen NA custom14 en ovf14 (adressen van wild-14). Wat er teruggezet wordt staat in lijst.json; een regel erbij is genoeg voor een nieuwe instelling.
soorten in lijst.json: voor (functie roepen voor RESET), nummer (eigen instelnummer: de zetter krijgt 0x1affffff), woord, byte (vast adres krijgt een waarde), blok (woord in het instellingenblok 0x9caf04), blokhalf (half woord daar), na (functie roepen na RESET).
Een andere module kan ook zelf regels aanbieden: extra(regels) voor pas_toe. Alle schakelaars uit = niets gewijzigd."""
import struct, json, os
HIER = os.path.dirname(os.path.abspath(__file__)) + '/'
AAN = {'scherm': 1, 'extra': 1, 'maat': 1, 'recept': 1, 'knoppen': 1, 'lens': 1, 'wacht': 1}          # wacht: onze filmcode vraagt de camera niets terwijl het opnamescherm nog moet openen (zwart scherm na RESET met een extra film)
SOORT = {'voor': 1, 'nummer': 2, 'woord': 3, 'byte': 4, 'blok': 5, 'na': 6, 'blokhalf': 7}
BAS = {2: 0x130000, 4: 0x774000, 5: 0xe0ec80, 6: 0x1420000}
CODE, EIND, N = 0x8e6c00, 0x8e7190, 48
DOOD = 0xe7f000f0
BL = lambda van, naar: 0xeb000000 | (naar - van - 8) >> 2 & 0xffffff
DOEL = lambda van, w: van + 8 + (((w & 0xffffff) ^ 0x800000) - 0x800000 << 2)
HAAK = {0xf18228: (0xf171b0, 'reset_alles'), 0xf17fc4: (0x7935ec, 'reset_blok')}
WOORD = {0x3f3c74: 0xef5eec, 0x8d1114: 0xef5eec}          # adres van 0xef5eec in de filmcode (nazien) en in de receptcode (shift_doorgeven)
WISSEL = {2: [(0x3f3c74, 0x3f3c78)], 4: [(CODE, EIND), (0x8d1114, 0x8d1118)], 5: [(a, a + 4) for a in HAAK]}
MEER = []
def extra(regels): MEER.extend(regels)
def elf():
    d = open(HIER + 'reset.elf', 'rb').read(); ph, sh, _, _, pe, pn, se, sn, sx = struct.unpack_from('<IIIHHHHHH', d, 28); uit = None; sym = {}
    for i in range(pn):
        t, off, va, _, fs, ms, *_ = struct.unpack_from('<8I', d, ph + i * pe)
        if t == 1 and ms: assert va == CODE and uit is None and fs == ms, (hex(va), fs, ms); uit = d[off:off + fs]
    S = [struct.unpack_from('<10I', d, sh + i * se) for i in range(sn)]
    for s in S:
        if s[1] == 2:
            n0 = S[s[6]][4]
            for o in range(s[4], s[4] + s[5], 16): n, v = struct.unpack_from('<II', d, o); e = d.index(b'\0', n0 + n); sym[d[n0 + n:e].decode()] = v
    assert CODE + len(uit) <= EIND; return uit, sym
def pas_toe(m, sym=None):
    if AAN['extra'] and not AAN['wacht']: AAN['extra'] = 0; print('reset15: extra heeft wacht nodig en blijft ook uit (View in black & white terugzetten laat de filmcode net zo goed iets vragen)')
    regels = [r for r in json.load(open(HIER + 'lijst.json')) + MEER if AAN.get(r['schakelaar'], 1)]
    if not any(AAN.values()): print('reset15: alles uit, niets gewijzigd'); return
    plek = lambda a: next((m[k], a - b) for k, b in sorted(BAS.items(), reverse=True) if a >= b)
    def u(a): d, o = plek(a); return struct.unpack_from('<I', d, o)[0]
    code, s = elf(); d, o = plek(CODE)
    assert bytes(d[o:o + EIND - CODE]).replace(struct.pack('<I', DOOD), b'') == b'', 'reset15: plaats 0x8e6c00 is niet vrij'
    for a, (oud, _) in HAAK.items(): w = u(a); assert w >> 24 == 0xeb and DOEL(a, w) == oud, f'reset15: {a:#x} roept {DOEL(a, w):#x}'
    assert u(0xf17fe0) == 0x9caf14 and u(0xf18198) == 0xe35000a5, 'reset15: RESET van 3.82 is anders'
    for a, oud in WOORD.items(): assert u(a) == oud, f'reset15: {a:#x} is anders'
    L = []
    for r in regels:
        a = int(r['adres'], 0)
        if 'als_woord' in r and u(int(r['als_woord'][0], 0)) != int(r['als_woord'][1], 0): print('reset15: overgeslagen, module zit er niet in:', r['naam']); continue
        if 'als_code' in r and u(int(r['als_code'], 0)) in (DOOD, 0, 0xffffffff): print('reset15: overgeslagen, module zit er niet in:', r['naam']); continue
        if r['soort'] in ('voor', 'na'): assert u(a) >> 16 == 0xe92d, f"reset15: {a:#x} ({r['naam']}) is geen begin van een functie"
        if r['soort'] == 'nummer': assert 0x16d <= a <= 0x172 or r.get('eigen'), f'reset15: {a:#x} is geen eigen nummer'
        if r['soort'] in ('blok', 'blokhalf'): assert 0xac <= a and a + (4 if r['soort'] == 'blok' else 2) <= 0xce and (a in (0xb0, 0xb4) or r.get('eigen')), f'reset15: plaats {a:#x} in het blok is niet van ons'
        L.append((SOORT[r['soort']], a, r.get('waarde', 0)))
    assert len(L) <= N, 'reset15: te veel regels'
    t = b''.join(struct.pack('<3I', *x) for x in L); o2 = s['LIJST'] - CODE
    assert code[o2:o2 + 12 * N] == bytes(12 * N); code = code[:o2] + t + bytes(12 * N - len(t)) + code[o2 + 12 * N:]
    d[o:o + len(code)] = code
    if AAN['wacht']:
        for a in WOORD: e, p = plek(a); struct.pack_into('<I', e, p, s['vraag'])
    for a, (_, n) in HAAK.items(): e, p = plek(a); struct.pack_into('<I', e, p, BL(a, s[n]))
    print('reset15:', [k for k, v in AAN.items() if v], len(L), 'regels, code', len(code), 'bytes')
