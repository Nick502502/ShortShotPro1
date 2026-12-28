"""MACRO-toets (pijl omhoog) als extra Fn-knop. De code staat bij de recepten (crate/src/knop.rs en knop.s, kenmerk macroknop), want ze deelt daar
de bestandstaak en het kopieren van de instellingen. Hier: de haken, en een derde regel in FUNCTION (Fn) SETTING. Vooral het pad van de pijl omlaag (param 0xe) wordt gevolgd:
die is in 3.82 zelf al een tweede Fn-knop. In het geheugen van de camera komt niets bij; de bewaarde keuzes van Fn en omlaag blijven die van stock."""
import struct
from classic_chrome.engine.card import Part

B, BL, BLNE, BLGT = 0xea000000, 0xeb000000, 0x1b000000, 0xcb000000


class MacroKnop(Part):
    wie = 'macro-knop'
    BLOB1 = {0x78fb58: (0xe1a0c000, 'h_kn_lees', B), 0x793818: (0xe28db014, 'h_kn_zet', B)}
    BLOB2 = {0xeeb15c: (0xe92d4800, 'h_kn_functie', B), 0xe29900: (0xe30c3040, 'h_kn_toets', B)}
    REGEL = (0xf20ff0, 0xf1dbdc)                                   # bl: cursor een regel lager bij lang indrukken
    MOD41 = {0x143dcbc: (0xc3a0300e, 'a_kn_laatste', BLGT), 0x143dce8: (0xe3403142, 'a_kn_rijen', BL), 0x147e350: (0x13a06000, 'a_kn_teken', BLNE), 0x148c454: (0xe28db008, 'h_kn_tekst', B)}
    TITEL = (0x143ef04, 0x145d714)
    PAGINA, PAGINA_OUD = 0x779ca8, 0x77675c                        # knoop FUNCTION (Fn) SETTING: lijst met Fn en omlaag
    MAAT, MAAT_OUD, MAAT_NIEUW = 0x142b884, 0x07020207, 0x07030307          # rij 0x1b: 2 regels wordt 3 (maat zoals rij 0x1d)
    REGELS, REGELS_OUD = 0x142bcc8 + 24 * 0x1b + 20, 0x142e918
    LIJST, RIJEN = 0x77932c, 0x1429e74
    def __init__(self, rec, recepten): self.rec, self.recepten = rec, recepten
    @staticmethod
    def spr(van, naar, op): return op | (naar - van - 8 >> 2) & 0xffffff
    def check(self, fw):
        r, s = self.rec, self.rec.sym; d = lambda n, k: struct.unpack_from(f'<{k}I', r.blob, s[n] - r.basis)
        for a, (o, n, _) in {**self.BLOB1, **self.BLOB2, **self.MOD41}.items(): fw.expect(a, o, n)
        for a, t in (self.REGEL, self.TITEL): fw.expect(a, r._bl_word(a, t), 'MACRO-knop')
        assert fw.words(self.PAGINA - 0x14, 6) == [1, 0xc, 7, 0, 0x779754, self.PAGINA_OUD] and __import__('hashlib').sha256(struct.pack('<5I', *fw.words(self.PAGINA_OUD, 5))).hexdigest() == '0128b20cdbfd4623c90de1b0a1b2c888754e267a76a6ac92cf25064bd1ee7a5a'
        assert fw.words(0x779cac, 6) == [1, 0xe, 7, 0, 0x779c94, self.LIJST]
        assert list(d('KNOP_LIJST', 34)) == [4, 0] + fw.words(self.LIJST, 32) and 4 not in fw.words(self.LIJST, 32)[::2]          # de lijst van de camera, met MACRO ervoor
        om = [fw.word(0x78eac0 + 12 * i - 0) for i in range(16)]; assert sorted(om) == list(range(16)) and om[4] == 4              # omrekentabel van param 0xe: elke waarde heeft haar code, waarde 4 is code 4
        fw.expect(self.MAAT, self.MAAT_OUD, 'maat van FUNCTION (Fn) SETTING'); fw.expect(self.REGELS, self.REGELS_OUD, 'regels van FUNCTION (Fn) SETTING'); assert fw.words(self.REGELS_OUD, 3) == [0x93, 0x94, 0]
        assert list(d('KNOP_KNOOP', 6)) == [1, 0xe, 7, 0, 0x779c94, 0] and list(d('KNOP_REGELS', 4))[:2] == [0x93, 0x94]
        zet = lambda n, i, v: struct.pack_into('<I', r.blob, s[n] - r.basis + 4 * i, v)
        zet('KNOP_KNOOP', 5, s['KNOP_LIJST']); zet('KNOP_PAGINA', 1, 0x7759b4); zet('KNOP_PAGINA', 3, 0x779cac); zet('KNOP_PAGINA', 5, s['KNOP_KNOOP'])
        rij = fw.words(self.RIJEN, 15); assert rij[10] == 0xb7
        if self.recepten: rij[10] = s['NAMEN'] + 24 * 66               # Recipes, zoals onze/fnknop.py in de lijsten van Fn en omlaag
        for i, x in enumerate(rij): zet('KNOP_RIJEN', i + 1, x)
    def nummers(self): return [('tekst', t, f'MACRO-knop: {n}') for t, n in ((0x95, 'titel'), (0x621, 'regel'), (0x45c, 'rij MACRO'), (0x35d, 'pictogram'))] + [('bestand', b, 'keuze van de MACRO-toets') for b in ('FNKNOP.BIN', 'FNKNOP.BAK')]
    def markers(self):
        s = self.rec.sym
        return [(a, o, self.spr(a, s[n], op)) for a, (o, n, op) in self.BLOB1.items()] + [(self.PAGINA, self.PAGINA_OUD, s['KNOP_PAGINA'])]
    def blob2_words(self):
        s = self.rec.sym; a, t = self.REGEL
        return [(x, o, self.spr(x, s[n], op), 0) for x, (o, n, op) in self.BLOB2.items()] + [(a, self.rec._bl_word(a, t), self.rec.bl(a, s['a_kn_regel']), 0)]
    def module_words(self):
        s = self.rec.sym; a, t = self.TITEL
        return {0x41: [(x, o, self.spr(x, s[n], op)) for x, (o, n, op) in self.MOD41.items()] + [(a, self.rec._bl_word(a, t), self.rec.bl(a, s['a_kn_titel'])),
                       (self.MAAT, self.MAAT_OUD, self.MAAT_NIEUW), (self.REGELS, self.REGELS_OUD, s['KNOP_REGELS'])]}
