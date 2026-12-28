#!/usr/bin/env python3
"""Bouwt onze SD-startkaart (V4.4) voor een X-Pro 1 met ONGEWIJZIGDE firmware 3.82 in het flashgeheugen.
Gebruik: ccpy.sh onze/bouw.py NAAM UITMAP RECEPTEN.BIN [STIJLMAP]     (namen: zie KAARTEN)
Een bestand per deel in onze/ (overzicht: README.md). Geheugen: onze/geheugenkaart.py.
Basis: het project van rjcalow (zie ORIGIN.md). Hun kaart rekent op een camera waar hun gewijzigde firmware al in geflasht is
(kleurwaarden en tooncurve 38). Hier komt alles van de kaart zelf: oude waarden = stock, en curve 38 gaat via stage B in het RAM. Er wordt nooit geflasht."""
import hashlib, json, os, struct, sys, zlib
H = os.path.dirname(os.path.abspath(__file__)) + '/'
RE = H + '../basis/cc/re'
sys.dont_write_bytecode = True
sys.path.insert(0, RE)
sys.path[:0] = [H, H + '../py']
import classic_chrome.convert as CV
from classic_chrome.engine.firmware import Firmware
from classic_chrome.engine.card import Part, Card
from classic_chrome.engine import sdcard
from classic_chrome.features import cc_look
from classic_chrome.features.looks import OwnLook
from classic_chrome.config.film_sims import MENU_ORDER, lineup
import xpro1_cc_patch as P                        # public/: kleurwaarden en curve (door engine.firmware op het pad gezet)
FW = H + '../basis/cc/FPUPDATE.DAT'

KAARTEN = {   # naam: menustijl erbij?  Alle andere delen zitten in allebei; v4basis is er alleen om mee te vergelijken.
    'v4': True, 'v4basis': False,
    'v4rand': True}             # zoals v4, maar 4:3 met zwarte randen op het scherm (reserve als de beeldchip 720x480 niet aankan)
FN_RECEPTEN = os.environ.get('FN_RECEPTEN', '1') != '0'      # snelknop: Fn opent RECIPES (onze/fnknop.py); FN_RECEPTEN=0 ./bouw.sh = byte-gelijk aan de kaart zonder snelknop
MACRO_KNOP = os.environ.get('MACRO_KNOP', '1') != '0'      # MACRO-toets als extra Fn-knop (onze/macroknop.py); MACRO_KNOP=0 ./bouw.sh = byte-gelijk aan zonder
RUIS_UIT = os.environ.get('RUIS_UIT', '1') != '0'      # NOISE REDUCTION Off (onze/ruisuit.py); RUIS_UIT=0 ./bouw.sh = byte-gelijk aan zonder
FILMS_EXTRA = RUIS_UIT and os.environ.get('FILMS_EXTRA', '1') != '0'      # extra filmsimulaties (onze/films.py); FILMS_EXTRA=0 ./bouw.sh = byte-gelijk aan zonder
MET_VERHOUDING = {'v4': True, 'v4basis': True, 'v4rand': False}      # onze/verhouding.py; waarde: 4:3 beeldvullend op het scherm
BEWERK = os.environ.get('RECEPT_BEWERK', '1') != '0'           # recepten bewerken op de camera (onze/bewerken.py); 0 = kaart byte-gelijk aan die zonder
VOORC = BEWERK and os.environ.get('RECEPT_C', '1') != '0'         # onze lijst in plaats van CUSTOM 1-7 in opnamemenu en Q (onze/voorcustom.py); 0 = byte-gelijk aan zonder
MET_EFFECTEN = {'v4', 'v4basis', 'v4rand'}                           # onze/effecten.py: halation en korrel bij RAW CONVERSION


