deel64:                                  @ 0x9c4a88  r1:r0 / r3:r2 zonder teken; deler boven 32 bits: de oude weg vanaf 0x9c4b84
 cmp r3, #0
 bne #OUD
 cmp r1, #0
 bne breed
 mov r1, r2
 push {r3, lr}
 bl #0x9c2a9c
 pop {r1, pc}
breed:
 cmp r2, #0
 beq #NUL
 push {r4, r5, r6, r7, r8, lr}
 clz r3, r2
 lsl r4, r2, r3
 movw ip, #TAB_LO
 movt ip, #TAB_HI
 ldrb ip, [ip, r4, lsr #24]
 add ip, ip, #256
 lsl ip, ip, #23
 umull r5, r6, ip, r4
 mvn r6, r6
 umull r5, ip, r6, ip
 lsl ip, ip, #1
 umull r5, r6, ip, r4
 mvn r6, r6, lsl #1
 umull r5, r6, ip, r6
 add ip, ip, r6
 sub ip, ip, #1
 mov r7, #0
 cmp r1, r2
 blo b2
 umull r5, r6, ip, r1
 rsb r5, r3, #31
 lsr r7, r6, r5
 mls r1, r7, r2, r1
b1:
 cmp r1, r2
 subhs r1, r1, r2
 addhs r7, r7, #1
 bhs b1
b2:
 rsb r5, r3, #32
 lsr r5, r0, r5
 orr r1, r5, r1, lsl r3
 lsl r0, r0, r3
 umull r5, r6, ip, r1
 lsl r6, r6, #1
 orr r6, r6, r5, lsr #31
 umull r5, r8, r6, r4
 subs r0, r0, r5
 sbc r1, r1, r8
b3:
 cmp r1, #0
 cmpeq r0, r4
 blo b4
 subs r0, r0, r4
 sbc r1, r1, #0
 add r6, r6, #1
 b b3
b4:
 mov r0, r6
 mov r1, r7
 pop {r4, r5, r6, r7, r8, pc}
