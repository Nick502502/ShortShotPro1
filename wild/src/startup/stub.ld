ENTRY(_start)
SECTIONS {
    . = 0x01f00000;
    .text : { KEEP(*(.text.start)) *(.text*) *(.rodata*) *(.data*) . = ALIGN(4); }
    .bss 0x01f20000 (NOLOAD) : { __bss_start = .; *(.bss*) *(COMMON) . = ALIGN(4); __bss_end = .; }
    /DISCARD/ : { *(.ARM.exidx*) *(.comment) *(.ARM.attributes) }
}
