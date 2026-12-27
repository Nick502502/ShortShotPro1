@ Ingangen van het receptenblad (blad.rs). HAAK staat in hooks.s.
@ De functies van het blad staan in STIJL.BIN. Zolang dat bestand niet gelezen en goedgekeurd is (blad::VER), doet een haak niets.
    .section .text.hooks, "ax", %progbits
    .balign 4
    .macro POORT functie
p_\functie:
    ldr   r12, =BLAD_VER
    ldrb  r12, [r12]
    cmp   r12, #0
    ldrne pc, =\functie
    mov   r0, #0
    bx    lr
    .endm
    POORT blad_zet
    POORT blad_nu
    POORT blad_af
    POORT blad_anders
    POORT blad_rechts
    POORT blad_links
    POORT blad_waarde
    .ltorg
    .macro BLAD naam, functie, oud, terug
    HAAK \naam, p_\functie, \oud, \terug
    .endm
    BLAD h_blad_zet,     blad_zet,        0xe92d49f0, 0x79c34c
    BLAD h_blad_nu,      blad_nu,         0xe92d4830, 0x79c0d0
    BLAD h_blad_af,      blad_af,         0xe92d4810, 0x79e894
    BLAD h_blad_anders,  blad_anders,     0xe92d4ff0, 0xf115a8
    BLAD h_blad_rechts,  blad_rechts,     0xe92d4810, 0xe8b9f4
    BLAD h_blad_links,   blad_links,      0xe92d4810, 0xe8be64
    BLAD h_blad_waarde,  blad_waarde,     0xe52db004, 0x147003c

@ op de plaats van `cmp r2, #0x92` in de afhandeling van rechts (0xe8cbf8) en OK (0xe8d9e8): Z = er hangt een blad onder deze regel
    .macro VERGELIJK naam, ok
    .global \naam
\naam:
    push  {r0-r3, r4, r12, lr}
    mov   r4, sp
    bic   sp, sp, #7
    mov   r0, r2
    mov   r1, #\ok
    bl    blad_open
    mov   sp, r4
    cmp   r0, #1
    pop   {r0-r3, r4, r12, pc}
    .endm
    VERGELIJK v_rechts, 0
    VERGELIJK v_ok, 1

@ bij het laden van module 0x41: alle registers blijven zoals ze waren
    .global i_blad
i_blad:
    push  {r0-r3, r4, r12, lr}
    mov   r4, sp
    bic   sp, sp, #7
    bl    blad_begin
    mov   sp, r4
    pop   {r0-r3, r4, r12, pc}

@ delen voor de compiler (klein in plaats van snel; geen deelopdrachten van de processor)
    .global __aeabi_uidiv, __aeabi_uidivmod, __aeabi_idiv
__aeabi_idiv:
    eor   r12, r0, r1
    cmp   r0, #0
    rsblt r0, r0, #0
    cmp   r1, #0
    rsblt r1, r1, #0
    push  {r12, lr}
    bl    __aeabi_uidiv
    pop   {r12, lr}
    cmp   r12, #0
    rsblt r0, r0, #0
    bx    lr
__aeabi_uidiv:
__aeabi_uidivmod:
    push  {r4, lr}
    mov   r2, #0
    mov   r3, #0
    mov   r4, #32
1:  adds  r0, r0, r0
    adc   r3, r3, r3
    cmp   r3, r1
    subhs r3, r3, r1
    adc   r2, r2, r2
    subs  r4, r4, #1
    bne   1b
    mov   r0, r2
    mov   r1, r3
    pop   {r4, pc}

@ kopieren en wissen voor de compiler
    .global __aeabi_memcpy, __aeabi_memcpy4, __aeabi_memcpy8, __aeabi_memclr, __aeabi_memclr4, __aeabi_memclr8
__aeabi_memcpy:
__aeabi_memcpy4:
__aeabi_memcpy8:
1:  subs  r2, r2, #1
    bxlo  lr
    ldrb  r3, [r1], #1
    strb  r3, [r0], #1
    b     1b
__aeabi_memclr:
__aeabi_memclr4:
__aeabi_memclr8:
    mov   r2, #0
1:  subs  r1, r1, #1
    bxlo  lr
    strb  r2, [r0], #1
    b     1b
