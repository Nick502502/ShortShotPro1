/* Vast adres in het gat tussen section-5-BSS (einde 0x14162c0) en section-6 (0x1420000).
   MOD_BASE en MOD_SIZE komen uit symbols.ld (patch.json). */
ENTRY(MOD_STATUS)
PHDRS { mod PT_LOAD FLAGS(7); }   /* geen ELF-koppen in het segment */
SECTIONS
{
  . = MOD_BASE;
  .mod : {
    KEEP(*(.mod_status))      /* altijd op MOD_BASE + 0, 64 bytes */
    . = ALIGN(64);
    KEEP(*(.text.hooks))
    *(.text .text.*)
    . = ALIGN(4);
    *(.rodata .rodata.*)
    . = ALIGN(64);
    *(.data .data.*)
    *(.bss .bss.* COMMON)     /* als nullen in het blob: niemand wist BSS voor ons */
    . = ALIGN(4);
  } :mod
  MOD_END = .;
  ASSERT(MOD_END <= MOD_BASE + MOD_SIZE, "blob past niet in het gereserveerde gat")
  ASSERT(MOD_STATUS == MOD_BASE, "statusblok staat niet vooraan")
  /DISCARD/ : { *(.ARM.exidx*) *(.ARM.extab*) *(.ARM.attributes) *(.comment) *(.note*) }
}
