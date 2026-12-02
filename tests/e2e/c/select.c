#include <stdio.h>
static int clamp(int x, int lo, int hi) { return x < lo ? lo : x > hi ? hi : x; }
static double sel(double a, double b, int c) { return c ? a : b; }
int main(void) {
    int s = 0;
    for (int i = -50; i < 50; i += 7) s += clamp(i, -20, 30);
    printf("%d %.2f %.2f %d\n", s, sel(1.25, 2.5, 1), sel(1.25, 2.5, 0), (s & 1) ? s * 3 : s / 2);
    return 0;
}
