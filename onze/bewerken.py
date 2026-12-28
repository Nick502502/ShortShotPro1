"""Recepten bewerken op de camera: het blad van EDIT/SAVE CUSTOM SETTING, maar met een recept.
klasse(Recepten) geeft de receptenpagina met deze haken erbij. Zonder: niets gewijzigd. Uitzetten: RECEPT_BEWERK=0 ./bouw.sh
Het blad zelf (code en vaste tabellen) staat achteraan in STIJL.BIN (crate/link-ver.ld, hang_aan)."""
import os, struct, subprocess
from classic_chrome.features import cc_menu as CM
H = os.path.dirname(os.path.abspath(__file__)) + "/"
# haken op de eerste instructie: adres -> (oud woord, ingang)
BLOB1 = {0x79c348: (0xe92d49f0, 'h_blad_zet'), 0x79c0cc: (0xe92d4830, 'h_blad_nu'), 0x79e890: (0xe92d4810, 'h_blad_af')}
BLOB2 = {0xf115a4: (0xe92d4ff0, 'h_blad_anders'), 0xe8b9f0: (0xe92d4810, 'h_blad_rechts'), 0xe8be60: (0xe92d4810, 'h_blad_links')}
VERGELIJK = {0xe8cbf8: 'v_rechts', 0xe8d9e8: 'v_ok'}          # cmp r2, #0x92 wordt een aanroep die dezelfde vlag zet
CMP = 0xe3520092
MOD41 = {0x1470038: (0xe52db004, 'h_blad_waarde')}
# verwijzingen (movw, movt) naar de rijtabel en de vaktabel van scherm 0x15
RIJTABEL, RIJ_REFS = 0x142d630, (0x14702ec, 0x147034c, 0x14795d4, 0x1479934, 0x1479ca4, 0x147a068)
VAKTABEL, VAK_REFS = 0x142b8dc, (0x1477a2c, 0x1478264, 0x147897c)
PAGINAS = 0x142ce90
# regel op het blad: (plaats in het recept, rij van scherm 0x15, optielijst van de camera, instelling met de omrekentabel)
STOCK = {0: (24, 3, 0x77969c, 0x3d), 3: (25, 2, 0x7786a4, 0x42), 4: (35, 1, 0x77bcf0, 0xf7), 5: (26, 4, 0x77a1f4, 0x130), 8: (27, 4, 0x77904c, 0x131), 9: (30, 5, 0x77bdb0, 0x48),
         10: (31, 6, 0x77a794, 0x49), 11: (32, 7, 0x77a2dc, 0x4a), 12: (33, 8, 0x77638c, 0x4b), 13: (34, 9, 0x775f24, 0x39)}
KLEUR, SCHERPTE = {2: 3, 1: 4, 0: 0, -1: 6, -2: 5}, {2: 3, 1: 4, 0: 0, -1: 2, -2: 1}


