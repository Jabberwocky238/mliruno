#include <stdio.h>
#include <stdlib.h>
static int order[4], n = 0;
__attribute__((constructor)) static void early(void) { order[n++] = 1; }
__attribute__((constructor(200))) static void earlier(void) { order[n++] = 2; }
static void bye(void) { puts("bye"); }
int main(void) {
    atexit(bye);
    printf("%d %d %d\n", n, order[0], order[1]);
    return 0;
}
