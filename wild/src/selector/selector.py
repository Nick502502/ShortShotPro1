"""module.py van module knop15: pijl links en pijl rechts elk als instelbare knop. Toepassen NA custom14/15, ovf14 en wiel15, voor reset15: de keuzelijst is die van de MACRO-knop
van dat moment met Off en Shutter speed ervoor. Elke haak onthoudt waar ze eerst heen ging. Schakelaar uit = niets gewijzigd. Klopt een oude byte niet, dan stopt de bouw."""
import struct, os
HIER = os.path.dirname(os.path.abspath(__file__)) + '/'
AAN = {'knoppen': 1}
BAS = {'lader': 0, 2: 0x130000, 3: 0x510000, 4: 0x774000, 5: 0xe0ec80, 6: 0x1420000, 'taal': 0x4f0000}
EINDE = 0x7ffffffe; UIT, TIJD, LENS = 18, 19, 17
def elf():
    d = open(HIER + 'knop.elf', 'rb').read(); ph, sh = struct.unpack_from('<II', d, 28); pe, pn, se, sn, _ = struct.unpack_from('<HHHHH', d, 42); stuk = []; sym = {}
    for i in range(sn):
        n, t, f, a, o, g, l, *_ = struct.unpack_from('<10I', d, sh + i * se)
        if f & 2 and g: stuk.append((a, d[o:o + g] if t != 8 else bytes(g)))
        if t == 2:
            n0 = struct.unpack_from('<10I', d, sh + l * se)[4]
            for q in range(o, o + g, 16): n, v = struct.unpack_from('<II', d, q); e = d.index(b'\0', n0 + n); sym[d[n0 + n:e].decode()] = v
    return stuk, sym
