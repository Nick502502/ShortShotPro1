"""module.py van module play-knop: PLAY die valt in een tijd waarin de camera of onze foto-effecten hem negeren, wordt onthouden en daarna uitgevoerd.
Toepassen NA wild-start (gebruikt adressen van wild-12).
play_onthouden : hangt aan de toetsenronde (taak keytimer, elke 8 ms), dezelfde plaats en taak waar een gewone PLAY vandaan komt.
Onthouden enkel als de druk aantoonbaar verloren gaat: terugkijkbeeld (0x9d055c), Halation of Grain rekent, net uit PLAY, of net gestart. Elke andere knop, uitzetten of 30 s laat hem vervallen."""
import struct
from keystone import Ks, KS_ARCH_ARM, KS_MODE_ARM
AAN = {'play_onthouden': 1}
S4 = 0x774000
CODE, EIND, DATA = 0x8f3200, 0x8f3400, 0x8f33e0      # vrij in sectie 4 (wild-start: 0x8f3100-0x8f3bd4; wild-flash gebruikt 0x8f3100-0x8f3200)
ROEP = 0x85a8b0                                      # bl 0x859d8c in toetsen_ronde
SAMEN = 0x403fa1c0                                   # stand van Halation/Grain in wild (kop XP3F op 0x3f6000, woord +0xc), venster zonder cache
ASM = '''
    push {r4, r5, r6, r7, r8, sb, sl, lr}
    bl 0x859d8c              @ wat hier stond: de toetsen doorsturen
    movw r4, #%(dl)d
    movt r4, #%(dh)d
    movw r5, #0x2818         @ tikken van 10 ms
    movt r5, #0x400c
    ldr r5, [r5]
    movw r6, #0xf4b0         @ 3 = opname, 4 = weergave
    movt r6, #0x9c
    ldr r6, [r6]
    ldr r0, [r4]
    cmp r0, r6
    strne r6, [r4]
    strne r5, [r4, #4]       @ sinds wanneer
    movw r7, #0xb834         @ toetsentabel: 60 rijen van 0x1c, +0x15 = ingedrukt
    movt r7, #0x85
    mov r8, #0               @ andere knoppen, een bit per rij
    mov r1, #5
t1: mov r2, #0x1c
    mla r2, r1, r2, r7
    ldrb r3, [r2, #0x15]
    cmp r3, #1
    moveq r3, #1
    orreq r8, r8, r3, lsl r1
    add r1, r1, #1
    cmp r1, #19
    blo t1
    ldrb r3, [r7, #0x635]    @ rij 56 Fn
    cmp r3, #1
    orreq r8, r8, #0x1000000
    ldrb r3, [r7, #0x651]    @ rij 57 instelwiel indrukken
    cmp r3, #1
    orreq r8, r8, #0x2000000
    @ sb = 1: een druk gaat nu verloren
    mov sb, #0
    movw r0, #0x055c
    movt r0, #0x9d
    ldr r0, [r0]
    cmp r0, #1
    moveq sb, #1
    movw r1, #%(sl)d
    movt r1, #%(sh)d
    ldr r0, [r1, #4]         @ wachtend
    ldr r2, [r1, #8]         @ bezig
    orr r0, r0, r2
    ldr r2, [r1, #0x14]      @ uitgestelde schermwissels
    orr r0, r0, r2
    ldr r2, [r1, #0x38]
    orr r0, r0, r2
    ldr r2, [r1, #0x3c]
    orrs r0, r0, r2
    movne sb, #1
    ldr r0, [r4, #4]
    sub r0, r5, r0
    cmp r0, #60              @ net uit PLAY: 0,6 s
    movlo sb, #1
    cmp r5, #250             @ net gestart
    movlo sb, #1
    ldrb sl, [r7, #0x5fd]    @ rij 54 PLAY
    cmp sl, #1
    movne sl, #0
    ldr r0, [r4, #8]
    str sl, [r4, #8]
    ldr r1, [r4, #12]
    str r8, [r4, #12]
    cmp sl, #0
    beq los
    cmp r0, #0
    bne uit                  @ nog altijd ingedrukt
    mov r0, #0               @ net ingedrukt
    cmp r6, #3
    moveq r0, sb
    str r0, [r4, #16]
    str r5, [r4, #20]
    str r5, [r4, #24]
    b uit
los:
    ldr r0, [r4, #16]
    cmp r0, #0
    beq uit
    bics r0, r8, r1          @ een andere knop: vergeten
    bne weg
    cmp r6, #3
    bne weg                  @ PLAY is al open
    ldrb r0, [r7, #0x5e1]    @ rij 53 schakelaar
    cmp r0, #1
    bne weg
    ldr r0, [r4, #20]
    sub r0, r5, r0
    cmp r0, #3008
    bhi weg
    cmp sb, #0
    strne r5, [r4, #24]
    bne uit
    ldr r0, [r4, #24]
    sub r0, r5, r0
    cmp r0, #30              @ 0,3 s nadat het weer kan
    blo uit
    mov r0, #0
    str r0, [r4, #16]
    ldr r0, [r4, #28]
    add r0, r0, #1
    str r0, [r4, #28]        @ teller voor proeven
    mov r0, #0x1e
    mov r1, #0
    bl 0x859a74
    mov r0, #0x9e
    mov r1, #0
    bl 0x859a74
    b uit
weg:
    mov r0, #0
    str r0, [r4, #16]
uit:
    pop {r4, r5, r6, r7, r8, sb, sl, pc}
'''
def asm(t, a):
    import re
    c, _ = Ks(KS_ARCH_ARM, KS_MODE_ARM).asm(re.sub(r'@.*', '', t), a); return bytes(c)
def stukken():
    d = DATA | 0x40000000
    c = asm(ASM % dict(dl=d & 0xffff, dh=d >> 16, sl=SAMEN & 0xffff, sh=SAMEN >> 16), CODE); assert CODE + len(c) <= DATA, len(c)
    return {CODE: c, DATA: bytes(32), ROEP: asm(f'bl #{CODE}', ROEP)}
def pas_toe(m, sym=None):
    if not AAN['play_onthouden']: return
    r = lambda a, n: bytes(m[4][a - S4:a - S4 + n])
    assert r(ROEP, 4) == asm('bl #0x859d8c', ROEP), 'toetsen_ronde is anders'
    assert r(CODE, EIND - CODE).replace(struct.pack('<I', 0xe7f000f0), b'').strip(b'\xff\0') == b'', 'plaats 0x8f3200 is niet vrij'
    assert bytes(m[2][0x3f6000 - 0x130000:][:4]) == b'XP3F' and struct.unpack('<I', bytes(m[2][0x3f600c - 0x130000:][:4]))[0] == SAMEN & 0x0fffffff, 'rekenblok van Halation/Grain verhuisd'
    for a, b in stukken().items(): m[4][a - S4:a - S4 + len(b)] = b
