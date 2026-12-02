#include <stdio.h>
static const char *dense(int x) {
    switch (x) { case 0: return "a"; case 1: return "b"; case 2: return "c"; case 3: return "d"; case 4: return "e"; case 5: return "f"; default: return "?"; }
}
static int sparse(long x) {
    switch (x) { case -100: return 1; case 7: return 2; case 1000: return 3; case 123456789: return 4; default: return 0; }
}
int main(void) {
    for (int i = -1; i < 7; i++) printf("%s", dense(i));
    printf(" %d%d%d%d%d\n", sparse(-100), sparse(7), sparse(1000), sparse(123456789), sparse(8));
    return 0;
}
