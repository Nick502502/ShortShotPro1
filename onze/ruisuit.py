"""NOISE REDUCTION Off: een stand onder -2 in het opnamemenu, in Q en in de recepten. De code staat bij de recepten (crate/src/ruis.rs en ruis.s, kenmerk ruisuit).
In het geheugen van de camera zelf komt niets bij: zij staat op -2. Hier: de haken, en een zesde regel in de lijst van NOISE REDUCTION."""
import struct
from classic_chrome.engine.card import Part

B, BL = 0xea000000, 0xeb000000
MOVW = 0xe301358c                                               # movw r3, #0x158c


class RuisUit(Part):
    wie = 'ruis-uit'
    CODES = 0x78ba10 + 4 * 0x39                                 # omrekentabel van instelling 0x39
    KNOOP, KNOOP_OUD = 0x779cdc, [1, 0x39, 5, 0, 0x779754, 0x77ab4c]          # NOISE REDUCTION in het opnamemenu
    KNOOP_Q, KNOOP_Q_OUD = 0x77bb70, [0x3c, 0x39, 7, 0, 0x776214, 0x77bb10]          # en in Q
    BLOB2 = {0xf22e08: (0xe1a05000, 'h_ru_kies', B), 0x1023fa8: (MOVW, 'a_ru_foto', BL), 0x1023e20: (MOVW, 'a_ru_foto2', BL)}
    AANROEP = {0xf29274: (0xf34aec, 'a_ru_blok'), 0x108d138: (0x10166f8, 'a_ru_stap')}          # omgeleide bl: het ruisblok van een foto, en elke stap van een processlijst
    RIJ = (0x146f5cc, 0xe7d20003)                                # ldrb r0, [r2, r3]
    TABEL = 0x142bcc8 + 24 * 0x10                                # rij 0x10 van de menupagina's: {rij, titel, icoon, 1, waarden, keuzes}
    MAAT, MAAT_OUD, MAAT_NIEUW = 0x142b834 + 3 * 0x10, 0x02050505, 0x02040606          # {zichtbaar, rijen, beginrij} van het uitklapvak, en een byte van de volgende rij
    VAK = {0x142f320: (0x1427d44, 'RUIS_VAK'), 0x142f328: (0x1427464, 'RUIS_CIJFER')}          # tabellen van het vak in Q
    TIMER = 0x142f3a8                                            # vak SELF-TIMER in Q, waarden: 2 s, 10 s, Off
    def __init__(self, rec): self.rec = rec
    @staticmethod
    def spr(van, naar, op): return op | (naar - van - 8 >> 2) & 0xffffff
    def check(self, fw):
        r, s = self.rec, self.rec.sym; d = lambda n, k: list(struct.unpack_from(f'<{k}I', r.blob, s[n] - r.basis)); w = lambda a, n: list(fw.words(a, n))
        for a, (o, n, _) in self.BLOB2.items(): fw.expect(a, o, n)
        for a, (t, n) in self.AANROEP.items(): fw.expect(a, r._bl_word(a, t), n)
        fw.expect(*self.RIJ, 'waarde van NOISE REDUCTION'); fw.expect(self.MAAT, self.MAAT_OUD, 'maat van NOISE REDUCTION')
        assert w(self.KNOOP, 6) == self.KNOOP_OUD and w(self.KNOOP_Q, 6) == self.KNOOP_Q_OUD
        for a in (self.KNOOP_OUD[5], self.KNOOP_Q_OUD[5]): assert w(a, 11) == d('RUIS_LIJST', 10) + [0x7ffffffe], hex(a)          # de lijst van de camera, met Off eronder
        assert d('RUIS_LIJST', 14)[10:] == [5, 0, 0x7ffffffe, 0]
        self.codes = fw.word(self.CODES); assert w(self.codes, 18) == d('RUIS_CODES', 15) + [0xffff] * 3 and d('RUIS_CODES', 21)[15:] == [0, 0x7ffffffe, 0] + [0xffff] * 3          # code = waarde = stand, 0 tot 4; Off geeft de camera een gewone 0
        rij = w(self.TABEL, 6); assert rij[:2] == [0x10, 0x2c3] and rij[3] == 1
        self.tab = {self.TABEL + 16: (rij[4], 'RUIS_WAARDE'), self.TABEL + 20: (rij[5], 'RUIS_KEUZE')}
        nr = w(0x142bcc8 + 24 * 0x1c, 6); assert nr[:2] == [0x1c, 0x2ce]                                 # LONG EXPOSURE NR: haar OFF is ook het onze
        assert d('RUIS_WAARDE', 6) == w(rij[4], 5) + [w(nr[4], 2)[1]] and d('RUIS_KEUZE', 6) == w(rij[5], 5) + [w(nr[5], 2)[1]]
        for a, (o, n) in self.VAK.items(): fw.expect(a, o, n); assert d(n, 5) == w(o, 5), n
        assert d('RUIS_CIJFER', 6)[5] == w(fw.word(self.TIMER), 3)[2]
    def markers(self):
        s = self.rec.sym
        return [(self.CODES, self.codes, s['RUIS_CODES']), (self.KNOOP + 8, 5, 6), (self.KNOOP + 20, self.KNOOP_OUD[5], s['RUIS_LIJST']), (self.KNOOP_Q + 20, self.KNOOP_Q_OUD[5], s['RUIS_LIJST'])]
    def blob2_words(self):
        s = self.rec.sym
        return [(x, o, self.spr(x, s[n], op), 0) for x, (o, n, op) in self.BLOB2.items()] + [(a, self.rec._bl_word(a, t), self.rec.bl(a, s[n]), 0) for a, (t, n) in self.AANROEP.items()]
    def module_words(self):
        s = self.rec.sym
        return {0x41: [(self.RIJ[0], self.RIJ[1], self.spr(self.RIJ[0], s['h_ru_rij'], B)), (self.MAAT, self.MAAT_OUD, self.MAAT_NIEUW)] + [(a, o, s[n]) for a, (o, n) in {**self.tab, **self.VAK}.items()]}
