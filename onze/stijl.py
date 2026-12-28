"""Dunne menustijl als deel (Part) van de ketenkaart. Op de kaart zelf staat alleen de starter (keten/starter, 0x3f000-0x40000 in het vulgebied van de lader)
en per haak een sprong; code en gegevens komen uit \\SHOTPRO\\STIJL.BIN. Lengte en controlegetal van dat ene bestand zitten in de starter: ffboot.bin en STIJL.BIN horen bij elkaar."""
import json, os, struct, subprocess, sys, zlib
import plaatsen as P
import schakelaars as S
from classic_chrome.engine.card import Part
from elf import een as elf
W = os.path.abspath(os.path.dirname(os.path.abspath(__file__)) + '/../stijl') + '/'
GEBIED = (P.STARTER, P.STARTER_EINDE)
sys.path.append(os.path.dirname(os.path.abspath(__file__)) + '/../stijl/py'); from meng import meng
som = lambda b: meng(b) if S.SNEL_SOM else zlib.crc32(b)          # controlegetal van STIJL.BIN in de starter; formaat/ rekent hetzelfde (onze/formaat.py, SOM_STIJL)
UIT = W + 'keten/uit/doel/armv7r-none-eabi/release/xp1start'
KOPPEL, KOPPEL_FN = 0x956a2c, 0x965050          # bestandstaak: kaart koppelen
LUS, LUS_FN = 0x1427278, 0x14267d8              # schermtaak: gebeurtenis verwerken


