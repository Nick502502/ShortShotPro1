"""Keuring van onze eigen bron en code bij het bouwen: soorten fouten die in V4.5 pas in een lange proefronde (of niet) opvielen, houden nu de bouw tegen.
bron()   nog voor er iets gebouwd wordt (bouw.sh): elk vast adres op een plaats, een klok, eigen woorden van een foto, zelfde nummers van films in code, tekeningen en proeven
kaart()  op de klare code (onze/bouw.py): wie raakt de schermmodule aan voor ze geladen is, en vormen in STIJL.BIN die niet in stijl/py/punten.json verwerkt zijn
Elke functie krijgt haar tekst van lees(), zodat proef/keuring.py er een fout in kan zetten en ziet dat ze gevonden wordt."""
import glob, json, os, re, struct, sys
H = os.path.dirname(os.path.abspath(__file__)) + '/'; W = os.path.abspath(H + '..') + '/'; sys.path[:0] = [H, W + 'gedeeld/py']
import plaatsen as P
class Fout(SystemExit): pass
def stop(t): raise Fout('KEURING: ' + t)
ANDERS = {}                                  # pad -> andere tekst (enkel voor proef/keuring.py)
def lees(p): return ANDERS[p] if p in ANDERS else open(W + p, encoding='utf-8').read()
def kaal(p, t):
    """zonder commentaar en teksten van een regel of meer: alleen wat de computer leest"""
    if p.endswith('.rs'): return re.sub(r'//[^\n]*', '', t)
    if p.endswith('.s'): return re.sub(r'[ \t]@[^\n]*|^@[^\n]*', '', t, flags=re.M)
    if p.endswith('.py'): return re.sub(r'(^|\s)#\s[^\n]*', r'\1', re.sub(r'^("""|    """|        """|            """).*?"""', '', t, flags=re.M | re.S))
    return t
def paden(*q): return sorted({os.path.relpath(x, W) for p in q for x in glob.glob(W + p)})
CODE = lambda: paden('crate/src/*', 'crate/*.rs', 'bv/src/*', 'bv/*.rs', 'ef/src/*', 'ef/*.rs', 'foto/src/*', 'foto/*.rs', 'formaat/src/*', 'formaat/*.rs', 'gedeeld/*.rs', 'gedeeld/*.s', 'stijl/keten/starter/src/*', 'stijl/keten/starter/*.rs',
    'stijl/patch/dunne-ui/*.rs', 'stijl/patch/dunne-ui/*.s', 'stijl/*.py', 'onze/*.py')
getallen = lambda t: ((m.start(), int(m[0].replace('_', ''), 16)) for m in re.finditer(r'\b0x[0-9a-fA-F][0-9a-fA-F_]*', t))
regel = lambda t, i: t.count('\n', 0, i) + 1

def plaatsen():
    """Een adres in een eigen gebied staat enkel in gedeeld/plaatsen.rs. De fout van V4.5: INFO_GAP schoof op in python, crate/ schreef nog op de oude plaats en de receptenlijst bleef leeg."""
    G = [(P.VERHOUDING, P.VERHOUDING_EINDE), (P.FILMTAB, P.STARTER_EINDE), (P.STIJL, P.WERK_EINDE), (P.PEAK, P.PEAK_EINDE), (P.MENUTAB, P.MENUTAB_EINDE)]; M = {v for k, v in P.ALLE.items() if k.startswith('MERK_')} | {P.EFFECTEN + o for o in range(4, 0x54, 4)}
    MAG = {('crate/build.rs', 0x480000), ('onze/bewerken.py', 0x480000),          # plaats van het blad op een kaart zonder STIJL.BIN (v4basis): nergens gebruikt
        ('stijl/pipeline.py', 0x354000), ('formaat/src/main.rs', 0x400000 + 1), ('onze/geheugenkaart.py', 0x1e000)}          # begin van het vrije gat; een aantal sectoren; een lengte
    MAG |= {(p, P.MENUTAB + o) for p in ('crate/src/film.rs', 'onze/geheugenkaart.py') for o in (0xd0, 0xd4)} | {('crate/src/scherm.rs', P.MENUTAB + 0x800)}          # rij 8 van de kopie van cc_menu.py; stand zonder peaking (kaart v42), bouw_code.sh geeft de echte
    for p in CODE():
        if p in ('gedeeld/plaatsen.rs', 'onze/keuring.py'): continue
        t = kaal(p, lees(p))
        for i, v in getallen(t):
            if (any(a <= v < b for a, b in G) or v in M) and (p, v) not in MAG: stop(f'{p}: {v:#x} staat als getal in de code; gebruik de naam uit gedeeld/plaatsen.rs ({t[max(0, i - 40):i + 14].strip()!r})')

