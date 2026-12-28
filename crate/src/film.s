@ Extra filmsimulaties: ingangen vanuit de firmware (src/film.rs, onze/films.py). Zolang STIJL.BIN niet goedgekeurd is (BLAD_VER), doen ze enkel wat de camera deed.
    .section .text.hooks, "ax", %progbits
    .balign 4
@ begin van een functie van de camera: r0-r3 gaan als rij naar onze functie; geeft die 1, dan is r0 uit de rij het antwoord, anders loopt de camera door met de rij
    .macro FHAAK naam, functie, oud, terug
    .global \naam
\naam:
    ldr   r12, =\functie
    push  {r0-r3, r12, lr}
    mov   r0, sp
    bl    fx_ver
    cmp   r0, #0
    pop   {r0-r3, r12, lr}
    bxne  lr
    .word \oud
    ldr   pc, =\terug
    .endm
    FHAAK h_fx_kies,  film_kies,      0xe92d49f0, 0xf22e04
    FHAAK h_fx_raw,   film_raw,       0xe92d4870, 0xf10e5c
    FHAAK h_fx_exif,  film_exif,      0xe52db004, 0x1092690
    FHAAK h_fx_kleur, film_exifkleur, 0xe52db004, 0x10923ac
    FHAAK h_fx_anders, film_anders,  0xe52db004, 0xf935bc
    FHAAK h_fx_oud,   film_exifoud,   0xe52db004, 0x1092cd8
@ roept r12 = functie in STIJL.BIN aan, als dat bestand er is; anders r0 = 0. Bewaart r4
fx_ver:
    push  {r3, r4, lr}
    ldr   r3, =BLAD_VER
    ldrb  r3, [r3]
    cmp   r3, #0
    ldr   r3, [sp]
    moveq r0, #0
    beq   1f
    mov   r4, sp
    bic   sp, sp, #7
    blx   r12
    mov   sp, r4
1:  pop   {r3, r4, pc}
@ in plaats van bl FUN(context, uit): eerst de camera, dan wij
    .macro KLEUR naam, fun, soort
    .global \naam
\naam:
    push  {r0, r1, r2, lr}
    bl    \naam\()_c
    pop   {r0, r1}
    mov   r2, #\soort
    b     fx_kleur
\naam\()_c:
    ldr   pc, =\fun
    .endm
    KLEUR a_fx_3x3,   0xf338f8, 0
    KLEUR a_fx_curve, 0xf32808, 1
    KLEUR a_fx_2x2,   0xf2dcfc, 2
    KLEUR a_fx_2x2b,  0xf31568, 3
fx_kleur:
    ldr   r12, =film_kleur
    bl    fx_ver
    pop   {r2, pc}
@ in plaats van bl 0x793814(instelling, code, slot) op 0x79ac9c: Reset zet een instelling op haar beginwaarde
    .global a_fx_reset
a_fx_reset:
    push  {r0-r3, r12, lr}
    ldr   r12, =film_reset
    bl    fx_ver
    pop   {r0-r3, r12, lr}
    ldr   pc, =0x793814
@ in plaats van bl FUN_00f38848(context, film)
    .global a_fx_foto
a_fx_foto:
    mov   r2, r6
    b     1f
    .global a_fx_live
a_fx_live:
    mov   r2, #0
1:  push  {r0, r1, r2, lr}
    ldr   r12, =0xf38848
    blx   r12
    pop   {r0, r1, r2}
    ldr   r12, =film_context
    bl    fx_ver
    pop   {pc}
@ 0x110eccc: orrs r1, r3, r1 = is er voor het livebeeld iets gewijzigd? Een andere film van ons op dezelfde film van de camera ziet zij niet
    .global a_fx_nieuw
a_fx_nieuw:
    orrs  r1, r3, r1
    bxne  lr
    push  {r0-r3, r12, lr}
    ldr   r12, =film_nieuw
    bl    fx_ver
    cmp   r0, #0
    pop   {r0-r3, r12, pc}
@ 0x1062e04: str r2, [r4, r3]
    .global a_fx_volg
a_fx_volg:
    str   r2, [r4, r3]
    push  {r3, lr}
    mov   r1, r0
    mov   r0, r4
    ldr   r12, =film_volg
    bl    fx_ver
    pop   {r3, pc}
@ 0x10a59f8: str r2, [r5, r3]; r1 blijft nodig
    .global a_fx_conv
a_fx_conv:
    str   r2, [r5, r3]
    push  {r0-r3, r12, lr}
    mov   r0, r5
    ldr   r12, =film_conv
    bl    fx_ver
    pop   {r0-r3, r12, pc}
