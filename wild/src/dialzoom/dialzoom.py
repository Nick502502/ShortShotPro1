"""module.py van module zoom15: draaien aan het instelwiel in PLAY zoomt in en uit, met de stappen van de zoomknoppen DRIVE en AE.
Zes cellen van drie toestandsmachines plus een klein stuk code; geen sprong in code van de camera. Schakelaar uit = niets gewijzigd."""
import struct, os
HIER = os.path.dirname(os.path.abspath(__file__)) + '/'
AAN = {'zoom': 1}
BAS = {2: 0x130000, 4: 0x774000, 5: 0xe0ec80, 6: 0x1420000}
CODE, EIND = 0x8e9070, 0x8e9270
CEL = {0xebc518: (0xe3ee08, 'gewoon'), 0xebc524: (0xe3edc4, 'gewoon'), 0xecf198: (0xe6aa40, 'stap'), 0xecf19c: (0xe6aa08, 'stap'), 0xebd078: (0xe3ea80, 'laden'), 0xebd07c: (0xe3ea3c, 'laden')}
ROEP = (0xea7cfc, 0xea5d70, 0xea5e1c, 0xea5e40, 0xe3ee08, 0xe3edc4, 0xe59a4c, 0xe599c4, 0xe59414, 0xe5938c, 0xf0c9d4, 0xf08ad4, 0x781a5c)
WISSEL = {4: [(CODE, EIND)], 5: [(a, a + 4) for a in CEL]}
def elf():
    d = open(HIER + 'zoom.elf', 'rb').read(); sh, = struct.unpack_from('<I', d, 32); se, sn, _ = struct.unpack_from('<HHH', d, 46); S = [struct.unpack_from('<10I', d, sh + i * se) for i in range(sn)]
    code = [d[s[4]:s[4] + s[5]] for s in S if s[2] & 2 and s[5]]; assert len(code) == 1 and [s[3] for s in S if s[2] & 2 and s[5]] == [CODE]; sym = {}
    for s in S:
        if s[1] == 2:
            n0 = S[s[6]][4]
            for o in range(s[4], s[4] + s[5], 16): n, v = struct.unpack_from('<II', d, o); e = d.index(b'\0', n0 + n); sym[d[n0 + n:e].decode()] = v
    assert CODE + len(code[0]) <= EIND; return bytearray(code[0]), sym
def pas_toe(m, sym=None):
    if not AAN['zoom']: print('zoom15: uit, niets gewijzigd'); return
    plek = lambda a: next((m[k], a - b) for k, b in sorted(BAS.items(), reverse=True) if a >= b)
    def u(a): d, o = plek(a); return struct.unpack_from('<I', d, o)[0]
    code, s = elf(); d, o = plek(CODE); assert not bytes(d[o:o + EIND - CODE]).replace(bytes.fromhex('f000f0e7'), b'').strip(b'\0'), 'zoom15: plaats 0x8e9070 is niet vrij'
    for a in ROEP: assert u(a) >> 16 in (0xe92d, 0xe52d), f'zoom15: op {a:#x} begint geen functie meer: {u(a):#x}'
    d[o:o + len(code)] = code
    for a, (oud, n) in CEL.items():
        assert u(a) == oud, f'zoom15: cel {a:#x} is {u(a):#x} in plaats van {oud:#x}'
        d, o = plek(a); struct.pack_into('<I', d, o, s[n])
    print('zoom15:', len(code), 'bytes code, 6 cellen')
