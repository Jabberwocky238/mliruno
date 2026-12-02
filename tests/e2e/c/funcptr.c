#include <stdio.h>
#include <stdlib.h>
static int add(int a, int b) { return a + b; }
static int mul(int a, int b) { return a * b; }
static int sub(int a, int b) { return a - b; }
static int (*ops[])(int, int) = {add, mul, sub};
static int cmp(const void *a, const void *b) { return *(const int *)a - *(const int *)b; }
int main(void) {
    int acc = 1;
    for (int i = 0; i < 9; i++) acc = ops[i % 3](acc, i + 2);
    int v[] = {9, 3, 7, 1, 8, 2};
    qsort(v, 6, sizeof v[0], cmp);
    printf("%d %d%d%d%d%d%d\n", acc, v[0], v[1], v[2], v[3], v[4], v[5]);
    return 0;
}
