#include <stdio.h>
typedef unsigned __int128 u128;
typedef __int128 i128;
static void put(u128 v) { char buf[48]; int i = 47; buf[i] = 0; do { buf[--i] = '0' + (int)(v % 10); v /= 10; } while (v); fputs(buf + i, stdout); }
int main(void) {
    u128 a = (u128)0xffffffffffffffffULL * 0xfffffffffULL;
    i128 b = -(i128)a / 7;
    put(a); putchar(' ');
    put((u128)(-b)); putchar(' ');
    put(a >> 70); putchar(' ');
    put((a << 3) ^ a); putchar('\n');
    return 0;
}
