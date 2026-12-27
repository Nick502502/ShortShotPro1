#!/usr/bin/env python3
"""De ene lijst van meetgebieden: gebieden.json, gemaakt uit de geheugenkaart van versie 4.
  python3 -I lijst.py maak  [V4-geheugenkaart.py]     schrijft gebieden.json (daarna ./bouw.sh)
  python3 -I lijst.py toets [V4-geheugenkaart.py]     stopt als versie 4 iets gebruikt dat gebieden.json niet dekt (doet bouw.sh altijd)
RUIMTES = al het geheugen dat volgens onze analyse vrij is, met de manier waarop het gevuld kan worden. Alles daarvan krijgt een patroon; de stukken
van versie 4 krijgen een eigen naam, de rest heet FREE."""
import importlib.util, json, os, sys
H = os.path.dirname(os.path.abspath(__file__)) + '/'
V4 = H + '../../onze/geheugenkaart.py'
JSON = H + 'areas.json'
VROEG, VULLING, LAAT, START, MODULE = range(5)          # zie crate/src/main.rs
EIGEN = (0x14c80, 0x1b000)                      # code en gegevens van de meetkaart zelf: het enige vrije stuk zonder patroon
RUIMTES = [   # (begin, einde, soort, wat)
    (0x0007280, 0x0009000, VULLING, 'vulgebied lader kern 0'),
    (0x0009000, 0x000a000, START,   'vulgebied lader kern 0; hier staat tot het eerste scherm de startcode'),
    (0x000a000, 0x0010000, VULLING, 'vulgebied lader kern 0'),
    (0x001b000, 0x0020000, VULLING, 'vulgebied lader kern 1, achter onze eigen code'),
    (0x0034540, 0x0040000, VULLING, 'staart van de lader'),
    (0x0350000, 0x04f0000, VROEG,   'tussen sectie 2 en de taalbank'),
    (0x0592000, 0x05b0000, LAAT,    'vrije staart van sectie 3 (achter het pictogrammenfont)'),
    (0x0deec80, 0x0e0ec80, VROEG,   'na de parameterdatabank'),
    (0x14162c0, 0x1420000, VROEG,   'na de BSS'),
    (0x14baa00, 0x14c0000, LAAT,    'sectie 6, gat 1'),
    (0x14e3600, 0x1500000, MODULE,    'sectie 6, gat 2'),
    (0x15b8d00, 0x15c0000, MODULE,    'sectie 6, gat 3'),
    (0x16999a0, 0x16a0000, MODULE,    'sectie 6, gat 4'),
    (0x16a0000, 0x1734000, VROEG,   'na sectie 6')]
NAAM = {'kaartmotor': 'V4ENGINE', 'recepten': 'V4RECIPE', 'stijlstarter': 'V4START', 'menustijl': 'V4STYLE', 'FUJIMOD-tekst': 'V4TEXT', 'menupagina': 'V4MENU'}
KLEIN = 16                                       # een wijziging tot 16 bytes in bestaande gegevens van de firmware is geen geheugengebruik


class Fout(SystemExit): pass
def stop(t): raise Fout('MEETGEBIEDEN: ' + t)


def v4_gebruikt(pad):
    """[(begin, einde, eigenaar, wat)] en de kleine wijzigingen in bestaande gegevens."""
    s = importlib.util.spec_from_file_location('v4kaart', pad); m = importlib.util.module_from_spec(s); s.loader.exec_module(m)
    g = [tuple(x) for x in m.GEBIEDEN]; klein = []
    for a, n, w, t in m.LOPEND: (klein if n <= KLEIN else g).append((a, a + n, w, t))
    return sorted(g), klein