def klasse(Recepten):
    class Bewerken(Recepten):
        bewerk = True
        def check(self, fw):
            super().check(fw)
            for a, (o, n) in {**BLOB1, **BLOB2, **MOD41}.items(): fw.expect(a, o, n)
            for a in VERGELIJK: fw.expect(a, CMP, 'EDIT/SAVE CUSTOM SETTING')
            for t, refs in ((RIJTABEL, RIJ_REFS), (VAKTABEL, VAK_REFS)):
                for a in refs: assert self._movwt(fw.word(a), fw.word(a + 4)) == t, hex(a)
            assert [fw.word(RIJTABEL + 24 * i) for i in range(10)] == list(range(10))
            self.lijsten(fw)
            assert fw.word(PAGINAS) == 0x01000602
            assert fw.words(0x77ac44, 5) == [0, 0, 1, 0, 0x7ffffffe] and fw.words(0x77ab34, 6) == [0x2b, 0xa2, 2, 0, 0x77845c, 0x77ac44]          # de vraag "bewaren?"
        def hang_aan(self, st):
            """Bouwt de receptencode met het blad op het adres vlak achter STIJL.BIN en hangt het daar aan. Zonder menustijl (kaart v4basis) staat het blad nergens en blijft het dus uit."""
            from recepten import ELF, lees_elf
            a = st.basis + len(st.bestand) if st else 0x480000; assert a % 64 == 0
            r = subprocess.run(['bash', H + '../bouw_code.sh', 'ver'], capture_output=True, text=True, env={**os.environ, 'RECEPT_BASIS': hex(a)}); assert r.returncode == 0, (r.stdout + r.stderr)[-3000:]
            va, ver = lees_elf(ELF + '-bewerk')[2]['$ver']; assert va == a, hex(va)
            if st: st.bestand = (st.bestand + ver).ljust(-(-(len(st.bestand) + len(ver)) // 512) * 512, b'\0')
            return a, len(ver)
        def lijsten(self, fw):
            """Elke keuzelijst van het blad naast die van EDIT/SAVE CUSTOM SETTING: zelfde teksten en zelfde opslagcode per regel. Eigen regels: Keep, Classic Chrome, WB shift, kelvin, Grain, Halation, Copy, Delete."""
            va, ver = self.sym.get("$ver", (0, b"")); in_ver = lambda a: va <= a < va + len(ver)
            uit = lambda a: (ver, a - va) if in_ver(a) else (self.blob, a - self.basis)
            w = lambda a, n=1: struct.unpack_from(f'<{n}I', *uit(a)); eigen = lambda t: self.basis <= t < self.basis + len(self.blob) or in_ver(t)
            tel = 0
            for i, (off, r, lijst, param) in STOCK.items():
                o, c, nc, l, nl, b, nb = w(self.sym['VELDEN'] + 28 * i, 7); assert o == off and nc == nl == nb
                codes = struct.unpack_from(f'<{nc}b', *uit(c)); L, B = w(l, nl), w(b, nb); r6 = fw.words(RIJTABEL + 24 * r, 6)
                if off != 27: assert w(self.sym['TITELS'] + 4 * i)[0] == r6[1]
                t = fw.word(CM.CONV_PTRS + 4 * param); p = 0; stock = {}
                while (x := fw.word(lijst + 8 * p)) != 0x7ffffffe: stock[fw.word(t + 12 * x)] = (fw.word(r6[5] + 4 * p), fw.word(r6[4] + 4 * p)); p += 1
                nr = {30: KLEUR, 31: SCHERPTE}.get(off, {v: 2 - v for v in range(-2, 3)} if off in (32, 33) else {v: v + 2 for v in range(-2, 3)} if off == 34 else None); tel -= off == 34 and nc == 7; tel -= 9 * (off == 24 and nc == 21)          # Off (onze/ruisuit.py); de extra films (onze/films.py)
                for k, v in enumerate(codes):
                    if v == 0x7f: assert k == 0; continue
                    if off == 24 and v == 13: assert eigen(L[k]) and eigen(B[k]); continue
                    if off == 24 and 0x21 <= v <= 0x29: assert eigen(L[k]) and eigen(B[k]); tel += 1; continue
                    if off == 34 and v == -3: assert L[k] == 0x2d2 and eigen(B[k]); tel += 1; continue
                    s = nr[v] if nr else v; assert s in stock, (off, v)
                    if off != 27: assert (L[k], B[k]) == stock[s], (off, v, hex(L[k]), hex(B[k]))
                    tel += 1
            assert tel == 11 - 1 + 4 + 16 + 10 + 31 + 25, tel
        def markers(self): return super().markers() + [(a, o, self._spring(a, self.sym[n])) for a, (o, n) in BLOB1.items()]
        def blob2_words(self): return super().blob2_words() + [(a, o, self._spring(a, self.sym[n]), 0) for a, (o, n) in BLOB2.items()] + [(a, CMP, self.bl(a, self.sym[n]), 0) for a, n in VERGELIJK.items()]
        def module_words(self):
            m = super().module_words(); w = [(a, o, self._spring(a, self.sym[n])) for a, (o, n) in MOD41.items()]
            for n, refs in (('RIJTABEL', RIJ_REFS), ('VAKTABEL', VAK_REFS)):
                for a in refs: w += [(a, self.fw.word(a), self._imm(self.fw.word(a), self.sym[n] & 0xffff)), (a + 4, self.fw.word(a + 4), self._imm(self.fw.word(a + 4), self.sym[n] >> 16))]
            m[0x41] = m[0x41] + w; return m
        def module_init_calls(self): m = super().module_init_calls(); m[0x41] = m[0x41] + [self.sym['i_blad']]; return m
        def nummers(self): return super().nummers() + [('bestand', 'RECEPTEN.BAK', 'kopie van de receptenlijst')]
    return Bewerken
