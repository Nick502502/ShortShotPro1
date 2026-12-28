#!/usr/bin/env python3
"""Bouwt de code van de menustijl: hooks.s + symbols.ld + code.rs -> blob.bin (Rust), nagekeken tegen het stockbeeld (oude woorden, vrije plaats, enkel ARM-code, geen VFP), met data.bin ernaast.

Gebruik: pipeline.py PATCHMAP STOCK_FFUSER UITMAP DATA.bin PLAN_JSON CRATE CARGO_TARGET      (INSTELLINGEN = uitvoer van plaats.py, STAP = uitvoer van py/stap.py)
Schrijft alleen in UITMAP en CARGO_TARGET. Overschrijft nooit een bestaande UITMAP. Raakt geen camera of apparaat aan.
"""
import hashlib, json, os, struct, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)) + '/../gedeeld/py'); import plaatsen
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)) + '/../onze'); import schakelaars as S
from capstone import Cs, CS_ARCH_ARM, CS_MODE_ARM
from capstone.arm import ARM_OP_REG, ARM_OP_MEM, ARM_OP_IMM, ARM_REG_PC

TARGET = 'armv7r-none-eabi'      # soft-float: de firmware gebruikt nergens VFP

# Gebieden waar een patch in het RAM-image niet blijft staan (zie, par. 5)
VLUCHTIG = [
    (0x130000, 0x345A54, 'section-2 wordt door FUN_00863770 opnieuw uit de interne flash geladen'),
    (0x510000, 0x591134, 'section-3 wordt door FUN_00863718 opnieuw uit de interne flash geladen'),
    (0x001800, 0x004000, 'stapels van de loader, worden bij het starten op nul gezet'),
    (0x0067E0, 0x007280, 'BSS van de loader, wordt bij het starten op nul gezet'),
]

def hoort(h): return (S.OPNAME or not h.get('k3')) and (not h.get('snel') or getattr(S, h['snel']))          # snel: schakelaar van een versnelling
def k3const():
    s = json.load(open(os.environ['STAP'])); k = s['k3beeld']
    return ''.join(f"const {n}: {'u32' if n[:3] == 'K3_' else 'i32'} = {v};\n" for n, v in s['k3'].items()) + f'static K3BEELD: [u16; {len(k)}] = {k};\n'
def bron(pdir):
    s = open(os.path.join(pdir, 'code.rs')).read(); films = S.FILMS_EXTRA          # extra filmsimulaties (onze/films.py): regels met //@films enkel dan
    zonder = lambda t: ''.join(l.replace(' //@films\n', '\n') for l in t.splitlines(True) if films or not l.endswith('//@films\n'))
    if S.SNEL_HIST: s = s.replace('= 21 //@k3\n;', '= 22 //@k3\n;')
    if S.OPNAME: s = s.replace('//@k3bestand\n', zonder(open(os.path.join(pdir, 'opname.rs')).read()) + k3const()); return ''.join(l.replace(' //@k3\n', '\n') for l in s.splitlines(True) if not l.endswith('//@k3uit\n'))
    return ''.join(l.replace(' //@k3uit\n', '\n') for l in s.splitlines(True) if not l.endswith(('//@k3\n', '//@k3bestand\n'))).replace('= 19\n;', '= 19;')

