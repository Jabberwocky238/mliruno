#include <stdio.h>
static long many(long a, long b, long c, long d, long e, long f, long g, long h, long i, long j, double x, double y, double z, double w, double u, double v, double p, double q, double r) {
    return a + b * 2 + c * 3 + d * 4 + e * 5 + f * 6 + g * 7 + h * 8 + i * 9 + j * 10 + (long)(x + y + z + w + u + v + p + q + r);
}
int main(void) {
    signed char big[20000];
    for (int i = 0; i < 20000; i++) big[i] = (signed char)(i & 0x7f) - 64;
    long s = 0;
    for (int i = 0; i < 20000; i += 97) s += big[i];
    printf("%ld %ld\n", s, many(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 0.5, 0.5, 1, 1, 1, 1, 1, 1, 1));
    return 0;
}
