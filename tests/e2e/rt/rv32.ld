/* The bare RV32 programs' layout under qemu-riscv32: one flat image from 0x10000, loaded as is
   (nothing to copy from flash), with the heap in .bss (rt/rv32.c). */
ENTRY(_start)
SECTIONS {
    . = 0x10000;
    .text : { *(.text._start) *(.text .text.*) }
    .rodata : { *(.rodata .rodata.* .srodata .srodata.*) }
    . = ALIGN(4096);
    .init_array : { PROVIDE(__init_array_start = .); KEEP(*(SORT(.init_array.*))) KEEP(*(.init_array)) PROVIDE(__init_array_end = .); }
    .fini_array : { PROVIDE(__fini_array_start = .); KEEP(*(.fini_array)); PROVIDE(__fini_array_end = .); }
    .data : { *(.data .data.*) }
    .sdata : { __global_pointer$ = . + 0x800; *(.sdata .sdata.*) }
    .tdata : { PROVIDE(__tls_base = .); *(.tdata .tdata.*) }
    .tbss : { *(.tbss .tbss.*) }
    .bss : { PROVIDE(__bss_start = .); *(.sbss .sbss.* .bss .bss.* COMMON) PROVIDE(__bss_end = .); }
    PROVIDE(__heap_start = .);
    PROVIDE(__heap_end = .);
    PROVIDE(__stack = .);
    /DISCARD/ : { *(.note.*) *(.comment) }
}
