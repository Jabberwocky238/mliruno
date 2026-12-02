#include <stdio.h>
int main(void) {
    double x = 3.25, y = -1.5;
    float f = 2.5f, g = 0.125f;
    printf("%.6f %.6f %.6f %.6f\n", x + y, x - y, x * y, x / y);
    printf("%.6f %.6f %.6f %.6f\n", (double)(f + g), (double)(f * g), (double)(f / g), (double)(-f));
    printf("%d %d %lld %u\n", (int)x, (int)y, (long long)(x * 1e9), (unsigned)(f * 100));
    printf("%.6f %.6f\n", (double)(float)x, (double)123456789);
    printf("%d %d %d %d\n", x < y, x > y, x == 3.25, f != g);
    return 0;
}
