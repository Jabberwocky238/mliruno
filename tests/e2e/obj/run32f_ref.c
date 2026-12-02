/* run32f.mlir's functions in C. */
#include <math.h>
#include <stdint.h>

int32_t twice(int32_t);

double fmax(double a, double b) { return (a > b ? a : b) * 2.0; }
int32_t preds(double a, double b) {
    int u = isunordered(a, b);
    return u | (a == b) << 1 | !(a == b) << 2 | (a < b) << 3 | !(a < b) << 4 | (a <= b) << 5 | !(a <= b) << 6
        | (!u && a != b) << 7 | !u << 8;
}
double calls(int32_t n, double y) { return (double)(int32_t)(hypot((double)twice(n), y) * 1000.0); }
double fsum(int32_t n, double step) { double acc = 0.0; for (int32_t i = 0; i < n; i++) acc = acc + (double)i * step; return acc; }
double single(float x, int8_t b, float *p) {
    *p = x;
    float y = *p;
    float s = y * 0.5f + (float)b;
    return (double)-s;
}
float narrowing(double a, double b) { return (float)(a - b); }
