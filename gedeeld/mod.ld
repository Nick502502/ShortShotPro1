/* Inhoud van een blok eigen code in het vulgebied van de lader; voor crate/, bv/, ef/ en stijl/keten/starter/ (ook link-ver.ld van crate/ gebruikt dit).
   BASIS en GRENS komen uit build.rs van elk deel; onze/geheugenkaart.py toetst ze bij het bouwen van de kaart. Zonder .bss-stuk apart: alles staat als bytes in het bestand. */
  . = BASIS;
  .mod : {
    KEEP(*(.mod_stand))
    . = ALIGN(64);
    KEEP(*(.mod_stand2))
    KEEP(*(.text.hooks))
    *(.text .text.*)
    CODE_EINDE = .;
    . = ALIGN(4);
    TEKST_BEGIN = .; KEEP(*(.tekst)) TEKST_EINDE = .;          /* enkel ef/: de eigen menuteksten bij elkaar */
    . = ALIGN(4);
    *(.rodata .rodata.*)
    . = ALIGN(64);
    *(.data .data.*)
    *(.bss .bss.* COMMON)
    . = ALIGN(64);
  } :mod
  MOD_EINDE = .;
  ASSERT(MOD_EINDE <= GRENS, "past niet in het vulgebied")
  /DISCARD/ : { *(.ARM.exidx*) *(.ARM.extab*) *(.ARM.attributes) *(.comment) *(.note*) }
