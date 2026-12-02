#include <stdio.h>
static long loop(long n, long acc) { if (n == 0) return acc; return loop(n - 1, acc + n); }
static int even(int n);
static int odd(int n) { return n == 0 ? 0 : even(n - 1); }
static int even(int n) { return n == 0 ? 1 : odd(n - 1); }
int main(void) {
    printf("%ld %d %d\n", loop(10000, 0), even(1000), odd(777));
    return 0;
}
