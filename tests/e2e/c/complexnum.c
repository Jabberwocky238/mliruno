#include <stdio.h>
#include <complex.h>
int main(void) {
    double complex a = 1.0 + 2.0 * I, b = 3.0 - 1.0 * I;
    double complex c = a * b + a / b;
    printf("%.4f %.4f %.4f\n", creal(c), cimag(c), cabs(a));
    return 0;
}
