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
