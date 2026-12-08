/* 裸机启动与输出（qemu-riscv32 用户态，Linux 系统调用：write = 64、exit = 93），不用 libc */
typedef unsigned int u32;

static long sys(long n, long a, long b, long c) {
    register long a0 __asm__("a0") = a, a1 __asm__("a1") = b, a2 __asm__("a2") = c, a7 __asm__("a7") = n;
    __asm__ volatile("ecall" : "+r"(a0) : "r"(a1), "r"(a2), "r"(a7) : "memory");
    return a0;
}

void put(const char *s) {
    long n = 0;
    while (s[n]) n++;
    sys(64, 1, (long)s, n);
}

/* 十六进制打印一个 32 位值，后跟换行 */
void hex(u32 v) {
    char b[11];
    b[0] = '0';
    b[1] = 'x';
    for (int i = 0; i < 8; i++) b[2 + i] = "0123456789abcdef"[(v >> (28 - 4 * i)) & 15];
    b[10] = '\n';
    sys(64, 1, (long)b, 11);
}

void hexd(double d) {
    union { double d; u32 w[2]; } u = { d };
    hex(u.w[1]);
    hex(u.w[0]);
}

void hexf(float f) {
    union { float f; u32 w; } u = { f };
    hex(u.w);
}

int run(void);

__attribute__((naked, noreturn)) void _start(void) {
    __asm__ volatile("call run\n li a7, 93\n ecall");
}
