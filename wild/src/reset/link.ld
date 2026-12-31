/* module reset15: 0x8e6c00-0x8e7190 in sectie 4 (vrijgemaakt door wild-start; altijd geladen) */
ENTRY(reset_alles)
PHDRS { mod PT_LOAD FLAGS(7); }
SECTIONS
{
  . = 0x8e6c00;
  .mod : { KEEP(*(.lijst)) KEEP(*(.text .text.*)) . = ALIGN(4); *(.rodata .rodata.*) . = ALIGN(4); } :mod
  EIND = .;
  ASSERT(EIND <= 0x8e7190, "past niet")
  .fout : { *(.data .data.*) *(.bss .bss.* COMMON) }
  ASSERT(SIZEOF(.fout) == 0, "geen eigen werkgeheugen")
  /DISCARD/ : { *(.ARM.exidx*) *(.ARM.extab*) *(.ARM.attributes) *(.comment) *(.note*) }
}
