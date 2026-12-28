"""Vaste plaatsen van onze delen voor python: leest gedeeld/plaatsen.rs, de enige bron. Gebruik: import plaatsen as P; P.STARTER"""
import os, re
BRON = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'plaatsen.rs')
ALLE = {}
for _r in open(BRON):
    if _r.startswith('pub const '):
        _m = re.match(r'pub const ([A-Z0-9_]+): usize = (0x[0-9a-f]+);', _r); assert _m, 'plaatsen.rs: regel niet in de vaste vorm: ' + _r
        assert _m[1] not in ALLE, 'plaatsen.rs: dubbel: ' + _m[1]; ALLE[_m[1]] = int(_m[2], 16)
globals().update(ALLE)
