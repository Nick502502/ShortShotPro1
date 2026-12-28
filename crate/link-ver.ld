/* Kenmerk bewerk: zoals gedeeld/link.ld, maar het receptenblad (src/blad.rs, op een klein vast deel na) staat achteraan in STIJL.BIN. Dat adres = het einde van de menustijl
   en wordt bij het bouwen van de kaart ingevuld (RECEPT_BASIS, onze/bewerken.py). ffboot.bin houdt zo plaats over. Tellers en tabellen die wijzigen blijven op 0x35000. */
ENTRY(STAND)
PHDRS { mod PT_LOAD FLAGS(7); ver PT_LOAD FLAGS(5); }
SECTIONS
{
  . = RECEPT_BASIS;
  .ver : {
    VER_BEGIN = .;
    *(.text.*6xp1rec4blad* .text.blad_* .text.*6xp1rec4film* .text.film_*)
    . = ALIGN(4);
    *(.rodata.*6xp1rec4blad* .rodata.VELDEN .rodata.TITELS .rodata.*6xp1rec4film* .rodata.FILM_*)
    . = ALIGN(64);
    VER_EINDE = .;
  } :ver
  INCLUDE mod.ld
}
