@ Ingangen vanuit de firmware. ARM-modus, geen VFP. De stapel van de firmware is niet altijd op 8 uitgelijnd: dat doen wij.
    .syntax unified
    .arm
    .section .text.hooks, "ax", %progbits
    .balign 4

@ kaartmotor, stage B (kern 0, voor blob1 start)
    .global a_vroeg
a_vroeg:
    push  {r0-r3, r4, r12, lr}
    mov   r4, sp
    bic   sp, sp, #7
    bl    vroeg
    mov   sp, r4
    pop   {r0-r3, r4, r12, pc}

@ in plaats van `blx r3` (0x9717b8): r3 = startfunctie van een module die net in het RAM staat
    .global a_module
a_module:
    push  {r0-r3, r4, lr}
    mov   r4, sp
    bic   sp, sp, #7
    mov   r0, r3
    bl    module_start
    mov   sp, r4
    pop   {r0-r3, r4, lr}
    bx    r3

@ in plaats van `bl 0x14267d8`: zelfde argumenten en uitkomst
    .global a_scherm
a_scherm:
    push  {r4, lr}
    mov   r4, sp
    bic   sp, sp, #7
    bl    gebeurtenis
    mov   sp, r4
    pop   {r4, pc}

@ haak op een instructie: eerst wij, dan de oude instructie, dan verder
    .macro HAAK naam, functie, oud, terug
    .global \naam
\naam:
    push  {r0-r3, r12, lr}
    mrs   r12, cpsr
    push  {r4, r12}
    mov   r4, sp
    bic   sp, sp, #7
    bl    \functie
    mov   sp, r4
    pop   {r4, r12}
    msr   cpsr_f, r12
    pop   {r0-r3, r12, lr}
    .word \oud
    ldr   pc, =\terug
    .ltorg
    .endm
    HAAK h_hud,  tekst_tekenen, 0xe30e3f50, 0x1467268
    HAAK h_half, tekst_tekenen, 0xe1a00007, 0x1437f60
