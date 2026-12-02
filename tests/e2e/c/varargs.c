#include <stdio.h>
#include <stdarg.h>
static long sum(int n, ...) { va_list ap; va_start(ap, n); long s = 0; for (int i = 0; i < n; i++) s += va_arg(ap, int); va_end(ap); return s; }
static double avg(int n, ...) { va_list ap; va_start(ap, n); double s = 0; for (int i = 0; i < n; i++) s += va_arg(ap, double); va_end(ap); return s / n; }
static void fmt(char *out, const char *f, ...) { va_list ap; va_start(ap, f); vsprintf(out, f, ap); va_end(ap); }
int main(void) {
    char buf[128];
    fmt(buf, "%d-%s-%.1f-%c", 42, "x", 2.5, 'z');
    printf("%ld %.3f %s %d %lld\n", sum(5, 1, 2, 3, 4, 5), avg(3, 1.0, 2.0, 4.5), buf, 7, (long long)1 << 40);
    return 0;
}
