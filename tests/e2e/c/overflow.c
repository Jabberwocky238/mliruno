#include <stdio.h>
#include <limits.h>
int main(void) {
    int r; long l; unsigned u;
    int o1 = __builtin_add_overflow(INT_MAX, 1, &r);
    int o2 = __builtin_mul_overflow(LONG_MAX / 2, 3L, &l);
    int o3 = __builtin_sub_overflow(0u, 1u, &u);
    int o4 = __builtin_add_overflow(1, 2, &r);
    printf("%d %d %d %d %d %u\n", o1, o2, o3, o4, r, u);
    return 0;
}
