@ Ingangen vanuit de firmware (firmware 3.82). r0-r3, r12 en lr blijven overal gelijk, behalve waar een uitkomst hoort.
    .syntax unified
    .arm
    .section .text.hooks, "ax", %progbits
    .balign 4

@ 0x9b25d4: einde van FUN_009b2538 (gegevens van een foto naar haar context); r5 = context
    .global h_stempel
h_stempel:
    mov   r0, r5
    ROEP  stempel
    pop   {r4, r5, fp, pc}
@ 0x1080bb0: FUN_0108073c heeft net de uitsnede voor de JPEG in de context gezet; [r5] = context
    .global h_uitsnede
h_uitsnede:
    ldr   r0, [r5]
    ROEP  uitsnede
    ldr   pc, =0x1080cf8
@ 0x101ec48: tussenbeeld van 640x480 voor thumbnail en schermbeeld, alle takken samen; r7 = context
    .global h_mini
h_mini:
    mov   r0, r7
    ROEP  mini
    movw  r6, #0xc37c
    ldr   pc, =0x101ec4c
@ omgeleide bl naar FUN_0151aed0 en FUN_0151ae74 (r1 = breedte, r2 = hoogte): JPEG-doelgrootte. Onze maten staan niet in hun tabel; ze krijgen
@ de rij van een bestaande maat. Andere maten gaan ongewijzigd door
    .macro MAAT naam, doel
    .global \naam
