@ Rekenlussen van de rode peaking (peak.rs). Een cel = 1 woord (Y0 Y1 Cb Cr) breed en 2 regels hoog; gekeken wordt naar de bovenste regel. Rode cellen staan als bits in een kaart
@ van 64 bytes per celrij (cel n = bit n), enkel van kern 1.
@
@ u32 pk_rij(r0 = eerste woord van de rij, r1 = buffer met de vorige celrij (eindigt op een veelvoud van 1024), r2 = drempel in alle vier de bytes, r3 = bits van deze rij)
@ Randmaat per beeldpunt = |Y - Y twee punten naar links| + |Y - Y twee regels hoger|; boven de drempel = rand. Per 8 cellen een LDM: dezelfde bus als een cacheregel.
@ In de buffer staan de vier paren van een groep als 1, 2, 3, 0 (de volgorde van de registers), zodat ze met een STM weg kunnen. Geeft het aantal rode cellen.
    .syntax unified
    .arm
    .section .text.peak, "ax", %progbits
    .balign 32
    .macro LINKS p, x, y                @ p = laatste woord links; daarna p = vier Y's, x = verschil met links
    pkhbt lr, \p, \x, lsl #16
    pkhbt \p, \x, \y, lsl #16
    uqsub8 \x, \p, lr
    uqsub8 lr, lr, \p
    orr   \x, \x, lr
    .endm
    .macro BOVEN p, x, oud              @ een van de twee verschillen is altijd nul
    uqsub8 lr, \p, \oud
    uqsub8 \oud, \oud, \p
    uqadd8 \x, \x, lr
    uqadd8 \x, \x, \oud
    .endm
    .macro BIT x, n
    lsls  r5, \x, #16
    orrne r3, r3, #1 << \n
    lsrs  r5, \x, #16
    orrne r3, r3, #2 << \n
    .endm
    .macro GROEP p, y7           @ p = laatste woord links van de groep, y7 = register van het laatste woord (wordt p van de volgende)
    LINKS \p, r4, r5
    LINKS r5, r6, r7
    LINKS r7, r8, r9
    LINKS r9, r10, \y7
    ldrd  r2, r3, [r1]
    BOVEN r5, r6, r2
    BOVEN r7, r8, r3
    ldrd  r2, r3, [r1, #8]
    stmia r1!, {r5, r7, r9, \p}
    BOVEN r9, r10, r2
    BOVEN \p, r4, r3
    ldr   r2, [sp, #8]
    uqsub8 r4, r4, r2
    uqsub8 r6, r6, r2
    uqsub8 r8, r8, r2
    uqsub8 r10, r10, r2
    orr   lr, r4, r6
    orr   r3, r8, r10
    orrs  lr, lr, r3
    beq   9f
    mov   r3, #0
    BIT   r4, 0
    BIT   r6, 2
    BIT   r8, 4
    BIT   r10, 6
    ldrd  r4, r5, [sp]
    strb  r3, [r4, r1, lsr #4]
8:  sub   r9, r3, #1                    @ bits tellen
    add   r5, r5, #1
    ands  r3, r3, r9
    bne   8b
    str   r5, [sp, #4]
9:  lsls  r3, r1, #22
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
    mov   r5, r2
    add   r12, r1, #16                  @ byte van een groep = r3 + (r1 na de groep - begin - 16) / 16
    sub   r3, r3, r12, lsr #4
    push  {r3, r4, r5, lr}              @ [sp] plaats van de bits, [sp+4] aantal, [sp+8] drempel
    ldr   r12, [r0]
1:  ldmia r0!, {r4-r11}
    GROEP r12, r11
    beq   2f
    ldmia r0!, {r4-r10, r12}
    GROEP r11, r12
    bne   1b
2:  ldr   r0, [sp, #4]
    add   sp, sp, #16
    pop   {r4-r11, pc}

@ void pk_vul(r0 = eerste woord van de rij, r1 = buffer): enkel de buffer van pk_rij vullen met deze rij
    .global pk_vul
pk_vul:
    push  {r4-r10, lr}
1:  ldmia r0!, {r3-r10}
    pkhbt r12, r3, r4, lsl #16
    pkhbt r5, r5, r6, lsl #16
    pkhbt r7, r7, r8, lsl #16
    pkhbt r9, r9, r10, lsl #16
    stmia r1!, {r5, r7, r9, r12}
    lsls  r3, r1, #22
    bne   1b
    pop   {r4-r10, pc}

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
