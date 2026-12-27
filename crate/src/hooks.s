@ Ingangen vanuit de firmware. Elke haak is een sprong op de eerste instructie van een firmwarefunctie (h_*) of een omgeleide bl (a_*).
    .syntax unified
    .arm
    .section .text.hooks, "ax", %progbits
    .balign 4

@ haak met Frame*: geeft de functie 0 terug, dan loopt de firmware gewoon door; anders gaat r0 uit het Frame terug naar de aanroeper
    .macro HAAK naam, functie, oud, terug
    .global \naam
\naam:
    push  {r0-r3, r12, lr}
    mrs   r12, cpsr
    push  {r4, r12}
    mov   r4, sp
    bic   sp, sp, #7
    mov   r0, r4
    bl    \functie
    cmp   r0, #0
    mov   sp, r4
    popne {r4, r12}
    popne {r0-r3, r12, lr}
    bxne  lr
    pop   {r4, r12}
    msr   cpsr_f, r12
    pop   {r0-r3, r12, lr}
    .word \oud
    ldr   pc, =\terug
    .ltorg
    .endm

@ omgeleide aanroep: zelfde argumenten, stapel uitgelijnd
    .macro AANROEP naam, functie
    .global \naam
\naam:
    push  {r4, lr}
    mov   r4, sp
    bic   sp, sp, #7
    bl    \functie
    mov   sp, r4
    pop   {r4, pc}
    .endm

    HAAK h_shift_lezen,   shift_lezen,     0xe92d4800, 0x79e25c
    HAAK h_shift_r,       shift_r_bewaren, 0xe92d4800, 0x79e158
    HAAK h_shift_b,       shift_b_bewaren, 0xe92d4800, 0x79e054
    HAAK h_kaart,         kaart_gekoppeld, 0xe92d4ff0, 0x965054
    HAAK h_kopie,         stand_kopie,     0xe92d4810, 0x7838bc
    HAAK h_cursor,        cursor_bepalen,  0xe92d48f0, 0xf1e24c
    HAAK h_stap,          cursor_stap,     0xe92d48f0, 0xf0ee3c
    HAAK h_lijst,         lijst_tekenen,   0xe92d4df0, 0x14812b0
    AANROEP a_laden, recept_laden
    AANROEP a_lus,   hoofdlus

@ getter 0x78fb50(instelling, bank, standaard, slot): enkel het schijnslot van een recept is van ons
    .global h_getter
h_getter:
    lsr   r12, r3, #16
    cmp   r12, #0x5200
    beq   1f
2:  push  {r4, fp, lr}
    ldr   pc, =0x78fb54
1:  push  {r0-r3, r4, lr}
    mov   r4, sp
    bic   sp, sp, #7
    bl    slot_lezen
    mov   sp, r4
    cmn   r0, #1
    addne sp, sp, #16
    popne {r4, pc}
    pop   {r0-r3, r4, lr}
    mov   r3, #7
    b     2b
    .ltorg

@ tekst in een vak (0x143324c: [sp,#8] = tekst) en tekst op een cel (0x1433480: r2 = tekst). Is het een titel van ons, dan tekenen wij;
@ anders verder naar de volgende (het adres staat in VERDER_VAK / VERDER_CEL, ingevuld door onze/recepten.py)
    .macro TEKST naam, functie, verder
    .global \naam
\naam:
    push  {r0-r3, r12, lr}
    push  {r4, r5}
    mov   r4, sp
    bic   sp, sp, #7
    mov   r0, r4
    bl    \functie
    cmp   r0, #0
    mov   sp, r4
    pop   {r4, r5}
    pop   {r0-r3, r12, lr}
    bxne  lr
    ldr   r12, =\verder
    ldr   r12, [r12]
    bx    r12
    .ltorg
    .endm
    TEKST h_vak, vak_tekst, VERDER_VAK
    TEKST h_cel, cel_tekst, VERDER_CEL
@ filmnaam in de lijst van FILM SIMULATION BKT (bracket.py leidt twee `bl 0x1433604` hierheen): CLASSIC CHROME tekenen wij, de rest de firmware
    TEKST h_naam, cel_tekst, VERDER_NAAM
    .balign 4
@ standaardvervolg van h_cel: de gewone functie
    .global cel_gewoon
cel_gewoon:
    push  {r4, r5, r6, r7, r8, sl, fp, lr}
    ldr   pc, =0x1433484
@ waarde-index op een menupagina (0x146ef68, r0 = rijnummer): onze rij heeft altijd waarde 0 (= de naam van het gekozen recept)
    .global h_waarde
h_waarde:
    cmp   r0, #0x50
    moveq r0, #0
    bxeq  lr
    str   fp, [sp, #-4]!
    ldr   pc, =0x146ef6c
    .ltorg
