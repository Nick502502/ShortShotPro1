#!/usr/bin/env python3
"""Checks a copy of the camera's internal memory, made with test card 3. Only the Python standard library; reads the copy, changes nothing.

  python3 check_backup.py FOLDER [--number N] [--update FPUPDATE.DAT] [--join NAND.BIN]

FOLDER    the folder XP1BACK from the card (or a copy of it)
--number  which copy (B01, B02, ...); default: the highest number
--update  your FPUPDATE.DAT 3.82, to compare the firmware blocks 0-291 with it
--join    afterwards writes all data as one file of 134,217,728 bytes (a new file, readable only by you)

Exit code: 0 = COPY OK, 1 = NOT OK (incomplete or damaged), 2 = wrong usage.
The copy contains the serial numbers of your camera and lenses: do not share it. This program prints block numbers and counts, never contents."""
import argparse, hashlib, os, re, struct, sys, zlib

SECTOR, PAGE, EXTRA, PAGES, BLOCKS, PER = 512, 2048, 16, 64, 1024, 64          # PER = blocks in one file
DATA = PAGE * PAGES
RECORD = DATA + EXTRA * PAGES + SECTOR
HEADER, FW_BLOCKS = 0x25C, 292
UPDATE_SHA = '709e26f6dd77e922660010628fb20937b269be871b188b8810eb2cb4d5d33236'
EMPTY, CORRECTED, RAW, UNREAD, EXTRA_UNREAD = 1, 2, 4, 8, 16
PARTS = range((BLOCKS + PER - 1) // PER)


def sealed(b): return len(b) == SECTOR and zlib.crc32(b[:508]) == struct.unpack_from('<I', b, 508)[0]
def short(l): return ', '.join(map(str, l[:12])) + (f' and {len(l) - 12} more' if len(l) > 12 else '')


class Copy:
    """errors: the copy cannot be used. notes: good to know."""
    def __init__(self, folder, number=None):
        self.errors, self.notes = [], []
        names = {n.upper(): os.path.join(folder, n) for n in os.listdir(folder)}
        numbers = sorted({int(m[1]) for n in names if (m := re.fullmatch(r'B(\d\d)(P\d\d\.BIN|LIST\.TXT)', n))})
        if not numbers: print('no copy found (B01P00.BIN, ...) in this folder'); sys.exit(2)
        self.number = number or numbers[-1]
        if self.number not in numbers: print(f'copy {self.number} is not here; found: {numbers}'); sys.exit(2)
        self.part = {i: names.get(f'B{self.number:02d}P{i:02d}.BIN') for i in PARTS}
        self.list_path = names.get(f'B{self.number:02d}LIST.TXT')
        self.crc, self.info, self.place = {}, {}, {}

    def read_parts(self, each):
        for i in PARTS:
            if self.part[i]: self.read_part(i, self.part[i], each)
            else: self.errors.append(f'part P{i:02d} is missing (blocks {i * PER}-{i * PER + PER - 1})')

    def read_part(self, i, path, each):
        name, size = f'part P{i:02d}', os.path.getsize(path)
        if size != 2 * SECTOR + PER * RECORD: self.errors.append(f'{name}: {size} bytes instead of {2 * SECTOR + PER * RECORD}: incomplete')
        with open(path, 'rb') as f:
            head = f.read(SECTOR)
            if not sealed(head) or head[:8] != b'XP1BACK1' or struct.unpack_from('<10I', head, 8) != (1, self.number, i, i * PER, PER, BLOCKS, PAGES, PAGE, EXTRA, RECORD):
                return self.errors.append(f'{name}: the header is wrong')
            total = 0
            for k in range(PER):
                b = i * PER + k
                f.seek(SECTOR + k * RECORD)
                r = f.read(RECORD)
                if len(r) != RECORD: return self.errors.append(f'block {b}: cut off')
                data, extra, tail = r[:DATA], r[DATA:-SECTOR], r[-SECTOR:]
                if not sealed(tail) or tail[:8] != b'XP1BLOCK': self.errors.append(f'block {b}: info sector damaged'); continue
                nr, crc = struct.unpack_from('<2I', tail, 8)
                owner = struct.unpack_from('<I', tail, 36)[0]
                if nr != b or owner != self.number: self.errors.append(f'block {b}: this is block {nr} of copy {owner}'); continue
                if zlib.crc32(extra, zlib.crc32(data)) != crc: self.errors.append(f'block {b}: wrong checksum'); continue
                total = zlib.crc32(tail, total)
                self.crc[b], self.info[b], self.place[b] = crc, tail[64:320], (path, SECTOR + k * RECORD)
                each(b, data)
            f.seek(SECTOR + PER * RECORD)
            end = f.read(SECTOR)
            if not sealed(end) or end[:8] != b'XP1PEND1' or struct.unpack_from('<6I', end, 8) != (1, self.number, i, i * PER, PER, total): self.errors.append(f'{name}: the end is missing or wrong')
            if f.read(1): self.errors.append(f'{name}: something follows after the end')

    def read_list(self):
        if not self.list_path: return self.errors.append('LIST.TXT is missing: the camera did not finish')
        d = open(self.list_path, 'rb').read()
        lines = [d[o:o + 64] for o in range(0, len(d), 64)]
        m = re.match(rb'END (\d+) ([0-9A-F]{8}) RAW (\d+) NOTREAD (\d+) DIFF (\d+) *\r\n$', lines[-1]) if lines else None
        if not m or len(lines) != 8 + BLOCKS + 1: return self.errors.append('LIST.TXT is not complete: the camera did not finish')
        if zlib.crc32(d[:-64]) != int(m[2], 16) or int(m[1]) != BLOCKS: return self.errors.append('LIST.TXT is damaged')
        differ = []
        for b, line in enumerate(lines[8:-1]):
            q = re.match(rb'BLK +(\d+) ([0-9A-F]{8}) .*(SAME|DIFF [0-9A-F]{8}) *\r\n$', line)
            if not q or int(q[1]) != b: self.errors.append(f'LIST.TXT: the line of block {b} is wrong'); continue
            if b in self.crc and self.crc[b] != int(q[2], 16): self.errors.append(f'block {b}: the list and the part disagree')
            if q[3] != b'SAME': differ.append(b)
        if len(differ) != int(m[5]): self.errors.append('LIST.TXT: the DIFF count is wrong')
        firmware, rest = [b for b in differ if b < FW_BLOCKS], [b for b in differ if b >= FW_BLOCKS]
        if firmware: self.errors.append(f'firmware block read twice with different results: {short(firmware)}')
        if rest: self.notes.append(f'{len(rest)} block(s) outside the firmware were different the second time ({short(rest)}): the camera saved something in between, or a weak cell. Make a second copy')

    def read_pages(self):
        found, self.empty, bits = {k: [] for k in (CORRECTED, RAW, UNREAD, EXTRA_UNREAD)}, 0, 0
        for b, info in sorted(self.info.items()):
            for p in range(PAGES):
                self.empty += info[p] & EMPTY
                for k in found:
                    if info[p] & k: found[k].append(b)
                if info[p] & CORRECTED: bits += info[192 + p]
        blocks = lambda k: short(sorted(set(found[k])))
        if found[CORRECTED]: self.notes.append(f'{len(found[CORRECTED])} page(s) with {bits} bit(s) repaired by the error correction (block {blocks(CORRECTED)}): normal, the copy holds the repaired contents')
        if found[RAW]: self.notes.append(f'{len(found[RAW])} page(s) could not be repaired by the camera (block {blocks(RAW)}): the RAW contents are in the copy')
        if found[UNREAD]: self.notes.append(f'{len(found[UNREAD])} page(s) NOT READ (block {blocks(UNREAD)}): the copy holds the text NOT-READ there')
        if found[EXTRA_UNREAD]: self.notes.append(f'extra bytes not read {len(found[EXTRA_UNREAD])} time(s) (block {blocks(EXTRA_UNREAD)})')


class Update:
    """Firmware blocks next to the official update: memory byte n = update byte 0x25c + n with all bits inverted."""
    def __init__(self, path):
        d = open(path, 'rb').read()
        if hashlib.sha256(d).hexdigest() != UPDATE_SHA: print('this is not the official X-Pro 1 update 3.82 (other checksum)'); sys.exit(2)
        self.d = d[HEADER:HEADER + FW_BLOCKS * DATA].translate(bytes(255 - i for i in range(256)))
        self.seen, self.differ = 0, []

    def __call__(self, b, data):
        if b >= FW_BLOCKS: return
        self.seen += 1
        for p in range(PAGES):
            x, y = data[p * PAGE:(p + 1) * PAGE], self.d[b * DATA + p * PAGE:][:PAGE]
            if x != y: self.differ.append((b, p, bin(int.from_bytes(x, 'little') ^ int.from_bytes(y, 'little')).count('1')))

    def report(self):
        if not self.differ: return print(f'  firmware 3.82: {self.seen} of {FW_BLOCKS} blocks equal to the official update')
        print(f'  firmware 3.82: {len(self.differ)} page(s) differ from the official update')
        for b, p, n in self.differ[:12]: print(f'    block {b} page {p}: {n} bit(s)')
        if any(n > 8 for *_, n in self.differ): print('    MORE than single bits: this is not exactly the official 3.82. Do not use any other card, report this first')
        else: print('    single bits: reported, but no reason to reject the copy')


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument('folder'); a.add_argument('--number', type=int); a.add_argument('--update'); a.add_argument('--join')
    a = a.parse_args()
    if a.join and os.path.exists(a.join): print('--join: this file already exists'); return 2
    copy, update = Copy(a.folder, a.number), Update(a.update) if a.update else None
    copy.read_parts(update or (lambda b, d: None)); copy.read_list(); copy.read_pages()
    print(f'Copy {copy.number:02d}: {len(copy.crc)} of {BLOCKS} blocks intact, {copy.empty} empty pages')
    for t in copy.errors[:20]: print('  ERROR:', t)
    if len(copy.errors) > 20: print(f'  ... and {len(copy.errors) - 20} more errors')
    for t in copy.notes: print('  note:', t)
    if update: update.report()
    if copy.errors: print('NOT OK: make a new copy'); return 1
    if a.join:
        with os.fdopen(os.open(a.join, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), 'wb') as f:
            for b in range(BLOCKS):
                path, at = copy.place[b]
                with open(path, 'rb') as g: g.seek(at); f.write(g.read(DATA))
        print(f'  joined: {a.join} ({BLOCKS * DATA} bytes)')
    print('COPY OK' + (' WITH NOTES' if copy.notes or (update and update.differ) else ''))
    return 0


if __name__ == '__main__': sys.exit(main())
