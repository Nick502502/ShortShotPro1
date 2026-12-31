@ VULLEN met een woord, 8 woorden per keer (r0 naar, r1 waarde, r2 woorden, minstens 8). Scheef, apparaat of eerste 2,5 s: woord per woord zoals vroeger.
 tst r0, #3
 bne #TRAAG
 cmp r0, #0
 blt #TRAAG
 movw r3, #0x2818
 movt r3, #0x400c
 ldr r3, [r3]
 cmp r3, #250
 blo #TRAAG
 push {r4, r5, r6, r7, r8, r9}
 mov ip, r0
 mov r3, r1
 mov r4, r1
 mov r5, r1
 mov r6, r1
 mov r7, r1
 mov r8, r1
 mov r9, r1
 sub r2, r2, #8
g1:
 stm ip!, {r1, r3, r4, r5, r6, r7, r8, r9}
 subs r2, r2, #8
 bhs g1
 pop {r4, r5, r6, r7, r8, r9}
 adds r2, r2, #8
 bxeq lr
g2:
 str r1, [ip], #4
 subs r2, r2, #1
 bne g2
 bx lr
