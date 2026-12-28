"""Extra filmsimulaties: Classic Neg., Nostalgic Neg., Eterna, Bleach Bypass, Reala Ace en Acros (met Ye, R en G). Uitleg, herkomst van de kleuren en bewijs:.
Schakelaar FILMS_EXTRA, standaard aan; 0 = kaart byte-gelijk aan die zonder. De camera zelf staat op PROVIA of MONOCHROME en krijgt nooit een onbekende film; onze keuze staat ernaast.
De code en de tabellen staan in STIJL.BIN (crate/src/film.rs); hier: de sprongen erheen. Zonder goedgekeurd STIJL.BIN blijft alles zoals zonder dit deel."""
import struct
import plaatsen as P
from classic_chrome.engine.card import Part

B, BL = 0xea000000, 0xeb000000
# eerste instructie van een functie (en een plaats in 0xf105f4, die lr niet bewaart): een sprong naar onze ingang
START = {0xf22e00: (0xe92d49f0, 'h_fx_kies'), 0xf10e58: (0xe92d4870, 'h_fx_raw'), 0x109268c: (0xe52db004, 'h_fx_exif'), 0x10923a8: (0xe52db004, 'h_fx_kleur'), 0x1092cd4: (0xe52db004, 'h_fx_oud'), 0xf935b8: (0xe52db004, 'h_fx_anders'), 0xf107e4: (0xe5830008, 'h_fx_open')}
# omgeleide bl: plaats -> (functie van de camera, onze ingang)
AANROEP = {0xf28cfc: (0xf338f8, 'a_fx_3x3'), 0xf292dc: (0xf338f8, 'a_fx_3x3'), 0xf28ccc: (0xf32808, 'a_fx_curve'), 0xf2930c: (0xf32808, 'a_fx_curve'), 0xf2942c: (0xf2dcfc, 'a_fx_2x2'),
           0xf28e2c: (0xf31568, 'a_fx_2x2b'), 0xf29648: (0xf31568, 'a_fx_2x2b'), 0xf390d8: (0xf38848, 'a_fx_foto'), 0x10c03dc: (0xf38848, 'a_fx_live'), 0x10c0764: (0xf38848, 'a_fx_live')}
# een instructie wordt een aanroep
WOORD = {0x1062e04: (0xe7842003, 'a_fx_volg'), 0x10a59f8: (0xe7852003, 'a_fx_conv'), 0x110eccc: (0xe1931001, 'a_fx_nieuw')}
SCHERM = {0x147c758: (0xe7934104, 'a_fx_naam', BL), 0x147c62c: (0xe7934104, 'a_fx_naam', BL), 0x143e318: (0xe7929104, 'a_fx_naam_bkt', BL), 0x147077c: (0x97d11002, 'h_fx_bkt', B)}
LEZERS = {0x1602c38: (0xe58430c8, 'a_fx_lees1'), 0x1602c40: (0xe19530b3, 'a_fx_acros1'), 0x1603034: (0xe58530c8, 'a_fx_lees2'), 0x16030a8: (0xe19430b3, 'a_fx_acros2')}
RESET = (0x79ac9c, 0x793814)                                    # bl FUN_00793814(instelling, code, slot): bewaren; code 0x1affffff = beginwaarde (Reset)
BLAD = (0x143e124, 0xe353000a)                                  # cmp r3, #0xa; daarna movgt r3, #laatste en strgt: het blad van FILM SIMULATION BKT
CAP = {0x147c748: 0xe3540009, 0x147c61c: 0xe3540009}            # cmp r4, #9: hoogste rij van de namenlijsten
INFO, DETAIL = 0x1439630, 0x1469cac                             # weergave: hier springt WeergaveFilm (onze/bouw.py) naar haar stukjes
WAARDE = 0x146ef68                                             # begin van FUN_0146ef68(rij): hier springen de recepten al heen (h_waarde, of h_waarde2 met voorc)
LAATSTE = 19
TAB = (P.FILMTAB, P.FILMTAB_EINDE)                    # zes tabellen van 20 woorden en tellers (film.rs: TAB, VOOR, GETOOND), pas gevuld als de camera loopt