def klok():
    """FUN_0096a2e8 telt tikken van 10 ms: enkel langs gedeeld/klok.rs, waar de eenheid in de naam zit."""
    for p in CODE():
        if p in ('gedeeld/klok.rs', 'onze/keuring.py'): continue
        for i, v in getallen(kaal(p, lees(p))):
            if v in (0x96a2e8, 0x96a324): stop(f'{p}: roept de klok {v:#x} zelf aan; gebruik gedeeld/klok.rs')

def contextwoorden(ons=None):
    """Onze woorden in de gegevens van een foto: elk maar een keer, en niet een dat 3.82 zelf gebruikt (het merk van NOISE REDUCTION stond in V4.5 eerst op FILM 1 van FILM SIMULATION BKT)."""
    J = json.loads(lees('gedeeld/contextwoorden.json')); zij = {int(x, 16) for x in J['woorden']}; ons = ons or {k: v for k, v in P.ALLE.items() if k.startswith('CTX_')}
    BEREIK = {0x1498: 0x2a}          # per stand (+0x1478, hoogstens 0x29); de andere rijen zijn kort: 16 woorden is ruim
    if len(set(ons.values())) != len(ons): stop('twee eigen woorden van een foto op dezelfde plaats')
    for n, w in ons.items():
        if w % 4 or w in zij: stop(f'{n}: +{w:#x} in de gegevens van een foto gebruikt de camera zelf (gedeeld/contextwoorden.json)')
        for r in (int(x, 16) for x in J['rijen']):
            if r <= w < r + 4 * BEREIK.get(r, 16): stop(f'{n}: +{w:#x} ligt in een rij die de camera vanaf +{r:#x} leest (gedeeld/contextwoorden.json)')
    for p in CODE():
        if p in ('gedeeld/plaatsen.rs', 'onze/keuring.py') or p.startswith('onze/'): continue
        for i, v in getallen(kaal(p, lees(p))):
            if v in ons.values(): stop(f'{p}: +{v:#x} staat als getal in de code; gebruik de naam uit gedeeld/plaatsen.rs')

def instelnummers(): return {int(x, 16) for x in json.loads(lees('gedeeld/instelnummers.json'))['instellingen']}
def instellingen(ons=None):
    """Nummers van onze instellingen: na elkaar, elk maar een keer, en niet een dat 3.82 zelf gebruikt. In V4.5 waren Peaking strength en 4:3 preview 0x196 en 0x197, van FUN_00f22e00: kiezen schreef ook velden van de camera, tot in de RAF."""
    ons = ons or {k: v for k, v in P.ALLE.items() if k.startswith('IN_')}; zij = instelnummers()
    for n, w in ons.items():
        if w in zij: stop(f'{n}: instelling {w:#x} gebruikt de camera zelf (gedeeld/instelnummers.json)')
    L = list(ons.values())
    if L != list(range(L[0], L[0] + len(L))): stop('de nummers van onze instellingen (IN_.. in gedeeld/plaatsen.rs) volgen elkaar niet op: h_getter, h_setter en h_waarde (ef/src/hooks.s) rekenen daarop')
    if f'.equ EERSTE, {L[0]:#x}' not in kaal('.s', lees('ef/src/hooks.s')): stop(f'EERSTE in ef/src/hooks.s is niet {L[0]:#x} (IN_HALATION in gedeeld/plaatsen.rs)')
    for p in CODE():
        if p in ('gedeeld/plaatsen.rs', 'onze/keuring.py', 'ef/src/hooks.s') or not p.startswith(('ef/', 'onze/')): continue
        for i, v in getallen(kaal(p, lees(p))):
            if v in L: stop(f'{p}: instelling {v:#x} staat als getal in de code; gebruik de naam uit gedeeld/plaatsen.rs')

