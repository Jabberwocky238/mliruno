// Quicksort and a heap sort of pseudo-random ints: compares, branches, swaps, recursion.
#include <stdint.h>
#include <stdio.h>
#define N 2000000
static int32_t v[N], w[N];
static uint32_t seed = 12345;
static uint32_t rnd(void) { seed = seed * 1103515245u + 12345u; return seed >> 1; }
static void qs(int32_t *a, int lo, int hi) {
    while (lo < hi) {
        int32_t p = a[(lo + hi) / 2]; int i = lo, j = hi;
        while (i <= j) {
            while (a[i] < p) i++;
            while (a[j] > p) j--;
            if (i <= j) { int32_t t = a[i]; a[i] = a[j]; a[j] = t; i++; j--; }
        }
        if (j - lo < hi - i) { qs(a, lo, j); lo = i; } else { qs(a, i, hi); hi = j; }
    }
}
static void sift(int32_t *a, int i, int n) {
    for (;;) {
        int l = 2 * i + 1, m = i;
        if (l < n && a[l] > a[m]) m = l;
        if (l + 1 < n && a[l + 1] > a[m]) m = l + 1;
        if (m == i) return;
        int32_t t = a[i]; a[i] = a[m]; a[m] = t; i = m;
    }
}
int main(void) {
    for (int i = 0; i < N; i++) w[i] = v[i] = (int32_t)(rnd() % 1000000) - 500000;
    qs(v, 0, N - 1);
    for (int i = N / 2 - 1; i >= 0; i--) sift(w, i, N);
    for (int n = N - 1; n > 0; n--) { int32_t t = w[0]; w[0] = w[n]; w[n] = t; sift(w, 0, n); }
    uint64_t h = 0;
    for (int i = 0; i < N; i++) { if (v[i] != w[i]) return 1; h = h * 31 + (uint32_t)v[i]; }
    printf("%llu\n", (unsigned long long)h);
    return 0;
}