def pas_toe(m, sym=None):
    if not AAN['knoppen']: print('knop15: uit, niets gewijzigd'); return
    def plek(a, n=4):
        for k, b in sorted(((k, b) for k, b in BAS.items() if k in m), key=lambda x: -x[1]):
            if b <= a and a + n <= b + len(m[k]): return m[k], a - b
        raise ValueError(f'knop15: {a:#x} ligt in geen sectie')
    def u(a): d, o = plek(a); return struct.unpack_from('<I', d, o)[0]
    def by(a, n): d, o = plek(a, n); return bytes(d[o:o + n])
    def zet(a, oud, nw, wat): assert oud is None or u(a) == oud, f'knop15: {wat} op {a:#x} is {u(a):#x} en niet {oud:#x}'; d, o = plek(a); struct.pack_into('<I', d, o, nw)
    def leg(a, w): d, o = plek(a, len(w)); d[o:o + len(w)] = w
    rij = lambda a, n: [u(a + 4 * i) for i in range(n)]
    doel = lambda a: a + 8 + (((u(a) & 0xffffff) ^ 0x800000) - 0x800000 << 2)
    def lit(a): w = u(a); assert w & 0x0f7f0000 == 0x051f0000, f'knop15: {a:#x} is geen ldr uit het geheugen'; return u(a + 8 + (w & 0xfff) * (1 if w >> 23 & 1 else -1))
    stuk, S = elf()
    for a, w in stuk:
        leeg = by(a, len(w)); assert any(leeg.replace(x, b'') == b'' for x in (bytes.fromhex('f000f0e7'), b'\xd4')) or not leeg.strip(b'\0'), f'knop15: plaats {a:#x} is niet vrij'; leg(a, w)
    # --- haken
    B, BL, BLGT = 0xea, 0xeb, 0xcb
    for i, (a, n, op) in enumerate(((0xe29900, 'h_toets', B), (0xeeb15c, 'h_functie', B), (0xf20ff0, 'h_regel', BL), (0x793814, 'h_zet', B), (0x78fb50, 'h_lees', B), (0xf1e248, 'h_cursor', B),
                                    (0x143dcbc, 'h_laatste', BLGT), (0x143dce8, 'h_rijen', BL), (0x148c450, 'h_tekst', B))):
        w = u(a); assert w >> 24 == op, f'knop15: op {a:#x} staat {w:#x}'; zet(S['KNOP_OUD'] + 4 * i, 0, doel(a), 'doel'); zet(a, w, op << 24 | (S[n] - a - 8 >> 2) & 0xffffff, n)
    # wild-menu (zes.rs) roept de code van de MACRO-knop rechtstreeks: fn_einde (blgt) en fn_rijen (bl)
    for i, n in ((6, 'h_laatste'), (7, 'h_rijen')):
        z = u(S['KNOP_OUD'] + 4 * i); g = [a for a in range(0x156cdc0, 0x15a0000, 4) if u(a) >> 25 & 7 == 5 and u(a) >> 28 != 15 and doel(a) == z]; assert len(g) == 1, f'knop15: {n} {[hex(x) for x in g]}'
        zet(g[0], u(g[0]), u(g[0]) & 0xff000000 | (S[n] - g[0] - 8 >> 2) & 0xffffff, n); print(f'  {n} ook op {g[0]:#x}')
    a = 0x1574b40; zet(a, 0xe58d0008, BL << 24 | (S['h_icoon'] - a - 8 >> 2) & 0xffffff, 'pictogram'); assert u(a - 12) == 0xe1a00100 and u(a - 8) == 0xe7900001, 'knop15: knoppen() van wild-menu is anders'
    # --- de MACRO-knop van 4.6 en de keuzelijsten van dit moment
    assert u(0x8cd894) >> 24 == BL and u(0x8cd890) == 0xe1a00004, 'knop15: h_kn_toets staat ergens anders'; V = S['KNOP_VAST']; zet(V, 1, doel(0x8cd894), 'knop_toets')
    lens = u(0x8d2b00) == 0x534e454c
    if lens: z = doel(0xf20c1c); assert u(0xf20c1c) >> 24 == BL and u(z) == 0xe92d0003, 'knop15: h_zoek is anders'; zet(V + 4, 0, lit(z + 4), 'LENS_WENS')
    MK, FN, OM = 0x8d2684, 0x7759b4, 0x779cac; assert rij(MK, 5) == [1, 0xe, 7, 0, 0x779c94]; lm = u(MK + 20); M = []
    while u(lm + 8 * len(M)) != EINDE: M.append(u(lm + 8 * len(M))); assert len(M) < 20
    assert M[0] == 4 and sorted(M) == list(range(17 + lens)), M
    rijen = 0x8cd994; tm = lit(rijen + 0x2c); T = rij(tm, len(M)); assert T[0] == 0x45c, hex(T[0])
    K = S['KNOP_KNOOP']; vul = lambda n, w, g: [zet(S[n] + 4 * i, 1, x, n) for i, x in enumerate(w)] and None if len(w) <= g else 1 / 0
    N = [UIT, TIJD] + M; vul('KNOP_LIJST', [x for v in N for x in (v, 0)] + [EINDE, 0], 42); vul('KNOP_RIJEN', [S['KNOP_TEKST'] + 64, S['KNOP_TEKST'] + 32] + T, 20); zet(S['KNOP_AANTAL'], 1, len(N), 'aantal')
    for i in (0, 1): zet(K + 24 * i + 20, 0, S['KNOP_LIJST'], 'lijst')
    p = 0x78ba10 + 4 * 0xe; co = u(p); C = []
    while rij(co + 12 * len(C), 3) != [0xffff] * 3: C.append(rij(co + 12 * len(C), 3)); assert len(C) < 20
    assert [c[0] for c in C] == list(range(17 + lens)) or sorted(c[0] for c in C) == list(range(17 + lens)), C
    if not lens: C.append([LENS, EINDE, EINDE])          # rij n hoort bij waarde n
    C += [[UIT, EINDE, EINDE], [TIJD, EINDE, EINDE], [0xffff] * 3]; vul('KNOP_CODES', sum(C, []), 63); zet(p, co, S['KNOP_CODES'], 'codes omlaag')
    # --- FUNCTION SETTING: vijf regels
    b0 = u(0x779c94 + 20); assert rij(b0, 7) == [0, FN, 1, OM, 2, MK, EINDE], [hex(x) for x in rij(b0, 7)]; vul('KNOP_BLAD', [0, FN, 1, OM, 2, MK, 3, K, 4, K + 24, EINDE, 0], 12); zet(0x779c94 + 20, b0, S['KNOP_BLAD'], 'blad')
    r = 0x14bb004 + 24 * 0x1b + 16; t0 = u(r); assert rij(t0, 2) == [0x93, 0x94]; vul('KNOP_REGELS', rij(t0, 3) + [S['KNOP_TEKST'], S['KNOP_TEKST'] + 16, 0], 6); zet(r, t0, S['KNOP_REGELS'], 'regels')
    a = 0x14bb828 + 3 * 0x1b; assert by(a, 3) == b'\3\3\7', by(a, 3); leg(a, b'\5\5\7')
    print('knop15:', len(N), 'keuzes;', ', '.join(f'{a:#x} {len(w)}' for a, w in stuk), 'bytes')