def films():
    """De nummers van de beelden van de extra films staan in de code, de tekeningen en het bakken van de strepen; de verwijzingen die film.rs wijzigt ook in de geheugenkaart (voor de proeven)."""
    f = kaal('.rs', lees('crate/src/film.rs')); g = kaal('.py', lees('stijl/py/gvffkunst.py')); n = lambda t: [v for _, v in getallen(t)]
    rij = lambda naam: n(re.search(rf'static {naam}: [^=]+= \[([^;]+?)\];', f)[1]); teken = lambda naam: n(re.search(rf'{naam}=\{{(0x[^}}]+)\}}', g)[1])
    if rij('HUD') != teken('FILMX') or rij('QB') != teken('FILMQ'): stop('beelden van de extra films: HUD en QB in crate/src/film.rs zijn niet FILMX en FILMQ in stijl/py/gvffkunst.py')
    k = lees('stijl/py/punten_bak.py'); extra = n(re.search(r'EXTRA=\{([^}]+)\}', k)[1])
    if set(extra) != {*rij('HUD'), *rij('QB')}: stop('beelden van de extra films: EXTRA in stijl/py/punten_bak.py loopt uit elkaar met crate/src/film.rs')
    import geheugenkaart as GK
    veld = set(n(re.search(r'static VELD: [^=]+= \[(.+?)\];', f, re.S)[1])); veld = {v for v in veld if v > 0x1400000} | ({0x142ecb0 + 0x30} if '0x142_ecb0 + 0x30' in f else set()) | {int(re.search(r'const RAWVELD: usize = (\w+);', f)[1].replace('_', ''), 16)}
    if {a for a in GK.FILMS_LOOPT if a >= 0x1400000} != veld: stop('FILMS_LOOPT in onze/geheugenkaart.py is niet VELD en RAWVELD in crate/src/film.rs')

def bron():
    plaatsen(); klok(); contextwoorden(); instellingen(); films(); print('keuring bron: vaste adressen, klok, contextwoorden, instelnummers, films goed')

# ---------- op de klare code ----------
MODULES = ((0x1420000, 0x14c0000), (0x1600000, 0x1700000))          # 0x41 (scherm, met onze menutabellen erachter) en 0x44
# Bereikbaar van buiten de module en toch goed: elk loopt pas als de module er zeker staat
MAG_MODULE = {'film::aan': 'enkel als blad::MODULE gezet is', 'film::VELD': 'tabel van film::aan', 'blad::cursor': 'enkel met een van onze knopen open', 'scherm::vakmaat': 'enkel als onze lijst opengaat of open is',
    'terugkijk': 'geen adres: 640x360 als breedte en hoogte in een woord'}
INGEBOUWD = ('cursor_bepalen', 'blad::bank_dicht', 'blad::bewaren', 'blad::wissen', 'blad::paginas', 'blad_af', 'blad_zet', 'film::scherm')          # aanroepers van de vier hierboven: bij een andere keuze van delen zet de compiler ze daar soms gewoon in
def module_adressen(elfs, haken):
    """De camera laadt de schermmodule pas als iets haar adressen aanraakt, en ook lezen telt: te vroeg aanraken schuift heel het opstarten op (V4.5, films). Volgt elke sprong en elk adres vanaf onze haken buiten de modules."""
    import elf
    from capstone import Cs, CS_ARCH_ARM, CS_MODE_ARM
    from capstone.arm import ARM_OP_IMM, ARM_OP_MEM, ARM_REG_PC
    import bisect
    md = Cs(CS_ARCH_ARM, CS_MODE_ARM); md.detail = True; inmod = lambda a: any(x <= a < y for x, y in MODULES)
    naam, code, soort = {}, [], {}
    for pad in elfs:
        mk = []; seg, sym = elf.lees(pad, mk); soort.update(mk)          # vanaf hier opdrachten of gegevens
        for n, v in sym.items():
            if not n.startswith('$'): naam.setdefault(v, n)
        code += seg
    grens = sorted(soort); opdracht = lambda a: (i := bisect.bisect_right(grens, a)) > 0 and soort[grens[i - 1]] == 'a'
    adres = sorted(naam); w32 = lambda a: next((struct.unpack_from('<I', b, a - va)[0] for va, b in code if va <= a and a + 4 <= va + len(b)), None)
    fn = lambda a: adres[bisect.bisect_right(adres, a) - 1] if adres and a >= adres[0] else None; ons = lambda a: any(va <= a < va + len(b) for va, b in code)
    def lijst(f):
        """(waar gaat f heen, welke adressen maakt ze)"""
        e = adres[bisect.bisect_right(adres, f):][:1]; va, b = next((s for s in code if s[0] <= f < s[0] + len(s[1])), (0, b'')); eind = min(e[0] if e else va + len(b), va + len(b)); K, r = {}, set(); a = f
        while a + 4 <= eind:
            if not opdracht(a): a += 4; continue
            for x in md.disasm(b[a - va:a - va + 4], a):
                o = x.operands
                if x.mnemonic[0] == 'b' and o and o[0].type == ARM_OP_IMM: r.add(o[0].imm)
                elif x.mnemonic.startswith('movw'): K[o[0].reg] = o[1].imm
                elif x.mnemonic.startswith('movt'): r.add(K.get(o[0].reg, 0) | o[1].imm << 16)
                elif x.mnemonic.startswith('ldr') and len(o) > 1 and o[1].type == ARM_OP_MEM and o[1].mem.base == ARM_REG_PC and not o[1].mem.index: r.add(w32(a + 8 + o[1].mem.disp) or 0)
            a += 4
        if naam[f].startswith(('h_', 'a_', 'v_', 'i_', 'p_', 'fx_', 'haak_', 'pas_')) and eind < va + len(b) and opdracht(eind - 4) and opdracht(eind) and doorloop(b, va, eind): r.add(eind)
        if naam[f].endswith('VELD'): r |= {struct.unpack_from('<I', b, i - va)[0] for i in range(f, eind - 3, 4)}
        return r
    def doorloop(b, va, eind):          # onze assembler: loopt de vorige ingang gewoon door in de volgende? (Rust doet dat nooit)
        w = struct.unpack_from('<I', b, eind - va - 4)[0]; return eind - va >= 4 and (w >> 28 != 0xe or not ((w >> 24 & 15) == 10 or (w & 0x0fff0000) == 0x08bd0000 and w & 0x8000 or (w & 0x0ffffff0) == 0x012fff10 or (w & 0x0c10f000) == 0x0410f000)) and w >> 28 < 15
    mooi = lambda n: '::'.join(re.sub(r'^\d+', '', x) for x in re.findall(r'\d+[A-Za-z_]\w*?(?=\d+[A-Za-z_]|$)', re.sub(r'^_R.*?_6xp1rec|^_RNvC\w+?_6xp1rec|^_RN\w*?_5xp1ef|^_RN\w*?_5xp1bv', '', n))) if n.startswith('_R') else n
    st = [(fn(d), h) for h, d in haken if not inmod(h) and ons(d)]; van = {}
    def weg(f):
        t = []
        while f in van and len(t) < 9: f = van[f]; t.append(mooi(naam[f]) if f in naam else 'haak ' + hex(f))
        return 'langs ' + ' < '.join(t)
    while st:
        f, h = st.pop()
        if f is None or f in van: continue
        van[f] = h
        for a in lijst(f):
            if inmod(a):
                if not any(mooi(naam[f]).endswith(k) for k in (*MAG_MODULE, *INGEBOUWD)): stop(f'{mooi(naam[f])} raakt {a:#x} in een module aan en is te bereiken {weg(f)}: staat die module er dan zeker al? Zo ja: zet haar met reden in MAG_MODULE (onze/keuring.py)')
            elif ons(a) and fn(a) not in van and (opdracht(a) or naam[fn(a)].endswith('VELD')): st.append((fn(a), f))
    return len(van)

