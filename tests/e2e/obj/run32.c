/* Calls every function of crates/mlirllvm/tests/machine_code/run32.mlir and prints what each gives:
   linked once with our object file of it and once with run32_ref.c, the two must print the same. */
#include <stdint.h>
#include <stdio.h>

int32_t poly(int32_t, int32_t);
int32_t sum(int32_t);
int32_t fib(int32_t);
int32_t swap(int32_t, int32_t, int32_t);
int32_t divs(int32_t, int32_t);
int32_t divu(int32_t, int32_t);
int32_t narrow(int32_t, int32_t);
int32_t bytediv(int8_t, int8_t);
int32_t calls(int32_t);
int32_t memory(int32_t *, int32_t);
int32_t bytes(uint8_t *);
int32_t locals(int32_t);
int32_t consts(int32_t);

int32_t twice(int32_t x) { return 2 * x; }

int main(void) {
    int32_t pa[][2] = {{3, 4}, {-7, 5}, {40000, -3}, {0, 0}};
    for (int i = 0; i < 4; i++) printf("poly %d\n", poly(pa[i][0], pa[i][1]));
    int32_t ns[] = {0, 1, 10, 1000};
    for (int i = 0; i < 4; i++) printf("sum %d locals %d fib %d\n", sum(ns[i]), locals(ns[i]), fib(ns[i] % 40));
    for (int i = 0; i < 4; i++) printf("swap %d %d\n", swap(ns[i], 10, 3), swap(ns[i] + 1, -4, 9));
    int32_t da[][2] = {{7, 2}, {-7, 2}, {7, -2}, {-7, -2}, {100000, 7}};
    for (int i = 0; i < 5; i++) printf("divs %d divu %d\n", divs(da[i][0], da[i][1]), divu(da[i][0], da[i][1]));
    int32_t na[][2] = {{5, 3}, {-5, 3}, {INT32_MAX, 1}, {-1, -2}};
    for (int i = 0; i < 4; i++) printf("narrow %d\n", narrow(na[i][0], na[i][1]));
    int8_t ba[][2] = {{7, 2}, {-7, 2}, {100, -3}, {-128, 5}, {3, 3}};
    for (int i = 0; i < 5; i++) printf("bytediv %d\n", bytediv(ba[i][0], ba[i][1]));
    printf("calls %d %d\n", calls(5), calls(-9));
    int32_t cells[] = {1, 2, 3, 4};
    printf("memory %d", memory(cells, 4));
    for (int i = 0; i < 4; i++) printf(" %d", cells[i]);
    union { uint8_t b[8]; int16_t h[4]; } raw = {{200, 100, 7, 0, 0x34, 0x92, 0, 0}};
    printf("\nbytes %d %d\n", bytes(raw.b), raw.b[2]);
    int32_t ca[] = {0, 1, -1, 305419896, -2049, -2050, 2000000000};
    for (int i = 0; i < 7; i++) printf("consts %d\n", consts(ca[i]));
    return 0;
}
