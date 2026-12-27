
    .global stub_{n}
stub_{n}:                         @ hook op {addr:#x}: niet 0 uit {fn} = deze functie overslaan, met haar gewone uitkomst
    push  {{r0-r3, r12, lr}}
    push  {{r4, r5}}
    mov   r4, sp
    bic   sp, sp, #7              @ firmware houdt sp niet op 8 uitgelijnd
    mov   r0, r1
    bl    {fn}
    mov   sp, r4
    cmp   r0, #0
    pop   {{r4, r5}}
    pop   {{r0-r3, r12, lr}}
    bne   1f
    .global stub_{n}_oud
stub_{n}_oud:
    .word {old:#010x}             @ verplaatst: {txt}
    b     fw_terug_{n}
1:  movw  r0, #0x0001
    movt  r0, #0xfd00
    bx    lr