def punten(stijl):
    """Is elke vorm van STIJL.BIN op haar plaats al eens nagekeken op dunne strepen (proef streepjes)? De lijst staat in stijl/py/punten_gekeurd.json; een nieuw beeld of een andere plaats staat er niet in.
    In V4.5 vielen de namen van de nieuwe films pas in de proefronde op: 35 fouten, omdat punten.json niet opnieuw gebakken was. Andere groepen, OPNAME=0 of PUNTEN=0: vergelijkingskaart, niet gekeurd."""
    import schakelaars as S
    if S.PUNTEN != '1' or not S.OPNAME or S.GROEPEN is not None: return
    V = vormen(stijl); G = set(json.loads(lees('stijl/py/punten_gekeurd.json')))
    if (n := {v: b for v, b in V.items() if v not in G}): stop(f'{len(n)} vormen in STIJL.BIN zijn nog niet nagekeken op dunne strepen (beelden {", ".join(sorted({hex(b) for b in n.values()})[:8])}). Bouwen met PUNTEN=kaal, stijl/py/punten_bak.py bij, de proeven streepjes en streepjes-scherm, en dan: ./ccpy.sh onze/keuring.py punten STIJL.BIN')
def vormen(stijl):
    """{vorm en plaats binnen 4 punten: beeld}: meer telt niet voor lcd (1 op 1) en zoeker (1,25)"""
    sys.path.append(W + 'proef'); from strepen import beelden
    import hashlib
    return {f'{hashlib.sha256(k).hexdigest()[:12]}.{x % 128}.{y % 128}': n for n, (_, _, _, _, P_) in beelden(stijl).items() for _, L in P_ for _, k, x, y in L}

def kaart(st, elfs, haken):
    n = module_adressen(elfs, haken); punten(st); print(f'keuring kaart: {n} functies buiten de modules raken er geen aan, dunne strepen gekeurd')

if __name__ == '__main__':
    if sys.argv[1:2] == ['punten']: V = sorted(vormen(open(sys.argv[2], 'rb').read())); open(W + 'stijl/py/punten_gekeurd.json', 'w').write('[\n' + ',\n'.join(f'"{v}"' for v in V) + '\n]\n'); print(len(V), 'vormen als gekeurd vastgelegd')
    else: bron()
