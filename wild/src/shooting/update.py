"""module.py van module custom15. Vervangt de code van custom14 (0x151bb50) door dezelfde code met onze delen erbij, plus een letter A. Toepassen NA custom14 en ovf14.
Uitleg:. Alles uit = niets gewijzigd (byte voor byte wild-14)."""
import struct, json, os
HIER = os.path.dirname(os.path.abspath(__file__)) + '/'
SCHAKEL = {'waterpas': 1, 'hulp': 1, 'tijd': 1, 'iso': 1, 'mf': 1, 'batterij': 1, 'maat': 1, 'lijst': 1}
BITS = {'waterpas': 16, 'hulp': 32, 'tijd': 64, 'iso': 128, 'mf': 256, 'batterij': 512, 'maat': 1024, 'lijst': 2048}
BASIS = {2: 0x130000, 4: 0x774000, 5: 0xe0ec80, 6: 0x1420000}; STUK = (0x151bb50, 0x1540000)
def elf(pad):
    d = open(pad, 'rb').read(); ph, sh, _, _, pe, pn, se, sn, sx = struct.unpack_from('<IIIHHHHHH', d, 28); uit = b''; sym = {}
    for i in range(pn):
        t, off, va, _, fs, ms, *_ = struct.unpack_from('<8I', d, ph + i * pe)
        if t == 1 and ms: assert va == STUK[0]; uit = d[off:off + fs] + bytes(ms - fs)
    S = [struct.unpack_from('<10I', d, sh + i * se) for i in range(sn)]
    for s in S:
        if s[1] == 2:
            n0 = S[s[6]][4]
            for o in range(s[4], s[4] + s[5], 16):
                n, v, *_ = struct.unpack_from('<IIIBBH', d, o); e = d.index(b'\0', n0 + n); sym[d[n0 + n:e].decode()] = v
    return uit, sym
