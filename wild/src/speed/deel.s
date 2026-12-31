@ DELEN. W = iets onder 2^63/D (D = deler naar links geschoven tot bit 31), uit een tabel van 128 bytes en twee verfijningen.
@ Het quotient wordt nooit te groot geschat; de lus op het einde telt de laatste paar bij. Daardoor klopt elk antwoord zolang W niet te groot is (nagerekend voor alle 2^31 waarden van D).
udeel:                                   @ 0x9c2a9c  r0 / r1 zonder teken
 subs r2, r1, #1
 bxeq lr
 blo nul
 cmp r0, r1
 movlo r0, #0
 bxlo lr
 push {r4, r5}
 clz r2, r1
 lsl r3, r1, r2
 movw ip, #TAB_LO
 movt ip, #TAB_HI
 ldrb ip, [ip, r3, lsr #24]
 add ip, ip, #256
 lsl ip, ip, #23
 umull r4, r5, ip, r3
 mvn r5, r5
 umull r4, ip, r5, ip
 lsl ip, ip, #1
 umull r4, r5, ip, r3
 mvn r5, r5, lsl #1
 umull r4, r5, ip, r5
 add ip, ip, r5
 sub ip, ip, #1
 umull r4, r5, ip, r0
 rsb r2, r2, #31
 lsr r2, r5, r2
 mls r0, r2, r1, r0
 cmp r0, r1
 blo u2
u1:
 sub r0, r0, r1
 add r2, r2, #1
 cmp r0, r1
 bhs u1
u2:
 mov r0, r2
 pop {r4, r5}
 bx lr
nul:                                     @ delen door 0: zelfde foutmelding van de kernel als vroeger
 str lr, [sp, #-8]!
 bl #0x43ba8
 mov r0, #0
 ldr pc, [sp], #8
