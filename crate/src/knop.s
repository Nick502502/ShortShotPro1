@ MACRO-toets als extra Fn-knop: ingangen vanuit de firmware (src/knop.rs, onze/macroknop.py). Alle haken zitten op woorden die geen ander deel gebruikt.
    .syntax unified
    .arm
    .section .text.hooks, "ax", %progbits
    .balign 4
@ springt naar \anders tenzij onze lijst openstaat (menu open, en de knoop onder de cursor is KNOP_KNOOP); r12 en \t gaan verloren
    .macro ONZE_LIJST t, anders
    movw  r12, #0x1254
    movt  r12, #0x9d
    ldr   \t, [r12, #0x464]          @ 0x9d16b8: menu open
    cmp   \t, #0
    beq   \anders
    ldr   \t, [r12]
    ldr   r12, =KNOP_KNOOP
    cmp   \t, r12
    bne   \anders
    .endm
@ 0x78fb58: derde instructie van de getter FUN_0078fb50(instelling, bank, standaard, slot); {r4, fp, lr} staat op de stapel. Onze lijst is die van de pijl omlaag
@ (param 0xe), dus zolang ze openstaat, antwoorden wij met onze keuze
    .global h_kn_lees
h_kn_lees:
    cmp   r0, #0xe
    cmpeq r1, #0
    bne   1f
    cmp   r2, #1
    beq   1f
    ONZE_LIJST r4, 1f
    ldr   r12, =KNOP_KEUS
    ldr   r0, [r12]
    pop   {r4, fp, pc}
1:  mov   r12, r0
    ldr   pc, =0x78fb5c
@ 0x793818: tweede instructie van de setter FUN_00793814(instelling, waarde, bank, slot); {r4-r7, fp, lr} staat op de stapel
    .global h_kn_zet
h_kn_zet:
    cmp   r0, #0xe
    cmpeq r2, #0
    bne   1f
    ldr   r12, =0x1affffff           @ de camera zet haar instellingen terug op de fabriekswaarde: onze knop wordt weer MACRO
    cmp   r1, r12
    moveq r4, #4
    beq   2f
    ONZE_LIJST r4, 1f
    and   r4, r1, #0xf
    ldr   r12, =KNOP_KEUS
    str   r4, [r12]
    mov   r0, #1
    str   r0, [r12, #4]              @ zelf gekozen
    pop   {r4, r5, r6, r7, fp, pc}
2:  ldr   r12, =KNOP_KEUS
    str   r4, [r12]
1:  add   fp, sp, #0x14
    ldr   pc, =0x79381c
    .ltorg
@ 0xeeb15c: FUN_00eeb15c(knop): welke functie heeft de knop? Terwijl wij de Fn-weg voor de MACRO-toets laten lopen (KNOP_LOOPT), is dat onze keuze
    .global h_kn_functie
h_kn_functie:
    cmp   r0, #0
    bne   1f
    ldr   r12, =KNOP_LOOPT
    ldr   r3, [r12]
    cmp   r3, #0
    bne   2f
    ldr   r3, =0xe999dc              @ een menu dat met een knop geopend werd, gaat dicht: welke functie had die knop?
    cmp   lr, r3
    bne   1f
    ldr   r3, [r12, #4]              @ was het de onze?
    cmp   r3, #0
    beq   1f
2:    ldr   r12, =KNOP_KEUS
    mov   r0, #0xe
    ldr   r1, [r12]
    mov   r2, #1
    mov   r3, #0
    ldr   pc, =0x78a9ec              @ bewaarde code -> waarde, zoals het einde van FUN_00eeb15c
1:  push  {fp, lr}
    ldr   pc, =0xeeb160
@ 0xe29900: FUN_00e298e8 verwerkt een bericht op het opnamescherm; {r4, fp, lr} staat op de stapel
    .global h_kn_toets
h_kn_toets:
    sub   sp, sp, #12
    mov   r4, sp
    bic   sp, sp, #7
    mov   r0, r4
    bl    knop_toets
    mov   sp, r4
    ldr   r4, [sp], #12
    cmp   r0, #0
    movw  r3, #0xc040
    ldreq pc, =0xe29904
    ldr   pc, =0xe2ae18              @ mov r0, r4; pop {r4, fp, pc}
@ bl op 0xf20ff0 (lang indrukken, pijl omlaag: cursor een regel lager in FUNCTION (Fn) SETTING): voor de MACRO-toets nog een regel
    .global a_kn_regel
a_kn_regel:
    ldr   r12, =KNOP_OMHOOG
    ldr   r3, [r12]
    cmp   r3, #0
    ldreq pc, =0xf1dbdc
    mov   r3, #0
    str   r3, [r12]
    push  {r0-r2, lr}
    ldr   r12, =0xf1dbdc
    blx   r12
    pop   {r0-r2, lr}
    ldr   pc, =0xf1dbdc
@ bl op 0x143ef04 (titel van de lijst, tekst 0x97): bij onze lijst onze titel
    .global a_kn_titel
a_kn_titel:
    push  {r1, lr}
    ONZE_LIJST r3, 1f
    mov   r0, #0x95
1:  pop   {r1, lr}
    ldr   pc, =0x145d714
@ 0x148c454: tweede instructie van FUN_0148c450(tekstnummer, deel) = adres van een tekst (de eerste is van de verhoudingen); {r4, fp, lr} staat op de stapel
    .global h_kn_tekst
h_kn_tekst:
    cmp   r0, #0x95
    movwne r12, #0x621
    cmpne r0, r12
    movwne r12, #0x45c
    cmpne r0, r12
    movwne r12, #0x35d
    cmpne r0, r12
    beq   1f
    add   fp, sp, #8
    ldr   pc, =0x148c458
1:  mov   r4, sp
    bic   sp, sp, #7
    bl    knop_tekst
    mov   sp, r4
    pop   {r4, fp, pc}
@ 0x143dcbc: movgt r3, #0xe = laatste rij van de lijst; de onze heeft er een meer. Voorwaarden blijven zoals ze waren
    .global a_kn_laatste
a_kn_laatste:
    push  {r0, r12}
    mrs   r0, cpsr
    push  {r0}
    mov   r3, #0xe
    ONZE_LIJST r0, 1f
    mov   r3, #0xf
1:  pop   {r0}
    msr   cpsr_f, r0
    pop   {r0, r12}
    bx    lr
@ 0x143dce8: movt r3, #0x142 = tabel met de teksten van de rijen
    .global a_kn_rijen
a_kn_rijen:
    ldr   r3, =0x1429e74
    push  {r0, r12}
    ONZE_LIJST r0, 1f
    ldr   r3, =KNOP_RIJEN
1:  pop   {r0, r12}
    bx    lr
@ 0x147e350: movne r6, #0 = pictogram achter regel 3 en verder van FUNCTION (Fn) SETTING. r6 = plaats in de tabel 0x142a720; r0-r2 blijven
    .global a_kn_teken
a_kn_teken:
    push  {r0, r1, r2, lr}
    cmp   r2, #2
    movne r6, #0
    popne {r0, r1, r2, pc}
    bl    knop_teken
    mov   r6, r0
    pop   {r0, r1, r2, pc}
    .ltorg
