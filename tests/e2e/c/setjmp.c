#include <stdio.h>
#include <setjmp.h>
static jmp_buf env;
static int depth = 0;
static void dive(int n) { depth = n; if (n == 5) longjmp(env, n * 10); dive(n + 1); }
int main(void) {
    volatile int tries = 0;
    int r = setjmp(env);
    tries++;
    if (r == 0) dive(0);
    printf("%d %d %d\n", r, depth, tries);
    return 0;
}
