/* sectie 4, vrij na ovf14: zie */
ENTRY(h_toets)
SECTIONS {
  .code 0x8ebc40 : { KEEP(*(.haken)) *(.text .text.*) *(.rodata .rodata.*) . = ALIGN(4); *(.data .data.* .bss .bss.* COMMON) . = ALIGN(4); BYTE(0) BYTE(0) BYTE(0) BYTE(0) EIND = .; }
  ASSERT(EIND <= 0x8ec140, "past niet")
  /DISCARD/ : { *(.ARM.exidx*) *(.ARM.extab*) *(.ARM.attributes) *(.comment) *(.note*) }
}
