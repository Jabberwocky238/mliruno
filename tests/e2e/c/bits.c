#include <stdio.h>
#include <stdint.h>
int main(void) {
    uint64_t x = 0x0123456789abcdefULL;
    uint32_t y = 0xf0f00f0fu;
    printf("%d %d %d %d\n", __builtin_popcountll(x), __builtin_clzll(x), __builtin_ctzll(x), __builtin_popcount(y));
    printf("%llx %x\n", (unsigned long long)__builtin_bswap64(x), __builtin_bswap32(y));
    uint32_t r = (y << 7) | (y >> 25);
    printf("%x %d %d\n", r, __builtin_clz(y), __builtin_ctz(y));
    int64_t m = -5;
    printf("%lld %lld\n", (long long)(m >> 1), (long long)((uint64_t)m >> 60));
    return 0;
}
