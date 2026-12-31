/* Ingangen in het lege stuk van de lader (0x9000). De tabel vooraan is voor bouw.py. */
    .syntax unified
    .section .text.start, "ax"
    .arm
    .global tabel_in
tabel_in:
    .word   in_lader, in_s3, in_bank, in_s5, in_s6, lees_fn, lees_omlaag, zet_fn, zet_omlaag
    .global H
H:  .space  0x54                    /* struct haak, ingevuld door bouw.py en de stub */

in_lader:                           /* 0x48dc in de lader: bl 0x4ca8. Kern 1 wacht hier nog op kern 0, dus niemand voert sectie 4 al uit */
    push    {r3-r11, lr}
    ldr     r0, =0x4ca8
    blx     r0
    mov     r4, r0
    bl      lader
    mov     r0, r4
    pop     {r3-r11, pc}

in_s3:                              /* 0x863764: bl 0x8631d0 (vijfde argument op de stapel) */
    push    {r4, lr}
    ldr     ip, [sp, #8]
    push    {r3, ip}                /* houdt de stapel op 8 */
    ldr     ip, [sp, #4]
    str     ip, [sp]
    ldr     ip, =0x8631d0
    blx     ip
    mov     r4, r0
    add     sp, sp, #8
    bl      na_s3
    mov     r0, r4
    pop     {r4, pc}

in_bank:                            /* 0x863388: bl 0x8632a4 */
    push    {r4, r5, r6, lr}
    mov     r4, r0
    ldr     ip, =0x8632a4
    blx     ip
    mov     r5, r0
    mov     r1, r4
    bl      na_bank
    mov     r0, r5
    pop     {r4, r5, r6, pc}

in_s5:                              /* 0x972520: bl 0x854e48 */
    push    {r0-r3, ip, lr}
    bl      na_s5
    pop     {r0-r3, ip, lr}
    ldr     ip, =0x854e48
    bx      ip

in_s6:                              /* eerste opdracht van 0x970f1c(bytes) */
    push    {r0-r3, ip, lr}
    bl      na_s6
    pop     {r0-r3, ip, lr}
    push    {r4, r5, fp, lr}
    ldr     ip, =0x970f20
    bx      ip

/* FOCUS CHECK (functie 4) op Fn en omlaag. 3.82 kent die functie niet; bewaard heet ze 3 (Fn) en 4 (omlaag). In het bewaarde halfje van 0x9caf71
   komt daarom 0 (de fabrieksstand van die knop in 3.82)
   en in een byte die 3.82 bewaart (+0x6f) twee bits die geen enkele instelling van 3.82 gebruikt (proef/vrijebits.py): 0x40 voor Fn, 0x80 voor omlaag. De vlag telt enkel als het halfje 0 is:
   kiest iemand in gewone 3.82 iets anders, dan geldt dat ook in wild. */
lees_fn:                            /* 0x7905a4: r3 = blok */
    ldrb    r0, [r3, #0x6d]
    lsrs    r0, r0, #4
    ldrbeq  r2, [r3, #0x6f]
    popne   {r4, fp, pc}
    tst     r2, #0x40
    movne   r0, #3
    pop     {r4, fp, pc}
lees_omlaag:                        /* 0x7905c8 */
    ldrb    r0, [r3, #0x6d]
    ands    r0, r0, #15
    ldrbeq  r2, [r3, #0x6f]
    popne   {r4, fp, pc}
    tst     r2, #0x80
    movne   r0, #4
    pop     {r4, fp, pc}
zet_fn:                             /* 0x794638: r3 = blok + 0x6c, r4 = bewaarde code */
    ldrb    r1, [r3, #3]
    cmp     r4, #3
    bicne   r1, r1, #0x40
    orreq   r1, r1, #0x40
    moveq   r4, #0
    strb    r1, [r3, #3]
    ldrb    r2, [r3, #1]
    ldr     ip, =0x79463c
    bx      ip
zet_omlaag:                         /* 0x794690 */
    ldrb    r1, [r3, #3]
    cmp     r4, #4
    bicne   r1, r1, #0x80
    orreq   r1, r1, #0x80
    moveq   r4, #0
    strb    r1, [r3, #3]
    ldrb    r2, [r3, #1]
    ldr     ip, =0x794694
    bx      ip
    .ltorg
