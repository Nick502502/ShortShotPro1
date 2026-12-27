#!/usr/bin/env python3
"""Reads an X-Pro 1 that was started with test card 2, over USB. It can only READ (one extra USB operation, 0x9010); there is no write command here.

  python3 read_usb.py what               which firmware or card is running?
  python3 read_usb.py backup FOLDER      save the factory data, settings and boot ROM of this camera (read twice and compared)

Needs the package pyusb (pip install pyusb) and, on Linux, permission to use the camera: see MANUAL.md. The files are from your own camera and
contain code by Fujifilm: do not share them."""
import hashlib, os, struct, sys

PEEK, CHUNK = 0x9010, 0x8000
ROM_SHA = '7dc7e332a90802d9069d54be4487df0cc731820c9942692245e9ce5a5cec31d7'          # boot ROM of the X-Pro 1
CARD_ID, OUR_MARKER = b'XPRO1 ROMDUMP\0\0\0', 0xE3A03039                                # the instruction that makes Ver3.89 in photos
FACTORY = (0x40D3B580, 0xB3700)
ALLOWED = ((0x0, 0x02000000), (0x40000000, 0x42000000), (0x80000000, 0x80004000))       # normal memory and the boot ROM


class Problem(Exception): pass
class NotStarted(Problem): pass


def open_camera():
    try: import usb.core, usb.util
    except ImportError: raise Problem('pyusb is missing: pip install pyusb')
    d = usb.core.find(idVendor=0x04CB)
    if d is None: raise Problem('no Fujifilm camera on USB. Is it on, and is the cable plugged in?')
    try:
        i = next(x for x in d.get_active_configuration() if x.bInterfaceClass == 6)
        try:
            if d.is_kernel_driver_active(i.bInterfaceNumber): d.detach_kernel_driver(i.bInterfaceNumber)
        except (NotImplementedError, usb.core.USBError): pass
        usb.util.claim_interface(d, i.bInterfaceNumber)
    except usb.core.USBError as e: raise Problem(f'USB refused ({e}). No permission: see MANUAL.md. "Resource busy": close the photo program that holds the camera.')
    bulk = [e for e in i if usb.util.endpoint_type(e.bmAttributes) == usb.util.ENDPOINT_TYPE_BULK]
    side = lambda want: next(e for e in bulk if usb.util.endpoint_direction(e.bEndpointAddress) == want)
    return side(usb.util.ENDPOINT_IN), side(usb.util.ENDPOINT_OUT)


class Camera:
    def __init__(self, inp, out): self.inp, self.out, self.count = inp, out, 0

    def packet(self):
        b = bytes(self.inp.read(0x10400, timeout=10000))
        size, kind, code, _ = struct.unpack('<IHHI', b[:12])
        while len(b) < size: b += bytes(self.inp.read(0x10400, timeout=10000))
        return kind, code, b[12:size]

    def do(self, code, *numbers):
        assert code in (0x1002, 0x1003, PEEK), 'reading only'
        self.count += 1
        self.out.write(struct.pack('<IHHI', 12 + 4 * len(numbers), 1, code, self.count) + struct.pack(f'<{len(numbers)}I', *numbers), timeout=5000)
        kind, answer, data = self.packet()
        payload = b''
        if kind == 2: payload = data; kind, answer, data = self.packet()
        if kind != 3: raise Problem(f'unexpected answer from the camera (kind {kind})')
        return answer, payload

    def read(self, at, size):
        if at % 4 or size % 4 or not any(a <= at and at + size <= b for a, b in ALLOWED): raise Problem(f'address {at:#x} is not allowed')
        out = b''
        while len(out) < size:
            n = min(CHUNK, size - len(out))
            answer, d = self.do(PEEK, at + len(out), n)
            if answer == 0x2005: raise NotStarted()
            if answer != 0x2001 or len(d) != n: raise Problem(f'reading at {at + len(out):#x} failed: answer {answer:#x}, {len(d)} of {n} bytes')
            out += d
        return out


def what(c):
    try: head = c.read(0xB000, 0x20)
    except NotStarted:
        print('RESULT: NORMAL FIRMWARE. The card did not start. Take the battery out, put it back, and start with Fn and the command dial pressed.')
        return False
    marker = struct.unpack('<I', c.read(0x857A98, 4))[0]
    if head[:16] != CARD_ID or struct.unpack_from('<I', head, 0x1C)[0] != 1 or marker != OUR_MARKER:
        print('RESULT: UNKNOWN. Do not go on, report this.')
        return False
    print('RESULT: THE READ CARD IS RUNNING (Ver3.89).')
    return True


def backup(c, folder):
    os.makedirs(folder, exist_ok=True)
    if os.listdir(folder): raise Problem(f'{folder} is not empty; choose a new folder')
    sums = []
    for name, at, size, fixed in (('boot-rom', 0x80000000, 0x4000, True), ('factory-data', *FACTORY, True), ('settings', 0x409CAF00, 0x400, False),
                                  ('current-state', 0x409C9EC0, 0x480, False), ('start-up-traces', 0x400A0000, 0x100, False)):
        first, second = c.read(at, size), c.read(at, size)
        if first != second and fixed: raise Problem(f'{name}: reading twice gave a difference. Try again.')
        with open(f'{folder}/{name}.bin', 'wb') as f: f.write(first)
        sums.append(f'{hashlib.sha256(first).hexdigest()}  {name}.bin')
        print(f'  {name}: {size} bytes' + ('' if first == second else ' (changes while reading, that is fine here)'))
        if name == 'boot-rom': known = hashlib.sha256(first).hexdigest() == ROM_SHA
        if name == 'factory-data': intact = first[0x200:0x202] == b'\x55\xaa'
    with open(f'{folder}/SHA256SUMS', 'w') as f: f.write('\n'.join(sums) + '\n')
    print('  boot ROM:', 'the known X-Pro 1 ROM' if known else 'DIFFERENT from the known ROM')
    print('  factory data:', 'signature found' if intact else 'signature missing')
    print('RESULT: BACKUP', 'OK' if known and intact else 'NOT OK (the files are saved; report this before you go on)', 'in', folder)
    return known and intact


def main(args, camera=None):
    if not args or args[0] not in ('what', 'backup') or len(args) != (2 if args[0] == 'backup' else 1): print(__doc__); return 2
    try:
        c = camera or Camera(*open_camera())
        answer, _ = c.do(0x1002, 1)
        if answer not in (0x2001, 0x201E): raise Problem(f'opening the session gave {answer:#x}')
        try: return 0 if what(c) and (args[0] == 'what' or backup(c, args[1])) else 1
        finally: c.do(0x1003)
    except Problem as e:
        print('RESULT: FAILED.', e)
        return 1


if __name__ == '__main__': sys.exit(main(sys.argv[1:]))
