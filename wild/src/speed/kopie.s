@ KOPIEREN (memcpy). Oplopend kopieren per 1, 2, 4 of 32 bytes geeft altijd dezelfde inhoud, ook bij overlap, zolang de stap niet groter is dan de afstand. Daarom: 32 per keer enkel als
@ de bestemming geen 1-31 bytes na de bron ligt; apparaatadressen (bit 31) houden de oude breedte. Vlot kopieren pas 2,5 s na het starten, zodat de volgorde van de kernen bij het starten niet wijzigt.
@ Zoals bij Fujifilm geeft een uitgelijnde kopie boven 1024 bytes in r0 het laatst gelezen woord terug.
 cmp r2, #16
 blo klein
 eor ip, r0, r1
 tst ip, #3
 bne klein
 movw r3, #0x2818
 movt r3, #0x400c
 ldr r3, [r3]
 cmp r3, #250
 blo rustig
 orrs ip, r0, r1
 bmi rustig
 sub ip, r0, r1
 bic ip, ip, #0xf0000000
 cmp ip, #32
 movhs ip, #1
 bhs vlot
rustig:
 mov ip, #0
 cmp r2, #1024
 bls klein
vlot:
 push {r0, r2, r4, r5, r6, r7, r8, r9, r10}
kop:
 tst r0, #3
 beq recht
 ldrb r3, [r1], #1
 strb r3, [r0], #1
 sub r2, r2, #1
 b kop
recht:
 cmp ip, #0
 beq woord
 subs r2, r2, #32
 blo blokuit
blok:
 ldm r1!, {r3, r4, r5, r6, r7, r8, r9, r10}
 stm r0!, {r3, r4, r5, r6, r7, r8, r9, r10}
 subs r2, r2, #32
 bhs blok
 mov r3, r10
blokuit:
 add r2, r2, #32
woord:
 subs r2, r2, #4
 blo staart
woord1:
 ldr r3, [r1], #4
 str r3, [r0], #4
 subs r2, r2, #4
 bhs woord1
staart:
 adds r2, r2, #4
 beq einde
staart1:
 ldrb ip, [r1], #1
 strb ip, [r0], #1
 subs r2, r2, #1
 bne staart1
einde:
 mov ip, r3
 pop {r0, r2, r4, r5, r6, r7, r8, r9, r10}
 cmp r2, #1024
 movhi r0, ip
 bx lr
klein:
 orr ip, r0, r1
 mov r3, #0
 tst ip, #1
 bne bytes
half:
 subs r2, r2, #2
 ldrhhs ip, [r1, r3]
 strhhs ip, [r0, r3]
 addhs r3, r3, #2
 bhs half
 add r2, r2, #2
 tst r2, #1
 ldrbne ip, [r1, r3]
 strbne ip, [r0, r3]
 bx lr
bytes:
 cmp r3, r2
 ldrbne ip, [r1, r3]
 strbne ip, [r0, r3]
 addne r3, r3, #1
 bne bytes
 bx lr
