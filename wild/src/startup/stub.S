/* ffboot.bin van 5.0.wild (eigen code). De boot-ROM zet dit bestand op adres 0 en springt naar 0.
   Eerst alles naar 0x01f00000, want op 0 komt straks de gewone lader. Stapel in SRAM onder 0xfff00f00: de bestandsfuncties
   van de boot-ROM schrijven hele sectoren als een buffer in gewoon geheugen staat (daarop liepen vroegere kaarten vast). */
    .syntax unified
    .section .text.start, "ax"
    .arm
    .global _start
_start:
    cpsid   if
    adr     r0, _start
    ldr     r1, =_start
    ldr     r2, inst_maat
1:  ldr     r3, [r0], #4
    str     r3, [r1], #4
    subs    r2, r2, #4
    bgt     1b
    ldr     r0, =__bss_start
    ldr     r1, =__bss_end
    mov     r2, #0
2:  cmp     r0, r1
    strlo   r2, [r0], #4
    blo     2b
    dsb
    isb
    ldr     sp, =0xfff00ef8
    ldr     r0, =start
    bx      r0
    .ltorg
    .balign 128
    .global inst
inst:                               /* 0x80, ingevuld door bouw.py */
inst_maat:  .word 0                 /* bytes van ffboot.bin */
    .word 0, 0, 0, 0                /* ingepakte lader: plaats, lengte; uitgepakt: lengte, som */
    .word 0, 0                      /* WILD.BIN: lengte, som */
    .word 0                         /* plaats van het standwoord in de lader (haak.c) */
    .word 0x53575058                /* 'XPWS' */

    .text
    .arm
    .global vang                    /* opvangen van de afbreking die de boot-ROM laat hangen */
vang:
    push    {r0, r1}
    ldr     r0, =gevangen
    ldr     r1, [r0]
    add     r1, r1, #1
    str     r1, [r0]
    pop     {r0, r1}
    subs    pc, lr, #8
    .ltorg
