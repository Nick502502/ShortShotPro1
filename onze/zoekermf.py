"""Handmatig scherpstellen in de optische zoeker. Bedoeld voor een manuele lens zonder contacten; met een Fujifilm-lens werkt het ook.
1 kijken     Stand M, optische zoeker, opnamescherm in rust: het instelwiel INDRUKKEN opent meteen FOCUS CHECK (elektronische zoeker met loep; peaking als MF ASSIST zo staat). Kort
             tikken = hij blijft staan zoals bij Fujifilm. Vasthouden tot het beeld er is en dan LOSLATEN = terug naar de optische zoeker. Half indrukken gaat altijd terug (3.82 zelf).
             De camera krijgt enkel haar eigen toetsen: indrukken en loslaten van het wiel. Vervalt daar: 1 s inhouden = MF ASSIST wisselen (kan nog op het scherm, in de loep en in het menu).
2 balk       Enkel met MF ASSIST op FOCUS PEAKING: onder het AF-veld een balk met de contrastwaarde die 3.82 in elke stand al meet (0x4ffefaf8), tussen het laagste en het hoogste van de laatste
             tijd. Kader en balk worden groen als het contrast terug bij het hoogste is NADAT je er voorbij gedraaid bent: zonder contacten kent de camera het maximum niet vooraf.
Hier wordt geen enkel hardwareblok aangeraakt: enkel gelezen (instellingen, meetwaarde, ontspanknop) en getekend met de rechthoek van de firmware. Alles loopt op kern 0.
Schakelaar ZOEKER_MF, standaard aan; 0 = byte-gelijk aan de kaart zonder dit bestand."""
import os, struct
from classic_chrome.engine.card import Part
AAN = os.environ.get('ZOEKER_MF', '1') == '1'
TOETS, METING, KADER = 0x859d84, 0x10e87f8, 0x1455300
POST, METEN, RECHTHOEK, HERTEKEN = 0x859a74, 0x11111e0, 0x14339b8, 0xfa45f8
STAPPEN = 12
GROEN = 59                # in de kleurtabel 0x79ff6c
N = 756                  # maat van CODE (nagekeken bij het bouwen)
EXTRA = ((0x859a74, 0xe92d4830), (0x11111e0, 0xe92d4810), (0x14339b8, 0xe92d4830), (0xfa45f8, 0xe92d4810), (0xfa4614, 0xebe72c78), (0x1455304, 0xea000019))
CODE = f"""
    b toets
    b meting
    b kader
gegevens:                       @ kijk (wiel ingedrukt door ons), glad, laag, hoog, voorbij, getoond, wacht, gemeten
    .word 0, 0, 0, 0, 0, -1, 0, 0
rust:                           @ gelijk = opnamescherm in rust, optische zoeker, scherpstelling M, ontspanknop los; r3 = instellingen; wijzigt r2, r3
    movw r3, #0x9014
    movt r3, #0xfff8
    ldr r2, [r3]
    mvn r2, r2
    tst r2, #4                  @ poort 0 bit 2: 0 = half ingedrukt
    movw r3, #0xf4b0
    movt r3, #0x9c
    ldreq r2, [r3]              @ 0x9cf4b0 = 3: opname
    cmpeq r2, #3
    movweq r3, #0x16b8
    movteq r3, #0x9d
    ldreq r2, [r3]              @ 0x9d16b8 = 0: geen menu
    cmpeq r2, #0
    movw r3, #0xb2fc
    movt r3, #0x9c
    ldreq r2, [r3, #0xf4]       @ 0 = M
    cmpeq r2, #0
    ldreq r2, [r3, #0x1b0]      @ 2 = optische zoeker
    cmpeq r2, #2
    bx lr
toets:                          @ in de plaats van bl POST(r0 = toets, r1 = 0)
    cmp r0, #0x29
    cmpne r0, #0xa9
    bne {POST:#x}
    push {{r4, lr}}
    adr r4, gegevens
    cmp r0, #0xa9
    beq los
    bl rust
    bne door
    ldr r2, [r3, #0x3ec]        @ loep al open? dan is het de toets van de camera
    cmp r2, #0
    bne door
    str r0, [r4]
klik:
    mov r0, #0x29
    mov r1, #0
    bl {POST:#x}
    mov r0, #0xa9
door:
    pop {{r4, lr}}
    mov r1, #0
    b {POST:#x}
los:
    ldr r2, [r4]
    cmp r2, #0
    beq door
    mov r2, #0
    str r2, [r4]
    movw r3, #0xb2fc
    movt r3, #0x9c
    ldr r2, [r3, #0x1b0]
    cmp r2, #1                  @ elektronische zoeker
    ldreq r2, [r3, #0x3ec]
    cmpeq r2, #3                @ met de loep: vastgehouden tot het beeld er was -> terug
    beq klik
    pop {{r4, pc}}              @ kort getikt, of half indrukken bracht hem al terug: de camera heeft deze toets al gehad
meting:                         @ in de plaats van bl METEN
    push {{r4, lr}}
    bl {METEN:#x}
    push {{r0, r5}}
    adr r4, gegevens
    bl rust
    ldreq r2, [r3, #0x440]      @ MF ASSIST: 2 = FOCUS PEAKING
    cmpeq r2, #2
    bne opnieuw                 @ ook half indrukken: niets doen, en daarna opnieuw beginnen
    movw r3, #0xfaf8
    movt r3, #0x4ffe
    ldrh r0, [r3]               @ contrast in het AF-veld
    cmp r0, #0
    beq klaar
    lsl r0, r0, #4
    ldmib r4, {{r1, r2, r3}}    @ glad, laag, hoog
    ldr r5, [r4, #28]
    cmp r5, #0
    moveq r1, r0                @ eerste meting
    moveq r2, r0
    moveq r3, r0
    streq r5, [r4, #16]
    add r5, r5, #1
    str r5, [r4, #28]
    sub r0, r0, r1
    add r1, r1, r0, asr #2      @ glad += verschil / 4
    sub r0, r3, r2              @ hoog en laag kruipen in ongeveer 90 s naar elkaar toe
    sub r3, r3, r0, lsr #12
    add r2, r2, r0, lsr #12
    cmp r1, r2
    movlo r2, r1
    subs r5, r1, r3
    movhi r3, r1
    stmib r4, {{r1, r2, r3}}
    sub r0, r3, r2              @ bereik
    mov r12, #0
    cmphi r5, r0, lsr #3
    strhi r12, [r4, #16]        @ in een sprong veel hoger dan ooit (ander onderwerp): de top is nog niet voorbij
    sub r1, r1, r2
    mov r2, #0
    cmp r0, r3, lsr #6
    bls geen                    @ bereik onder 1,6 %: te weinig verschil om iets te zeggen, balk leeg
    add r1, r1, r1, lsl #1
    lsl r1, r1, #2              @ x STAPPEN
stap:
    cmp r1, r0
    blo gedeeld
    sub r1, r1, r0
    add r2, r2, #1
    cmp r2, #{STAPPEN}
    blo stap
gedeeld:
    cmp r2, #{STAPPEN * 3 // 4}
    movlo r12, #1
    strlo r12, [r4, #16]        @ onder driekwart: de top is voorbij
    ldr r12, [r4, #16]
    cmp r2, #{STAPPEN - 1}
    cmphs r12, #1
    orrhs r2, r2, #0x100        @ terug bij de top: groen
geen:
    ldr r3, [r4, #24]
    subs r3, r3, #1
    strhs r3, [r4, #24]
    bhs klaar                   @ hoogstens om de 8 metingen hertekenen (6 keer per seconde)
    ldr r3, [r4, #20]
    cmp r2, r3
    beq klaar
    str r2, [r4, #20]
    mov r2, #7
    str r2, [r4, #24]
    movw r0, #0x82b             @ gebeurtenis "lichtmeting veranderd" naar de schermtaak: zo vraagt 3.82 zelf een nieuw beeld (0xfae100)
    mov r1, #0
    bl {HERTEKEN:#x}
klaar:
    pop {{r0, r5}}
    pop {{r4, pc}}
opnieuw:
    mov r2, #0
    str r2, [r4, #28]
    mvn r2, #0
    str r2, [r4, #20]
    b klaar
kader:                          @ in de plaats van bl RECHTHOEK(aan, x0, y0, x1, y1, dikte, kleur): het AF-veld bij M
    push {{r4-r8, lr}}
    sub sp, sp, #16
    mov r4, r1
    mov r5, r2
    mov r6, r3
    bl rust
    ldreq r2, [r3, #0x440]
    cmpeq r2, #2
    mvn r7, #0
    adreq r8, gegevens
    ldreq r7, [r8, #20]         @ r7 = -1: geen balk
    ldr r8, [sp, #48]           @ kleur van de camera
    cmp r7, #0x100
    movge r8, #{GROEN}
    mov r1, r4
    mov r2, r5
    mov r3, r6
    ldr r12, [sp, #40]
    ldr r0, [sp, #44]
    bl doos
    cmp r7, #0
    blt kaderuit
    add r4, r4, r6
    asr r4, r4, #1
    sub r4, r4, #{STAPPEN * 3 // 2}          @ x van de balk
    ldr r5, [sp, #40]
    add r5, r5, #8              @ y van de balk
    sub r1, r4, #3
    sub r2, r5, #3
    add r3, r4, #{STAPPEN * 3 + 3}
    add r12, r5, #5
    mov r0, #1
    bl doos                     @ omtrek
    ands r7, r7, #0xff
    beq kaderuit
    add r7, r7, r7, lsl #1
    mov r1, r4
    mov r2, r5
    add r3, r4, r7
    add r12, r5, #2
    mov r0, #2
    bl doos                     @ vulling
kaderuit:
    add sp, sp, #16
    pop {{r4-r8, pc}}
doos:                           @ r1 x0, r2 y0, r3 x1, r12 y1, r0 dikte, r8 kleur
    str r12, [sp]
    str r0, [sp, #4]
    str r8, [sp, #8]
    mov r0, #1
    b {RECHTHOEK:#x}
"""

BL = lambda van, naar: 0xeb000000 | (naar - van - 8) >> 2 & 0xffffff

class ZoekerMf(Part):
    wie = 'scherpstellen in de optische zoeker'
    HAAK = {TOETS: (POST, 0), METING: (METEN, 1), KADER: (RECHTHOEK, 2)}
    def check(self, fw):
        for a, (doel, _) in self.HAAK.items(): fw.expect(a, BL(a, doel), 'zoeker MF: haak')
        for a, w in EXTRA: fw.expect(a, w, 'zoeker MF')
    def allocate(self, alloc): self.a = alloc(N, 32)
    def write(self, L, asm, bl):
        c = asm(CODE, self.a); assert len(c) == N, len(c); L[self.a:self.a + N] = c
    def _haak(self, a): d, n = self.HAAK[a]; return a, BL(a, d), BL(a, self.a + 4 * n)
    def markers(self): return [self._haak(TOETS)]
    def blob2_words(self): return [self._haak(METING) + (0,)]
    def module_words(self): return {0x41: [self._haak(KADER)]}
