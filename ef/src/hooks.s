@ Ingangen vanuit de firmware (3.82). De meeste haken zitten op de tweede of derde instructie van een functie, omdat andere delen van de kaart
@ (recepten, verhoudingen) de eerste al gebruiken. r0-r3, r12 en lr blijven gelijk, behalve waar een uitkomst hoort.
    .syntax unified
    .arm
    .equ EERSTE, 0x16d                  @ IN_HALATION, het eerste nummer (gedeeld/plaatsen.rs; onze/keuring.py vergelijkt ze)
    .section .text.hooks, "ax", %progbits
    .balign 4

@ omgeleide bl op 0x108df78 naar FUN_0108040c(p, 0): stap 0x29 van een processlijst (verkleinen voor thumbnail en voorbeeld)
    .global h_stap29
h_stap29:
    ROEP  stap
    ldr   pc, =0x108040c
    .if AANTAL < 3
@ kopie8(naar, van, n woorden, veelvoud van 8): stukken van 32 bytes in een keer, voor geheugen zonder cache
    .global kopie8
kopie8:
    push  {r4-r10, lr}
1:  ldm   r1!, {r3-r10}
    subs  r2, r2, #8
    stm   r0!, {r3-r10}
    bne   1b
    pop   {r4-r10, pc}
    .endif

@ 0x78fb54: tweede instructie van de getter FUN_0078fb50(instelling, bank, standaard, slot); {r4, fp, lr} staat op de stapel
    .global h_getter
h_getter:
    sub   r12, r0, #(EERSTE & 0xff0)
    sub   r12, r12, #(EERSTE & 0xf)
    cmp   r12, #AANTAL
    blo   1f
    add   fp, sp, #8
    ldr   pc, =0x78fb58
1:  cmp   r2, #1
    moveq r0, #0
    popeq {r4, fp, pc}
    mov   r4, sp
    bic   sp, sp, #7
    bl    ef_lees
    mov   sp, r4
    pop   {r4, fp, pc}
@ 0x793814: setter (instelling, waarde, bank, slot). 1 = bewaard, zoals de eigen gevallen van de firmware
    .global h_setter
h_setter:
    sub   r12, r0, #(EERSTE & 0xff0)
    sub   r12, r12, #(EERSTE & 0xf)
    cmp   r12, #AANTAL
    blo   1f
    push  {r4, r5, r6, r7, fp, lr}
    ldr   pc, =0x793818
1:  push  {r4, lr}
    mov   r4, sp
    bic   sp, sp, #7
    bl    ef_zet
    mov   sp, r4
    mov   r0, #1
    pop   {r4, pc}
@ 0x146ef6c: tweede instructie van FUN_0146ef68(r0 = rij): plaats van de waarde in de lijst met teksten; fp staat op de stapel
    .global h_waarde
h_waarde:
    cmp   r0, #0x51
    cmpne r0, #0x52
    .if AANTAL > 2
    cmpne r0, #0x53
    .endif
    .if AANTAL > 3
    cmpne r0, #0x54
    cmpne r0, #0x55
    .endif
    .if AANTAL > 5
    cmpne r0, #0x56
    .endif
    beq   1f
    add   fp, sp, #0
    ldr   pc, =0x146ef70
1:  push  {r1-r3, r4, r12, lr}
    add   r0, r0, #(EERSTE - 0x51)      @ rij 0x51 = de eerste
    mov   r4, sp
    bic   sp, sp, #7
    bl    ef_lees
    mov   sp, r4
    pop   {r1-r3, r4, r12, lr}
    ldr   fp, [sp], #4
    bx    lr
@ 0x7838c0: derde instructie van FUN_007838b8(wat): de firmware bewaart of herstelt haar instellingen
    .global h_kopie
h_kopie:
    ROEP  ef_kopie
    mov   r4, r0
    ldr   pc, =0x7838c4
@ 0x965058: derde instructie van FUN_00965050: bestandstaak koppelt een kaart
    .global h_kaart
h_kaart:
    ROEP  ef_kaart
    sub   sp, sp, #0x28
    ldr   pc, =0x96505c
@ 0xe2e838: hoofdtaak 1, tussen twee berichten in (na de haken van recepten en verhoudingen); r0 = 0
    .global h_lus
h_lus:
    ROEP  ef_lus
    mov   r1, r0
    ldr   pc, =0xe2e83c

@ tekst van ons? Dan tekenen wij, anders gaat de functie gewoon verder. Eerste instructie (push) is al gedaan; r12 is vrij
    .macro IS_ONS
    push  {r0-r3, r4, lr}
    mov   r0, r12
    mov   r4, sp
    bic   sp, sp, #7
    bl    ef_van_ons
    mov   sp, r4
    cmp   r0, #0
    pop   {r0-r3, r4, lr}
    .endm
@ 0x1433484: FUN_01433480(kolom, rij, tekst, ..), {r4-r8, sl, fp, lr} staat op de stapel
    .global h_cel
h_cel:
    mov   r12, r2
    IS_ONS
    bne   1f
    add   fp, sp, #0x1c
    ldr   pc, =0x1433488
1:  mov   r12, #0
    mov   r4, r2
    mov   r2, r1
    mov   r3, r1
    mov   r1, r0
    mov   r0, r4
    mov   r4, sp
    bic   sp, sp, #7
    push  {r12, lr}
    bl    ef_teken
    mov   sp, r4
    pop   {r4, r5, r6, r7, r8, sl, fp, pc}
@ 0x1433608: FUN_01433604(kolom, rij, tekst), {fp, lr} staat op de stapel
    .global h_regel
h_regel:
    mov   r12, r2
    IS_ONS
    bne   1f
    add   fp, sp, #4
    ldr   pc, =0x143360c
1:  push  {r4, lr}
    mov   r12, #0
    mov   r4, r2
    mov   r2, r1
    mov   r3, r1
    mov   r1, r0
    mov   r0, r4
    mov   r4, sp
    bic   sp, sp, #7
    push  {r12, lr}
    bl    ef_teken
    mov   sp, r4
    pop   {r4, lr}
    pop   {fp, pc}
@ 0x1433250: FUN_0143324c(kolom, rechts, boven, onder, uitlijning, stand, tekst), {r4-r8, r9, sl, fp, lr} (36 bytes) staat op de stapel
    .global h_vak
h_vak:
    ldr   r12, [sp, #44]
    IS_ONS
    bne   1f
    add   fp, sp, #0x20
    ldr   pc, =0x1433254
1:  mov   r5, r0
    ldr   r12, [sp, #40]
    ldr   r0, [sp, #44]
    mov   r1, r5
    mov   r4, sp
    bic   sp, sp, #7
    push  {r12, lr}
    bl    ef_teken
    mov   sp, r4
    pop   {r4, r5, r6, r7, r8, r9, sl, fp, pc}
    .ltorg
