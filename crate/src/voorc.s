@ Ingangen voor recepten in plaats van CUSTOM 1-7 (kenmerk voorc). Macro's staan in hooks.s.
    .section .text.hooks, "ax", %progbits
    .balign 4
    TEKST h_q, q_vak, VERDER_NAAM
    AANROEP a_grijs, q_grijs
@ waarde-index: ook rij 0x14 (Recipes op de plaats van SELECT CUSTOM SETTING, en het eerste vak van Q) heeft altijd waarde 0
    .global h_waarde2
h_waarde2:
    cmp   r0, #0x14
    moveq r0, #0
    bxeq  lr
    b     h_waarde
