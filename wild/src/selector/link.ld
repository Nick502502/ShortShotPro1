/* sectie 4, vrij na ovf14 (0x8ec800-0x8ed4d4). Teksten in Latin-1 op 0x8d2a80: in het gebied dat de tekstfunctie van de recepten als eigen tekst kent. */
ENTRY(h_toets)
SECTIONS {
  .code 0x8ec800 : { KEEP(*(.haken)) *(.text .text.*) *(.rodata .rodata.*) . = ALIGN(4); KEEP(*(.gegevens)) *(.data .data.*) . = ALIGN(4); *(.bss .bss.* COMMON) . = ALIGN(4); BYTE(0) BYTE(0) BYTE(0) BYTE(0) EIND = .; }
  ASSERT(EIND <= 0x8ed4d4, "past niet")
  .tekst 0x8d2a80 : { KEEP(*(.tekst*)) . = ALIGN(4); TEKST_EIND = .; }
  ASSERT(TEKST_EIND <= 0x8d2b00, "teksten passen niet")
  /DISCARD/ : { *(.ARM.exidx*) *(.ARM.extab*) *(.ARM.attributes) *(.comment) *(.note*) }
}
