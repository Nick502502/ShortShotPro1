@ B4a: vervangt objecten_bijwerken 0x148bfbc-0x148c0a0 (57 woorden) op zijn plaats. Zelfde uitkomst; een leeg vak krijgt enkel stand 0 in plaats van 300 bytes nullen.
@ De oude routine wachtte in elke object_vrijgeven tot de beeldchip klaar was (0x9d6730): dat wachten gebeurt nu een keer, vooraan, voor er iets wijzigt.
    push {r4, r5, r6, r7, r8, r9, r11, lr}
    ldr  r8, klaar
w1: ldr  r3, [r8]
    cmp  r3, #1
    bne  w2
    mov  r0, #3
    bl   #0x96bf50
    b    w1
w2: ldr  r4, vakken
    ldr  r9, lijsten
    mov  r7, #18
laag:
    mov  r5, #0x80
vak:
    ldr  r3, [r4, #0x10]
    cmp  r3, #2
    bne  door
    ldm  r4, {r0, r1, r2, r3}
    orr  r0, r0, r1
    orr  r0, r0, r2
    orr  r0, r0, r3
    ldr  r1, [r4, #0x14]
    orrs r0, r0, r1
    streq r0, [r4, #0x10]
    movne r0, r4
    blne #0x148bf3c
door:
    add  r4, r4, #0x12c
    subs r5, r5, #1
    bne  vak
    ldr  r6, [r9, #8]!
    mov  r5, #0x80
obj:
    cmp  r6, #0
    beq  klaarlaag
    ldr  r3, [r6, #0x10]
    mov  r0, r6
    cmp  r3, #1
    bhi  volg
    beq  bij
    bl   #0x148b7b8
    cmp  r0, #0
    bne  volg
    add  r0, r6, #4
    mov  r1, #0
    mov  r2, #0x128
    bl   #0x967130
    b    volg
bij: bl  #0x148bc68
volg:
    ldr  r6, [r6]
    subs r5, r5, #1
    bne  obj
klaarlaag:
    subs r7, r7, #1
    bne  laag
    mov  r0, #1
    pop  {r4, r5, r6, r7, r8, r9, r11, pc}
klaar:   .word 0x9d6730
vakken:  .word 0x12c4a34
lijsten: .word 0x12bb388
