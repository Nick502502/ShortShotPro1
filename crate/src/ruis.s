@ NOISE REDUCTION Off: ingangen vanuit de firmware (src/ruis.rs, onze/ruisuit.py)
    .section .text.hooks, "ax", %progbits
    .balign 4
@ 0xf22e08, derde instructie van FUN_00f22e00(instelling, waarde) = een keuze toepassen (ook bij het bladeren): Off wordt -2 met onze vlag; elke andere keuze zet de vlag uit
    .global h_ru_kies
h_ru_kies:
    mov   r5, r0
    cmp   r0, #0x39
    bne   1f
    subs  r2, r1, #5
    movne r2, #0
    moveq r2, #1
    moveq r1, #0
    ldr   r3, =RUIS_UIT
    str   r2, [r3]
1:  ldr   pc, =0xf22e0c
@ 0x146f5cc: ldrb r0, [r2, r3] = plaats van de waarde van NOISE REDUCTION in de teksttabel (opnamemenu en Q); r3 = stand 0 tot 4. De functie bewaart lr niet
    .global h_ru_rij
h_ru_rij:
    ldrb  r0, [r2, r3]
    cmp   r3, #0
    ldreq r2, =RUIS_UIT
    ldreq r2, [r2]
    cmpeq r2, #1
    moveq r0, #5
    ldr   pc, =0x146fa04
@ movw r3, #0x158c op twee plaatsen: de camera leest de stand van foto r4; alle andere registers en de vlaggen blijven
    .macro RU_FOTO naam, soort:vararg
    .global \naam
\naam:
    push  {r0-r2, r4, r12, lr}
    mrs   r3, cpsr
    push  {r3}
    mov   r0, r4
    \soort
    mov   r4, sp
    bic   sp, sp, #7
    bl    ruis_foto
    mov   sp, r4
    pop   {r3}
    msr   cpsr_f, r3
    pop   {r0-r2, r4, r12, lr}
    movw  r3, #0x158c
    bx    lr
    .endm
    RU_FOTO a_ru_foto,  and r1, r8, #0x10          @ r8 = welke blokken deze stap vult
    RU_FOTO a_ru_foto2, mov r1, #1
@ bl 0x10166f8 op 0x108d138: voor elke stap van een processlijst; r0 = foto, r6 = parameterblok (+4 = lijst), r5 + 4 x r8 = plaats van het stapnummer
    .global a_ru_stap
a_ru_stap:
    ldr   r1, [r6, #4]
    cmp   r1, #0x2a
    ldreq r1, [r5, r8, lsl #2]
    cmpeq r1, #0x48
    ldrne pc, =0x10166f8
    push  {r0, r4, r12, lr}
    mov   r4, sp
    bic   sp, sp, #7
    bl    ruis_begin
    mov   sp, r4
    pop   {r0, r4, r12, lr}
    ldr   pc, =0x10166f8
    AANROEP a_ru_blok, ruis_blok
    .ltorg
