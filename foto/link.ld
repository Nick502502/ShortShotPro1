/* Achter de gegevens van de menustijl in STIJL.BIN; het adres (BASIS) volgt uit hun lengte en komt van onze/foto.py. */
ENTRY(KOP)
PHDRS { mod PT_LOAD FLAGS(7); }
SECTIONS
{
  . = BASIS;
  .mod : {
    KEEP(*(.mod_kop))
    . = ALIGN(64);
    KEEP(*(.text.hooks))
    *(.text .text.*)
    . = ALIGN(4);
    *(.rodata .rodata.*)
    . = ALIGN(64);
    *(.data .data.*)
    *(.bss .bss.* COMMON)
    . = ALIGN(64);
  } :mod
  /DISCARD/ : { *(.ARM.exidx*) *(.ARM.extab*) *(.ARM.attributes) *(.comment) *(.note*) }
}
