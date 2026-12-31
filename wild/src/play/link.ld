/* eigen stuk van module play in sectie 6: 0x1540800-0x155edb0 */
INCLUDE camera.ld
PHDRS { m PT_LOAD FLAGS(7); }
SECTIONS {
  . = 0x1540800;
  .m : { KEEP(*(.ingang .ingang.*)) *(.text .text.*) . = ALIGN(4); *(.rodata .rodata.*) *(.data .data.*) . = ALIGN(4); } :m
  PLAY_EINDE = .;
  .leeg : { *(.bss .bss.*) }
  ASSERT(SIZEOF(.leeg) == 0, "geen eigen werkgegevens hier")
  ASSERT(PLAY_EINDE <= 0x155edb0, "te groot")
  /DISCARD/ : { *(.ARM.exidx*) *(.ARM.extab*) *(.ARM.attributes) *(.comment) *(.note*) }
}
