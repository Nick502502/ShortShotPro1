@ B7  0x10d88ec: sorteer r1 getallen (16 bits met teken) vanaf r0 van klein naar groot, ter plaatse (Shell, stappen 132 57 23 10 4 1).
 push {r4, r5, r6, r7, r8, lr}
 add r8, pc, #0x4c
stap:
 ldrb r2, [r8], #1
 cmp r2, #0
 popeq {r4, r5, r6, r7, r8, pc}
 lsl r3, r2, #1
 mov r4, r2
rij:
 cmp r4, r1
 bhs stap
 add r5, r0, r4, lsl #1
 ldrsh r6, [r5]
schuif:
 sub r7, r5, r3
 cmp r7, r0
 blo zet
 ldrsh ip, [r7]
 cmp ip, r6
 strhgt ip, [r5]
 movgt r5, r7
 bgt schuif
zet:
 strh r6, [r5]
 add r4, r4, #1
 b rij
 .word 0x0a173984
 .word 0x00000104
