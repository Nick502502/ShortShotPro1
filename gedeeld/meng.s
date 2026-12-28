@ u32 meng(r0 = adres, r1 = aantal bytes, r2 = begin van de bank of 0): controlegetal, zelfde uitkomst als stijl/py/meng.py. Een rest van 1 tot 3 bytes telt als woord met nullen erachter.
@ Met r2: een woord binnen r2 .. r2 + 0x20000 telt als nul (verwijzing in een taalbank)
    .section .text.meng, "ax", %progbits
    .balign 4
    .macro MENG w
    eor   r3, r3, \w
    mul   r3, r3, r12
    eor   r3, r3, r3, lsr #15
    .endm
    .macro BANKWOORD w
    sub   lr, \w, r2
    cmp   lr, #0x20000
    movlo \w, #0
    .endm
    .global meng
meng:
    push  {r4-r11, lr}
    ldr   r12, =0x85ebca77
    ldr   r3, =0x9e3779b9
1:  subs  r1, r1, #32
    blo   3f
    ldmia r0!, {r4-r11}
    cmp   r2, #0
    beq   2f
    BANKWOORD r4
    BANKWOORD r5
    BANKWOORD r6
    BANKWOORD r7
    BANKWOORD r8
    BANKWOORD r9
    BANKWOORD r10
    BANKWOORD r11
2:  MENG  r4
    MENG  r5
    MENG  r6
    MENG  r7
    MENG  r8
    MENG  r9
    MENG  r10
    MENG  r11
    b     1b
3:  adds  r1, r1, #32                   @ rest: 0 tot 31 bytes
    beq   6f
4:  subs  r1, r1, #4
    ldr   r4, [r0], #4
    rsblo r5, r1, #0                    @ 1 tot 3 bytes te veel gelezen: weg ermee
    lsllo r5, r5, #3
    lsllo r4, r4, r5
    lsrlo r4, r4, r5
    cmp   r2, #0
    beq   5f
    BANKWOORD r4
5:  MENG  r4
    cmp   r1, #0
    bgt   4b
6:  mov   r0, r3
    pop   {r4-r11, pc}
    .ltorg
