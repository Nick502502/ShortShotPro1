#!/usr/bin/env python3
"""Prepares the working copy in build/work: reads your FPUPDATE.DAT and your checkout of rjcalow's project. Called by build.sh.

Usage: prepare.py FPUPDATE.DAT CHECKOUT WORK
Everything it makes contains firmware by Fujifilm or code by rjcalow. It stays in build/ on your own computer: do not share it.
"""
import hashlib, json, os, re, shutil, subprocess, sys

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.realpath(__file__))
sys.path[:0] = [HERE]
import firmware_image as F

sha = lambda b: hashlib.sha256(b).hexdigest()
read = lambda p: open(p, 'rb').read()


def write(path, data):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, 'wb') as f: f.write(data)


def check_checkout(repo):
    """The build only works with one exact version of rjcalow's project."""
    known = json.load(open(HERE + '/rjcalow_files.json'))
    wrong = [n for n, h in known['sha256'].items() if not os.path.isfile(f'{repo}/{n}') or sha(read(f'{repo}/{n}')) != h]
    if wrong:
        sys.exit(f"{repo} is not the right version of rjcalow/Fujifilm-xpro1-CC-patch ({len(wrong)} files differ, first: {wrong[0]}).\n"
                 f"Run: git -C {repo} checkout {known['commit']}\n(On Windows, clone with: git clone -c core.autocrlf=false ...)")
    return known['sha256']


def apply_edits(root, table):
    for name, e in table.items():
        data = read(f'{root}/{name}')
        if sha(data) != e['original']: sys.exit(f'{name}: unexpected contents')
        tokens = re.findall(r'\w+|\n|[^\S\n]+|[^\w\s]', data.decode())
        for at, count, text in reversed(e['edits']): tokens[at:at + count] = [text]
        data = ''.join(tokens).encode()
        if sha(data) != e['result']: sys.exit(f'{name}: our changes do not fit')
        write(f'{root}/{name}', data)


def main(dat, repo, work):
    raw = read(dat)
    inverted, ram = F.images(raw)
    files = check_checkout(repo)
    write(work + '/basis/inverted.bin', inverted)
    write(work + '/stijl/ref/stock-ffuser.bin', ram)
    plan = dict(size=F.IMAGE_SIZE, edits=[], bss=[dict(name=n, address=a, size=s) for n, a, s in F.BSS],
                regions=[dict(name=n, address=a, source=dict(decoded_size=s)) for n, a, _, _, s, _ in F.SECTIONS])
    write(work + '/basis/testbank/plan.json', json.dumps(dict(plan=plan)).encode())
    for root in ('basis/original', 'basis/cc'):          # original: for the test cards; cc: with our additions
        for name in files: write(f'{work}/{root}/{name}', read(f'{repo}/{name}'))
    write(work + '/basis/cc/FPUPDATE.DAT', raw)
    apply_edits(work + '/basis/cc', json.load(open(work + '/onze/engine_edits.json'))['files'])
    out = work + '/basis/original/re/work/chain'
    r = subprocess.run(['sh', work + '/basis/original/re/sdchain/build.sh', sys.executable, out], capture_output=True, text=True)
    if r.returncode or not os.path.isfile(out + '/chain_crumbs.bin'): sys.exit('The start-up stub does not build (Python package ziglang):\n' + (r.stdout + r.stderr)[-1500:])
    shutil.copytree(out, work + '/basis/cc/re/work/chain')
    print('firmware 3.82 and the checkout are recognised')


if __name__ == '__main__':
    if len(sys.argv) != 4: sys.exit(__doc__)
    main(*map(os.path.abspath, sys.argv[1:]))
