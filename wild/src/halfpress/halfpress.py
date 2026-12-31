"""module.py van module loep15: half indrukken sluit de loep ook als de camera geen lens ziet en SHOOT WITHOUT LENS op Off staat. Toepassen NA ovf14.
3.82 weigert half indrukken dan (s1_mag 0xef4b0c geeft 2) en s1_loep (0xe9a5e0, enkel met de loep open) doet niets. Hier: enkel als dat de reden is en de camera
niets anders te doen heeft, dezelfde vraag als een tik op het instelwiel (0xeeb408 + 0xe270b8). Er wordt niet gemeten en geen foto genomen. Uit = niets gewijzigd."""
import struct
from keystone import Ks, KS_ARCH_ARM, KS_MODE_ARM
AAN = {'sluit': 1}
PLEK, EIND = 0x8e8f80, 0x8e9274          # oude zoekercode van 4.6, door ovf14 gewist
HAAK = 0xe9a6d4                          # bl 0xeedaf4 in s1_loep
DOOD = 0xe7f000f0; BAS = {4: 0x774000, 5: 0xe0ec80}
ROEP = {0xeedaf4: 0xe92d4800, 0xeee808: 0xe92d4800, 0xeeb408: 0xe92d4800, 0xe270b8: None, 0x793048: None, 0x785d4c: None}
def is_(a, w, cc): return f'movw r3, #{a & 0xffff:#x}; movt r3, #{a >> 16:#x}; ldr r3, [r3]; cmp r3, #{w}; {cc} niet;'
ASM = f'''
    mov r0, #0xf4; mov r1, #0; bl {0x793048:#x}; cmp r0, #1; bne niet;          @ SHOOT WITHOUT LENS staat op Off
    {is_(0x9cf804, 0, 'bne')} {is_(0x9cf838, 0, 'bne')}                          @ en er is geen lens
    {is_(0x9d0624, 1, 'beq')} {is_(0x9d05b4, 1, 'beq')} {is_(0x9d0570, 1, 'beq')} {is_(0x9d52b0, 3, 'beq')}
    {is_(0xa864e4, 0, 'bne')}                                                     @ zoekergordijn staat stil
    movw r3, #0xcd54; movt r3, #0x77; ldr r3, [r3]; ldr r3, [r3]; lsls r3, r3, #12; bne niet;          @ geen antwoord te goed
    bl {0x785d4c:#x}; cmp r0, #1; beq niet;
    bl {0xeee808:#x}; cmp r0, #0; beq niet;
    bl {0xeeb408:#x}; bl {0xe270b8:#x}; pop {{fp, pc}};
niet:
    bl {0xeedaf4:#x}; mov r0, #0; pop {{fp, pc}};
'''
def pas_toe(m, sym=None):
    if not AAN['sluit']: return
    def plek(a): k = 5 if a >= BAS[5] else 4; return m[k], a - BAS[k]
    def u(a): d, o = plek(a); return struct.unpack_from('<I', d, o)[0]
    import re
    code = bytes(Ks(KS_ARCH_ARM, KS_MODE_ARM).asm(re.sub(r'@.*', '', ASM), PLEK)[0]); assert len(code) <= EIND - PLEK
    assert all(u(a) == DOOD for a in range(PLEK, EIND, 4)), 'loep15: 0x8e8f80 is niet vrij (eerst ovf14)'
    assert u(HAAK) == 0xeb000000 | (0xeedaf4 - HAAK - 8) >> 2 & 0xffffff and u(HAAK + 4) == 0xe3a00000 and u(HAAK + 8) == 0xe8bd8800 and u(0xe9a5e0) == 0xe92d4800, 'loep15: s1_loep is anders'
    for a, w in ROEP.items(): assert u(a) != DOOD and (w is None or u(a) == w), f'loep15: functie {a:#x} is anders ({u(a):#x})'
    d, o = plek(PLEK); d[o:o + len(code)] = code
    d, o = plek(HAAK); struct.pack_into('<I', d, o, 0xea000000 | (PLEK - HAAK - 8) >> 2 & 0xffffff)
    print('loep15:', len(code), 'bytes op', hex(PLEK))
