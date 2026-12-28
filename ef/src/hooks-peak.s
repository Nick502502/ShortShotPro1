
@ ---- kenmerk peak: rode peaking (rekenwerk in foto/src/peak.rs, STIJL.BIN). Zonder goedgekeurd STIJL.BIN (blok = 0) doen alle drie precies wat 3.82 doet ----
    .section .text.hooks, "ax", %progbits
@ omgeleide bl op 0x89142c naar FUN_0088a4a4(scherm, beeldadres): elke schermpuls, in een onderbreking. Wij mogen een ander beeld van dezelfde ring geven
    .global h_pk_toon
h_pk_toon:
    ldr   r3, =STAND + 0x44
    ldr   r3, [r3]
    cmp   r3, #0
    beq   1f
    push  {r0, r4, r5, lr}
    mov   r4, sp
    bic   sp, sp, #7
    ldr   r3, [r3, #0x28]
    blx   r3
    mov   sp, r4
    mov   r1, r0
    pop   {r0, r4, r5, lr}
1:  ldr   pc, =0x88a4a4
@ tabel van taak 40, toestand 4 (livebeeld), bericht 0x381c (na elke schermpuls), plaats 0x11d25b0: eerst de firmware, dan mogen wij werk uitdelen
    .global h_pk_na
h_pk_na:
    push  {r4, lr}
    ldr   r3, =0x11d8fd0
    blx   r3
    ldr   r3, =STAND + 0x44
    ldr   r3, [r3]
    cmp   r3, #0
    popeq {r4, pc}
    ldr   r3, [r3, #0x2c]
    mov   r4, sp
    bic   sp, sp, #7
    blx   r3
    mov   sp, r4
    pop   {r4, pc}
@ omgeleide ldr r3, [.., #0xa4] op 0x10bfb9c en 0x10bfe80 (vlag "peaking aan", bij het instellen van de randversterking): is de kleur rood, dan 0, zodat de witte rand
@ van de beeldchip wegblijft. De vlag zelf blijft juist staan. Enkel r3 en de vlaggen zijn vrij
    .global h_pk_vlag2
h_pk_vlag2:                             @ 0x10bfe80 leest langs r2
    mov   r3, r2
    .global h_pk_vlag
h_pk_vlag:
    ldr   r3, [r3, #0xa4]
    cmp   r3, #1
    bxne  lr
    ldr   r3, =STAND + 0x44
    ldr   r3, [r3]
    cmp   r3, #0
    ldrne r3, [r3, #0x30]
    orrne r3, r3, #0x40000000
    ldrne r3, [r3]
    rsb   r3, r3, #1
    bx    lr
    .ltorg
