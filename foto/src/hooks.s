    .syntax unified
    .arm
    .section .text.hooks, "ax", %progbits
    .balign 4
@ kopie8(naar, van, n woorden, veelvoud van 8): stukken van 32 bytes in een keer, voor geheugen zonder cache
    .global kopie8
kopie8:
    push  {r4-r10, lr}
1:  ldm   r1!, {r3-r10}
    subs  r2, r2, #8
    stm   r0!, {r3-r10}
    bne   1b
    pop   {r4-r10, pc}
@ post(code, waarde): toetsenpost FUN_00859a74 van de firmware, voorbij onze eigen haak op haar tweede instructie
    .global post
post:
    push  {r4, r5, fp, lr}
    add   fp, sp, #0xc
    ldr   pc, =0x859a7c
@ op_stapel(functie, gegevens, top): functie(gegevens) op een eigen stapel; de vaste taken van kern 1 hebben maar 4 KB
    .global op_stapel
op_stapel:
    push  {r4, lr}
    mov   r4, sp
    mov   sp, r2
    mov   r12, r0
    mov   r0, r1
    blx   r12
    mov   sp, r4
    pop   {r4, pc}
@ geheugenhulp voor de compiler (geen libc); in assembler, want in Rust maakt de compiler er een aanroep van zichzelf van
    .global memcpy
    .global __aeabi_memcpy
    .global __aeabi_memcpy4
    .global __aeabi_memcpy8
memcpy:
__aeabi_memcpy:
__aeabi_memcpy4:
__aeabi_memcpy8:
    mov   r12, r0
1:  subs  r2, r2, #1
    ldrbhs r3, [r1], #1
    strbhs r3, [r12], #1
    bhi   1b
    bx    lr
    .global __aeabi_memclr
    .global __aeabi_memclr4
    .global __aeabi_memclr8
__aeabi_memclr:
__aeabi_memclr4:
__aeabi_memclr8:
    mov   r2, #0
    .global __aeabi_memset
    .global __aeabi_memset4
    .global __aeabi_memset8
__aeabi_memset:
__aeabi_memset4:
__aeabi_memset8:
    mov   r12, r0
1:  subs  r1, r1, #1
    strbhs r2, [r12], #1
    bhi   1b
    bx    lr
    .global memset
memset:
    mov   r12, r1
    mov   r1, r2
    mov   r2, r12
    b     __aeabi_memset
    .ltorg
