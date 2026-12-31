mdeel:                                   @ 0x9c2bac  r0 / r1 met teken
 cmp r1, #0
 beq mnul
 eor ip, r0, r1
 rsbmi r1, r1, #0
 cmp r0, #0
 rsbmi r0, r0, #0
 push {ip, lr}
 bl #0x9c2a9c
 pop {ip, lr}
 cmp ip, #0
 rsbmi r0, r0, #0
 bx lr
mnul:
 str lr, [sp, #-8]!
 bl #0x43ba8
 mov r0, #0
 ldr pc, [sp], #8
