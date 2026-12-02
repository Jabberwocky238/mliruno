#include <stdio.h>
#include <stdint.h>
int main(void) {
    int64_t a = 123456789, b = -98765;
    int32_t c = 40000, d = -7;
    uint32_t e = 0xdeadbeefu;
    printf("%lld %lld %lld %lld %lld\n", (long long)(a + b), (long long)(a - b), (long long)(a * b), (long long)(a / b), (long long)(a % b));
    printf("%d %d %d %d\n", c * d, c / d, c % d, c >> 3);
    printf("%u %u %u %u\n", e >> 7, e << 5, e / 13u, e % 13u);
    printf("%d %d %d\n", (int8_t)200, (int16_t)70000, (uint8_t)-1);
    return 0;
}
