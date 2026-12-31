/* eigen stuk van sectie 6 voor module opname */
ENTRY(onderdeel)
PHDRS { mod PT_LOAD FLAGS(7); }
SECTIONS
{
  . = 0x151bb50;
  .mod : { KEEP(*(.ingang .ingang.*)) *(.text .text.*) . = ALIGN(4); *(.rodata .rodata.*) . = ALIGN(16); *(.data .data.*) *(.bss .bss.* COMMON) . = ALIGN(4); } :mod
  EIND = .;
  ASSERT(EIND <= 0x1540000, "past niet")
  /DISCARD/ : { *(.ARM.exidx*) *(.ARM.extab*) *(.ARM.attributes) *(.comment) *(.note*) }
}
