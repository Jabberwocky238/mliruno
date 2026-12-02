#include <stdio.h>
struct flags { unsigned a : 3; unsigned b : 5; signed c : 4; unsigned d : 20; };
union pun { float f; unsigned u; unsigned char bytes[4]; };
int main(void) {
    struct flags f = {5, 17, -3, 123456};
    f.a += 3; f.c -= 1; f.d ^= 0xfffff;
    union pun p; p.f = 1.0f;
    printf("%u %u %d %u %08x %u\n", f.a, f.b, f.c, f.d, p.u, (unsigned)sizeof f);
    return 0;
}
