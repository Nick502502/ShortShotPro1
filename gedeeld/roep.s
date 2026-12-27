    .macro ROEP functie
    push  {r0-r4, r12, lr}
    mov   r4, sp
    bic   sp, sp, #7
    bl    \functie
    mov   sp, r4
    pop   {r0-r4, r12, lr}
    .endm
