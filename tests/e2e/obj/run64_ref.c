/* run.mlir's functions in C, wrapping as the llvm dialect's integers do. */
#include <math.h>
#include <stdint.h>

int64_t twice(int64_t);

int64_t poly(int64_t a, int64_t b) { return (int64_t)(((uint64_t)a * (uint64_t)a + (uint64_t)b * 3u) ^ (uint64_t)(a - b)); }
int64_t sum(int64_t n) { int64_t acc = 0; for (int64_t i = 0; i < n; i++) acc += i; return acc; }
int64_t divs(int64_t a, int64_t b) { return (a / b) * 1000 + a % b; }
int32_t narrow(int32_t a, int32_t b) { return (a < b) + ((int32_t)((uint32_t)a + (uint32_t)b) >> 1); }
double fmax(double a, double b) { return (a > b ? a : b) * 2.0; }
int64_t unordered(double a, double b) { return isunordered(a, b); }
double calls(int64_t n, double y) { return (double)(int64_t)(hypot((double)twice(n), y) * 1000.0); }
int64_t memory(int64_t *p, int64_t n) { int64_t acc = 0; for (int64_t i = 0; i < n; i++) { acc += p[i]; p[i] += p[i]; } return acc; }
int64_t bytes(uint8_t *p) { int64_t s = (int64_t)p[0] + p[1]; p[2] = (uint8_t)s; return s; }
int64_t pressure(int64_t x) {
    uint64_t v[20];
    for (int k = 0; k < 20; k++) v[k] = (uint64_t)x * (uint64_t)(k + 1);
    uint64_t acc = v[0];
    for (int i = 1; i < 20; i++) acc = (acc ^ v[i]) + v[20 - i];
    return (int64_t)acc;
}
double across(int64_t n, double y) {
    int64_t a = n * 7;
    double h = y * y;
    int64_t u = twice(twice(n));
    double p = hypot(y, y);
    return ((double)(a + u) + h) + p;
}
double fsum(int64_t n, double step) { double acc = 0.0; for (int64_t i = 0; i < n; i++) acc = acc + (double)i * step; return acc; }
int64_t locals(int64_t n) { int64_t acc = 0; for (int64_t i = 0; i < n; i++) acc += i; return acc; }
