//! Ingangen vanuit de camera. KNOP_OUD[n]: waar haak n vroeger heen ging (module.py vult dat in), zodat elke andere module daarna gewoon aan de beurt komt.
core::arch::global_asm!(r#"
    .syntax unified
    .arm
    .section .haken, "ax", %progbits
    .balign 4
    .macro ROEP f
    mov   r4, sp
    bic   sp, sp, #7
    bl    \f
    mov   sp, r4
    .endm
    .macro VERDER n
    ldr   r12, =KNOP_OUD + 4 * \n
    ldr   pc, [r12]
    .endm
    .global KNOP_OUD
KNOP_OUD: .fill 10, 4, 0
@ 0 0xe29900: een bericht op het opnamescherm; {{r4, fp, lr}} staat op de stapel
    .global h_toets
h_toets:
    sub   sp, sp, #12
    mov   r4, sp
    bic   sp, sp, #7
    mov   r0, r4
    bl    knop_toets
    mov   sp, r4
    ldr   r4, [sp], #12
    cmp   r0, #0
    ldrne pc, =0xe2ae18              @ mov r0, r4; pop {{r4, fp, pc}}
    VERDER 0
@ 1 0xeeb15c: welke functie heeft een knop?
    .global h_functie
h_functie:
    push  {{r0-r4, lr}}
    mov   r1, lr
    ROEP  knop_functie
    cmn   r0, #1
    addne sp, sp, #16
    popne {{r4, pc}}
    pop   {{r0-r4, lr}}
    VERDER 1
@ 2 0xf20ff0 (bl): cursor een regel lager
    .global h_regel
h_regel:
    push  {{r0-r5, r6, lr}}
    ROEP  knop_regels
    movs  r5, r0
    beq   2f
1:  ldr   r0, [sp]
    ldr   r1, [sp, #4]
    ldr   r2, [sp, #8]
    ldr   r12, =0xf1dbdc
    blx   r12
    subs  r5, r5, #1
    bne   1b
    pop   {{r0-r5, r6, pc}}
2:  pop   {{r0-r5, r6, lr}}
    VERDER 2
@ 3 0x793814: een instelling krijgt een waarde
    .global h_zet
h_zet:
    cmp   r0, #0xe
    bne   1f
    push  {{r0-r4, lr}}
    ROEP  knop_zet
    cmp   r0, #0
    addne sp, sp, #16
    popne {{r4, pc}}
    pop   {{r0-r4, lr}}
1:  VERDER 3
@ 4 0x78fb50: een instelling wordt gelezen
    .global h_lees
h_lees:
    cmp   r0, #0xe
    bne   1f
    push  {{r0-r4, lr}}
    ROEP  knop_lees
    cmn   r0, #1
    addne sp, sp, #16
    popne {{r4, pc}}
    pop   {{r0-r4, lr}}
1:  VERDER 4
@ 5 0xf1e248: waar komt de cursor?
    .global h_cursor
h_cursor:
    cmp   r2, #0xe
    bne   1f
    push  {{r0-r4, lr}}
    mov   r0, r2
    mov   r1, r3
    ROEP  knop_cursor
    cmn   r0, #1
    addne sp, sp, #16
    popne {{r4, pc}}
    pop   {{r0-r4, lr}}
1:  VERDER 5
@ 6 0x143dcbc (blgt): r3 = laatste rij op dit blad, r4 = eerste; enkel r3 wijzigt, de voorwaarde blijft staan
    .global h_laatste
h_laatste:
    push  {{r0, r1, r2, r4, r12, lr}}
    mrs   r1, cpsr
    push  {{r1, r2}}
    mov   r0, r4
    ROEP  knop_laatste
    mov   r3, r0
    cmp   r3, #0
    pop   {{r1, r2}}
    beq   1f
    msr   cpsr_f, r1
    pop   {{r0, r1, r2, r4, r12, pc}}
1:  msr   cpsr_f, r1
    pop   {{r0, r1, r2, r4, r12, lr}}
    VERDER 6
@ 7 0x143dce8 (bl): r3 = tabel met de teksten van de rijen; de andere registers blijven
    .global h_rijen
h_rijen:
    push  {{r0, r1, r2, r4, r12, lr}}
    ROEP  knop_rijen
    movs  r3, r0
    popne {{r0, r1, r2, r4, r12, pc}}
    pop   {{r0, r1, r2, r4, r12, lr}}
    VERDER 7
@ 8 0x148c450: adres van een tekst(nummer, deel)
    .global h_tekst
h_tekst:
    cmp   r0, #0x97
    bne   1f
    push  {{r0-r4, lr}}
    ROEP  knop_titel
    cmp   r0, #0
    addne sp, sp, #16
    popne {{r4, pc}}
    pop   {{r0-r4, lr}}
1:  VERDER 8
@ 0x1574b40 in wild-menu, voet.rs knoppen(): str r0, [sp, #8]; r0 = tekst rechts, r1 = 0, r8 = schermrij
    .global h_icoon
h_icoon:
    push  {{r1-r4, r12, lr}}
    mov   r1, r8
    ROEP  knop_icoon
    pop   {{r1-r4, r12, lr}}
    str   r0, [sp, #8]
    bx    lr
    .ltorg
"#);