class Films(Part):
    wie = 'films'
    def __init__(self, rec, weergave): self.rec, self.weergave = rec, weergave
    def check(self, fw):
        r, s = self.rec, self.rec.sym
        for a, (o, n) in {**START, **WOORD, **LEZERS}.items(): fw.expect(a, o, n)
        for a, (o, n, _) in SCHERM.items(): fw.expect(a, o, n)
        for a, (t, n) in AANROEP.items(): fw.expect(a, r._bl_word(a, t), n)
        assert __import__('hashlib').sha256(struct.pack('<4I', *fw.words(0x10c4fbc, 4))).hexdigest() == '99da917e531ad057309057409ea105c47a8d6544b78fc67073e28a360c7872a0'          # de laatst getoonde film staat op 0x13a0974 + 0x14 (film_nieuw)
        fw.expect(RESET[0], r._bl_word(*RESET), 'Reset'); fw.expect(*BLAD, 'blad van FILM SIMULATION BKT'); assert fw.word(0x143e120) == 0xe2843006 and fw.word(0x143e128) == 0xc3a03009
        assert s['FILMSTAND'] == P.FILMSTAND, hex(s['FILMSTAND'])          # vaste plaats: stijl/patch/dunne-ui/opname.rs leest haar
        # onze lijsten beginnen met die van de camera, met Classic Chrome erachter
        d = lambda n, k: self.lees(s[n], k); E = 0x7ffffffe
        for n, a, k in (('FILM_LIJST', 0x779a84, 10), ('FILM_LIJST', 0x77b908, 10), ('FILM_LIJST', 0x77917c, 10), ('FILM_LIJST', 0x77a4d4, 10), ('FILM_LIJST', 0x7759e4, 10), ('FILM_LIJST_RAW', 0x779cf4, 10)):
            l = d(n, 42); assert l[:20] == list(fw.words(a, 20)) and l[20:] == [x for i in range(10, 20) for x in (i, 0)] + [E, 0], n
        for a in (0x78f168, 0x78f804, 0x78d680, 0x78c7b0): assert d('FILM_CODES', 30) == list(fw.words(a, 30))
        c = d('FILM_CODES', 63); assert c[30:33] == [13, E, 6] and c[60:] == [0xffff] * 3
        for i in range(9): assert c[33 + 3 * i:36 + 3 * i] in [c[3 * k:3 * k + 3] for k in range(10)]          # elke eigen rij is een film van de camera
        c = d('FILM_CODES_RAW', 63); assert c[:30] == list(fw.words(0x78adc8, 30)) and c[32] == 8 and c[60:] == [0xffff] * 3
        for a, v in ((0x779ffc, 0x3d), (0x77a544, 0x3d), (0x775e94, 0x3f), (0x779fe4, 0x40), (0x778244, 0x41), (0x778d9c, 0x152)): assert fw.word(a + 4) == v
        fw.expect(0x78bf58, 0x78adc8, 'omrekentabel RAW CONVERSION'); assert 0x78ba10 + 4 * 0x152 == 0x78bf58
    def lees(self, a, k):
        va, ver = self.rec.sym['$ver']; return list(struct.unpack_from(f'<{k}I', ver, a - va))
    @staticmethod
    def spr(van, naar, op): return op | (naar - van - 8 >> 2) & 0xffffff
    def markers(self): return [(RESET[0], self.rec._bl_word(*RESET), self.spr(RESET[0], self.rec.sym['a_fx_reset'], BL))]
    def blob2_words(self):
        s = self.rec.sym
        return ([(a, o, self.spr(a, s[n], B), 0) for a, (o, n) in START.items()] + [(a, self.rec._bl_word(a, t), self.spr(a, s[n], BL), 0) for a, (t, n) in AANROEP.items()]
                + [(a, o, self.spr(a, s[n], BL), 0) for a, (o, n) in WOORD.items()])
    def module_words(self):
        s = self.rec.sym
        return {0x41: [(a, o, self.spr(a, s[n], op)) for a, (o, n, op) in SCHERM.items()] + [(BLAD[0], BLAD[1], self.spr(BLAD[0], s['a_fx_blad'], BL))],
                0x44: [(a, o, self.spr(a, s[n], BL)) for a, (o, n) in LEZERS.items()]}
    def write(self, L, asm, bl):
        assert all(x == 0xff for x in L[TAB[0]:TAB[1]]), 'plaats van de filmtabellen niet vrij'
        struct.pack_into('<2I', L, self.rec.sym['FX_VERDER'], self.weergave.a, self.weergave.b)


RUIM = (P.FILMRUIM, P.FILMRUIM_EINDE)                                      # rest van hetzelfde lege stuk van de lader
def verhuis(deel):
    """Het gebied van de kaartmotor (0x9000-0xd000) is met LENS_KAAL en de films samen net te klein: de code van een ander deel (onze/zoekermf.py) krijgt dan een plaats in RUIM."""
    plek = [RUIM[0]]; schrijf = deel.write; plaats = deel.allocate
    def alloc(n, uit=4):
        a = -(-plek[0] // uit) * uit; plek[0] = a + n; assert plek[0] <= RUIM[1], 'RUIM vol'; return a
    def write(L, asm, bl): assert all(x == 0xff for x in L[RUIM[0]:RUIM[1]]), 'RUIM niet vrij'; schrijf(L, asm, bl)
    deel.allocate = lambda _alloc: plaats(alloc); deel.write = write; return lambda: plek[0] - RUIM[0]


def verbind(delen, rec):
    """Instructies die andere delen al wijzigen, krijgen een andere waarde: de hoogste rij van twee namenlijsten en van FILM SIMULATION BKT, de naam bij weergave (twee) en de waarde op een menupagina."""
    plaatsen = {*CAP, 0x143e128, INFO, DETAIL, WAARDE}; gezien = set(); spr = Films.spr
    def waarde(a): return 0xe3540000 | LAATSTE if a in CAP else 0xc1a03003 if a == 0x143e128 else spr(a, rec.sym['a_fx_info'], BL) if a == INFO else spr(a, rec.sym['h_fx_detail'], B) if a == DETAIL else spr(a, rec.sym['h_waarde3'], B)          # pas na het lezen van de code (check)
    for p in delen:
        def woorden(p=p, oud=p.module_words):
            m = oud()
            for mod, l in m.items():
                for i, w in enumerate(l):
                    if w[0] in plaatsen: assert mod == 0x41; l[i] = (w[0], w[1], waarde(w[0])); gezien.add(w[0])
            return m
        p.module_words = woorden
    return lambda: gezien == plaatsen