def v2_tuning(stock):
    """Kleurwaarden zoals hun geflashte v2 ze heeft, berekend uit stock (alleen als bron, komt nergens in een flash)."""
    t = bytearray(stock)
    for i, oud, nieuw in P.PARAMS:
        oud, nieuw = bytes.fromhex(oud), bytes.fromhex(nieuw)
        assert t[i:i + len(oud)] == oud, hex(i)
        t[i:i + len(nieuw)] = nieuw
    return bytes(t)


def doel_tuning(stock):
    """Eindtoestand van het kleurgebied voor Classic Chrome als elfde film (PRO Neg. Hi blijft stock)."""
    v2 = v2_tuning(stock)
    d = bytearray(v2)
    for i, (_, n) in cc_look.db_bytes(stock, v2).items():
        d[i] = n
    return bytes(d)


class StockLook(OwnLook):
    wie = 'kleur'
    def tuning_bytes(self, fw):
        if not self.sim:
            return {}
        s, d = fw.tuning, doel_tuning(fw.tuning)
        return {i: (s[i], d[i]) for i in range(len(s)) if s[i] != d[i]}


class Curve38(Part):
    wie = 'kleur'
    """Tooncurve 38 (X-E2) over de ongebruikte curve 40 in blob1, bij stage B in het RAM."""
    NIEUW = bytes.fromhex(P.CURVE_NEW)

    def check(self, fw):
        n = len(self.NIEUW) // 4
        assert len(self.NIEUW) == 0x48 and fw.word(P.CURVE_SLOT) == 40
        self.woorden = [(P.CURVE_SLOT + 4 * i, fw.word(P.CURVE_SLOT + 4 * i), struct.unpack_from('<I', self.NIEUW, 4 * i)[0]) for i in range(n)]

    def markers(self):
        return [w for w in self.woorden if w[1] != w[2]]


class ExifKleur(Part):
    wie = 'cc-exif'
    """EXIF bij Classic Chrome: de sprongtabel 0x10923c4 van FUN_010923a8 (EXIF-waarde van Color) kent filmcode 6 niet en geeft altijd "normaal". Zelfde tak als Provia
   . Raakt alleen de EXIF; de beeldchip kreeg de juiste Color al."""
    WOORD, OUD, NIEUW = 0x10923dc, 0x010924ec, 0x01092408
    OUDE_FILM = 0x1092d74          # sprongtabel 0x1092d60 van FUN_01092cd4 (tag 0x1424, oude filmcode): filmcode 6 laat de tag weg zoals PRO Neg.; stock zou PROVIA schrijven
    def check(self, fw):
        fw.expect(self.WOORD, self.OUD, 'EXIF Color, filmcode 6'); fw.expect(self.WOORD - 24, self.NIEUW, 'EXIF Color, Provia')
        fw.expect(self.OUDE_FILM, 0x01092d90, 'EXIF 0x1424, filmcode 6'); fw.expect(self.OUDE_FILM + 20, 0x01092de0, 'EXIF 0x1424, PRO Neg. Std')
    def blob2_words(self): return [(self.WOORD, self.OUD, self.NIEUW, 0), (self.OUDE_FILM, 0x01092d90, 0x01092de0, 0)]      # sectie 5: pas na stage B2


