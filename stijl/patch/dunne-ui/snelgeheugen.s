
@ ---------- snelgeheugen (OP-D1/OP-D2, schakelaar SNEL_GEHEUGEN) ----------
@ Vervangers voor de vul- en kopieerroutines van firmware 3.82: 8 woorden per keer. Zelfde uitkomst, zelfde registers terug (r0 blijft, r4-r11 bewaard).
@ Alles wat niet gewoon geheugen is (adres vanaf 0x80000000), klein is, scheef ligt of dicht overlapt, gaat langs de oude routine van Fujifilm zelf.
@ snel_aan() zet de vier sprongen; de starter roept dat op zodra STIJL.BIN goedgekeurd is, dus lang na het starten van kern 1.
    .balign 4
@ vul32(r0 naar, r1 waarde, r2 woorden)                     vervangt 0x967100
vul32:
    cmp   r2, #8
    blo   v_kort
    tst   r0, #3
    bne   v_kort
    movs  ip, r0
    bmi   v_kort
    push  {r4, r5, r6, r7, r8, r9}
    mov   r3, r1
    mov   r4, r1
    mov   r5, r1
    mov   r6, r1
    mov   r7, r1
    mov   r8, r1
    mov   r9, r1
    sub   r2, r2, #8
v_1:
    stm   ip!, {r1, r3, r4, r5, r6, r7, r8, r9}
    subs  r2, r2, #8
    bhs   v_1
    pop   {r4, r5, r6, r7, r8, r9}
    adds  r2, r2, #8
    bxeq  lr
v_2:
    str   r1, [ip], #4
    subs  r2, r2, #1
    bne   v_2
    bx    lr
v_kort:
    cmp   r2, #0
    mov   ip, r0
    bne   v_2
    bx    lr
@ kopie8(r0 naar, r1 van, r2 bytes)                         vervangt 0x43b20
kopieer8:
    cmp   r2, #16
    blo   k_oud
    eor   ip, r0, r1
    tst   ip, #3
    bne   k_oud
    orrs  ip, r0, r1
    bmi   k_oud
    sub   ip, r0, r1
    bic   ip, ip, #0xf0000000
    cmp   ip, #32
    bhs   kopieer
k_oud:
    str   fp, [sp, #-4]!
    ldr   pc, =0x43b24
@ memcpy                                                     vervangt 0x966f88
memcpy_snel:
    cmp   r2, #16
    blo   m_oud
    eor   ip, r0, r1
    tst   ip, #3
    bne   m_oud
    orrs  ip, r0, r1
    bmi   m_oud
    sub   ip, r0, r1
    bic   ip, ip, #0xf0000000
    cmp   ip, #32
    bhs   kopieer
m_oud:
    push  {r4, r5, r6, r7, fp}
    ldr   pc, =0x966f8c
@ gedeeld: minstens 16 bytes, zelfde uitlijning, geen overlap die telt
kopieer:
    push  {r4, r5, r6, r7, r8, r9, r10}
    mov   ip, r0
c_0:
    tst   ip, #3
    ldrbne r3, [r1], #1
    strbne r3, [ip], #1
    subne r2, r2, #1
    bne   c_0
    subs  r2, r2, #32
    blo   c_2
c_1:
    ldm   r1!, {r3, r4, r5, r6, r7, r8, r9, r10}
    stm   ip!, {r3, r4, r5, r6, r7, r8, r9, r10}
    subs  r2, r2, #32
    bhs   c_1
c_2:
    add   r2, r2, #32
    subs  r2, r2, #4
c_3:
    ldrhs r3, [r1], #4
    strhs r3, [ip], #4
    subshs r2, r2, #4
    bhs   c_3
    adds  r2, r2, #4
    beq   c_5
c_4:
    ldrb  r3, [r1], #1
    strb  r3, [ip], #1
    subs  r2, r2, #1
    bne   c_4
c_5:
    pop   {r4, r5, r6, r7, r8, r9, r10}
    bx    lr
@ binnenlus van FUN_00907c20 (rij beeldpunten kopieren): r6 van, r5 naar, ip woorden (> 0)      vervangt 0x907cb8-0x907cd4
rij:
    push  {r0, r3, r7, r8, r9, r10}
    orrs  r1, r5, r6
    tstpl r1, #3
    mov   r1, ip
    bne   r_3                     @ geen gewoon geheugen of scheef: woord per woord
    subs  r1, r1, #8
    blo   r_2
r_1:
    ldm   r6!, {r0, r2, r3, r4, r7, r8, r9, r10}
    stm   r5!, {r0, r2, r3, r4, r7, r8, r9, r10}
    subs  r1, r1, #8
    bhs   r_1
r_2:
    adds  r1, r1, #8
    beq   r_4
r_3:
    ldr   r4, [r6], #4
    str   r4, [r5], #4
    subs  r1, r1, #1
    bne   r_3
r_4:
    pop   {r0, r3, r7, r8, r9, r10}
    ldr   pc, =0x907cd8
@ {plaats in de firmware, oude opdracht, vervanger}
snel_tab:
    .word 0x967100, 0xe52db004, vul32
    .word 0x43b20, 0xe52db004, kopieer8
    .word 0x966f88, 0xe92d08f0, memcpy_snel
    .word 0x907cb8, 0xe1a0200a, rij
@ snel_aan() -> 1 als de vier sprongen gezet zijn, 0 als een van de vier plaatsen niet de bekende opdracht heeft (dan wijzigt er niets).
@ Elke sprong is een enkel woord op de EERSTE opdracht, de rest van de oude routine blijft staan: wie er middenin zit (andere taak, onderbreking, kern 1)
@ maakt ze gewoon af, en wie ze begint, ziet het oude of het nieuwe woord. Kern 1 mag het oude woord in haar instructiecache houden.
    .global snel_aan
snel_aan:
    push  {r4, lr}
    ldr   r4, =snel_tab
    mov   r12, #4
1:  ldm   r4!, {r0, r1, r2}
    ldr   r3, [r0]
    cmp   r3, r1
    movne r0, #0
    popne {r4, pc}
    subs  r12, r12, #1
    bne   1b
    sub   r4, r4, #48
    mov   r12, #4
2:  ldm   r4!, {r0, r1, r2}
    sub   r3, r2, r0
    sub   r3, r3, #8
    ubfx  r3, r3, #2, #24
    orr   r3, r3, #0xea000000
    mcr   p15, 0, r0, c7, c14, 1  @ regel uit de datacache (wegschrijven en vergeten)
    dsb
    orr   r0, r0, #0x40000000     @ zelfde geheugen zonder cache: het woord staat meteen in het RAM, in een keer
    str   r3, [r0]
    subs  r12, r12, #1
    bne   2b
    dsb
    mov   r0, #0
    mcr   p15, 0, r0, c7, c5, 0   @ hele instructiecache van deze kern leeg, zoals de starter na het lezen
    mcr   p15, 0, r0, c7, c5, 6   @ sprongvoorspelling
    dsb
    isb
    mov   r0, #1
    pop   {r4, pc}
    .ltorg
