@ Korrel met de hand geschreven (OP-D2, schakelaar SNEL_KORREL): precies dezelfde uitkomst als ruisrij() en korrel_stuk() in kern.rs, minder opdrachten.
    .syntax unified
    .arm
    .section .text.korrel, "ax", %progbits
    .balign 4
@ ruis_snel(rij, n woorden (veelvoud van 4), toestand): r2 = xorshift-toestand voor woord 0, r3 = de toestand ervoor
    .global ruis_snel
ruis_snel:
    push  {r4-r10, lr}
    mov   r12, r3, lsr #24
    .macro een nu, na, uit
    eor   \na, \nu, \nu, lsl #13
    eor   \na, \na, \na, lsr #17
    eor   \na, \na, \na, lsl #5
    orr   \uit, r12, \nu, lsl #8
    mov   lr, \nu, lsr #8
    orr   lr, lr, \na, lsl #24
    mov   r12, \nu, lsr #24
    shadd8 \uit, \uit, lr
    shadd8 \uit, \uit, \nu
    .endm
1:  een   r2, r3, r4
    een   r3, r2, r5
    een   r2, r3, r6
    een   r3, r2, r7
    subs  r1, r1, #4
    stm   r0!, {r4-r7}
    bne   1b
    pop   {r4-r10, pc}
@ korrel_snel(beeldwoorden, {ruisrij y-1, y, y+1}, tabel sterkte, n woorden (veelvoud van 8, > 0))
    .global korrel_snel
korrel_snel:
    push  {r4-r11, lr}
    add   r3, r0, r3, lsl #2
    push  {r3}
    ldm   r1, {r1, r3, r12}                 @ r1 = y-1, r3 = y, r12 = y+1
    mov   r4, r2
    ldr   r5, =0xffff0000
    ldr   r6, =0x00800080
    mov   r7, #0xff00
    ldr   r8, =0x01010101
    mov   r2, r12
    @ k (r12) = kleinste van de twee sterktes; x (lr) = twee ruiswaarden met teken; beide helderheden + (x * k + 0x80 >> 8)
    .macro vier
    ldr   r11, [r1], #4
    ldr   r12, [r2], #4
    ldr   lr, [r3], #4
    shadd8 r11, r11, r12
    ldm   r0, {r9, r10}
    shadd8 r11, r11, lr
    uxtb  r12, r9
    ubfx  lr, r9, #8, #8
    ldrb  r12, [r4, r12]
    ldrb  lr, [r4, lr]
    qadd8 r11, r11, r8                      @ + 1: heft het afronden naar beneden op
    cmp   r12, lr
    movhs r12, lr
    mov   lr, r11, lsl #16
    and   lr, r5, lr, asr #8
    sxtab lr, lr, r11
    mla   lr, lr, r12, r6
    and   r12, r7, lr, lsr #16
    uxtab r12, r12, lr, ror #8
    uadd8 r9, r9, r12
    uxtb  r12, r10
    ubfx  lr, r10, #8, #8
    ldrb  r12, [r4, r12]
    ldrb  lr, [r4, lr]
    cmp   r12, lr
    movhs r12, lr
    and   lr, r5, r11, asr #8
    sxtab lr, lr, r11, ror #16
    mla   lr, lr, r12, r6
    and   r12, r7, lr, lsr #16
    uxtab r12, r12, lr, ror #8
    uadd8 r10, r10, r12
    stm   r0!, {r9, r10}
    .endm
1:  vier
    vier
    vier
    vier
    ldr   r12, [sp]
    cmp   r0, r12
    blo   1b
    add   sp, sp, #4
    pop   {r4-r11, pc}
    .ltorg

@ ---- Halation (4.6): zelfde uitkomst als masker(), de lijn in halo_rij() en licht() in kern.rs
@ masker_snel(rij in het beeld, acc, n woorden (veelvoud van 8)): licht boven de drempel (230) per 4 woorden optellen. Leest rechtstreeks uit het beeld, 32 bytes per keer.
@ Per byte blijft hoogstens 25 over, dus vier woorden passen in een byte
    .global masker_snel
masker_snel:
    push  {r4-r11, lr}
    ldr   r3, =0xffffe6e6
1:  ldm   r0!, {r4-r11}
    uqsub8 r4, r4, r3
    uqsub8 r5, r5, r3
    uqsub8 r6, r6, r3
    uqsub8 r7, r7, r3
    uqsub8 r8, r8, r3
    uqsub8 r9, r9, r3
    uqsub8 r10, r10, r3
    uqsub8 r11, r11, r3
    uadd8 r4, r4, r5
    uadd8 r6, r6, r7
    uadd8 r8, r8, r9
    uadd8 r10, r10, r11
    uadd8 r4, r4, r6
    uadd8 r8, r8, r10
    mov   r5, #0
    ldm   r1, {r12, lr}
    usada8 r12, r4, r5, r12
    usada8 lr, r8, r5, lr
    stm   r1!, {r12, lr}
    subs  r2, r2, #8
    bne   1b
    pop   {r4-r11, pc}
