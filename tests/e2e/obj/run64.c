/* Calls every function of crates/mlirllvm/tests/machine_code/run.mlir and prints what each gives:
   linked once with our object file of it and once with run64_ref.c, the two must print the same. */
#include <math.h>
#include <stdint.h>
#include <stdio.h>

int64_t poly(int64_t, int64_t);
int64_t sum(int64_t);
int64_t divs(int64_t, int64_t);
int32_t narrow(int32_t, int32_t);
double fmax(double, double);
int64_t unordered(double, double);
double calls(int64_t, double);
int64_t memory(int64_t *, int64_t);
int64_t bytes(uint8_t *);
int64_t pressure(int64_t);
double across(int64_t, double);
double fsum(int64_t, double);
int64_t locals(int64_t);

int64_t twice(int64_t x) { return 2 * x; }

int main(void) {
    int64_t pa[][2] = {{3, 4}, {-7, 5}, {(int64_t)1 << 40, -3}, {0, 0}};
    for (int i = 0; i < 4; i++) printf("poly %lld\n", (long long)poly(pa[i][0], pa[i][1]));
    int64_t ns[] = {0, 1, 10, 1000};
    for (int i = 0; i < 4; i++) printf("sum %lld locals %lld\n", (long long)sum(ns[i]), (long long)locals(ns[i]));
    int64_t da[][2] = {{7, 2}, {-7, 2}, {7, -2}, {-7, -2}};
    for (int i = 0; i < 4; i++) printf("divs %lld\n", (long long)divs(da[i][0], da[i][1]));
    int32_t na[][2] = {{5, 3}, {-5, 3}, {INT32_MAX, 1}, {-1, -2}};
    for (int i = 0; i < 4; i++) printf("narrow %d\n", narrow(na[i][0], na[i][1]));
    double fa[][2] = {{1.5, 2.5}, {-0.5, -1.0}, {3.0, 3.0}};
    for (int i = 0; i < 3; i++) printf("fmax %.17g\n", fmax(fa[i][0], fa[i][1]));
    printf("unordered %lld %lld\n", (long long)unordered(NAN, 1.0), (long long)unordered(2.0, 1.0));
    printf("calls %.17g\n", calls(5, 4.0));
    int64_t cells[] = {1, 2, 3, 4};
    printf("memory %lld", (long long)memory(cells, 4));
    for (int i = 0; i < 4; i++) printf(" %lld", (long long)cells[i]);
    uint8_t raw[] = {200, 100, 7};
    printf("\nbytes %lld %d %d %d\n", (long long)bytes(raw), raw[0], raw[1], raw[2]);
    int64_t px[] = {1, -3, (int64_t)1 << 33};
    for (int i = 0; i < 3; i++) printf("pressure %lld\n", (long long)pressure(px[i]));
    printf("across %.17g %.17g\n", across(3, 1.5), across(-2, 0.25));
    printf("fsum %.17g %.17g %.17g\n", fsum(0, 1.0), fsum(10, 0.5), fsum(1000, 0.001));
    return 0;
}
