// CRC-32 bit by bit and by table, Adler-32, FNV: shifts, xors, byte loads.
#include <stdint.h>
#include <stdio.h>
#define N (1 << 20)
static uint8_t data[N];
static uint32_t table[256];
int main(void) {
    for (int i = 0; i < N; i++) data[i] = (uint8_t)(i * 2654435761u >> 24);
    for (uint32_t i = 0; i < 256; i++) {
        uint32_t c = i;
        for (int k = 0; k < 8; k++) c = c & 1 ? 0xedb88320u ^ (c >> 1) : c >> 1;
        table[i] = c;
    }
    uint32_t crc = 0, bits = 0, a = 1, b = 0, f = 2166136261u;
    for (int r = 0; r < 40; r++) {
        crc = ~0u;
        for (int i = 0; i < N; i++) crc = table[(crc ^ data[i]) & 255] ^ (crc >> 8);
        crc = ~crc;
        for (int i = 0; i < N; i++) { a = (a + data[i]) % 65521; b = (b + a) % 65521; f = (f ^ data[i]) * 16777619u; }
    }
    bits = ~0u;
    for (int i = 0; i < N; i++) {
        bits ^= data[i];
        for (int k = 0; k < 8; k++) bits = (bits >> 1) ^ (0xedb88320u & -(bits & 1));
    }
    printf("%08x %08x %08x %08x\n", crc, ~bits, b << 16 | a, f);
    return 0;
}