class WeergaveFilm(Part):
    wie = 'weergave-film'
    """Filmnaam van Classic Chrome bij weergave. De EXIF-lezer (deel ExifFilmMode) geeft filmcode 8, en alleen voor onze FilmMode 0x600; andere onbekende films blijven -1.
    Infopagina (FUN_01438fbc): "---" wordt "Classic Chrome". Uitgebreide informatie (FUN_01469c5c): leeg vak wordt hetzelfde teken als op het opnamescherm."""
    INFO, INFO_OUD = 0x1439630, 0xe3402143            # movt r2, #0x143 (tekst "---"); r3 = filmcode + 1
    DETAIL, DETAIL_OUD = 0x1469cac, 0xea00004f        # b 0x1469df0 (einde, niets tekenen); r3 = filmcode + 1
    CODE8 = 9
    def __init__(self, sims): (self.sim,) = [s for s in sims if s.rawconv_code == self.CODE8 - 1]
    def check(self, fw):
        fw.expect(self.INFO, self.INFO_OUD, 'filmnaam infopagina'); fw.expect(self.INFO - 4, 0xe30d268c, 'filmnaam infopagina'); fw.expect(self.INFO + 4, 0xeb00712c, 'filmnaam infopagina')
        fw.expect(self.DETAIL, self.DETAIL_OUD, 'filmteken detail'); fw.expect(0x1469ca4, 0xe3530008, 'filmteken detail'); fw.expect(0x1469cd4, 0xe3a00006, 'filmteken detail')
    def allocate(self, alloc): self.tekst, self.a, self.b = alloc(16, 4), alloc(0x14, 4), alloc(0x20, 4)
    def write(self, L, asm, bl):
        L[self.tekst:self.tekst + 16] = b'Classic Chrome\0\0'
        for plek, n, bron in ((self.a, 0x14, f'movt r2, #0x143\n cmp r3, #{self.CODE8}\n movweq r2, #{self.tekst & 0xffff:#x}\n movteq r2, #{self.tekst >> 16:#x}\n bx lr'),
                              (self.b, 0x20, f'cmp r3, #{self.CODE8}\n bne 0x1469df0\n mov r0, #6\n mov r1, #0xa\n movw r2, #{self.sim.icon_id & 0xffff:#x}\n movt r2, #{self.sim.icon_id >> 16:#x}\n bl 0x1433604\n pop {{fp, pc}}')):
            c = asm(bron, plek); assert len(c) == n, len(c); L[plek:plek + n] = c
    def module_words(self):
        spr = lambda van, naar, op: op | (naar - van - 8 >> 2) & 0xffffff
        return {0x41: [(self.INFO, self.INFO_OUD, spr(self.INFO, self.a, 0xeb000000)), (self.DETAIL, self.DETAIL_OUD, spr(self.DETAIL, self.b, 0xea000000))]}


class QTegel(Part):
    wie = 'q-tegel'
    """Q-menu: de filmtegel had voor de nieuwe rijen geen icoon (toonde WB AUTO uit de volgende tabel). Kopie van de icoontabellen met de nieuwe rijen."""
    TABEL, VELDEN = 0x1429c9c, (0x142c55c, 0x142f350)      # 10 tekeningen in menuvolgorde; velden: Q-tegel en custom bewerken

    def __init__(self, sims): self.sims = sorted(sims, key=lambda film: film.row)

    def check(self, fw):
        for v in self.VELDEN: fw.expect(v, self.TABEL, 'filmtegel')
        self.rij = fw.words(self.TABEL, 10)
        assert self.rij[0] == 0xff00074c and fw.word(self.TABEL + 40) == 0xff000790
        for s in self.sims:
            self.rij.append(s.icon_id if s.icon_row is None else self.rij[MENU_ORDER.index(s.icon_row)])

    def allocate(self, alloc): self.plek = alloc(4 * (10 + len(self.sims)), 4)

    def write(self, L, asm, bl): L[self.plek:self.plek + 4 * len(self.rij)] = struct.pack(f'<{len(self.rij)}I', *self.rij)

    def module_words(self): return {0x41: [(v, self.TABEL, self.plek) for v in self.VELDEN]}


