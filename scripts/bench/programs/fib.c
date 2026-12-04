// Recursion and calls: Fibonacci, Ackermann, a mutually recursive pair.
#include <stdio.h>
static int fib(int n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); }
static int ack(int m, int n) { return m == 0 ? n + 1 : n == 0 ? ack(m - 1, 1) : ack(m - 1, ack(m, n - 1)); }
static int odd(unsigned n);
static int even(unsigned n) { return n == 0 ? 1 : odd(n - 1); }
static int odd(unsigned n) { return n == 0 ? 0 : even(n - 1); }
int main(void) {
    int e = 0;
    for (unsigned i = 0; i < 3000; i++) e += even(i);
    printf("%d %d %d\n", fib(35), ack(2, 2000), e);
    return 0;
}
