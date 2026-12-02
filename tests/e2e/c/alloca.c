#include <stdio.h>
static int work(int n) {
    int *v = __builtin_alloca(n * sizeof(int));
    for (int i = 0; i < n; i++) v[i] = i * i;
    int s = 0;
    for (int i = 0; i < n; i++) s += v[n - 1 - i] - i;
    return s;
}
int main(void) {
    int vla_n = 37;
    double vla[vla_n];
    for (int i = 0; i < vla_n; i++) vla[i] = i / 2.0;
    printf("%d %d %.1f\n", work(10), work(100), vla[vla_n - 1]);
    return 0;
}
