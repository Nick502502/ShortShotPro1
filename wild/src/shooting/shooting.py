"""module.py van module custom14: opnamescherm in Lato Regular, CUSTOM zelf in te stellen op de camera, STANDARD zonder afstandsschaal en standletter maar met de belichting als getal, met drie schakelaars (level, battery, scale).
Toepassen NA playknop (adressen van wild-13). Vervangt de code van wild-opname (0x151bb50) door dezelfde code met onze delen erbij. Uitleg:. Alles uit = niets gewijzigd."""
import struct, json, os, zlib, base64
HIER = os.path.dirname(os.path.abspath(__file__)) + '/'
SCHAKEL = {'lettertype': 1, 'custom': 1, 'standaard_balk': 1, 'standaard_keuze': 1, 'standaard_onderbalk': 1}
BASIS = {2: 0x130000, 4: 0x774000, 5: 0xe0ec80, 6: 0x1420000}
STUK = (0x151bb50, 0x1540000); LIJST = 0x8f3400; LIJST_EIND = 0x8f3bd4; N = 34; LEEG = 0xe7f000f0
BITS = {'custom': 1, 'standaard_balk': 2, 'standaard_keuze': 4, 'standaard_onderbalk': 8}
NIEUW_BL = {0xf7cc94: (0x1422520, 'onderdelen'), 0xe8eb28: (0xf1423c, 'menu_ok'), 0xf20160: (0xf0f680, 'menu_rijen')}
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
    if not any(K.values()): print('custom14: alles uit, niets gewijzigd'); return
    for k in ('custom', 'standaard_onderbalk'):
        if K[k] and not K['lettertype']: K[k] = 0; print('custom14:', k, 'heeft het nieuwe lettertype nodig en blijft ook uit')
    def plek(a, n=4):
        for k in (6, 5, 4, 2):
            if BASIS[k] <= a and a + n <= BASIS[k] + len(m[k]): return m[k], a - BASIS[k]
        raise ValueError(hex(a))
    u32 = lambda a: struct.unpack_from('<I', *plek(a))[0]
    def zet(a, v): d, p = plek(a); struct.pack_into('<I', d, p, v)
    spr = lambda w, a: a + 8 + (((w & 0xffffff) ^ 0x800000) - 0x800000 << 2); doel = lambda w, van, naar: w & 0xff000000 | (naar - van - 8) >> 2 & 0xffffff
    if K['lettertype']:
        for a, c, b in json.load(open(HIER + ('beelden-alles.json' if K['custom'] else 'beelden-standaard.json')))['schrijf']:
            b = base64.b64decode(b); d, p = plek(a, len(b)); assert zlib.crc32(bytes(d[p:p + len(b)])) == c, f'beelden: {a:#x} is niet zoals in wild-13'; d[p:p + len(b)] = b
    bits = sum(v for k, v in BITS.items() if K[k])
    if not bits: return
    oud, So = elf(HIER + 'opname-wild13.elf'); code, S = elf(HIER + 'custom14.elf'); d, p = plek(STUK[0]); n = STUK[1] - STUK[0]; assert len(oud) <= len(code) <= n, len(code)
    J = json.load(open(HIER + 'van_buiten.json')); nu = bytearray(d[p:p + len(oud)])
    for a, w in J['woorden']: struct.pack_into('<I', nu, a - STUK[0], w)          # vier adressen die wild-start en wild-play omzetten
    assert bytes(nu) == oud, 'de code van wild-opname is anders dan in wild-13'; assert not bytes(d[p + len(oud):p + n]).strip(b'\xff'), 'achter wild-opname is niet leeg'
    code = bytearray(code); struct.pack_into('<I', code, S['DELEN'] - STUK[0], bits)
    w = u32(0x1443104); assert w >> 24 == 0xea, hex(w); t = struct.pack('<I', 0x1443104)          # de lijst van Fujifilm blijft bereikbaar langs onze menucode
    if K['custom']: assert code.count(t) == 1; i = code.index(t); assert i % 4 == 0; struct.pack_into('<I', code, i, spr(w, 0x1443104))
    d[p:p + len(code)] = code
    for a, naam in J['sprong']: x = u32(a); assert spr(x, a) == So[naam], f'{a:#x} wijst niet naar {naam}'; zet(a, doel(x, a, S[naam]))
    x = 0xf7cc94; assert u32(x) >> 24 == 0xeb and spr(u32(x), x) == 0x1422520; zet(x, doel(u32(x), x, S['onderdelen']))
    if K['custom']:
        for a, (o, naam) in NIEUW_BL.items():
            if naam != 'onderdelen': x = u32(a); assert x >> 24 == 0xeb and spr(x, a) == o, hex(a); zet(a, doel(x, a, S[naam]))
        zet(0x1443104, doel(w, 0x1443104, S['menu_scherm'])); assert u32(0x14303c8) == spr(w, 0x1443104), 'schermtabel 0x14303c8 is anders'; zet(0x14303c8, S['menu_scherm'])          # wild-menu zette zijn functie rechtstreeks in de tabel
        assert u32(0x774550) == 0x6b and u32(0x774560) == 0x77a6dc, 'menuknoop van EVF/LCD is anders'; R = [(0x40 + i, 0) for i in range(N)]
        for i in range(40):
            r = (u32(0x77a6dc + 8 * i), u32(0x77a6e0 + 8 * i))
            if r[0] == 0x7ffffffe: break
            R.append(r)
        assert len(R) == N + 22; b = b''.join(struct.pack('<2I', *r) for r in R + [(0x7ffffffe, 0)]); d, p = plek(LIJST, len(b)); assert LIJST + len(b) <= LIJST_EIND
        assert bytes(d[p:p + len(b)]).replace(struct.pack('<I', LEEG), b'').strip(b'\0\xff') == b'', '0x8f3400 is niet vrij'; d[p:p + len(b)] = b; zet(0x774560, LIJST)
    print('custom14:', [k for k, v in K.items() if v], 'code', len(code), 'bytes')