@ lijn_snel(naar, vab, n cellen (even, minstens 8), mf): twee celrijen mengen, laag * (16 - f) + hoog * f, gedeeld door 16
    .global lijn_snel
lijn_snel:
    push  {r4-r11, lr}
    .macro MENG4 a, b, c, d
    smuad \a, \a, r3
    smuad \b, \b, r3
    smuad \c, \c, r3
    smuad \d, \d, r3
    lsr   \a, \a, #4
    lsr   \b, \b, #4
    lsr   \c, \c, #4
    lsr   \d, \d, #4
    .endm
    subs  r2, r2, #8
1:  ldm   r1!, {r4-r11}
    MENG4 r4, r5, r6, r7
    MENG4 r8, r9, r10, r11
    stm   r0!, {r4-r11}
    subs  r2, r2, #8
    bhs   1b
    adds  r2, r2, #8
    beq   3f
2:  ldm   r1!, {r4, r5}
    smuad r4, r4, r3
    smuad r5, r5, r3
    lsr   r4, r4, #4
    lsr   r5, r5, #4
    stm   r0!, {r4, r5}
    subs  r2, r2, #2
    bne   2b
3:  pop   {r4-r11, pc}
@ licht_snel(cellen, n) -> alles samen met OR, in groepen van 6 (een heel stuk telt 18 cellen); een paar cellen te veel kan geen kwaad: halo_stuk kijkt per vak opnieuw
    .global licht_snel
licht_snel:
    push  {r4-r7, lr}
    mov   r2, #0
1:  ldm   r0!, {r3-r7, r12}
    orr   r2, r2, r3
    orr   r2, r2, r4
    orr   r2, r2, r5
    orr   r2, r2, r6
    orr   r2, r2, r7
    orr   r2, r2, r12
    subs  r1, r1, #6
    bgt   1b
    mov   r0, r2
    pop   {r4-r7, pc}
    .ltorg
@ vaag_snel(plat, uit, n cellen (even), KPAAR): horizontaal vervagen, 19 gewichten per cel, twee per SMLAD. plat[10] = cel 0, aan elke kant 10 cellen rand. Een even cel begint op een
@ oneven plaats: dan schuift de rij gewichten een plaats op (eerste 10 woorden van KPAAR), de oneven cel neemt de volgende 10
    .macro TIEN eerst
    ldm   r0!, {r4-r8}
    ldm   r3!, {r9-r12, lr}
    \eerst
    smlad r2, r5, r10, r2
    smlad r2, r6, r11, r2
    smlad r2, r7, r12, r2
    smlad r2, r8, lr, r2
    ldm   r0!, {r4-r8}
    ldm   r3!, {r9-r12, lr}
    smlad r2, r4, r9, r2
    smlad r2, r5, r10, r2
    smlad r2, r6, r11, r2
    smlad r2, r7, r12, r2
    smlad r2, r8, lr, r2
    lsr   r2, r2, #15
    strh  r2, [r1], #2
    .endm
    .global vaag_snel
vaag_snel:
    push  {r2, r4-r11, lr}
1:  TIEN  "smuad r2, r4, r9"
    sub   r0, r0, #36
    TIEN  "smuad r2, r4, r9"
    sub   r0, r0, #40
    sub   r3, r3, #80
    ldr   r2, [sp]
    subs  r2, r2, #2
    str   r2, [sp]
    bne   1b
    pop   {r2, r4-r11, pc}
@ hoog_snel(paren, einde van paren, vab, n bytes per rij (veelvoud van 4)): verticaal vervagen, twee cellen en twee rijen per keer. paren = {rij, andere rij, gewicht | ander gewicht << 16}
@ Schuift de vorige celrij naar het lage halve woord van vab, geeft alles samen met OR
    .global hoog_snel
hoog_snel:
    push  {r4-r11, lr}
    mov   r4, #0                        @ plaats in de rij
    mov   r6, #0
1:  mov   r5, r0
    mov   r10, #0
    mov   r11, #0
2:  ldm   r5!, {r7, r8, r9}
    ldr   r12, [r7, r4]
    ldr   lr, [r8, r4]
    pkhbt r7, r12, lr, lsl #16
    pkhtb r8, lr, r12, asr #16
    smlad r10, r7, r9, r10
    smlad r11, r8, r9, r11
    cmp   r5, r1
    bne   2b
    lsr   r10, r10, #15
    lsr   r11, r11, #15
    orr   r6, r6, r10
    orr   r6, r6, r11
    ldm   r2, {r7, r8}
    lsr   r7, r7, #16
    lsr   r8, r8, #16
    orr   r7, r7, r10, lsl #16
    orr   r8, r8, r11, lsl #16
    stm   r2!, {r7, r8}
    add   r4, r4, #4
    cmp   r4, r3
    bne   1b
    mov   r0, r6
    pop   {r4-r11, pc}
    .ltorg
