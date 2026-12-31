"""wild-focus: FOCUS CHECK als keuze voor Fn, pijl omlaag en MACRO.
Zoekt onze eigen 4.6-code via de sprongen in de firmware, zodat ze mag verhuizen. Oude bytes worden nagekeken; klopt er een niet, dan stopt de bouw.
Fn en omlaag bewaren functie 4 (code 3 en 4, 4 bits in 0x9caf71; de camera had er wel plaats maar geen rij voor). Op MACRO is 4 al 'MACRO', daar is het 16."""
import struct
from keystone import Ks, KS_ARCH_ARM, KS_MODE_ARM
AAN = {'focus_check': 1}
BAS = {4: 0x774000, 5: 0xe0ec80, 6: 0x1420000, 'lader': 0, 2: 0x130000, 'taal': 0x4f0000}
CODE, CODE_E = 0x855b38, 0x855e58          # plaats van twee functies die niemand meer roept (dood-5.json); sectie 4 is als eerste geladen
DATA, DATA_E = 0x91c338, 0x91c658
TEKST = 0x39d                              # '30fps', door 3.82 noch 4.6 genoemd: wordt het losse teken van FOCUS CHECK (U+F139, zoals in tekst 0x15f). 0x38b leek vrij, maar is van de verhoudingen
F_TEKST = 0x15f                            # 'FOCUS CHECK' van de camera, met pictogram
ASM = '''
    b h_mag
    b h_toets
    b h_teken
    b h_icoon
h_mag:                      @ in plaats van bl 0xefe4d8(knop) aan het begin van "Fn losgelaten" (0xe98384) en "omlaag losgelaten" (0xe97bac)
    push {r4, lr}
    mov r4, r0
    bl 0xeeb15c             @ functie van deze knop
    cmp r0, #4
    cmpne r0, #16
    beq m1
    mov r0, r4
    pop {r4, lr}
    b 0xefe4d8
m1: bl vrij
    cmp r0, #0
    beq m9
    bl 0xeee808             @ mag de loep nu? zelfde vraag als het instelwiel
    cmp r0, #0
    beq m9
    movw r3, #0x2c48        @ eerst terug naar rust: enkel daar kent de camera het antwoord van de loep
    movt r3, #0x11f
    mov r2, #4
    strh r2, [r3]
    bl 0xee80e8             @ klok van lang indrukken stil
    movw r3, #0xf7d4
    movt r3, #0x9c
    mov r2, #0
    str r2, [r3]
    bl 0xeeb408             @ loep aan of uit
    bl 0xe270b8
    mov r3, r4
    pop {r4, lr}
    mov r4, r0
    cmp r3, #0
    beq 0xe98a70            @ einde van "Fn losgelaten"
    b 0xe982a0              @ einde van "omlaag losgelaten"
m9: mov r0, #0              @ niet nu: de camera doet wat ze bij elke geweigerde functie doet
    pop {r4, pc}
vrij:                       @ rest van 0xefe4d8 met functie 16: enkel kijken of er niets loopt
    push {r4, fp, lr}
    add fp, sp, #8
    mov r0, #16
    b 0xefe4e4
h_toets:                    @ voor KNOP_TOETS: staat de loep aan (toestand 0x15), dan zet dezelfde knop hem uit
    push {r4, r5, r6, lr}
    mov r4, r0
    movw r3, #0x2c48
    movt r3, #0x11f
    ldrh r3, [r3]
    cmp r3, #0x15
    bne t8
    movw r5, #0xc040
    movt r5, #0x9c
    ldrh r3, [r5, #8]
    cmp r3, #0
    bne t8
    ldr r0, [r5]
    cmp r0, #2
    bne t1
    movw r3, #KEUS_L
    movt r3, #KEUS_H
    ldr r0, [r3]
    cmp r0, #16
    b t3
t1: cmp r0, #0xc
    moveq r0, #0
    beq t2
    cmp r0, #3
    bne t8
    mov r0, #1
t2: bl 0xeeb15c
    cmp r0, #4
t3: bne t8
    bl vrij
    cmp r0, #0
    blne 0xe9579c           @ mag het, wissel, stuur
    str r0, [r4]
    mov r0, #1
    pop {r4, r5, r6, pc}
t8: mov r0, r4
    pop {r4, r5, r6, lr}
    b KNOP_TOETS
h_teken:                    @ voor KNOP_TEKEN: pictogram van de keuze van MACRO
    movw r3, #KEUS_L
    movt r3, #KEUS_H
    ldr r3, [r3]
    cmp r3, #16
    moveq r0, #0xff
    bxeq lr
    b KNOP_TEKEN
h_icoon:                    @ 0x147e404 en 0x147e484: ldr r3, [r3, r6, lsl #2]; plaats 0xff = teken van FOCUS CHECK
    cmp r6, #0xff
    ldrne r3, [r3, r6, lsl #2]
    movweq r3, #TEKST_
    bx lr
'''
def pas_toe(m, sym):
    if not AAN['focus_check']: return
    def plek(a, n=4):
        for k, b in BAS.items():
            if k in m and b <= a and a + n <= b + len(m[k]): return m[k], a - b
        raise ValueError(f'wild-focus: {a:#x} ligt in geen sectie')
    def u(a): d, o = plek(a); return struct.unpack_from('<I', d, o)[0]
    def rij(a, n): return [u(a + 4 * i) for i in range(n)]
    def zet(a, oud, nw, wat):
        assert u(a) == oud, f'wild-focus: {wat} op {a:#x} is {u(a):#x} en niet {oud:#x}'; d, o = plek(a); struct.pack_into('<I', d, o, nw)
    doel = lambda a: a + 8 + (((u(a) & 0xffffff) ^ 0x800000) - 0x800000 << 2)
    spr = lambda a, naar: u(a) & 0xff000000 | (naar - a - 8 >> 2) & 0xffffff
    def lit(a): v = u(a); assert v & 0x0f7f0000 == 0x051f0000, hex(a); return a + 8 + (v & 0xfff) * (1 if v >> 23 & 1 else -1)          # plaats van ldr rX, [pc, #n]
    # --- onze 4.6-code, via de haken
    toets, zetter, laatste, rijen, teken = doel(0xe29900) + 0x10, doel(0x793818), doel(0x143dcbc), doel(0x143dce8), doel(0x147e350) + 0x10
    for a in (toets, teken): assert u(a) >> 24 == 0xeb, f'wild-focus: geen bl op {a:#x}'
    assert u(zetter + 0x44) == 0xe59fc020, hex(u(zetter + 0x44)); keus, knoop = u(lit(zetter + 0x44)), u(lit(zetter + 0x34)); assert rij(knoop, 2) == [1, 0xe] and u(keus) == 4
    # --- gegevens
    fn, om, ml, code = 0x77812c, 0x77932c, u(knoop + 20), 0x78eac0; EINDE = 0x7ffffffe
    L = rij(fn, 32); assert L == rij(om, 32) and L[30] == EINDE and L[26] == 14 and 4 not in L[:30:2]; assert rij(ml, 34) == [4, 0] + L
    p = 28          # na FOCUS AREA (14), voor APERTURE SETTING (15)
    lijst = L[:p] + [4, 0] + L[p:]; lijst_m = [4, 0] + L[:p] + [16, 0] + L[p:]
    C = rij(code, 51); assert C[48:] == [0xffff] * 3 and sorted(C[:48:3]) == list(range(16)) and u(0x78ba48) == code; C = C[:48] + [16, EINDE, EINDE] + C[48:]
    s_rijen = lit(rijen); m_rijen = lit(rijen + 0x2c); assert u(s_rijen) == 0x1429e74, hex(u(s_rijen)); R, Q = rij(0x1429e74, 15), rij(u(m_rijen), 16); assert Q[1:] == R and R[13:] == [0xbf, 0xbc]
    b, plaats = DATA, {}
    def leg(naam, w):
        nonlocal b; plaats[naam] = b; assert b + 4 * len(w) <= DATA_E
        for x in w: zet(b, 0xe7f000f0, x, 'vrije plaats'); b += 4
    leg('lijst', lijst); leg('lijst_m', lijst_m); leg('code', C); leg('rijen', R[:14] + [F_TEKST] + R[14:]); leg('rijen_m', Q[:15] + [F_TEKST] + Q[15:])
    # --- code
    t = ASM
    for k, v in (('KEUS_L', keus & 0xffff), ('KEUS_H', keus >> 16), ('KNOP_TOETS', doel(toets)), ('KNOP_TEKEN', doel(teken)), ('TEKST_', TEKST)): t = t.replace(k, hex(v))
    import re; t = re.sub(r'@.*', '', t); c = bytes(Ks(KS_ARCH_ARM, KS_MODE_ARM).asm(t, CODE)[0]); assert len(c) % 4 == 0 and CODE + len(c) <= CODE_E
    for i in range(0, len(c), 4): zet(CODE + i, 0xe7f000f0, struct.unpack_from('<I', c, i)[0], 'vrije plaats')
    # --- woorden
    def w(a, oud, nw, wat): zet(a, oud, nw, wat)
    w(0xe98384, 0xeb019853, spr(0xe98384, CODE), 'Fn losgelaten'); w(0xe97bac, 0xeb019a49, spr(0xe97bac, CODE), 'omlaag losgelaten')
    w(toets, u(toets), spr(toets, CODE + 4), 'toets'); w(teken, u(teken), spr(teken, CODE + 8), 'pictogram MACRO')
    for a in (0x147e404, 0x147e484): w(a, 0xe7933106, 0xeb000000 | (CODE + 12 - a - 8 >> 2) & 0xffffff, 'pictogram')          # gekozen en gewone regel
    w(0x779cc0, om, plaats['lijst'], 'lijst omlaag'); f = [a for a in range(0x774000, 0x780000, 4) if u(a) == fn and u(a - 16) == 0xd]; assert len(f) == 1, f; w(f[0], fn, plaats['lijst'], 'lijst Fn')
    w(knoop + 20, ml, plaats['lijst_m'], 'lijst MACRO'); w(0x78ba48, code, plaats['code'], 'codes'); w(s_rijen, 0x1429e74, plaats['rijen'], 'teksten'); w(m_rijen, u(m_rijen), plaats['rijen_m'], 'teksten MACRO')
    w(laatste + 0xc, 0xe3a0300e, 0xe3a0300f, 'laatste rij'); w(laatste + 0x34, 0xe3a0300f, 0xe3a03010, 'laatste rij MACRO')
    w(zetter + 0x40, 0xe201400f, 0xe201401f, 'keuze bewaren')
    K = b'\x00\x10\xd5\xe5\x0f\x00\x51\xe3'; g = [(k, m[k].find(K)) for k in m if m[k].find(K) >= 0]; assert len(g) == 1 and m[g[0][0]].count(K) == 1, g; m[g[0][0]][g[0][1] + 4] = 0x10          # FNKNOP.BIN: keuze 16 is geldig
    for a, i in ((0x14836cc, 3), (0x1483a00, 4)): d, o = plek(a, 16); assert d[o + i] == 0 and d[o + i + 1] == 3; d[o + i] = 0xff
    w(0x4f7fac, 0xe130e133, 0xf139, 'los pictogram'); w(0x4f255c + 8 * TEKST, 0x10154, 0x10078, 'maat van het pictogram')
    print('focus: FOCUS CHECK op Fn, omlaag en MACRO;', len(c), 'bytes code,', b - DATA, 'bytes lijsten')
