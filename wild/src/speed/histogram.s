@ B2a: histogram enkel opnieuw naar de beeldchip als het echt anders is. Vraagt B4a (die roept maak op).
@ Plaats: 0x92c524 (vg_teken_letters, 568 bytes, nooit geroepen). Vingerafdruk staat in het tekenvak zelf (+0x64 som van alle beeldpunten, +0x68 merk, +0x6c 140 hoogtes van een byte), dus ze verdwijnt samen met het vlak.
@ 0x1488370 object_hergebruik(r0 laag, r1 bron, r2 x, r3 y, [sp] adres) -> nummer of -1; eerste opdracht wordt: b her
her:
    ldr  ip, bron
    cmp  r1, ip
    beq  h0
    push {r4, r5, r6, r7, r8, r10, r11, lr}
    b    #0x1488374
h0: push {r4, r5, r6, r7, r8, r9, r10, r11, lr}
    ldr  r4, vakken
    mov  ip, #0x9600
    uxth r0, r0
    mla  r4, r0, ip, r4
    ldr  r5, [sp, #36]
    uxth r2, r2
    uxth r3, r3
    orr  r6, r2, r3, lsl #16
    mov  r7, #0
h1: ldr  r0, [r4, #0x10]
    cmp  r0, #2
    ldreq r0, [r4, #8]
    cmpeq r0, r1
    ldreq r0, [r4, #0x34]
    cmpeq r0, r6
    ldreq r0, [r4, #0xc]
    cmpeq r0, r5
    ldreq r0, [r4, #0x68]
    ldreq r2, merk
    cmpeq r0, r2
    bne  h2
    ldr  r0, [r4, #4]
    cmp  r0, #0
    bne  h3
h2: add  r4, r4, #0x12c
    add  r7, r7, #1
    cmp  r7, #0x80
    bne  h1
nee: mvn r0, #0
    pop  {r4, r5, r6, r7, r8, r9, r10, r11, pc}
h3: ldr  r0, hoogtes
    add  r1, r4, #0x6c
    mov  r2, #35
h4: ldr  r3, [r0], #4
    ldr  ip, [r1], #4
    cmp  r3, ip
    bne  nee
    subs r2, r2, #1
    bne  h4
    ldr  r11, [r4, #0x64]
    mov  r12, r7
    push {r11, r12}
    bl   som
    pop  {r11, r12}
    cmp  r0, r11
    bne  nee
    mov  r0, r12
    pop  {r4, r5, r6, r7, r8, r9, r10, r11, pc}
@ maak(r0 vak): object_vlak_maken, en bij het histogram de vingerafdruk erbij
maak:
    push {r4, r5, r6, r7, r8, r9, r10, r11, lr}
    mov  r4, r0
    bl   #0x148b7b8
    ldr  r1, [r4, #8]
    ldr  r2, bron
    cmp  r0, #0
    cmpne r1, r2
    moveq r3, #1
    movne r3, #0
    cmp  r0, #0
    moveq r3, #0
    cmp  r3, #0
    beq  m9
    ldr  r5, [r4, #0xc]
    push {r0, r4}
    bl   som
    ldr  r4, [sp, #4]
    str  r0, [r4, #0x64]
    ldr  r0, hoogtes
    add  r1, r4, #0x6c
    mov  r2, #35
m1: ldr  r3, [r0], #4
    str  r3, [r1], #4
    subs r2, r2, #1
    bne  m1
    ldr  r3, merk
    str  r3, [r4, #0x68]
    pop  {r0, r4}
m9: pop  {r4, r5, r6, r7, r8, r9, r10, r11, pc}
@ som(r5 beeldpunten 140x72) -> r0, volgorde telt mee; wist r1-r11
som:
    mov  r0, #0
    ldr  r11, aantal
s1: ldm  r5!, {r1, r2, r3, r4, r6, r7, r8, r9}
    add  r0, r1, r0, ror #5
    add  r0, r2, r0, ror #5
    add  r0, r3, r0, ror #5
    add  r0, r4, r0, ror #5
    add  r0, r6, r0, ror #5
    add  r0, r7, r0, ror #5
    add  r0, r8, r0, ror #5
    add  r0, r9, r0, ror #5
    subs r11, r11, #1
    bne  s1
    bx   lr
bron:    .word 0xfd000001
merk:    .word 0x48495354
vakken:  .word 0x12bb434
hoogtes: .word 0x12b9674
aantal:  .word 1260