def constanten():
    """Constanten voor code.rs uit STAP en de schakelaars."""
    s = json.load(open(os.environ['STAP'])); j = json.dumps; ja = lambda x: j(bool(x))
    plek = ''.join(f'const P_{n}: u32 = {getattr(plaatsen, n):#x};\n' for n in ('VERHOUDING', 'MERK_VERHOUDING', 'BV_VERSIE', 'BV_STAND', 'FILMSTAND', 'MERK_FILMS', 'STARTER'))          # wat de code van andere delen leest
    return plek + '\n'.join(('', f"const CIJFERSTAP: [u8; 13] = {j(s['cijfer'])};", f"const TELLERSTAP: i32 = {s['teller']};", f"const TELLERBEELD: [u16; 10] = {j(s['beeld'])};",
        f"const STDSTAP: i32 = {s['stdstap']};", f"const STDBAND: u32 = {s['band']};", f"const STDVELD: u32 = {s['veld']};", f"const STDN: usize = {len(s['std'])};", f"const STDPAREN: [[u16; 2]; STDN] = {j(s['std'])};",
        f"const DRIVEBEELD: [[u16; 2]; 8] = {j(s['drive'])};", f"const WOORDBEELD: [u16; 2] = {j(s['woord'])};",
        f"const V43: bool = {ja(s['v43'])};", f"const V43B: bool = {ja(s['g2'])};", f"const V43Z: bool = {ja(s['g4'])};", f"const SNEL_SOM: bool = {ja(S.SNEL_SOM)};", f"const SNEL_KLEIN: bool = {ja(S.OPNAME and S.SNEL_KLEIN)};", ''))

def fail(msg):
    sys.exit('FOUT: ' + msg)

def i(v):
    return int(v, 0) if isinstance(v, str) else v

def word(b, a):
    return struct.unpack_from('<I', b, a)[0]

# ---------- gebieden uit het RAM-plan ----------
class Plan:
    def __init__(self, path):
        p = json.load(open(path))['plan']
        self.size = p['size']
        self.regions = [(r['address'], r['address'] + r['source']['decoded_size'], r['name']) for r in p['regions']]
        self.bss = [(b['address'], b['address'] + b['size'], 'BSS ' + b['name']) for b in p['bss']]
        self.edits = {e['address'] for e in p['edits']}
    def init_region(self, a, e):
        return next((r for r in self.regions if r[0] <= a and e <= r[1]), None)
    def overlap(self, a, e):
        return next((r for r in self.regions + self.bss if r[0] < e and a < r[1]), None)

# ---------- verplaatsbare instructie? ----------
def relocatable(w, addr):
    """De hook voert het oude woord elders uit; het mag dus niet van PC afhangen of springen."""
    md = Cs(CS_ARCH_ARM, CS_MODE_ARM); md.detail = True
    ins = next(md.disasm(struct.pack('<I', w), addr), None)
    if ins is None:
        fail(f'hook {addr:#x}: {w:#010x} is geen herkende ARM-instructie')
    if ins.mnemonic.startswith(('b', 'bl', 'bx', 'blx')) and not ins.mnemonic.startswith(('bic', 'bfc', 'bfi', 'bkpt')):
        fail(f'hook {addr:#x}: spronginstructie "{ins.mnemonic} {ins.op_str}" is niet verplaatsbaar')
    r, wr = ins.regs_access()
    if ARM_REG_PC in r or ARM_REG_PC in wr or any(
            (o.type == ARM_OP_REG and o.reg == ARM_REG_PC) or (o.type == ARM_OP_MEM and o.mem.base == ARM_REG_PC)
            for o in ins.operands):
        fail(f'hook {addr:#x}: "{ins.mnemonic} {ins.op_str}" gebruikt PC, niet verplaatsbaar')
    return f'{ins.mnemonic} {ins.op_str}'

STUB = '''
    .global stub_{n}
stub_{n}:                         @ hook op {addr:#x}
    push  {{r0-r3, r12, lr}}
    mrs   r12, cpsr
    push  {{r4, r12}}
    mov   r4, sp                  @ r4 overleeft de aanroep (AAPCS)
    bic   sp, sp, #7              @ firmware houdt sp niet op 8 uitgelijnd
    mov   r0, r4                  @ argument: Frame*
    bl    {fn}
    mov   sp, r4
    pop   {{r4, r12}}
    msr   cpsr_f, r12
    pop   {{r0-r3, r12, lr}}
    .global stub_{n}_oud
stub_{n}_oud:
    .word {old:#010x}             @ verplaatst: {txt}
    b     fw_terug_{n}
'''

