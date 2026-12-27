/* Eigen code in het vulgebied 0xff van de lader (0x14c80-0x1b000), zelfde plaats als meetkaart 2. */
ENTRY(STAND)
PHDRS { mod PT_LOAD FLAGS(7); }
SECTIONS
{
  . = 0x15000;
  .mod : {
    VAST_BEGIN = .;
    KEEP(*(.text.hooks))
    *(.text .text.*)
    . = ALIGN(4);
    *(.rodata .rodata.*)
    . = ALIGN(64);
    VAST_EINDE = .;
    KEEP(*(.mod_stand))
    . = ALIGN(64);
    *(.data .data.*)
    *(.bss .bss.* COMMON)
    . = ALIGN(64);
  } :mod
  MOD_EINDE = .;
  ASSERT(MOD_EINDE <= 0x1b000, "past niet in het vulgebied")
  /DISCARD/ : { *(.ARM.exidx*) *(.ARM.extab*) *(.ARM.attributes) *(.comment) *(.note*) }
}
