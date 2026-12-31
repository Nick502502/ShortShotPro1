#!/usr/bin/env python3
"""build.py: makes the 5.0.wild SD card. Called by ../build.sh.

Usage: build.py FPUPDATE.DAT CARD46 OUT
  FPUPDATE.DAT  your own copy of the official firmware 3.82 for the X-Pro 1
  CARD46        folder in which the first half of the build put 4.6 (lader.bin, woorden.json, ffsys.bin, SHOTPRO/...)
  OUT           folder for the finished card

recipe.json says for every changed piece where it comes from:
  copy   from your firmware file (F: unpacked, I: inverted, D: as it is; R: code with its jumps set to the same targets), from 4.6 as you just built it (S: style file, L: loader), or a fill value (=)
  own    from parts/*.part, our own bytes only
  words_of_46, moved, windows.py: see the comments below
Everything this program writes contains firmware by Fujifilm: do not share it."""
import hashlib, importlib.util, json, os, struct, sys, zlib
import numpy as np
sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__)) + '/'; ROOT = HERE + '../'; sys.path[:0] = [HERE, ROOT + 'tools', ROOT + 'onze', ROOT + 'stijl/py']
import firmware_image as F
import windows
from pak import pak
from meng import meng

NAME = 'wild-13'; BLOCK = 0x20000; LIST, LIST_END = 0x400000, 0x4cc000; MAGIC = 0x53575058; BANK = 0x4f0000
SEC = {'2': (0x130000, 0x2cbe00), '3': (0x510000, 0xa0000), '4': (0x774000, 0x2549c0), '5': (0xe0ec80, 0x3dbb00), '6': (0x1420000, 0x280000)}
u32 = lambda b, o: struct.unpack_from('<I', b, o)[0]
sha = lambda b: hashlib.sha256(b).hexdigest()
read = lambda p: open(p, 'rb').read()
def need(ok, text):
    if not ok: sys.exit('STOP: ' + text)
def bl(at, to, op=0xeb000000): return op | (to - at - 8 >> 2 & 0xffffff)
def fill(b, n=32): return bytes(b) + bytes(-len(b) % n)
def checksum(b):
    w = np.frombuffer(bytes(b), '<u4').astype(np.uint64); a = (np.cumsum(w, dtype=np.uint64) + np.uint64(1)) & np.uint64(0xffffffff)
    s, e = int(np.sum(a, dtype=np.uint64)) & 0xffffffff, int(a[-1]); return s ^ ((e << 16 | e >> 16) & 0xffffffff)