def pas_toe(m, sym=None):
    K = dict(SCHAKEL)
    if K['lijst'] and not (K['maat'] and K['hulp']): K['lijst'] = 0; print('custom15: lijst heeft maat en hulp nodig en blijft ook uit')
    bits = sum(v for k, v in BITS.items() if K[k])
    if not bits: print('custom15: alles uit, niets gewijzigd'); return
    def plek(a, n=4):
        for k in (6, 5, 4, 2):
            if BASIS[k] <= a and a + n <= BASIS[k] + len(m[k]): return m[k], a - BASIS[k]
        raise ValueError(hex(a))
    u32 = lambda a: struct.unpack_from('<I', *plek(a))[0]
    def zet(a, v): d, p = plek(a); struct.pack_into('<I', d, p, v)
    spr = lambda w, a: a + 8 + (((w & 0xffffff) ^ 0x800000) - 0x800000 << 2); doel = lambda w, van, naar: w & 0xff000000 | (naar - van - 8) >> 2 & 0xffffff
    oud, So = elf(HIER + '../custom14/custom14.elf'); code, S = elf(HIER + 'custom15.elf'); d, p = plek(STUK[0]); n = STUK[1] - STUK[0]; assert len(code) <= n, len(code)
    nu = bytes(d[p:p + n]); delen = So['DELEN'] - STUK[0]; b14 = struct.unpack_from('<I', nu, delen)[0]; assert b14 == 15, f'custom14 staat niet volledig aan ({b14})'
    t = struct.pack('<I', 0x1443104); i = oud.index(t); assert oud.count(t) == 1; echt = nu[i:i + 4]          # custom14 zet hier de lijst van Fujifilm
    oud = bytearray(oud); oud[i:i + 4] = echt; assert nu[:len(oud)] == bytes(oud), 'de code van custom14 is anders dan in wild-14'; assert not nu[len(oud):].strip(b'\xff'), 'achter custom14 is niet leeg'
    code = bytearray(code); struct.pack_into('<I', code, S['DELEN'] - STUK[0], b14 | bits); assert code.count(t) == 2; code = bytearray(bytes(code).replace(t, echt)); d[p:p + n] = b'\xff' * n; d[p:p + len(code)] = code
    nw = lambda naam: naam.replace('menu_', 'menu15_') if K['lijst'] and naam in ('menu_ok', 'menu_rijen', 'menu_scherm') else naam
    # alle verwijzingen naar de oude code: sprongen en een woord in de schermtabel
    J = json.load(open(HIER + '../custom14/van_buiten.json')); L = [tuple(x) for x in J['sprong']] + [(0xf7cc94, 'onderdelen'), (0xe8eb28, 'menu_ok'), (0xf20160, 'menu_rijen'), (0x1443104, 'menu_scherm')]
    for a, naam in L: x = u32(a); assert spr(x, a) == So[naam], f'{a:#x} wijst niet naar {naam}'; zet(a, doel(x, a, S[nw(naam)]))
    assert u32(0x14303c8) == So['menu_scherm']; zet(0x14303c8, S[nw('menu_scherm')])
    if K['iso']:          # het beeld 'Auto' (nummer 1234 in STANDARD en CUSTOM) wordt de letter A: dezelfde tekening, enkel de eerste letter
        X = 0x3caa78; d, p = plek(X, 84); assert bytes(d[p:p + 8]) == bytes.fromhex('5856473102025400') and bytes(d[p + 20:p + 26]) == bytes.fromhex('01040000dbf2') and bytes(d[p + 48:p + 54]) == bytes.fromhex('00040000eaf1'), "beeld 'Auto' is anders"
        kop = bytearray(d[p:p + 20]); kop[6] = 30; een = lambda o: bytes([d[p + o], 1, 0, 0]) + bytes(d[p + o + 4:p + o + 10]) + bytes(2); nw = bytes(kop) + een(20) + een(48); d[p:p + 76] = nw + bytes(76 - len(nw))
        D = 0x366000; k = lambda o: u32(D + o); key, tab, N = D + k(32), D + k(36), k(28)
        rijen = [tab + 16 * j for j in range(N) if u32(tab + 16 * j + 8) == X]; assert len(rijen) == 2, rijen
        for a in rijen: assert u32(a) == 0x300054; zet(a, 0x30001e)
    if K['lijst']:          # bladen: keuze 0x77924c (was OVF | EVF/LCD), Standard (nieuw), Custom 0x77454c, Optical finder 0x778c3c; lijsten na elkaar vanaf 0x8f3400. Volgorde en nummers zoals in menu15.rs
        L4 = 0x8f3400; oud = [(u32(L4 + 8 * i), u32(L4 + 4 + 8 * i)) for i in range(57)]; assert u32(0x774560) == L4 and [q[0] for q in oud[:34]] == list(range(0x40, 0x62)) and oud[56] == (0x7ffffffe, 0), 'lijst op 0x8f3400 is anders'
        kn = lambda a: [u32(a + 4 * i) for i in range(6)]
        assert kn(0x77924c) == [1, 0x6a, 7, 0, 0x779754, 0x775f0c] and kn(0x778c3c) == [0x2a, 0x82, 6, 0, 0x77924c, 0x77611c] and kn(0x77454c) == [0x2a, 0x6b, 6, 0, 0x77924c, L4], 'bladen van Disp. custom setting zijn anders'
        E = [(0x7ffffffe, 0)]; r = lambda b, n: [(b + i, 0) for i in range(n)]; STD = L4
        delen = [[(0x30, STD), (0x31, 0x77454c), (0x32, 0x778c3c)] + E, r(0x40, 4) + E, r(0x50, 30) + oud[34:56] + E, r(0x70, 17) + E]; pl = []; a = L4 + 24
        for q in delen: pl.append(a); a += 8 * len(q)
        d, p = plek(L4, a - L4); vrij = bytes(d[p + 8 * 57:p + a - L4]); assert a <= 0x8f3bd4 and vrij.replace(bytes.fromhex('f000f0e7'), b'').strip(b'\0\xff') == b'', 'achter de lijst is niet vrij'
        d[p:p + a - L4] = struct.pack('<6I', 0x2a, 0x6b, 6, 0, 0x77924c, pl[1]) + b''.join(struct.pack('<2I', *x) for q in delen for x in q)
        for b, w in ((0x77924c, (1, 0x6a, 7, 0, 0x779754, pl[0])), (0x77454c, (0x2a, 0x6b, 6, 0, 0x77924c, pl[2])), (0x778c3c, (0x2a, 0x6b, 6, 0, 0x77924c, pl[3]))):
            for i, x in enumerate(w): zet(b + 4 * i, x)
        assert u32(0x1430758) == 0x157117c, 'scherm van het menu is anders'; zet(0x1430758, S['menu15_hoofd']); assert u32(0x1430760) == 0x1570bc4, 'filmmenu is anders'; zet(0x1430760, S['menu15_film'])
        print('custom15: bladen tot', hex(a))
    elif K['maat']:          # een rij meer in Display custom setting: de lijst van custom14 op 0x8f3400 krijgt nummer 0x62 erbij
        L4 = 0x8f3400; oud = [(u32(L4 + 8 * i), u32(L4 + 4 + 8 * i)) for i in range(57)]; assert u32(0x774560) == L4 and [q[0] for q in oud[:34]] == list(range(0x40, 0x62)) and oud[56] == (0x7ffffffe, 0), 'lijst op 0x8f3400 is anders'; d, p = plek(L4 + 8 * 57, 8)
        assert bytes(d[p:p + 8]).replace(bytes.fromhex('f000f0e7'), b'').strip(b'\0\xff') == b'', 'achter de lijst is niet vrij'
        for i, (a, b) in enumerate(oud[:34] + [(0x62, 0)] + oud[34:]): zet(L4 + 8 * i, a); zet(L4 + 4 + 8 * i, b)
    print('custom15:', [k for k, v in K.items() if v], 'code', len(code), 'bytes')
