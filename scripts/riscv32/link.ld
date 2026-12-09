/* 裸机风格的链接脚本：uno-ld（mlirtarget 的链接器）与 ld.lld 对拍布局（run.sh 的 lds_ 变体） */
ENTRY(_start)
SECTIONS {
  . = 0x10000;
  .text : { *(.text.start) *(.text*) }
  . = ALIGN(0x1000);
  .data : { *(.data*) *(.sdata*) }
  .bss : { *(.sbss*) *(.bss*) *(COMMON) }
  /DISCARD/ : { *(.comment) *(.note*) }
  . = ALIGN(16);
  . = . + 0x1000;
  __stack_top = .;
  PROVIDE(__unused = 1);
}