def sections(dat, card46):
    """the changed firmware sections, in memory"""
    R = json.load(open(HERE + 'recipe.json')); inverted, ram = F.images(dat); style, loader = read(card46 + '/SHOTPRO/STIJL.BIN'), read(card46 + '/lader.bin')
    for n, h in R['parts'].items(): need(sha(read(HERE + f'parts/{n}.part')) == h, f'wild/parts/{n}.part is damaged: unpack the zip file again')
    need(sha(style) == R['style46'] and sha(loader) == R['loader46'], '4.6 was not built correctly')
    flash = lambda a, n: inverted[F.SHIFT + a:F.SHIFT + a + n]; stock = {k: ram[a:a + n] for k, (a, n) in SEC.items()}; stock['3'] = flash(0x1540000, 0xa0000); stock['bank'] = flash(131 * BLOCK, BLOCK)
    M = {k: bytearray(b) for k, b in stock.items()}; M['2'][0x215a54:] = bytes(0x1a5ac); M['2'] += style; need(len(M['2']) == 0x2cbe00, 'length of section 2'); M.update({k: bytearray(n) for k, n in R['start']['size'].items()})
    # 1. code and data of 4.6 that lived in the loader now live in section 4
    for a, e, n in R['moved']: M['4'][n - 0x774000:n - 0x774000 + e - a] = loader[a:e]
    # 2. single words that 4.6 also changes
    words = {int(a, 16): v[1] for a, v in json.load(open(card46 + '/woorden.json')).items()}
    for a in R['words_of_46']: k = next(k for k, (b, n) in SEC.items() if b <= a < b + n); struct.pack_into('<I', M[k], a - SEC[k][0], words[a])
    # 3. copies, fills and our own bytes
    source = dict(F=ram, I=inverted, D=dat, S=style, L=loader)
    for k, l in R['copy'].items():
        m = M[k]
        for kind, at, x, n in l:
            if kind == '=': m[at:at + n] = struct.pack('<I', x) * (n // 4)
            elif kind == 'R':
                for i in range(0, n, 4):
                    w = u32(ram, x + i)
                    if w >> 25 & 7 == 5 and w >> 28 != 15: w = bl(SEC[k][0] + at + i, x + i + 8 + (((w & 0xffffff) ^ 0x800000) - 0x800000 << 2), w & 0xff000000)
                    struct.pack_into('<I', m, at + i, w)
            else: m[at:at + n] = source[kind][x:x + n]
    for part, l in R['own'].items():
        b = read(HERE + f'parts/{part}.part')
        for k, at, o, n in l: M[k][at:at + n] = b[o:o + n]
    # 4. flat panels: measured in your firmware, drawn in our colours
    for n in windows.NUMBERS:
        w, h, s, a = struct.unpack_from('<HHII', ram, R['picture_table'] + 12 * n); to = u32(M['2'], R['picture_table'] + 12 * n + 8 - 0x130000) - 0x130000; b = windows.panel(n, w, h, s, ram[a:a + 200000]); M['2'][to:to + len(b)] = b
    for k, h in R['result'].items(): need(sha(M[k]) == h, f'section {k} is not the tested one')
    return M, stock, ram[:0x40000], R

def differences(old, new, base, step=None):
    """changed words -> list of {address, words | fill<<31, data}, closed by address 0"""
    a, b = np.frombuffer(bytes(old), '<u4'), np.frombuffer(bytes(new), '<u4'); out = bytearray(); runs = []; n = 0
    for i in np.flatnonzero(a != b).tolist():
        if runs and i - runs[-1][1] <= 2 and not (step and (i * 4) // step != (runs[-1][0] * 4) // step): runs[-1][1] = i + 1
        else: runs.append([i, i + 1])
    def add(i, e, v=None):
        nonlocal n; n += 1; out.extend(struct.pack('<2I', base + 4 * i, e - i | (0x80000000 if v is not None else 0))); out.extend(struct.pack('<I', v) if v is not None else b[i:e].tobytes())
    for i, e in runs:
        d = b[i:e]; r = [0, *(np.flatnonzero(np.diff(d)) + 1).tolist(), len(d)]; loose = 0
        for x, y in zip(r, r[1:]):
            if y - x >= 6:
                if loose < x: add(i + loose, i + x)
                add(i + x, i + y, int(d[x])); loose = y
        if loose < len(d): add(i + loose, e)
    return bytes(out) + bytes(4) if n else b''

def main(dat, card46, out):
    M, O, loader, R = sections(read(dat), card46); T = json.load(open(HERE + 'expected.json'))
    # section 2 goes along as a whole; FORMAT must keep our file
    s2 = bytearray(M['2']); old, new = b'A:\\SHOTPRO\\STIJL.BIN\0', b'A:\\SHOTPRO\\WILD.BIN\0\0'; need(s2.count(old) == 1, 'name of the style file'); p = s2.index(old); s2[p:p + len(old)] = new; s2 = fill(s2)
    # of the other sections only the changed words
    lists = bytearray(); at = {}; w4 = lambda a: u32(O['4'], a - 0x774000)
    for name, k, step in (('l4', '4', None), ('l3', '3', None), ('l5', '5', None), ('l6', '6', 0x800)): q = differences(O[k], M[k], SEC[k][0], step); at[name] = LIST + len(lists) if q else 0; lists += q
    lists = fill(lists); need(LIST + len(lists) <= LIST_END, 'lists too long')
    # our code in the empty part of the loader: it puts the words in place each time the camera has loaded a section
    hook = bytearray(fill(M['haak'], 4)); H = R['start']['H']; IN = dict(zip(('loader', 's3', 'bank', 's5', 's6', 'read_fn', 'read_down', 'set_fn', 'set_down'), struct.unpack_from('<9I', hook)))
    text = 'SHOOTING MENU'.encode('utf-16le') + b'\0\0'; note = 'WILD NOT READ'.encode('utf-16le') + b'\0\0'; need(O['bank'].count(text) == 1, 'title of the menu'); q = O['bank'].index(text); warn = bytearray(O['bank']); warn[q:q + len(text)] = note
    a = 0x9000 + len(hook); bank = differences(O['bank'], M['bank'], BANK); hook += bank; warning = 0x9000 + len(hook); hook += differences(O['bank'], warn, BANK); table = 0x9000 + len(hook)
    places = [(0x863388, 'bank', 0xeb000000), (0x863764, 's3', 0xeb000000), (0x8637bc, None, 0xe3a00000), (0x972520, 's5', 0xeb000000), (0x970f1c, 's6', 0xea000000), (0x7905a4, 'read_fn', 0xea000000), (0x7905c8, 'read_down', 0xea000000), (0x794638, 'set_fn', 0xea000000), (0x794690, 'set_down', 0xea000000)]
    for x, to, op in places: need(u32(M['4'], x - 0x774000) == w4(x), f'{x:#x} changed'); hook += struct.pack('<3I', x, w4(x), bl(x, IN[to], op) if to else op)
    fixed = [0, 0x130000, len(s2), checksum(s2), LIST, len(lists), checksum(lists), checksum(O['4']), at['l4'], at['l3'], at['l5'], at['l6'], a if bank else 0, warning, table, len(places), 0x8e935c, 0, 0, 0, 0]
    # SHOTPRO/WILD.BIN
    head = bytearray(512); struct.pack_into('<4I', head, 0, 0x444c4957, 2, 1, 0); body = b''
    for i, (b, to) in enumerate(((bytes(s2), 0x130000), (bytes(lists), LIST))): c = pak(b); struct.pack_into('<4I', head, 16 + 16 * i, 512 + len(body), len(c), to, len(b)); body += fill(c, 4)
    head[0x40:0x40 + len(NAME)] = NAME.encode(); wild = fill(bytes(head) + body, 512); fixed[17], fixed[18] = len(wild), meng(wild); struct.pack_into('<21I', hook, H - 0x9000, *fixed)
    # ffboot.bin: our start-up code and the packed loader of your own firmware with that code in it
    l = bytearray(loader); need(not l[0x9000:0x9000 + len(hook)].strip(b'\xff') and u32(l, 0x48dc) == bl(0x48dc, 0x4ca8), 'loader of 3.82'); l[0x9000:0x9000 + len(hook)] = hook; struct.pack_into('<I', l, 0x48dc, bl(0x48dc, IN['loader'])); l = bytes(l)
    stub = fill(M['stub'], 16); c = pak(l); b = bytearray(stub + fill(c, 4) + b'XPFK'); struct.pack_into('<9I', b, 0x80, len(b) + 4, len(stub), len(c), len(l), checksum(l), len(wild), checksum(wild), H, MAGIC); b = bytes(b) + struct.pack('<I', zlib.crc32(b)); need(len(b) <= 65535, 'ffboot.bin too large')
    files = {'ffsys.bin': read(card46 + '/ffsys.bin'), 'ffboot.bin': b, 'SHOTPRO/WILD.BIN': wild, 'SHOTPRO/RECEPTEN.BIN': read(card46 + '/SHOTPRO/RECEPTEN.BIN'), 'SHOTPRO/RECIPES.TXT': read(card46 + '/SHOTPRO/RECIPES.TXT')}
    os.makedirs(out + '/SHOTPRO', exist_ok=True); same = True
    for n, d in files.items():
        open(f'{out}/{n}', 'wb').write(d); ok = sha(d) == T['card'][n]; same &= ok; print(f"  {sha(d)}  {n}  {'identical' if ok else 'DIFFERENT'}")
    # the camera unpacks WILD.BIN to these two pieces; they do not depend on the version of 7-Zip
    content = sha(bytes(s2)) == T['content']['section2'] and sha(bytes(lists)) == T['content']['lists'] and [n for n in files if sha(files[n]) != T['card'][n]] in (['ffboot.bin', 'SHOTPRO/WILD.BIN'], ['ffboot.bin'], ['SHOTPRO/WILD.BIN'])
    if same: print('IDENTICAL to the tested card'); return 0
    if content: print('SAME CODE as the tested card, packed differently (another version of 7-Zip)'); return 0
    print('NOT the tested card: do not use it'); return 1
if __name__ == '__main__':
    if len(sys.argv) != 4: sys.exit(__doc__)
    sys.exit(main(*sys.argv[1:]))