\naam:
    push  {r0-r3, r4, lr}
    mov   r0, r1
    mov   r1, r2
    mov   r4, sp
    bic   sp, sp, #7
    bl    maat
    mov   sp, r4
    cmp   r0, #0
    lsrne r1, r0, #16
    strne r1, [sp, #4]
    uxthne r1, r0
    strne r1, [sp, #8]
    pop   {r0-r3, r4, lr}
    ldr   pc, =\doel
    .endm
    MAAT h_maat_a, 0x151aed0
    MAAT h_maat_b, 0x151ae74
    .ltorg
@ 0xf23ff4: FUN_00f22e00, tak IMAGE SIZE (parameter 0x3a); r7 = gekozen regel. Onze regels worden de regel van de basismaat
    .global h_kies
h_kies:
    push  {r0-r3, r12, lr}
    mov   r0, r7
    mov   r4, sp
    bic   sp, sp, #7
    bl    kies
    mov   sp, r4
    mov   r7, r0
    pop   {r0-r3, r12, lr}
    movw  r4, #0xbc08
    ldr   pc, =0xf23ff8
@ 0xf1ef20: FUN_00f1e248 vond de regel van de huidige beeldmaat; r4 = regel
    .global h_cursor
h_cursor:
    push  {r0-r3, r12, lr}
    mov   r0, r4
    mov   r4, sp
    bic   sp, sp, #7
    bl    regel_nu
    mov   sp, r4
    mov   r4, r0
    pop   {r0-r3, r12, lr}
    ldr   pc, =0xf1ff3c
@ sprongtabel van FUN_0146ef68, punt 4 (IMAGE SIZE): welke waarde staat er in het menu en in het Q-menu? De functie heeft enkel fp bewaard
    .global h_waarde4
h_waarde4:
    push  {r1-r3, r12, lr}
    mov   r2, sp
    bic   sp, sp, #7
    push  {r2, r3}
    bl    waarde_nu
    pop   {r2, r3}
    mov   sp, r2
    pop   {r1-r3, r12, lr}
    cmp   r0, #0
    movne sp, fp
    ldrne fp, [sp], #4
    bxne  lr
    ldr   pc, WAARDE4_OUD
    .global WAARDE4_OUD
WAARDE4_OUD:
    .word 0
@ 0x148c450(tekst-ID, deel): adres van een menutekst. Vier nummers die 3.82 nergens gebruikt zijn van ons
    .global h_tekst
h_tekst:
    sub   r12, r0, #0x380
    sub   r12, r12, #7
    cmp   r12, #5
    bhs   1f
    push  {r0-r4, lr}
    mov   r4, sp
    bic   sp, sp, #7
    bl    tekst
    mov   sp, r4
    mov   r12, r0
    pop   {r0-r4, lr}
    cmp   r12, #0
    movne r0, r12
    bxne  lr
1:  push  {r4, fp, lr}
    ldr   pc, =0x148c454
@ omgeleide bl naar FUN_014519f0(kader 1, kader 2, ..) in FUN_01461bd0 (enkel optische zoeker): daarna zijn de lichtkaders klaar om te tekenen
    .global h_kader
h_kader:
    push  {r0, r1, r4, r5, r6, lr}
    ldr   r12, =0x14519f0
    blx   r12
    mov   r5, r0
    ldm   sp, {r0, r1}
    mov   r4, sp
    bic   sp, sp, #7
    bl    kader
    mov   sp, r4
    mov   r0, r5
    add   sp, sp, #8
    pop   {r4, r5, r6, pc}
@ omgeleide bl naar FUN_00f926d0(soort, vlak, instellingen) in FUN_00f98540 (terugkijkbeeld direct na de foto)
    .global h_terugkijk
h_terugkijk:
    push  {r1, r2, r4, lr}
    ldr   r12, =0xf926d0
    blx   r12
    ldm   sp, {r0, r1}
    mov   r4, sp
    bic   sp, sp, #7
    bl    terugkijk
    mov   sp, r4
    pop   {r1, r2, r4, pc}
@ 0x147a440(regel, soort): aantal foto's achter een regel; onze regels tonen dat van de basismaat
    .global h_aantal
h_aantal:
    uxtb  r12, r0
    cmp   r1, #4
    subeq r12, r12, #9
    cmpeq r12, #0
    moveq r0, #0
    cmp   r1, #4
    cmpeq r12, #1
    moveq r0, #1
    str   fp, [sp, #-4]!
    ldr   pc, =0x147a444
@ 0x147fb9c: regel onder de lijst met de maat; r1 = breedte, r4 = hoogte, [fp-0x54] = megapixels
    .global h_menumaat
h_menumaat:
    push  {r0-r3, r5, r12, lr}
    mov   r5, sp
    bic   sp, sp, #7
    bl    menu_maat
    mov   sp, r5
    cmp   r0, #0
    strne r1, [fp, #-0x54]
    lsrne r1, r0, #16
    strne r1, [sp, #4]
    uxthne r4, r0
    pop   {r0-r3, r5, r12, lr}
    cmp   r1, #0
    ldr   pc, =0x147fba0
@ 0x11d36c8: FUN_011d36a0 kopieert de tabel met livevensters naar haar stapel (memcpy); daarna passen wij de kopie aan
    .global h_venster
h_venster:
    push  {r0, r4, r5, lr}
    ldr   r12, =0x43b20
    blx   r12
    ldr   r0, [sp]
    mov   r4, sp
    bic   sp, sp, #7
    bl    venster
    mov   sp, r4
    pop   {r0, r4, r5, pc}
@ 0x11d07f4(?, uit): maat van het livebeeld; eerst de functie zelf, dan wij
    .global h_livemaat
h_livemaat:
    push  {r1, r4, r5, lr}
    bl    1f
    ldr   r0, [sp]
    mov   r4, sp
    bic   sp, sp, #7
    bl    livemaat
    mov   sp, r4
    pop   {r1, r4, r5, pc}
1:  str   fp, [sp, #-4]!
    ldr   pc, =0x11d07f8
@ omgeleide bl naar FUN_010ce860(laag, uit) in FUN_011d36a0
    .global h_laag
h_laag:
    push  {r0, r1, r4, lr}
    mov   r4, sp
    bic   sp, sp, #7
    bl    laag
    mov   sp, r4
    pop   {r0, r1, r4, lr}
    ldr   pc, =0x10ce860
@ omgeleide bl naar memcpy (vijfde en laatste tabel) in FUN_01460984: hulplijnen; fp = die van de functie
    .global h_raster
h_raster:
    push  {r0, r4, r5, lr}
    ldr   r12, =0x43b20
    blx   r12
    mov   r0, fp
    mov   r4, sp
    bic   sp, sp, #7
    bl    raster
    mov   sp, r4
    pop   {r0, r4, r5, pc}
@ 0x145f010: einde van FUN_0145ef00(x, y, kolom, rij); r0 en r1 wijzen nog naar x en y
    .global h_afmidden
h_afmidden:
    push  {r0, r1, r4, lr}
    mov   r4, sp
    bic   sp, sp, #7
    bl    af_midden
    mov   sp, r4
    pop   {r0, r1, r4, lr}
    sub   sp, fp, #0x1c
    ldr   pc, =0x145f014
@ 0x14542a0: FUN_014536b8, grootte van het AF-kader; r5 = breedte, r0 = hoogte van het beeld
    .global h_afmaat
h_afmaat:
    push  {r0-r4, r12, lr}
    mov   r4, sp
    bic   sp, sp, #7
    bl    af_maat
    mov   sp, r4
    cmp   r0, #0
    .if PREVIEW
    lsrne r5, r0, #16
    uxthne r0, r0
    .else
    movne r5, #720
    movne r0, #480
    .endif
    strne r0, [sp]
    pop   {r0-r4, r12, lr}
    ldr   r1, [fp, #-0x13c]
    ldr   pc, =0x14542a4
    .if PREVIEW
@ 0x1454d40 (mov r4, #0x40) in FUN_014536b8: AF-kader bij scherpstelling M en bij keuze uit meer velden, vaste plaats en maat voor 640x426; r5 = hoogte, r4 = breedte, hoek op [fp-0x50] en [fp-0x54]
    .global h_mfkader
h_mfkader:
    push  {r0-r3, r12, lr}
    mov   r0, fp
    mov   r4, sp
    bic   sp, sp, #7
    bl    mf_kader
    mov   sp, r4
    cmp   r0, #0
    moveq r4, #0x40
    movne r4, #72
    movne r5, #47
    pop   {r0-r3, r12, pc}
    .endif
@ 0x7838bc: tweede instructie van FUN_007838b8(wat): de firmware bewaart (0, 2) of herstelt (1, 3) haar instellingen
    .global h_kopie
h_kopie:
    ROEP  stand_kopie
    add   fp, sp, #8
    ldr   pc, =0x7838c0
@ 0x965054: tweede instructie van FUN_00965050: bestandstaak koppelt een kaart
    .global h_kaart
h_kaart:
    ROEP  kaart_gekoppeld
    add   fp, sp, #0x20
    ldr   pc, =0x965058
@ 0xe2e834: hoofdtaak 1, tussen twee berichten in (na de haak van de recepten)
    .global h_lus
h_lus:
    ROEP  hoofdlus
    mov   r0, #0
    ldr   pc, =0xe2e838
    .ltorg
