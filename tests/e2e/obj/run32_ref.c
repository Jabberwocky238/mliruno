/* run32.mlir's functions in C, wrapping as the llvm dialect's integers do. */
#include <stdint.h>

int32_t twice(int32_t);

int32_t poly(int32_t a, int32_t b) { return (int32_t)(((uint32_t)a * (uint32_t)a + (uint32_t)b * 3u) ^ ((uint32_t)a - (uint32_t)b)); }
int32_t sum(int32_t n) { uint32_t acc = 0; for (int32_t i = 0; i < n; i++) acc += (uint32_t)i; return (int32_t)acc; }
int32_t fib(int32_t n) { uint32_t a = 0, b = 1; for (uint32_t i = 0; i < (uint32_t)n; i++) { uint32_t s = a + b; a = b; b = s; } return (int32_t)a; }
int32_t swap(int32_t n, int32_t x, int32_t y) { for (int32_t i = 0; i < n; i++) { int32_t t = x; x = y; y = t; } return (int32_t)((uint32_t)x - (uint32_t)y); }
int32_t divs(int32_t a, int32_t b) { return (int32_t)((uint32_t)(a / b) * 1000u + (uint32_t)(a % b)); }
int32_t divu(int32_t a, int32_t b) { return (int32_t)((((uint32_t)a / (uint32_t)b) << 16) | ((uint32_t)a % (uint32_t)b)); }
int32_t narrow(int32_t a, int32_t b) { return (a < b) + ((int32_t)((uint32_t)a + (uint32_t)b) >> 1); }
int32_t bytediv(int8_t a, int8_t b) {
    int32_t w = (int8_t)(a / b);
    int32_t z = (uint8_t)(int8_t)(a >> 1);
    int32_t d = w - z;
    return (uint8_t)a <= (uint8_t)b ? d + 100000 : d;
}
int32_t calls(int32_t n) { return twice(twice(n) + 1) + n; }
int32_t memory(int32_t *p, int32_t n) { uint32_t acc = 0; for (int32_t i = 0; i < n; i++) { acc += (uint32_t)p[i]; p[i] = (int32_t)((uint32_t)p[i] * 2u); } return (int32_t)acc; }
int32_t bytes(uint8_t *p) {
    int32_t s = (int32_t)p[0] + p[1];
    p[2] = (uint8_t)s;
    int16_t h = (int16_t)(p[4] | p[5] << 8);
    return s + h;
}
int32_t locals(int32_t n) { uint32_t acc = 0; for (int32_t i = 0; i < n; i++) acc += (uint32_t)i; return (int32_t)acc; }
int32_t consts(int32_t a) {
    const int32_t big = 305419896, neg = -2049;
    uint32_t y = ((uint32_t)a ^ (uint32_t)big) + (uint32_t)neg;
    uint32_t o = (uint32_t)(a >= neg) | (uint32_t)((uint32_t)a > (uint32_t)big) << 1 | (uint32_t)(a != big) << 2 | 1u << 3
        | (uint32_t)(a <= big) << 4 | (uint32_t)((uint32_t)a >= (uint32_t)neg) << 5;
    return (int32_t)((y << 8) ^ o);
}
