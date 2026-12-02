#include <stdio.h>
int counter = 5;
static double scale = 1.5;
const int table[8] = {1, 1, 2, 3, 5, 8, 13, 21};
static int zeros[64];
static const char *names[] = {"zero", "one", "two"};
static void bump(void) { counter += 2; zeros[counter] = counter; }
int main(void) {
    for (int i = 0; i < 4; i++) bump();
    int s = 0;
    for (int i = 0; i < 8; i++) s += table[i];
    for (int i = 0; i < 64; i++) s += zeros[i];
    printf("%d %d %.3f %s %s\n", counter, s, scale * counter, names[2], names[counter % 3]);
    return 0;
}
