#include <stdio.h>
static unsigned seed = 12345;
static unsigned rnd(void) { seed = seed * 1103515245u + 12345u; return (seed >> 16) & 0x7fff; }
static void quick(int *v, int lo, int hi) {
    if (lo >= hi) return;
    int p = v[(lo + hi) / 2], i = lo, j = hi;
    while (i <= j) { while (v[i] < p) i++; while (v[j] > p) j--; if (i <= j) { int t = v[i]; v[i] = v[j]; v[j] = t; i++; j--; } }
    quick(v, lo, j); quick(v, i, hi);
}
int main(void) {
    static int v[2000];
    for (int i = 0; i < 2000; i++) v[i] = (int)rnd() - 16000;
    quick(v, 0, 1999);
    int ok = 1; long long s = 0;
    for (int i = 1; i < 2000; i++) { ok &= v[i - 1] <= v[i]; s += (long long)v[i] * i; }
    printf("%d %d %d %lld\n", ok, v[0], v[1999], s);
    return 0;
}
