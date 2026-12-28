"""Geheugenkaart van versie 4: elk gebied en elke haak van alle delen, met eigenaar. bouw.py keurt hiermee VOOR er iets op schijf komt:
overlap van gebieden, twee eigenaars op een adres, of een oud woord dat niet in stock 3.82 staat = bouwen stopt."""
import json, os, struct

STIJL_EINDE = 0x4cc000      # hoogste grens van STIJL.BIN (0x360000-..): alles tot het werkgeheugen van de effecten. Nergens anders vastgezet: stijl/bouw.sh leest deze grens hier

GEBIEDEN = [   # (begin, einde, eigenaar, wat): vaste indeling; de bouw toetst de echte lengtes hieraan
    (0x009000, 0x00d000, 'kaartmotor', 'tabellen, haken en gegevens van de kaart (rjcalow + Q-tegel, bracketing)'),
    (0xd000, 0x10000, 'effecten', 'code en gegevens van halation en korrel (ef/)'),
    (0x01b000, 0x01f000, 'verhouding', 'code en gegevens van 4:3 en XPan (bv/)'),
    (0x034a00, 0x035000, 'films', 'extra films (onze/films.py): tabellen, pas gevuld als de camera loopt, en verhuisde code van onze/zoekermf.py'),
    (0x035000, 0x03f000, 'recepten', 'code en gegevens van de receptenpagina'),
    (0x03f000, 0x040000, 'stijlstarter', 'leest en keurt STIJL.BIN'),
    (0x360000, STIJL_EINDE, 'menustijl', 'STIJL.BIN: code vanaf 0x360000, gegevens vanaf 0x365000 (met K3 0x366000), daarachter het rekenblok van Effects on photos en dat van FORMAT; van het einde tot hier staat tijdens FORMAT de kopie van de mod (formaat/)'),
    (0x4cc000, 0x4ec000, 'effecten', 'werkgeheugen van halation en korrel, in gebruik tijdens RAW CONVERSION en (Effects on photos) bij het bewaren van een gewone foto; 0x4ea000-0x4ec000 = stapel voor kern 1'),
    (0xdf0000, 0xdf5180, 'peaking', 'regelbuffer, kaart met rode cellen en stand van de rode peaking (foto/src/peak.rs)'),
    (0x14bb000, 0x14bbb00, 'menupagina', 'kopie van menutabellen (cc_menu.py)'),
]
# plaatsen die niet via een vast woord lopen: door de stijl zelf tijdens het draaien gewijzigd, na controle op de oude inhoud
LOPEND = [(0x79ff6c + 3 * i, 3, 'menustijl', f'kleur {i} van de kleurtabel') for i in (90, 91, 93, 94, 101, 103)] + [
    (0x148e928, 8, 'menustijl', 'adres en lengte van FONT_LATIN'), (0x592000, 0x1e000, 'menustijl', 'eigen pictogrammen achter FONT_ICON (vrij stuk van sectie 3)'),
    (0x510051, 0x7ad20, 'menustijl', 'tabel en tekens van FONT_ICON: verwijzingen naar eigen tekens, en de kop van hun buren (V4.3)'),
    (0x20e190 + 12 * 0x690, 12, 'verhouding', 'rij van beeld 0x690 in de beeldentabel: maat en adres van de tegel "L XPan" (bv/src/menu.rs, beeld())')]
LOPEND += [(a, 4, 'menustijl', 'sprong naar snelgeheugen.s, gezet door de starter (SNEL_GEHEUGEN)') for a in (0x967100, 0x43b20, 0x966f88, 0x907cb8) if os.environ.get('SNEL_GEHEUGEN', '0') != '0']
# Extra films (crate/src/film.rs, aan()): zodra STIJL.BIN goedgekeurd is, wijzen deze verwijzingen naar onze langere lijsten en tabellen. Voor de proeven haken.py en opstart.py.
FILMS_LOOPT = {0x779ffc + 20, 0x77a544 + 20, 0x775e94 + 20, 0x779fe4 + 20, 0x778244 + 20, 0x778d9c + 20, *(0x78ba10 + 4 * i for i in (0x3d, 0x3f, 0x40, 0x41, 0x152)), 0x14299fc, 0x142bd98, 0x14bb0d0, 0x1429a00, 0x142bd9c, 0x14bb0d4,
    0x142c55c, 0x142f350, *(a + d for a in (0x142ecac, 0x142ecc4, 0x142ecdc) for d in (0, 4)), 0x142ae18}
def film_ok(a, v): return (a in FILMS_LOOPT and (0x34a00 <= v < 0x34be0 or 0x3f0000 <= v < 0x400000)) or (a == 0x142b84c and v >> 8 & 0xff == 20)          # die laatste: 20 rijen in de keuzelijst
SAMEN = {0x1467680: ('hud-icoon', 'menustijl', 'stijl_aan() vervangt het tekstteken van HudIcoon door het eigen beeld, alleen als het er precies zo staat')}


class Fout(SystemExit): pass
def stop(t): raise Fout('GEHEUGENKAART: ' + t)


