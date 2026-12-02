#include <stdio.h>
#include <stdint.h>
int main(void) {
    double vals[] = {-2.75, -0.5, 0.0, 1.999, 4294967295.0, 1e10};
    for (int i = 0; i < 6; i++) {
        double v = vals[i];
        printf("%lld %llu %d %.3f\n", (long long)v, v >= 0 ? (unsigned long long)v : 0ULL, (v > -2147483648.0 && v < 2147483647.0) ? (int)(float)v : -1, (double)(int64_t)(v * 3));
    }
    uint64_t big = 18446744073709551000ULL;
    printf("%.1f %.1f %.6f\n", (double)big, (double)(float)big, (double)(int32_t)-123 / 7);
    return 0;
}
