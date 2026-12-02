#include <stdio.h>
#include <string.h>
static unsigned hash(const char *s) { unsigned h = 5381; while (*s) h = h * 33 + (unsigned char)*s++; return h; }
int main(void) {
    char buf[64];
    strcpy(buf, "hello");
    strcat(buf, ", world");
    printf("%s %zu %u %d\n", buf, strlen(buf), hash(buf), (strcmp(buf, "hello") > 0) - (strcmp(buf, "hello") < 0));
    for (char *p = buf; *p; p++) if (*p >= 'a' && *p <= 'z') *p -= 32;
    puts(buf);
    return 0;
}
