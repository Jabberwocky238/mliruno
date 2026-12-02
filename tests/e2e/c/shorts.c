#include <stdio.h>
#include <stdint.h>
int main(void) {
    int8_t a = -100; uint8_t b = 250; int16_t c = -30000; uint16_t d = 65000;
    a += 50; b += 10; c -= 5000; d += 1000;
    int8_t arr[5] = {-1, 2, -3, 4, -5};
    int s = 0;
    for (int i = 0; i < 5; i++) s += arr[i] * (int)b;
    printf("%d %u %d %u %d %d\n", a, b, c, d, s, (int16_t)(a * c));
    return 0;
}
