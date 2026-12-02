/* What picolibc needs from an OS, written against qemu-riscv32's Linux syscalls: stdout and stderr
   through write(2), exit through exit_group(2), a fixed heap for malloc. */
#include <stdio.h>
#include <stdlib.h>
#include <errno.h>

static long sys3(long n, long a, long b, long c) {
    register long a0 __asm__("a0") = a;
    register long a1 __asm__("a1") = b;
    register long a2 __asm__("a2") = c;
    register long a7 __asm__("a7") = n;
    __asm__ volatile("ecall" : "+r"(a0) : "r"(a1), "r"(a2), "r"(a7) : "memory");
    return a0;
}

static int put(char c, FILE *f) {
    (void)f;
    sys3(64, 1, (long)&c, 1);
    return (unsigned char)c;
}

static FILE out = FDEV_SETUP_STREAM(put, NULL, NULL, _FDEV_SETUP_WRITE);
FILE *const stdout = &out;
FILE *const stderr = &out;
FILE *const stdin = NULL;

void _exit(int code) {
    sys3(94, code, 0, 0);
    for (;;) {}
}

static char heap[1 << 22];
static char *brk_at = heap;
void *sbrk(ptrdiff_t n) {
    if (brk_at + n > heap + sizeof heap) { errno = ENOMEM; return (void *)-1; }
    char *p = brk_at;
    brk_at += n;
    return p;
}
