#include <stdio.h>
static long add_asm(long a, long b) {
    long r;
#if defined(__aarch64__)
    __asm__("add %0, %1, %2" : "=r"(r) : "r"(a), "r"(b));
#elif defined(__x86_64__)
    __asm__("lea (%1,%2), %0" : "=r"(r) : "r"(a), "r"(b));
#elif defined(__i386__)
    __asm__("lea (%1,%2), %0" : "=r"(r) : "r"(a), "r"(b));
#elif defined(__mips__)
    __asm__("addu %0, %1, %2" : "=r"(r) : "r"(a), "r"(b));
#elif defined(__riscv)
    __asm__("add %0, %1, %2" : "=r"(r) : "r"(a), "r"(b));
#else
    r = a + b;
#endif
    return r;
}
int main(void) { printf("%ld\n", add_asm(40, 2)); return 0; }
