#include <stdio.h>
int main(void) {
    long s = 0;
    for (int i = 0; i < 1000; i++) for (int j = i; j < 1000; j += 7) s += i ^ j;
    int n = 27, steps = 0;
    while (n != 1) { n = n % 2 ? 3 * n + 1 : n / 2; steps++; }
    int k = 0;
    do { k += 3; } while (k < 100);
    printf("%ld %d %d\n", s, steps, k);
    return 0;
}
