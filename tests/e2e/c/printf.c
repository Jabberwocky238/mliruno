#include <stdio.h>
int main(void) {
    printf("[%5d] [%-5d] [%05d] [%x] [%X] [%o] [%c] [%10.3s]\n", 42, 42, 42, 255, 255, 8, 'k', "abcdef");
    printf("[%e] [%g] [%.0f] [%+.2f] [%%]\n", 12345.678, 0.0001234, 2.5, 3.14159);
    char buf[64];
    int n = snprintf(buf, sizeof buf, "%s=%d", "answer", 42);
    printf("%s %d\n", buf, n);
    return 0;
}