class Kaart:
    SOORTEN = ('beeld', 'icoonteken', 'tekst', 'instelling', 'menupunt', 'menurij', 'bestand')
    def __init__(s, fw, zonder=()): s.fw, s.haken, s.gebruikt, s.nummers, s.gebieden = fw, {}, [], {}, [g for g in GEBIEDEN if g[2] not in zonder]          # zonder: delen die niet op deze kaart zitten, hun gebied hoort van niemand te zijn
    def nummer(s, soort, n, wat, wie):
        """Een nummer dat een deel zich toe-eigent (nieuw beeld, tekst-ID, instelling, menupunt, rij op de pagina Extra, bestand in SHOTPRO): hoogstens een eigenaar."""
        if soort not in s.SOORTEN: stop(f'onbekende soort nummer {soort} ({wie})')
        t = n if isinstance(n, str) else hex(n)
        if (soort, n) in s.nummers: stop(f'{soort} {t} dubbel gebruikt: {s.nummers[soort, n][0]} ({s.nummers[soort, n][1]}) en {wie} ({wat})')
        s.nummers[soort, n] = (wie, wat)
    def stocknummers(s):
        """Beeldnummers die 3.82 zelf noemt: woord 0xff000nnn of movw in de code en tabellen (zelfde zoektocht als proef/vrijnummers.py)."""
        g = set()
        for d in (s.fw.blob1, s.fw.blob2, s.fw.module(0x41), s.fw.module(0x44)):
            for x in struct.unpack(f'<{len(d) // 4}I', d[:len(d) & ~3]):
                if x >> 24 == 0xff and x & 0xffffff <= 0x882: g.add(x & 0xffffff)
                if x & 0x0ff00000 == 0x03000000: g.add((x >> 4 & 0xf000) | x & 0xfff)
        return g
    def gebied(s, a, n, wie, wat):
        g = next((g for g in s.gebieden if g[0] <= a and a + n <= g[1]), None)
        if not g: stop(f'{wat} ({a:#x}-{a + n:#x}) ligt in geen enkel eigen gebied')
        if g[2] != wie: stop(f'{wat} ({a:#x}-{a + n:#x}) van {wie} ligt in het gebied van {g[2]}')
        for b, m, w, t in s.gebruikt:
            if a < b + m and b < a + n: stop(f'{wat} ({a:#x}-{a + n:#x}, {wie}) overlapt {t} ({b:#x}-{b + m:#x}, {w})')
        s.gebruikt.append((a, n, wie, wat))
    def haak(s, a, oud, nieuw, wie):
        if a in s.haken: stop(f'twee wijzigingen op {a:#x}: {s.haken[a][2]} en {wie}')
        if a % 4: stop(f'{a:#x} ({wie}) niet op 4 uitgelijnd')
        st = s.stock(a)
        if st != oud: stop(f'{a:#x} ({wie}): oud woord {oud:#010x}, stock heeft {st:#010x}')
        s.haken[a] = (oud, nieuw, wie)
    def stock(s, a): return s.fw.word(a)
    def keur(s):
        for i, a in enumerate(s.gebieden):
            for b in s.gebieden[i + 1:]:
                if a[0] < b[1] and b[0] < a[1]: stop(f'gebieden van {a[2]} en {b[2]} overlappen')
        stock = s.stocknummers()
        for (soort, n), (w, t) in s.nummers.items():          # de menustijl vervangt beelden van de firmware; een ander deel mag enkel een nummer nemen dat 3.82 nergens noemt
            if soort == 'beeld' and w != 'menustijl' and n in stock: stop(f'beeld {n:#x} ({w}, {t}) wordt door de firmware zelf gebruikt')
        for a, (o, n, w) in s.haken.items():
            g = next((g for g in s.gebieden if g[0] <= a < g[1]), None)
            if g: stop(f'wijziging {a:#x} ({w}) ligt in het gebied van {g[2]}')
            for b, m, w2, t in LOPEND:
                if b - 3 <= a < b + m and a not in SAMEN: stop(f'{a:#x} ({w}) valt samen met {t} ({w2})')
    def schrijf(s, pad):
        json.dump(dict(gebieden=[dict(begin=hex(a), einde=hex(a + n), bytes=n, eigenaar=w, wat=t) for a, n, w, t in sorted(s.gebruikt)],
                       ruimte=[dict(begin=hex(a), einde=hex(b), eigenaar=w, wat=t) for a, b, w, t in s.gebieden],
                       haken=[dict(adres=hex(a), oud=f'{o:08x}', nieuw=f'{n:08x}', eigenaar=w) for a, (o, n, w) in sorted(s.haken.items())],
                       nummers=[dict(soort=k, nummer=n if isinstance(n, str) else hex(n), eigenaar=w, wat=t) for (k, n), (w, t) in sorted(s.nummers.items(), key=lambda x: (x[0][0], str(x[0][1])))],
                       lopend=[dict(begin=hex(a), bytes=n, eigenaar=w, wat=t) for a, n, w, t in LOPEND],
                       samen=[dict(adres=hex(a), wie=x) for a, x in SAMEN.items()]), open(pad, 'w'), indent=1)
    def tel(s):
        t = {}
        for _, _, w in s.haken.values(): t[w] = t.get(w, 0) + 1
        return t
