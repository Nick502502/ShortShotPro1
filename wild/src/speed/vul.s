 cmp r2, #8
 bhs #GROOT
 cmp r2, #0
 bxeq lr
 mov r3, #0
v1:
 str r1, [r0, r3]
 add r3, r3, #4
 subs r2, r2, #1
 bne v1
 bx lr
