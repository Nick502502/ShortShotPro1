"""Lenscorrecties met een manuele lens op een kale adapter. MOUNT ADAPTOR SETTING, LENS 5 en 6: vertekening, kleurschaduw en randdonkerte.
3.82 vraagt overal "zit er een adapter MET contacten op?" (0x9cf838). Zonder: de drie regels grijs, en de bewaarde waarden worden bij het aanzetten en bij het kiezen van een lens niet
doorgegeven aan de opname. Hier zegt mag() ook ja als er helemaal niets op de contacten zit (0x9cf80c) en LENS 5 of 6 gekozen is.
1 grijs     FUN_00f113f4 zet de regels van de lenspagina grijs (de cursor slaat ze over)
2 tekenen   0x14741bc dimt dezelfde regels op het scherm, los van 1
3 vlag      FUN_007893c4 zet 0x9cb744: zonder die vlag komen de waarden niet in de ontwikkeling van de foto, ook als ze ingesteld zijn
4 opbouw    FUN_0078a498 zet de waarden voor de opname klaar (aanzetten, andere stand, andere lens); alles staat dan al op 0
5 kiezen    een andere lens in de lijst: met een kale adapter eerst alles op 0 (anders houdt LENS 1-4 de waarden van LENS 5), en de vlag opnieuw
XF-lens en adapter met contacten: 0x9cf80c is 0, dus elke beslissing zoals stock. LENS 1-4 zonder contacten: grijs en zonder correctie, zoals stock.
Schakelaar LENS_KAAL, standaard aan; 0 = byte-gelijk aan de kaart zonder dit bestand. De code staat in het gebied van de kaartmotor (alloc)."""
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import schakelaars as S
try: from classic_chrome.engine.card import Part
except ImportError: Part = object        # de proeven lezen enkel de adressen
AAN = S.LENS_KAAL
GRIJS, VLAG, OPBOUW, KIEZEN, KIES, DIM = 0xf11448, 0x7894b4, 0x78a4f4, 0xf24738, 0xf24724, 0x14741bc
CODE = """
mag:                            @ in de plaats van de vergelijking na het lezen van 0x9cf838: ne = correcties mogen; wijzigt r0-r3, r12
    movw r3, #0xf80c
    movt r3, #0x9c
    ldr r2, [r3, #0x2c]         @ 0x9cf838: adapter met contacten
    ldr r3, [r3]                @ 0x9cf80c: geen enkel contact
    cmp r2, #0
    bxne lr
    cmp r3, #0
    bxeq lr
    push {r3, lr}
    mov r0, #0xa6               @ gekozen lens, 0..5
    mov r1, #0
    bl 0x793048
    tst r0, #4                  @ LENS 5 en 6
    pop {r3, pc}
kies:                           @ in de plaats van bl FUN_00788a1c (brandpunt van de gekozen lens)
    movw r3, #0xf80c
    movt r3, #0x9c
    ldr r3, [r3]
    cmp r3, #0
    beq 0x788a1c
    push {r3, lr}
    bl 0x788ab8                 @ alle correcties op 0
    bl 0x788a1c
    bl mag
    moveq r0, #0
    movne r0, #1
    pop {r3, lr}
    b 0x77e204                  @ vlag "correcties gebruiken" (+0x448)
dim:                            @ in de plaats van "is 0x9cf838 1?" bij het tekenen: eq = de regels van deze lens niet dimmen; r2 = 0x9cc040, r7 = lens; wijzigt r3
    cmp r3, #1
    bxeq lr
    movw r3, #0x37cc
    ldr r3, [r2, r3]            @ 0x9cf80c
    cmp r7, #3
    movls r3, #0
    cmp r3, #1
    bx lr
"""
BL = lambda van, naar: 0xeb000000 | (naar - van - 8) >> 2 & 0xffffff
# het stuk rond elke wijziging: staat er iets anders, dan stopt de bouw
STOCK = {0xf11438: (6, 'b04553553c85098cbf0309c69e5efbe5248fd73c885d22285a2e6181d992f616'), 0x7894a4: (7, '3d9f55ff0b6e3945c31c096bc1766a966f5ae26d4ec90a0d12185043af9fe9b8'),
         0x78a4ec: (4, 'e2059e6aa58647fc0e61d5eaa188a7473ce91d86c94a96c94b48b2452a9716ef'),
         0x14741a8: (9, '77f65149702b5c1103b13ebe7c4ebbc2308a603a6f13d101bb550ea83ffc793d'),
         0xf24728: (6, '9726926abde4d43db793fff1aa69077042a8e5235759e7c397aa3919fffb85e9')}

class LensKaal(Part):
    wie, N = 'lenscorrecties zonder contacten', 4 * 35
    def check(self, fw):
        for a, l in STOCK.items():
            assert __import__('hashlib').sha256(__import__('struct').pack(f'<{l[0]}I', *fw.words(a, l[0]))).hexdigest() == l[1], 'lenscorrecties'          # SHA-256 van de woorden die er horen te staan
        fw.expect(KIES, BL(KIES, 0x788a1c), 'lenscorrecties: brandpunt'); fw.expect(0x789e44, BL(0x789e44, 0x788ab8), 'lenscorrecties: alles op 0')
        for a, w in ((0x793048, 0xe92d4830), (0x788ab8, 0xe92d4870), (0x788a1c, 0xe92d4800), (0x77e204, 0xe52db004), (0x77e214, 0xe5830448)): fw.expect(a, w, 'lenscorrecties')
    def allocate(self, alloc): self.a = alloc(self.N, 4)
    def write(self, L, asm, bl):
        c = asm(CODE, self.a); assert len(c) == self.N, len(c); L[self.a:self.a + self.N] = c
    # ingangen in CODE: mag 0, kies 14, dim 27 (woorden)
    def markers(self): return [(VLAG, 0xe3530001, BL(VLAG, self.a)), (VLAG + 4, 0x1a000002, 0x0a000002), (OPBOUW, 0xe1530006, BL(OPBOUW, self.a))]
    def blob2_words(self): return [(GRIJS, 0xe3530000, BL(GRIJS, self.a), 0), (KIEZEN, 0xe3530000, BL(KIEZEN, self.a), 0), (KIES, BL(KIES, 0x788a1c), BL(KIES, self.a + 4 * 14), 0)]
    def module_words(self): return {0x41: [(DIM, 0xe3530001, BL(DIM, self.a + 4 * 27))]}
