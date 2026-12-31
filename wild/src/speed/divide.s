@ B1  log2_honderdste 0x10cce90: *r2 = 100 x log2(r1:r0). Zelfde tabel, zelfde overloop boven 2^57; geen stapel, geen lus, geen deling.
 cmp r1, #0
 bne hoog
 cmp r0, #0
 moveq r0, #0x84
 bxeq lr
 clz ip, r0
 lsl r3, r0, ip
 mov r1, #200
 umull r3, r1, r3, r1
 rsb ip, ip, #31
uit:
 mov r0, #100
 mul ip, ip, r0
 movw r3, #0xd1b4
 movt r3, #0x10c
 ldrb r3, [r3, r1]
 add r3, r3, ip
 str r3, [r2]
 mov r0, #0
 bx lr
hoog:
 mov r3, #100
 umull r0, ip, r3, r0
 mla ip, r3, r1, ip
 clz r3, r1
 rsb r3, r3, #31
 lsr r1, ip, r3
 add ip, r3, #32
 b uit