class Stijl(Part):
    wie = 'menustijl'
    def __init__(self, map_):
        """map_: uitvoer van bouw.sh met keten/instellingen.json (blob.bin, data.bin, symbolen.json, patch.json)"""
        I = json.load(open(W + 'keten/instellingen.json')); self.basis, d = int(I['eigen_code']['basis'], 0), int(json.load(open(map_ + '/data.json'))['basis'], 0)          # plaats van de gegevens: zoals gebouwd (met K3 ligt ze een blad hoger)
        blob, data = open(map_ + '/blob.bin', 'rb').read(), open(map_ + '/data.bin', 'rb').read()
        self.databasis = d; b = blob.ljust(d - self.basis, b'\0') + data; self.bestand = b.ljust(-(-len(b) // 512) * 512, b'\0')
        self.sym = {k: int(v, 0) for k, v in json.load(open(map_ + '/symbolen.json')).items()}
        self.haken = [(int(h['adres'], 0), int(h['oud'], 0)) for h in json.load(open(W + 'patch/dunne-ui/patch.json'))['hooks'] if (S.OPNAME or not h.get('k3')) and (not h.get('snel') or getattr(S, h['snel']))]

    def check(self, fw):
        for a, o in self.haken: fw.expect(a, o, 'haak menustijl')
        self.bl_ = lambda van, naar: 0xeb000000 | (naar - van - 8 >> 2) & 0xffffff
        fw.expect(KOPPEL, self.bl_(KOPPEL, KOPPEL_FN), 'kaart koppelen'); fw.expect(LUS, self.bl_(LUS, LUS_FN), 'schermtaak')
        gen = W + 'keten/uit/gen'; os.makedirs(gen, exist_ok=True)
        s = ['    .syntax unified\n    .arm\n    .section .text.hooks, "ax", %progbits\n    .balign 4']
        for n, f in (('a_koppel', 'koppel'), ('a_lus', 'gebeurtenis')):
            s.append(f'    .global {n}\n{n}:\n    push {{r4, lr}}\n    mov r4, sp\n    bic sp, sp, #7\n    bl {f}\n    mov sp, r4\n    pop {{r4, pc}}')
        for i, (a, o) in enumerate(self.haken):       # ingang verandert geen enkel register; zolang de stijl uit staat: enkel de oude instructie
            s.append(f'    .global haak_{i}\nhaak_{i}:\n    ldr pc, VEC + {4 * i}\npas_{i}:\n    .word {o:#010x}\n    ldr pc, =' + f'{a + 4:#x}')
        s.append('    .ltorg\n    .global VEC\nVEC:\n    .word ' + ', '.join(f'pas_{i}' for i in range(len(self.haken))) + '\n')
        open(gen + '/haken.s', 'w').write('\n'.join(s))
        r = subprocess.run(['bash', '-c', f'cd {W}keten/starter; export GEN={gen} CARGO_TARGET_DIR={W}keten/uit/doel RUSTFLAGS=--remap-path-prefix={W}=.; cargo build -q --release --target armv7r-none-eabi --offline --features "{S.K_STARTER}"'], capture_output=True, text=True)
        assert r.returncode == 0, r.stderr[-3000:]
        va, self.blob, self.s = elf(UIT); assert va == GEBIED[0] and len(self.blob) <= GEBIED[1] - GEBIED[0]
        assert self.basis == P.STIJL; struct.pack_into('<4I', self.blob, 0x18, self.basis, len(self.bestand), som(self.bestand), self.sym['stijl_aan'])
        if S.SNEL_GEHEUGEN: struct.pack_into('<I', self.blob, 0x2c, self.sym['snel_aan'])

    def write(self, L, asm, bl):
        assert all(x == 0xff for x in L[GEBIED[0]:GEBIED[1]]), 'vulgebied van de lader niet vrij'
        L[GEBIED[0]:GEBIED[0] + len(self.blob)] = self.blob

    def nummers(self):
        """Alle beelden en icoontekens die STIJL.BIN zelf tekent (kop van het gegevensblok, zie stijl/py/bouwdata.py): eigen nummers en vervangen beelden van de firmware."""
        d = self.bestand[self.databasis - self.basis:]; k = lambda o: struct.unpack_from('<I', d, o)[0]; assert d[:4] == b'XUI1'
        return ([('beeld', n, 'getekend door STIJL.BIN') for n in sorted({x & 0x3fff for x in struct.unpack_from(f'<{k(28)}H', d, k(32))})]
                + [('icoonteken', struct.unpack_from('<H', d, k(44) + 12 * i)[0], 'getekend door STIJL.BIN') for i in range(k(40))] + [('bestand', 'STIJL.BIN', 'menustijl')])

    def _b(self, a, n): return 0xea000000 | (self.s[n] - a - 8 >> 2) & 0xffffff

    def markers(self):                                # blob1
        return [(KOPPEL, self.bl_(KOPPEL, KOPPEL_FN), self.bl_(KOPPEL, self.s['a_koppel']))] + [(a, o, self._b(a, f'haak_{i}')) for i, (a, o) in enumerate(self.haken) if a < 0xe00000]

    def module_words(self):                           # schermmodule 0x41
        return {0x41: [(LUS, self.bl_(LUS, LUS_FN), self.bl_(LUS, self.s['a_lus']))] + [(a, o, self._b(a, f'haak_{i}')) for i, (a, o) in enumerate(self.haken) if a >= 0x1420000]}


class HudIcoon(Part):
    wie = 'hud-icoon'
    """Filmnaam van Classic Chrome op het opnamescherm: tabel 0x1467668[MODE_FSIM],
    leeg vak -> tekst 1215 (het teken U+F2B9). De menustijl schrijft dat teken als 'Chrome'; zonder stijl blijft het het gewone teken."""
    TABEL = 0x1467668
    def __init__(self, sims): self.sims = [s for s in sims if s.icon_id]
    def check(self, fw):
        t = fw.words(self.TABEL, 13); assert t[3] == 0xff000368 and t[12] == 0xff000364 and t[7] == 0xff00032e
        for s in self.sims: fw.expect(self.TABEL + 4 * s.mode_fsim, 0, 'leeg vak')
    def module_words(self): return {0x41: [(self.TABEL + 4 * s.mode_fsim, 0, s.icon_id) for s in self.sims]}
