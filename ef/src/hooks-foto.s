
@ ---- kenmerk foto: Halation en Grain op een gewone opname (blok foto/ in STIJL.BIN) ----
    .section .text.hooks, "ax", %progbits
@ 0x108d13c: volgende stap van een processlijst; r6 = parameterblok, r5 + 4 x r8 = plaats van het stapnummer. r0-r3 zijn hier vrij
    .global h_lijst
h_lijst:
    add   r4, r5, r8, lsl #2
    mov   r0, r6
    ldr   r1, [r4]
    mov   r2, #0x10
    ROEP  via
    ldr   pc, =0x108d140
@ 0x859a78: tweede instructie van de toetsenpost FUN_00859a74(code, waarde); {r4, r5, fp, lr} staat op de stapel
    .global h_toets
h_toets:
    mov   r4, r0
    mov   r5, r1
    mov   fp, sp
    bic   sp, sp, #7
    mov   r2, #0x18
    bl    via
    mov   sp, fp
    cmp   r0, #0
    movne r0, #0
    popne {r4, r5, fp, pc}
    mov   r0, r4
    mov   r1, r5
    add   fp, sp, #0xc
    ldr   pc, =0x859a7c
@ 0xf0abe8: derde instructie van FUN_00f0abe0, waarmee de firmware zelf het scherm weer gelijkzet met de oogsensor (niet langs de toetsenpost); {r4, fp, lr} op de stapel
    .global h_oog
h_oog:
    mov   r4, r0
    sub   sp, sp, #4
    mov   r2, #0x1c
    bl    via
    add   sp, sp, #4
    cmp   r0, #0
    movne r0, #0
    popne {r4, fp, pc}
    ldr   pc, =0xf0abec
    .ltorg
