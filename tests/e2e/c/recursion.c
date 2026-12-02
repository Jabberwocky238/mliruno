#include <stdio.h>
static long fib(int n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); }
static unsigned ack(unsigned m, unsigned n) { return m == 0 ? n + 1 : n == 0 ? ack(m - 1, 1) : ack(m - 1, ack(m, n - 1)); }
static long long fact(int n) { return n <= 1 ? 1 : n * fact(n - 1); }
int main(void) {
    printf("%ld %u %lld\n", fib(25), ack(2, 3), fact(15));
    return 0;
}
