// Byte loops: string length, search, compare and copy, done by hand over a text buffer.
#include <stdio.h>
#define N 65536
static char text[N + 1], buf[N + 1];
static int my_strlen(const char *s) { const char *p = s; while (*p) p++; return (int)(p - s); }
static int count(const char *s, const char *w) {
    int n = 0;
    for (; *s; s++) {
        const char *a = s, *b = w;
        while (*b && *a == *b) { a++; b++; }
        if (!*b) n++;
    }
    return n;
}
static void rev_copy(char *d, const char *s, int n) { for (int i = 0; i < n; i++) d[i] = s[n - 1 - i]; d[n] = 0; }
static int cmp(const char *a, const char *b) { while (*a && *a == *b) { a++; b++; } return (unsigned char)*a - (unsigned char)*b; }
int main(void) {
    const char *words[] = {"the ", "quick ", "brown ", "fox ", "jumps ", "over ", "lazy ", "dog "};
    int p = 0;
    for (int i = 0; p < N - 8; i = (i * 5 + 3) & 7)
        for (const char *w = words[i]; *w && p < N; w++) text[p++] = *w;
    long total = 0;
    for (int r = 0; r < 1500; r++) {
        total += my_strlen(text) + count(text, "the ") * 3 + count(text, "o");
        rev_copy(buf, text, my_strlen(text));
        total += cmp(buf, text) + cmp(text, text);
    }
    printf("%ld\n", total);
    return 0;
}
