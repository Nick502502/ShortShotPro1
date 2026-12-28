"""Belichtingscorrectie in stand M met AUTO ISO. Het wiel verschuift dan de automatische ISO, sluitertijd en diafragma blijven staan.
De lichtmeting van 3.82 rekent de correctie in elke stand mee; in M zet de firmware ze zelf op 0 en slikt ze het wiel in. Hier gebeurt dat enkel nog als het moet.
Geldt = stand M (0x21), geen B (daar neemt de camera altijd ISO 200) en ISO op een van de vijf standen AUTO. M met vaste ISO, B, P, S, A en film: zoals stock.
1 het wiel    FUN_00ee7448 "mag dit wiel nu?": zegt in M ja als het geldt
2 de waarde   FUN_00ef5eec stuurt de instellingen naar de lichtmeting en het scherm, FUN_00781ff4 kopieert ze (bij het aanzetten gaat het enkel zo): net ervoor krijgt de correctie in M de
              stand van het wiel, of 0 als het niet geldt. Zo klopt ze ook na wisselen van ISO, sluitertijd of stand
3 het scherm  FUN_014654c8 tekent de schaal: als het geldt zoals in A (streepje, getal en teken van de correctie) in plaats van de meting van M
Schakelaar EV_IN_M, standaard aan; 0 = byte-gelijk aan de kaart zonder dit bestand. De code staat in het gebied van de kaartmotor (alloc)."""
import os, struct
from classic_chrome.engine.card import Part
AAN = os.environ.get('EV_IN_M', '1') == '1'
MAG, STUUR, KOPIE, SCHAAL = 0xee7448, 0xef5f08, 0x782010, 0x14654e0
INST = 0x9cb2fc          # instellingen van de opname: +4 stand, +8 soort film, +0x124 ISO, +0x134 correctie in derden, +0x148 sluitertijd (-1 = B)
MAG_EERST, MAG_N, MAG_SOM = 0xe52db004, 15, 'f0b2f637b8f606760ff1d9d90b7a64d31bff4d3ab961f0c429d68baeeec5679e'          # SHA-256 van de woorden die er horen te staan
SCHAAL_N, SCHAAL_SOM = 8, '3ddc675a2eed5f67f22c56bde19c4d7b8c4bb6dddb450a801000707ea3631f91'          # r3 = [0x9d59e4]; r5 stand; r9, r12, r10 velden; r2 = [0x9d597c]
CODE = f"""
stand:                          @ r3 = instellingen; r0 = stand, met M als 0x20 (A) wanneer het geldt; wijzigt enkel r0, r1, r12 en de vlaggen
    ldr r0, [r3, #4]
    cmp r0, #0x21
    bxne lr
    ldr r1, [r3, #0x148]
    cmn r1, #1
    bxeq lr
    ldr r1, [r3, #0x124]
    sub r12, r1, #1
    cmp r1, #0x1c               @ AUTO tot 400, 800, 1600, 3200 = 1..4, tot 6400 = 0x1c
    moveq r12, #0
    cmp r12, #3
    movls r0, #0x20
    bx lr
mag:                            @ in de plaats van FUN_00ee7448: 0 = het wiel doet niets
    push {{r3, lr}}
    movw r3, #{INST & 0xffff:#x}
    movt r3, #{INST >> 16:#x}
    ldr r0, [r3, #0x1ac]
    cmp r0, #1
    beq uit
    bl stand
    cmp r0, #0x21
    beq uit
    cmp r0, #0x1d
    ldreq r0, [r3, #8]
    cmpeq r0, #3
uit:
    moveq r0, #0
    movne r0, #1
    pop {{r3, pc}}
stuur:                          @ in de plaats van bl FUN_007827e4(r0) in FUN_00ef5eec
    push {{r0, r1, r2, lr}}
    bl zet
    pop {{r0, r1, r2, lr}}
    b 0x7827e4
kopie:                          @ in de plaats van bl FUN_00966f88(naar, van, lengte) in FUN_00781ff4
    movw r3, #{INST & 0xffff:#x}
    movt r3, #{INST >> 16:#x}
    cmp r1, r3
    bne 0x966f88
    push {{r0, r1, r2, lr}}
    bl zet
    pop {{r0, r1, r2, lr}}
    b 0x966f88
zet:                            @ in M: correctie = stand van het wiel als het geldt, anders 0; elke andere stand: niets
    movw r3, #{INST & 0xffff:#x}
    movt r3, #{INST >> 16:#x}
    ldr r1, [r3, #4]
    cmp r1, #0x21
    bxne lr
    push {{r4, lr}}
    bl stand
    cmp r0, #0x20
    movne r0, #0
    bleq 0x785858               @ stand van het wiel in derden, zoals de andere standen ze lezen
    pop {{r4, lr}}
    b 0x77d5b4                  @ correctie = r0
"""


BL = lambda van, naar: 0xeb000000 | (naar - van - 8) >> 2 & 0xffffff


class EvInM(Part):
    wie, N = 'belichtingscorrectie in M', 4 * 52
    def check(self, fw):
        assert __import__('hashlib').sha256(struct.pack(f'<{MAG_N}I', *fw.words(MAG, MAG_N))).hexdigest() == MAG_SOM, 'EV in M: mag het wiel'
        fw.expect(STUUR, BL(STUUR, 0x7827e4), 'EV in M: instellingen versturen')
        fw.expect(KOPIE, BL(KOPIE, 0x966f88), 'EV in M: instellingen kopieren')
        for i, w in enumerate((0xe30b32fc, 0xe340309c)): fw.expect(0xef5ef8 + 4 * i, w, 'EV in M: instellingen versturen')
        for a, w in ((0x785858, 0xe92d4800), (0x77d5b4, 0xe52db004), (0x77d5c4, 0xe5830134), (0x14654d8, 0xe30539e4), (0x14654dc, 0xe340309d)): fw.expect(a, w, 'EV in M')
        self.schaal_oud = fw.words(SCHAAL, SCHAAL_N); assert __import__('hashlib').sha256(struct.pack(f'<{SCHAAL_N}I', *self.schaal_oud)).hexdigest() == SCHAAL_SOM, 'EV in M: schaal'
    def _w(self, t): return struct.unpack('<I', self.asm(t, 0))[0]
    def allocate(self, alloc): self.a = alloc(self.N, 4)
    def write(self, L, asm, bl):
        c = asm(CODE, self.a); assert len(c) == self.N, len(c); L[self.a:self.a + self.N] = c
    # ingangen in CODE: stand 0, mag 13, stuur 28, kopie 32 (woorden)
    def markers(self): return [(KOPIE, BL(KOPIE, 0x966f88), BL(KOPIE, self.a + 4 * 32))]
    def blob2_words(self): return [(MAG, MAG_EERST, BL(MAG, self.a + 4 * 13) & ~0x01000000, 0), (STUUR, BL(STUUR, 0x7827e4), BL(STUUR, self.a + 4 * 28), 0)]
    def module_words(self):
        nieuw = [self._w('ldr r2, [r3, #-0x68]'), self._w('ldr r3, [r3]'), BL(SCHAAL + 8, self.a), *map(self._w, ('mov r5, r0', 'ldr r9, [r3, #0x1b0]', 'ldr r12, [r3, #0x17c]', 'ldr r10, [r3, #0x134]', 'nop'))]
        return {0x41: [(SCHAAL + 4 * i, w, n) for i, (w, n) in enumerate(zip(self.schaal_oud, nieuw))]}