def maak(g):
    """Knipt de ruimtes op de grenzen van versie 4. Elk stuk van versie 4 moet volledig in ruimtes liggen."""
    for a, e, w, t in g:
        x = a
        for ra, re, *_ in RUIMTES:
            if ra <= x < re: x = min(e, re)
        if x < e: stop(f'versie 4 gebruikt {a:#x}-{e:#x} ({w}: {t}); vanaf {x:#x} kan de meetkaart dat niet meten')
    uit, vrij, tel = [], 0, {}
    for ra, re, soort, wat in RUIMTES:
        p = ra
        for a, e, w, t in g + [(re, re, None, None)]:
            a, e = max(a & ~31, ra), min(e + 31 & ~31, re)
            if e <= p and w: continue
            if a > re or (w and a >= re): continue
            if a > p: vrij += 1; uit.append(dict(naam=f'FREE{vrij}', begin=p, einde=a, soort=soort, v4=None, wat=wat)); p = a
            if w and e > p:
                n = NAAM.get(w, 'V4OTHER'); tel[n] = tel.get(n, 0) + 1
                uit.append(dict(naam=n, begin=p, einde=e, soort=soort, v4=w, wat=t)); p = e
    for n, k in tel.items():                       # een onderdeel op meer plaatsen: volgnummer erachter
        if k > 1:
            for i, x in enumerate(x for x in uit if x['naam'] == n): x['naam'] = n[:7] + str(i + 1)
    return uit


def toets(l, g):
    vorig = 0
    for x in l:
        a, e = x['begin'], x['einde']
        if a % 32 or e % 32 or a >= e or a < vorig: stop(f'gebied {a:#x}-{e:#x} is niet in orde')
        if a < EIGEN[1] and EIGEN[0] < e: stop(f'gebied {a:#x} raakt onze eigen code')
        r = next((r for r in RUIMTES if r[0] <= a and e <= r[1]), None)
        if not r or r[2] != x['soort']: stop(f'gebied {a:#x}-{e:#x} ligt niet in een bekende vrije ruimte')
        vorig = e
    if len(l) > 40 or len({x['naam'] for x in l}) != len(l) or any(len(x['naam']) > 8 for x in l): stop('te veel gebieden of dubbele namen')
    for a, e, w, t in g:
        p = a
        for x in l:
            if x['begin'] <= p < x['einde']: p = min(e, x['einde'])
        if p < e: stop(f'versie 4 gebruikt {a:#x}-{e:#x} ({w}: {t}), maar vanaf {p:#x} meet deze kaart dat niet. Opnieuw maken met onze/lijst.py maak')


def lees(): return json.load(open(JSON))['gebieden']


if __name__ == '__main__':
    pad = sys.argv[2] if len(sys.argv) > 2 else V4
    g, klein = v4_gebruikt(pad)
    if sys.argv[1] == 'maak':
        l = maak(g); toets(l, g)
        d = dict(uitleg='Gemaakt door onze/lijst.py uit de geheugenkaart van versie 4. soort: 0 vroeg, 1 vroeg na controle op de vulling 0xff, 2 bij het eerste scherm, 3 startcode, 4 na het laden van module 0x44', bron=os.path.relpath(os.path.realpath(pad), H + '..'),
                 eigen=[hex(x) for x in EIGEN], bestaande_gegevens=[dict(adres=hex(a), bytes=e - a, eigenaar=w, wat=t) for a, e, w, t in klein], gebieden=[dict(x, begin_hex=hex(x['begin']), einde_hex=hex(x['einde'])) for x in l])
        json.dump(d, open(JSON, 'w'), indent=1, ensure_ascii=False)
    l = lees(); toets(l, g)
    if sys.argv[1] == 'toon' or sys.argv[1] == 'maak':
        for x in l: print(f"{x['naam']:8} {x['begin']:#09x}-{x['einde']:#09x} {x['einde'] - x['begin']:8} soort {x['soort']} {x['wat']}")
    print(f"meetgebieden goed: {len(l)} gebieden, {sum(x['einde'] - x['begin'] for x in l)} bytes; versie 4: {len(g)} gebieden gedekt, {len(klein)} kleine wijzigingen in bestaande gegevens")
