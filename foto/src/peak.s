@ Rekenlussen van de rode peaking (peak.rs). Een cel = 1 woord (Y0 Y1 Cb Cr) breed en 2 regels hoog; gekeken wordt naar de bovenste regel. Rode cellen staan als bits in een kaart
@ van 64 bytes per celrij (cel n = bit n), enkel van kern 1.
@
@ u32 pk_rij(r0 = eerste woord van de rij, r1 = buffer met de vorige celrij (eindigt op een veelvoud van 1024), r2 = drempel in alle vier de bytes, r3 = bits van deze rij)
@ Randmaat per beeldpunt = |Y - Y twee punten naar links| + |Y - Y twee regels hoger|; boven de drempel = rand. Per 8 cellen een LDM: dezelfde bus als een cacheregel.
@ Geeft het aantal rode cellen.
    .syntax unified
    .arm
    .section .text.peak, "ax", %progbits
    .balign 32
    .macro PAAR p, x, y
    pkhbt lr, \p, \x, lsl #16
    pkhbt \p, \x, \y, lsl #16
    uqsub8 \x, \p, lr
    uqsub8 lr, lr, \p
    orr   lr, lr, \x
    ldr   \x, [r1]
    str   \p, [r1], #4
    uqsub8 r3, \p, \x
    uqsub8 \x, \x, \p
    orr   \x, \x, r3
    uqadd8 \x, \x, lr
    uqsub8 \x, \x, r2
    .endm
    .macro BIT x, n
    lsls  r5, \x, #16
    orrne r3, r3, #1 << \n
    lsrs  r5, \x, #16
    orrne r3, r3, #2 << \n
    .endm
    .global pk_rij
pk_rij:
    push  {r4-r11, lr}
    mov   r4, #0
    mov   r5, r4
    mov   r6, r4
    mov   r7, r4
    mov   r12, r3
    stmia r12!, {r4-r7}
    stmia r12!, {r4-r7}
    stmia r12!, {r4-r7}
    stmia r12!, {r4-r7}
    add   r5, r1, #16                   @ byte van een groep = r3 + (r1 na de groep - begin - 16) / 16
    sub   r3, r3, r5, lsr #4
    push  {r3, r4}                      @ [sp] plaats van de bits, [sp+4] aantal
    ldr   r12, [r0]
1:  ldmia r0!, {r4-r11}
    PAAR  r12, r4, r5
    PAAR  r5, r6, r7
    PAAR  r7, r8, r9
    PAAR  r9, r10, r11
    orr   lr, r4, r6
    orr   r3, r8, r10
    orrs  lr, lr, r3
    bne   3f
2:  mov   r12, r11
    lsls  r3, r1, #22
    bne   1b
    pop   {r3, r4}
    mov   r0, r4
    pop   {r4-r11, pc}
3:  mov   r3, #0
    BIT   r4, 0
    BIT   r6, 2
    BIT   r8, 4
    BIT   r10, 6
    ldr   r5, [sp]
    strb  r3, [r5, r1, lsr #4]
    ldr   r7, [sp, #4]
4:  sub   r9, r3, #1                    @ bits tellen
    add   r7, r7, #1
    ands  r3, r3, r9
    bne   4b
    str   r7, [sp, #4]
    b     2b

@ void pk_stempel(r0 = beeld, r1 = bits, r2 = bytes per regel, r3 = celrijen, [sp] = woorden bits per rij): de rode cellen in het beeld zetten, twee regels hoog
    .global pk_stempel
pk_stempel:
    push  {r4-r11, lr}
    ldr   r4, =0xff554c4c               @ rood: Y 76 76, Cb 85, Cr 255
    mov   r12, #0x80000000
1:  add   r6, r0, #124
    mov   r7, r1
    ldr   r8, [sp, #36]
2:  ldr   r9, [r7], #4
    cmp   r9, #0
    bne   5f
3:  add   r6, r6, #128
    subs  r8, r8, #1
    bne   2b
    add   r0, r0, r2, lsl #1
    add   r1, r1, #64
    subs  r3, r3, #1
    bne   1b
    pop   {r4-r11, pc}
5:  clz   r10, r9
    bic   r9, r9, r12, lsr r10
    sub   r11, r6, r10, lsl #2
    str   r4, [r11]
    str   r4, [r11, r2]
    cmp   r9, #0
    bne   5b
    b     3b
    .ltorg
