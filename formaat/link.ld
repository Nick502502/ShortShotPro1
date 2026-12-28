/* Achteraan in STIJL.BIN; het adres (BASIS) volgt uit de lengte ervoor en komt van onze/formaat.py. */
ENTRY(KOP)
PHDRS { mod PT_LOAD FLAGS(7); }
SECTIONS
{
  . = BASIS;
  .mod : {
    KEEP(*(.mod_kop))
    . = ALIGN(64);
    *(.text .text.*)
    . = ALIGN(4);
    *(.rodata .rodata.*)
    . = ALIGN(64);
    *(.data .data.*)
    *(.bss .bss.* COMMON)
    . = ALIGN(64);
    EINDE = .;
  } :mod
  /DISCARD/ : { *(.ARM.exidx*) *(.ARM.extab*) *(.ARM.attributes) *(.comment) *(.note*) }
}
