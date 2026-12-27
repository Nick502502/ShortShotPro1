@ Ingangen vanuit de firmware. ARM-modus, geen VFP. De stapel van de firmware is niet altijd op 8 uitgelijnd: dat doen wij.
    .syntax unified
    .arm
    .section .text.hooks, "ax", %progbits
    .balign 4

@ kaartmotor, stage B (kern 0, voor blob1 start): patroon schrijven en blob1 aanpassen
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

@ in plaats van `bl 0x854e48` (0x972520): blob2 staat in het RAM en gaat nu lopen
    .global a_blob2
a_blob2:
    push  {r0-r3, r4, lr}
    mov   r4, sp
    bic   sp, sp, #7
    bl    blob2_start
    mov   sp, r4
    pop   {r0-r3, r4, lr}
    ldr   pc, =0x854e48
    .ltorg

@ omgeleide aanroep: zelfde argumenten en uitkomst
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
    AANROEP a_scherm,  gebeurtenis
    AANROEP a_hoofd,   hoofdlus
    AANROEP a_bestand, bestandstaak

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
    HAAK h_half, half_ingedrukt, 0xe1a00007, 0x1437f60

@ rusttaak van beide kernen (0x854e18: wfi in een lus; heeft geen registers nodig, laagste voorrang, stapel van 1 KB).
@ Kern 0 (taak 0x52): een stuk van de meting. Elke andere taak en elke onderbreking gaat voor, dus de camera merkt er niets van.
@ Kern 1 (taak 0x53): als erom gevraagd is de hele datacache wegschrijven, met dezelfde set/way-lus als de firmware zelf (0xd2bfc, bewerking 2 = DCCSW).
    .global a_rust
a_rust:
    mrc   p14, 0, r0, c2, c0, 0           @ kernnummer, zoals 0xd2c88: 0x4003 = kern 0
    movw  r1, #0x4003
    cmp   r0, r1
    beq   8f
    ldr   r12, =SPOEL + 0x40000000        @ buiten de cache om: [vraag, antwoord, aantal]
    ldr   r11, [r12]
    ldr   r10, [r12, #4]
    cmp   r11, r10
    beq   9f
    mov   r0, #0
    mcr   p15, 2, r0, c0, c0, 0           @ niveau 1, data
    isb
    mrc   p15, 1, r1, c0, c0, 0
    and   r2, r1, #7
    add   r2, r2, #4                      @ log2 van de regellengte
    ubfx  r4, r1, #3, #10                 @ wegen - 1
    ubfx  r7, r1, #13, #15                @ sets - 1
    clz   r5, r4
1:  mov   r9, r4
2:  lsl   r3, r9, r5
    orr   r3, r3, r7, lsl r2
    mcr   p15, 0, r3, c7, c10, 2
    subs  r9, r9, #1
    bge   2b
    subs  r7, r7, #1
    bge   1b
    dsb
    str   r11, [r12, #4]
    ldr   r0, [r12, #8]
    add   r0, r0, #1
    str   r0, [r12, #8]
    dsb
9:  ldr   pc, =0x854e20
8:  mov   r4, sp
    bic   sp, sp, #7
    bl    rust_kern0
    mov   sp, r4
    b     9b
    .ltorg
