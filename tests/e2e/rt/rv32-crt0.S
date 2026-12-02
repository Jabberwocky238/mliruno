/* The bare RV32 programs' entry under qemu-riscv32 (Linux user mode): the stack qemu set up is
   kept, the global pointer set, .bss cleared by picolibc's own init, then main and exit. */
    .section .text._start
    .globl _start
_start:
    .option push
    .option norelax
    la gp, __global_pointer$
    .option pop
    call __libc_init_array
    lw a0, 0(sp)
    addi a1, sp, 4
    call main
    call exit
1:  j 1b
