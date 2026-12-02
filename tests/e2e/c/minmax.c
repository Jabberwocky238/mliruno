#include <stdio.h>
#include <stdlib.h>
#include <math.h>
static int imin(int a, int b) { return a < b ? a : b; }
static unsigned umax(unsigned a, unsigned b) { return a > b ? a : b; }
int main(void) {
    printf("%d %u %d %ld\n", imin(-3, 4), umax(3u, 0xffffffffu), abs(-17), labs(-123456789L));
    printf("%.3f %.3f %.3f %.3f %.3f\n", fmin(1.5, -2.0), fmax(1.5, -2.0), copysign(3.0, -0.0), fabs(-2.25), fma(2.0, 3.0, 0.5));
    printf("%.3f %.3f %.3f %.3f\n", floor(-2.5), ceil(-2.5), trunc(-2.5), sqrt(2.0));
    return 0;
}
