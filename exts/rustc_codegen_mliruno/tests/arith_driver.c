#include <stdio.h>
/* core 的 panic 路径引用它（-Cpanic=abort 下不会调用） */
void rust_eh_personality(void) {}
#include <stdint.h>
uint32_t ovf(int64_t, int64_t); int64_t wrap(int64_t, int64_t); int32_t ord(int32_t, int32_t); uint64_t big(uint64_t);
int main(void) {
    int64_t v[] = {0, 1, -1, 2, 100, 127, -128, 255, 30000, -40000, 65535, 1LL << 31, -(1LL << 31), 1LL << 40,
                   INT64_MAX, INT64_MIN, 0x123456789LL, -3};
    int n = sizeof v / sizeof v[0];
    unsigned long long h = 0;
    for (int i = 0; i < n; i++)
        for (int j = 0; j < n; j++) {
            h = h * 1000003ULL + ovf(v[i], v[j]);
            h = h * 1000003ULL + (unsigned long long)wrap(v[i], v[j]);
            h = h * 1000003ULL + (unsigned)ord((int32_t)v[i], (int32_t)v[j]);
        }
    printf("%llx %llx\n", h, (unsigned long long)big(12345));
    return 0;
}
