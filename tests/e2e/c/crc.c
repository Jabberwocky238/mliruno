#include <stdio.h>
#include <stdint.h>
#include <string.h>
static uint32_t crc32(const uint8_t *p, size_t n) {
    uint32_t c = 0xffffffffu;
    for (size_t i = 0; i < n; i++) { c ^= p[i]; for (int k = 0; k < 8; k++) c = (c >> 1) ^ (0xedb88320u & -(c & 1)); }
    return ~c;
}
int main(void) {
    const char *s = "The quick brown fox jumps over the lazy dog";
    printf("%08x %08x\n", crc32((const uint8_t *)s, strlen(s)), crc32((const uint8_t *)"", 0));
    return 0;
}
