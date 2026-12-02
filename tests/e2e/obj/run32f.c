/* Calls every function of crates/mlirllvm/tests/machine_code/run32f.mlir and prints what each
   gives: linked once with our object file of it and once with run32f_ref.c. */
#include <math.h>
#include <stdint.h>
#include <stdio.h>

double fmax(double, double);
int32_t preds(double, double);
double calls(int32_t, double);
double fsum(int32_t, double);
double single(float, int8_t, float *);
float narrowing(double, double);

int32_t twice(int32_t x) { return 2 * x; }

int main(void) {
    double fa[][2] = {{1.5, 2.5}, {-0.5, -1.0}, {3.0, 3.0}, {NAN, 1.0}, {1.0, NAN}};
    for (int i = 0; i < 5; i++) printf("fmax %.17g preds %d\n", fmax(fa[i][0], fa[i][1]), preds(fa[i][0], fa[i][1]));
    printf("calls %.17g %.17g\n", calls(5, 4.0), calls(-3, 0.5));
    printf("fsum %.17g %.17g %.17g\n", fsum(0, 1.0), fsum(10, 0.5), fsum(1000, 0.001));
    float cell = 0;
    printf("single %.17g %.17g %.9g\n", single(3.0f, -5, &cell), single(-1.25f, 100, &cell), cell);
    printf("narrowing %.9g %.9g\n", narrowing(1.0, 0.1), narrowing(1e10, -3.5));
    return 0;
}