# ---------- kleine ELF32-lezer ----------
def read_elf(path):
    b = open(path, 'rb').read()
    if b[:6] != b'\x7fELF\x01\x01' or struct.unpack_from('<H', b, 18)[0] != 40:
        fail('geen little-endian ARM-ELF')
    phoff, shoff, flags = struct.unpack_from('<III', b, 28)
    phn = struct.unpack_from('<H', b, 44)[0]; shn = struct.unpack_from('<H', b, 48)[0]
    loads = []
    for k in range(phn):
        t, off, va, pa, fs, ms, fl, al = struct.unpack_from('<8I', b, phoff + 32 * k)
        if t == 1 and ms:
            loads.append((va, b[off:off + fs] + bytes(ms - fs)))
    secs = [struct.unpack_from('<10I', b, shoff + 40 * k) for k in range(shn)]
    syms = {}
    for s in secs:
        if s[1] in (4, 9):
            fail('ELF bevat nog relocaties')
        if s[1] == 2:
            st = secs[s[6]]
            for o in range(s[4], s[4] + s[5], 16):
                n, v, sz, info, oth, shx = struct.unpack_from('<IIIBBH', b, o)
                e = b.index(0, st[4] + n)
                name = b[st[4] + n:e].decode()
                if name: syms[name] = (v, sz)
    return loads, syms, flags

def build_blob(patch, out, crate, target_dir, plan, stock, pdir, I):
    cfg = I['eigen_code']; base, cap = i(cfg['basis']), i(cfg['maximum'])
    if base % 64: fail('blob-basis moet op 64 uitgelijnd zijn')
    hit = plan.overlap(base, base + cap)
    if hit: fail(f'blobruimte overlapt {hit[2]} ({hit[0]:#x}-{hit[1]:#x})')
    if base + cap > plan.size: fail('blobruimte ligt voorbij het RAM-image')
    if any(stock[base:base + cap]): fail('blobruimte is niet nul in het stock-image')
    gen = os.path.join(out, 'gen'); os.mkdir(gen)
    asm = ['    .syntax unified', '    .arm', '    .section .text.hooks, "ax", %progbits', '    .balign 4']
    ld = [f'MOD_BASE = {base:#x};', f'MOD_SIZE = {cap:#x};']
    ld.append(f"DATA_BASIS = {i(I['data']['basis']):#x};")
    for n, h in enumerate(patch['hooks']):
        a, old = i(h['adres']), i(h['oud'])
        if a % 4: fail(f'hook {a:#x} niet op 4 uitgelijnd')
        if not plan.init_region(a, a + 4): fail(f'hook {a:#x} ligt buiten geladen code')
        if word(stock, a) != old: fail(f'hook {a:#x}: verwacht {old:#010x}, stock heeft {word(stock, a):#010x}')
        asm.append((open(os.path.join(pdir, h['stub'])).read() if h.get('stub') else STUB).format(n=n, addr=a, fn=h['functie'], old=old, txt=relocatable(old, a)))
        ld.append(f'fw_terug_{n} = {a + 4:#x};')
    asm.append('    .balign 4\n    .global stub_tab\nstub_tab:\n    .word ' + ', '.join(f'stub_{n}' for n in range(len(patch['hooks']))))
    if S.SNEL_GEHEUGEN: asm.append(open(os.path.join(pdir, 'snelgeheugen.s')).read())          # OP-D2, aangezet door de starter; standaard uit
    open(gen + '/hooks.s', 'w').write('\n'.join(asm) + '\n')
    open(gen + '/patch.rs', 'w').write(bron(pdir) + constanten())
    open(gen + '/symbols.ld', 'w').write('\n'.join(ld) + '\n')
    env = dict(os.environ, MOD_GEN_DIR=os.path.abspath(gen), CARGO_TARGET_DIR=target_dir,
               RUSTFLAGS=f'--remap-path-prefix={os.path.dirname(os.path.abspath(crate))}=.')
    subprocess.run(['cargo', 'build', '-q', '--release', '--target', TARGET, '--offline'], cwd=crate, env=env, check=True)
    elf = os.path.join(target_dir, TARGET, 'release', 'xp1mod')
    loads, syms, flags = read_elf(elf)
    if len(loads) != 1 or loads[0][0] != base: fail(f'verwacht 1 segment op {base:#x}, kreeg {[hex(l[0]) for l in loads]}')
    blob = loads[0][1]; blob += bytes(-len(blob) % 4)
    if len(blob) > cap: fail('blob te groot')
    if flags & 0x400: fail('ELF is hard-float')
    check_code(blob, base, syms)
    open(out + '/blob.elf', 'wb').write(open(elf, 'rb').read())
    open(out + '/blob.bin', 'wb').write(blob)
    json.dump({k: hex(v[0]) for k, v in sorted(syms.items()) if not k.startswith('$')}, open(out + '/symbolen.json', 'w'), indent=1)
    return base, blob, syms

