ENTRY(blad_tekenen)
EXTERN(film_uitleg wb_uitleg filmkeuze s_brandpunt submenurand vraagrand s_reset s_format s_custom adapterlijst voet_opgelegd s_opname s_film s_f s_film_kort s_weergave_kort s_setup s_auteur s_scherp s_zoekerkeuze s_flits s_iso_auto s_wissen s_bracket s_fn s_disp s_adapter s_witbalans s_q s_q_film fn_terug overgang_einde overgang_starten vlag_c keus_zicht keus_rij keus_aantal_c rijnummer aantal_rijen)
PHDRS { mod PT_LOAD FLAGS(5); }
FORMAT_ZIN = 0xb698; K_FN_EINDE = 0x3564c; K_FN_RIJEN = 0x35694; K_FILM_EINDE = 0x35ab0; K_FILM_TEKST = 0x35aa0; K_FILM_CEL = 0x353ac; K_FILM_UIT = 0x35a90;
SECTIONS { . = 0x156d000; .mod : { KEEP(*(.text.in)) *(.text .text.*) . = ALIGN(4); *(.rodata .rodata.*) . = ALIGN(4); } :mod
 .verboden : { *(.data .data.*) *(.bss .bss.*) } :mod  /DISCARD/ : { *(.ARM.*) *(.comment) *(.note*) } }
ASSERT(SIZEOF(.verboden) == 0, "geen eigen geheugen")
ASSERT(. < 0x15a0000, "te groot")
