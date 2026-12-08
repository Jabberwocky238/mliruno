#include <stdarg.h>
void hex(unsigned v);
long long call_va(int, double, long long, int);

// 参数种类按出现次序：第 1 个变参是 int 或 double 由 n 决定
long long vsum(int n, ...) {
    va_list ap;
    va_start(ap, n);
    long long acc = 0;
    if (n == 4) {
        int z = va_arg(ap, int);
        double x = va_arg(ap, double);
        long long y = va_arg(ap, long long);
        int k = va_arg(ap, int);
        acc = z * 1000 + (long long)(x * 16) + y * 3 + k;
    } else {
        double x = va_arg(ap, double);
        int z = va_arg(ap, int);
        long long y = va_arg(ap, long long);
        acc = (long long)(x * 8) - z + (y >> 3);
    }
    va_end(ap);
    return acc;
}

int run(void) {
    static const double xs[] = { 0.5, -2.25, 1e9 };
    for (int i = 0; i < 3; i++) {
        long long v = call_va(i - 1, xs[i], 0x1234567890LL * (i + 1), 42 + i);
        hex((unsigned)((unsigned long long)v >> 32)); hex((unsigned)v);
    }
    return 0;
}