def bouw(naam, uit, bank, stijlmap=None):
    from classic_chrome.engine import card as KM, chain, hooks
    import pak, geheugenkaart as GK, recepten as RC, stijl as ST, bracket as BR, verhouding as VH, effecten as EF, bewerken as BW
    films, metstijl = ['classic_chrome'], KAARTEN[naam]
    MAP = os.environ['MAPNAAM'] = os.environ.get('MAPNAAM', 'SHOTPRO')          # map op de kaart; de Rust-bouw (starter, receptenblad) leest dezelfde omgevingsvariabele
    fw = Firmware(FW, FW)                          # flash van de camera = officiele 3.82
    k = CV.build_card(lineup(films), 'own', True, False, [], False, True)
    sims = lineup(films); look = StockLook(k.look.sim, k.look.extras)
    ef = EF.Effecten() if naam in MET_EFFECTEN else None
    bewerk = BEWERK and bool(ef); basisklasse = BW.klasse(RC.Recepten) if bewerk else RC.Recepten
    if bewerk and VOORC: import voorcustom; basisklasse = voorcustom.klasse(basisklasse)
    rec = EF.menu_klasse(basisklasse)(sims, bank, ef) if ef else RC.Recepten(sims, bank)
    extra = [Curve38(), QTegel(sims), ExifKleur(), WeergaveFilm(sims), ST.HudIcoon(sims), BR.Bracket(sims, rec), rec]
    if ef: extra.insert(0, ef)                     # voor de recepten: die schrijven tabellen met adressen uit deze code
    rec.samen = True
    if FN_RECEPTEN and rec.samen:
        import fnknop; extra.append(fnknop.FnKnop(rec))
    if MACRO_KNOP and rec.samen:
        import macroknop; extra.append(macroknop.MacroKnop(rec, FN_RECEPTEN))
    if RUIS_UIT and rec.samen:
        import ruisuit; extra.append(ruisuit.RuisUit(rec))
    vh = VH.Verhouding(MET_VERHOUDING[naam]) if naam in MET_VERHOUDING else None
    if vh: extra.append(vh)
    os.environ.setdefault('HALF_HERSTEL', '1')          # standaard aan (halfherstel.py zelf kijkt of er precies 1 staat); HALF_HERSTEL=0: byte-gelijk aan de kaart zonder
    os.environ.setdefault('HALF_HERSTEL_HDMI', '1')          # standaard aan; HALF_HERSTEL_HDMI=0: byte-gelijk aan V4.4
    import halfherstel as HH
    if HH.AAN and rec.samen: extra.append(HH.HalfHerstel())          # vastloper van stock 3.82 bij half indrukken; nooit op kaart v42
    if HH.AAN_HDMI and rec.samen: extra.append(HH.HalfHerstelHdmi())          # dezelfde fout in de schermpuls voor HDMI
    import evm as EV
    if EV.AAN and rec.samen: extra.append(EV.EvInM())          # belichtingscorrectie werkt in M met AUTO ISO (EV_IN_M, standaard aan;)
    import zoekermf as ZM
    if ZM.AAN and rec.samen: extra.append(ZM.ZoekerMf())          # scherpstellen in de optische zoeker: wiel vasthouden = loep, en een contrastbalk (ZOEKER_MF, standaard aan;)
    import lenskaal as LK
    if LK.AAN and rec.samen: extra.append(LK.LensKaal())          # lenscorrecties van LENS 5 en 6 met een kale adapter (LENS_KAAL, standaard aan;)
    st = ST.Stijl(stijlmap) if metstijl else None
    if bewerk: a, n = rec.hang_aan(st); print("receptenblad", hex(a), n, "bytes in STIJL.BIN" if st else "bytes, niet op deze kaart")          # voor de starter zijn lengte en controlegetal van STIJL.BIN overneemt
    import foto as FO
    if ef and st and FO.AAN: ef.blok, n, _ = FO.hang_aan(st); print('foto', hex(ef.blok), n, 'bytes in STIJL.BIN, kernen', FO.KERNEN)          # na het receptenblad, voor de starter zijn lengte en controlegetal van STIJL.BIN overneemt
    import formaat as FM
    if FM.AAN and rec.samen and st: a, n = FM.hang_aan(st); extra.append(FM.Formaat(a)); print('formaat', hex(a), n, 'bytes in STIJL.BIN')          # FORMAT behoudt de mod (FORMAT_HOUDT, standaard aan;)
    gezien = lambda: True
    if FILMS_EXTRA and bewerk and st:
        import films as FX; w = next(p for p in extra if isinstance(p, WeergaveFilm)); extra.append(FX.Films(rec, w)); gezien = FX.verbind([k.base, *k.extensions, *extra], rec)
        ruim = [FX.verhuis(p) for p in extra if type(p).__name__ == 'ZoekerMf']
    if metstijl: extra.append(st)
    k = Card(k.base, k.extensions + extra, look); k.keur = os.environ.get('FW_KEUR', '1') != '0'
    if pak.AAN: k.pak = pak.pak          # lader kleiner ingepakt; uitgepakt dezelfde bytes
    files, info = sdcard.build(fw, k, green=False)
    e = info['extra']

    # --- geheugenkaart: eerst keuren, dan pas schrijven
    G = GK.Kaart(fw); bl = lambda van, naar: 0xeb000000 | (naar - van - 8) >> 2 & 0xffffff
    for a, b, w, t in GK.GEBIEDEN[:1]: assert e['filler'][1] <= b
    G.gebied(0x9000, e['filler'][1] - 0x9000, 'kaartmotor', 'kaartmotor, tabellen en kleine delen')
    G.gebied(rec.basis, len(rec.blob), 'recepten', 'receptencode')
    if any(type(p).__name__ == 'Films' for p in extra): G.gebied(FX.TAB[0], FX.TAB[1] - FX.TAB[0], 'films', 'tabellen van de extra films'); [G.gebied(FX.RUIM[0], n(), 'films', 'code van onze/zoekermf.py, verhuisd uit het gebied van de kaartmotor') for n in ruim]
    G.gebied(0x14bb000, 0xb00, 'menupagina', 'menutabellen')
    if vh: G.gebied(vh.basis, len(vh.blob), 'verhouding', 'code 4:3 en XPan')
    if ef and EF.PK.AAN: G.gebied(EF.PK.BUF[0], EF.PK.BUF[1] - EF.PK.BUF[0], 'peaking', 'werkgeheugen')
    if ef: G.gebied(ef.basis, len(ef.blob), 'effecten', 'code halation en korrel'); G.gebied(EF.WERK[0], EF.WERK[1] - EF.WERK[0], 'effecten', 'werkgeheugen halation en korrel')
    if metstijl:
        G.gebied(ST.GEBIED[0], len(st.blob), 'stijlstarter', 'starter'); G.gebied(st.basis, len(st.bestand), 'menustijl', 'STIJL.BIN')
    for p in extra:
        for soort, n, wat in getattr(p, 'nummers', list)(): G.nummer(soort, n, wat, p.wie)
    if metstijl: assert all(G.nummers.get(('beeld', n), '-')[0] == 'menustijl' for n in RC.TABS)      # de tab van de receptenpagina staat in STIJL.BIN
    for p in k.parts + [look]:
        for w in list(p.markers()) + [x for ws in p.module_words().values() for x in ws] + list(p.blob2_words()): G.haak(w[0], w[1], w[2], getattr(p, 'wie', type(p).__name__))
    for a, o, n in ((KM.SITE_INIT, KM.BLX_R3, bl(KM.SITE_INIT, e['hook_init'])), (KM.SITE_B2, bl(KM.SITE_B2, KM.START_B2), bl(KM.SITE_B2, e['hook_b2'])), *chain.MARKER): G.haak(a, o, n, 'kaartmotor')
    for (a, f), h in zip([*hooks.DB_SITES, (hooks.SITE_LANG, hooks.FN_LANG)], [*info['cc']['hook_db'], info['cc']['hook_lang']]): G.haak(a, bl(a, f), bl(a, h), 'kaartmotor')
    G.keur(); assert gezien(), 'extra films: een instructie van een ander deel niet gevonden'

    if FM.AAN and rec.samen and st: FM.staart(files)
    b = files['ffboot.bin']; assert len(b) < 65535, f'ffboot.bin te groot: {len(b)}'
    m = b.find(struct.pack('<I', 0x4e494843)) - 0x14
    _, off, n, groot, crc = struct.unpack_from('<5I', b, m)
    L = zlib.decompress(b[off:off + n], -15)
    assert len(L) == groot and zlib.crc32(L) == crc
    if metstijl:                                   # de starter moet precies bij dit STIJL.BIN horen
        assert f'TABS=[' + ','.join(map(hex, RC.TABS)) + ']' in open(H + '../stijl/py/gvffkunst.py').read()
        assert struct.unpack_from('<2I', L, ST.GEBIED[0] + 0x1c) == (len(st.bestand), zlib.crc32(st.bestand))
    eigen = [(0x9000, 0xd000), (0x34a00, 0x35000), *([EF.GEBIED] if ef else []), *([VH.GEBIED] if vh else []), (0x35000, 0x3f000), (0x3f000, 0x40000)]
    anders = [i for i in range(len(L)) if L[i] != fw.loader[i] and not any(a <= i < b for a, b in eigen)]
    assert {i & ~3 for i in anders} == {0x405c}, [hex(i) for i in anders[:9]]        # buiten onze gebieden is de lader stock, op een sprong na
    paden = {bytes(L[i + 3:i + 10]) for i in range(len(L) - 24) if L[i:i + 3] == b'A:\\' and L[i + 10] == 0x5c}; assert paden == {MAP.encode()}, paden          # alle delen van de kaart gebruiken dezelfde map
    os.makedirs(uit, exist_ok=True)
    for n, b in files.items(): open(uit + '/' + n, 'wb').write(b); print(n, len(b), hashlib.sha256(b).hexdigest())
    open(uit + '/lader.bin', 'wb').write(L)        # voor de emulator: wat de stub op adres 0 zet (hoort niet op de kaart)
    json.dump({hex(a): (o, n) for a, (o, n, _) in G.haken.items()}, open(uit + '/woorden.json', 'w'), indent=0)
    json.dump({n: v for n, v in rec.sym.items() if not n.startswith('$')}, open(uit + '/symbolen.json', 'w'), indent=0)
    for p, n in ((vh, 'verhouding'), (ef, 'effecten')):
        if p: json.dump({n: v for n, v in p.sym.items() if not n.startswith('$')}, open(uit + f'/{n}.json', 'w'), indent=0)
    if getattr(st, 'formaat', None): json.dump({n: v for n, v in st.formaat[2].items() if not n.startswith('$')}, open(uit + '/formaat.json', 'w'), indent=0)
    if getattr(st, 'foto', None): json.dump({n: v for n, v in st.foto[2].items() if not n.startswith('$')}, open(uit + '/foto.json', 'w'), indent=0)
    G.schrijf(uit + '/geheugenkaart.json')
    if metstijl:
        os.makedirs(uit + '/' + MAP, exist_ok=True); open(uit + '/' + MAP + '/STIJL.BIN', 'wb').write(st.bestand)
        print('STIJL.BIN', len(st.bestand), hashlib.sha256(st.bestand).hexdigest(), 'starter', len(st.blob), 'bytes')
        json.dump({n: v for n, v in st.s.items() if not n.startswith('$')}, open(uit + '/starter.json', 'w'), indent=0)
    print('geheugenkaart goed:', len(G.haken), 'wijzigingen', len(G.nummers), 'nummers', G.tel(), 'kaartmotor tot', hex(e['filler'][1]), 'recepten tot', hex(rec.basis + len(rec.blob)))
    return k, info, G


if __name__ == '__main__':
    import recept as RF                            # receptomzetter (py/recept.py)
    bouw(sys.argv[1], sys.argv[2], open(sys.argv[3], 'rb').read(), sys.argv[4] if len(sys.argv) > 4 else None)
