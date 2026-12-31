/* module ovf14: 0x8e9c40-0x8ebc40 in sectie 4 (code vooraan, instellingen en werkgegevens op vaste plaats achteraan) */
ENTRY(toets)
PHDRS { mod PT_LOAD FLAGS(7); }
SECTIONS
{
  . = 0x8e9c40;
  .mod : { KEEP(*(.text .text.*)) . = ALIGN(4); *(.rodata .rodata.*) . = ALIGN(4); } :mod
  EIND = .;
  ASSERT(EIND <= 0x8eba00, "past niet")
  .fout : { *(.data .data.*) *(.bss .bss.* COMMON) }
  ASSERT(SIZEOF(.fout) == 0, "gegevens horen in Stand")
  /DISCARD/ : { *(.ARM.exidx*) *(.ARM.extab*) *(.ARM.attributes) *(.comment) *(.note*) }
}