def check_code(blob, base, syms):
    """Alleen ARM-code, geen VFP/NEON, geen SVC, geen CP15."""
    md = Cs(CS_ARCH_ARM, CS_MODE_ARM)
    lst = []
    thumb = [k for k in syms if k == '$t' or k.startswith('$t.')]
    if thumb: fail('blob bevat Thumb-code')
    for off in range(64, len(blob), 4):
        w = word(blob, off); cond = w >> 28
        ins = next(md.disasm(blob[off:off + 4], base + off), None)
        lst.append(f'{base + off:#x}: {w:08x}  ' + (f'{ins.mnemonic} {ins.op_str}' if ins else '.word'))
        if cond != 15 and (w >> 25 & 7 == 6 or w >> 24 & 15 == 14) and (w >> 8 & 15) in (10, 11):
            fail(f'VFP-instructie op {base + off:#x}: {w:08x}')
    global LISTING; LISTING = '\n'.join(lst) + '\n'
LISTING = ''

def main():
    if len(sys.argv) != 8: sys.exit(__doc__)
    pdir, stockp, out, datap, planp, crate, tdir = sys.argv[1:]
    patch = json.load(open(pdir + '/patch.json'))          # per haak: adres, oud woord, functie; k3 = enkel met OPNAME, stub = eigen sjabloon in plaats van STUB
    patch['hooks'] = [h for h in patch['hooks'] if hoort(h)]
    I = json.load(open(os.environ['INSTELLINGEN'])); plan = Plan(planp); stock = open(stockp, 'rb').read()
    if len(stock) != plan.size: fail('stock ffuser.bin heeft niet de plangrootte')
    adressen = [i(h['adres']) for h in patch['hooks']]
    if len(set(adressen)) != len(adressen): fail('twee haken op een adres')
    for a in adressen:
        if a in plan.edits: fail(f'{a:#x} wordt al door het bootplan gewijzigd')
        for lo, hi, why in VLUCHTIG:
            if lo <= a < hi: fail(f'{a:#x}: patch blijft niet staan: {why}')
    os.mkdir(out); base, blob, syms = build_blob(patch, out, crate, tdir, plan, stock, pdir, I); open(out + '/blob.lst', 'w').write(LISTING)
    db, dm, data = i(I['data']['basis']), i(I['data']['maximum']), open(datap, 'rb').read()
    if not 0x354000 <= db or db + dm > plaatsen.STIJL_EINDE or len(data) > dm or db % 16: fail('gegevensgebied moet binnen 0x354000-STIJL_EINDE liggen')
    if plan.overlap(db, db + dm) or any(stock[db:db + dm]): fail('gegevensgebied is niet vrij in het stock-image')
    open(out + '/data.bin', 'wb').write(data)
    for n, h in enumerate(patch['hooks']): print(f"  haak {i(h['adres']):#x} -> {h['functie']} (stub_{n} op {syms[f'stub_{n}'][0]:#x})")
    for naam, a, b in (('code', base, blob), ('gegevens', db, data)): print(f'  {naam} {a:#x}-{a + len(b):#x} ({len(b)} bytes) sha256 {hashlib.sha256(b).hexdigest()}')

if __name__ == '__main__':
    main()
