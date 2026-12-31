/* sectie 4, vrij na loep15: zie */
ENTRY(gewoon)
SECTIONS {
  .code 0x8e9070 : { *(.text .text.*) *(.rodata .rodata.*) . = ALIGN(4); EIND = .; }
  ASSERT(EIND <= 0x8e9270, "past niet")
  /DISCARD/ : { *(.ARM.exidx*) *(.ARM.extab*) *(.ARM.attributes) *(.comment) *(.note*) }
}