@ 0xf107e4: str r0, [r3, #8] = filmcode van de foto naar het blok van RAW CONVERSION; bij zwart-wit zet de camera daar 0. Code 14 = ACROS (a_fx_acros) moet blijven. De functie bewaart lr niet: een sprong heen en terug
    .global h_fx_open
h_fx_open:
    ldr   r2, [fp, #-0x5c]
    cmp   r2, #14
    moveq r0, r2
    str   r0, [r3, #8]
    ldr   pc, =0xf107e8
@ waarde-index op een menupagina: rij 8 = FILM SIMULATION; de functie bewaart lr niet en krijgt enkel r0
    .global h_waarde3
h_waarde3:
    cmp   r0, #8
    bne   h_waarde2
    push  {r0, r1, r2, lr}
    ldr   r12, =film_waarde
    bl    fx_ver
    cmp   r0, #0
    addne sp, sp, #4
    popne {r1, r2, pc}
    pop   {r0, r1, r2, lr}
    b     h_waarde2
@ 0x147077c: ldrbls r1, [r1, r2] (lr is hier nog in gebruik); r3 = 0-2 = FILM 1-3
    .global h_fx_bkt
h_fx_bkt:
    ldrbls r1, [r1, r2]
    ldr   r12, =BLAD_VER
    ldrb  r12, [r12]
    cmp   r12, #0
    beq   1f
    ldr   r12, =FILMSTAND + 12
    ldr   r12, [r12, r3, lsl #2]
    cmp   r12, #0
    addne r1, r12, #10
1:  ldr   pc, =0x1470780
@ ldr r4, [r3, r4, lsl #2] in de lijsten van FILM SIMULATION en RAW CONVERSION; vanaf 11 van ons
    .global a_fx_naam
a_fx_naam:
    cmp   r4, #11
    ldrhs r3, =FILM_VOL - 44
    ldr   r4, [r3, r4, lsl #2]
    bx    lr
@ 0x143e318: ldr sb, [r2, r4, lsl #2] in de lijst van FILM SIMULATION BKT
    .global a_fx_naam_bkt
a_fx_naam_bkt:
    cmp   r4, #11
    ldrhs r2, =FILM_VOL - 44
    ldr   r9, [r2, r4, lsl #2]
    bx    lr
@ 0x143e124: cmp r3, #0xa met daarna movgt r3, #laatste: laatste rij van het blad dat getekend wordt
    .global a_fx_blad
a_fx_blad:
    ldr   r3, =BLAD_VER
    ldrb  r3, [r3]
    cmp   r3, #0
    movne r3, #20
    moveq r3, #11
    add   r12, r4, #6
    cmp   r12, r3
    subgt r3, r3, #1
    bx    lr
@ 0x1602c38 en 0x1603034: str r3, [r4|r5, #0xc8] met r3 = -1: onbekende FilmMode in de EXIF
    .macro LEES naam, basis, plaats, doel
    .global \naam
\naam:
    push  {r0-r2, r12, lr}
    movw  r0, #\plaats
    ldrh  r0, [\basis, r0]
    ldr   r12, =film_lees
    bl    fx_ver
    cmp   r0, #0
    moveq r0, r3
    str   r0, [\doel, #0xc8]
    pop   {r0-r2, r12, pc}
    .endm
    LEES a_fx_lees1, r5, 0x224, r4
    LEES a_fx_lees2, r4, 0x4f0, r5
@ ldrh r3, [basis, r3] = Saturation; 0x500-0x503 = ACROS: lezen als MONOCHROME (0x300-0x303) en filmcode 14
    .macro ACROS naam, basis, doel
    .global \naam
\naam:
    ldrh  r3, [\basis, r3]
    sub   r12, r3, #0x500
    cmp   r12, #4
    bxhs  lr
    ldr   r3, =BLAD_VER
    ldrb  r3, [r3]
    cmp   r3, #0
    movne r3, #14
    strne r3, [\doel, #0xc8]
    add   r3, r12, #0x300
    bx    lr
    .endm
    ACROS a_fx_acros1, r5, r4
    ACROS a_fx_acros2, r4, r5
@ infopagina bij weergave (op de plaats van movt r2, #0x143; r3 = filmcode + 1) en uitgebreide informatie (r3 idem; teken op 6, 10)
    .global a_fx_info
a_fx_info:
    movt  r2, #0x143
    push  {r0, r1, r2, r3, r12, lr}
    mov   r0, r3
    mov   r1, #0
    ldr   r12, =film_naam
    bl    fx_ver
    cmp   r0, #0
    strne r0, [sp, #8]
    pop   {r0, r1, r2, r3, r12, lr}
    bxne  lr
    ldr   r12, =FX_VERDER
    ldr   pc, [r12]
    .global h_fx_detail
h_fx_detail:
    push  {r2, r3}
    mov   r0, r3
    mov   r1, #1
    ldr   r12, =film_naam
    bl    fx_ver
    pop   {r2, r3}
    movs  r2, r0
    ldreq r12, =FX_VERDER
    ldreq pc, [r12, #4]
    mov   r0, #6
    mov   r1, #0xa
    ldr   r12, =0x1433604
    blx   r12
    pop   {fp, pc}
    .ltorg
