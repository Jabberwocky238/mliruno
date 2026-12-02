#include <stdio.h>
#include <string.h>
struct rec { int id; char name[20]; double w; };
int main(void) {
    char a[100], b[100];
    memset(a, 'q', sizeof a);
    a[99] = 0;
    memcpy(b, a, 50);
    b[50] = 0;
    memmove(a + 10, a, 30);
    struct rec r = {7, "seven", 7.5}, s;
    s = r;
    s.id++;
    printf("%zu %zu %d %s %.1f %d\n", strlen(a), strlen(b), s.id, s.name, s.w, memcmp(&r, &s, sizeof r) != 0);
    return 0;
}
