ENTRY(tabel_in)
SECTIONS {
    . = 0x9000;
    .text : { KEEP(*(.text.start)) *(.text*) *(.rodata*) *(.data*) *(.bss*) *(COMMON) . = ALIGN(4); }
    /DISCARD/ : { *(.ARM.exidx*) *(.comment) *(.ARM.attributes) }
}
