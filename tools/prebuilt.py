#!/usr/bin/env python3
"""Stands in for `cargo` during the build (tools/bin/cargo), so that you do not need Rust.

The folder prebuilt/ of the release holds the compiled form of our own Rust code. Each file is filed under a checksum of everything it was made from:
all source files, the generated files, the options and the addresses. Does nothing match, then nothing is used and the build stops.
Every run of 8 bytes or more that also occurs in Fujifilm's firmware was cut out of these files (short machine code that any compiler makes, and lists of menu
text numbers). index.json says where those bytes are in your own FPUPDATE.DAT; they are put back here and the checksum of the whole is checked.
With REAL_CARGO set (build.sh --from-source) the real cargo runs; SAVE_PREBUILT=DIR then also keeps the result.
"""
import hashlib, json, os, re, shutil, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENV = ('MAPNAAM', 'RECEPT_BASIS', 'FOTO_BASIS', 'CARGO_PROFILE_RELEASE_OPT_LEVEL', 'INFO_GAP', 'FORMAAT_BASIS', 'FFSYS_SOM')
CODE = ('crate', 'bv', 'ef', 'foto', 'formaat', 'gedeeld', 'stijl/crate', 'stijl/keten/starter', 'testcards')


def key(args):
    work, h = os.environ['WORK'], hashlib.sha256()
    add = lambda *x: h.update(('\0'.join(x) + '\n').encode())
    add('v1', os.path.relpath(os.getcwd(), work), *args)
    for n in ENV: add(n, os.environ.get(n, ''))
    paths = [ROOT + '/rust-toolchain.toml']
    for c in CODE:
        for d, dirs, files in os.walk(f'{work}/{c}'):
            dirs[:] = [x for x in dirs if x not in ('target', '__pycache__')]
            paths += [f'{d}/{f}' for f in files if f.endswith(('.rs', '.s', '.ld', '.toml', '.lock'))]
    for n in ('GEN', 'MOD_GEN_DIR'):
        if n in os.environ: paths += [f'{os.environ[n]}/{f}' for f in os.listdir(os.environ[n])]
    lines = sorted(os.path.basename(p) + ' ' + hashlib.sha256(open(p, 'rb').read()).hexdigest() for p in paths)
    add(*lines)
    return h.hexdigest()


def main(args):
    name = re.search(r'(?m)^name = "(\w+)"', open('Cargo.toml').read())[1]
    result = f"{os.environ['CARGO_TARGET_DIR']}/armv7r-none-eabi/release/{name}"
    k = key(args)
    real, save = os.environ.get('REAL_CARGO'), os.environ.get('SAVE_PREBUILT')
    if real:
        code = subprocess.run([real, *args]).returncode
        if code == 0 and save:
            os.makedirs(save, exist_ok=True)
            shutil.copyfile(result, f'{save}/{name}-{k[:16]}.elf')
            index = f'{save}/index.json'
            table = json.load(open(index)) if os.path.exists(index) else {}
            table[k] = dict(file=f'{name}-{k[:16]}.elf', sha256=hashlib.sha256(open(result, 'rb').read()).hexdigest())
            json.dump(dict(sorted(table.items())), open(index, 'w'), indent=1)
        return code
    index = ROOT + '/prebuilt/index.json'
    entry = (json.load(open(index)) if os.path.exists(index) else {}).get(k)
    if not entry:
        print(f'{name}: no compiled version that belongs to exactly this source. Install Rust and use ./build.sh --from-source.', file=sys.stderr)
        return 1
    data = bytearray(open(f"{ROOT}/prebuilt/{entry['file']}", 'rb').read())
    work = os.environ['WORK']
    own = dict(ram=work + '/stijl/ref/stock-ffuser.bin', inverted=work + '/basis/inverted.bin', file=os.environ['FPUPDATE'])
    own = {n: open(p, 'rb').read() for n, p in own.items()}
    for layer in reversed(entry['from_your_firmware']):
        for at, size, image, address in layer: data[at:at + size] = own[image][address:address + size]
    if hashlib.sha256(data).hexdigest() != entry['sha256']:
        print(f"prebuilt/{entry['file']} is damaged", file=sys.stderr)
        return 1
    os.makedirs(os.path.dirname(result), exist_ok=True)
    with open(result, 'wb') as f: f.write(data)
    return 0


if __name__ == '__main__': sys.exit(main(sys.argv[1:]))
