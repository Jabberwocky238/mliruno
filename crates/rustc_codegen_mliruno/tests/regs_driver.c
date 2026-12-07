#include <stdio.h>
#include <stdint.h>
uint64_t fib(uint32_t); uint64_t rotate(uint32_t,uint64_t,uint64_t,uint64_t); uint64_t many(uint64_t);
double poly(double,uint32_t); double fmix(float,double,float,double); uint64_t ack(uint64_t,uint64_t);
int64_t sort(int32_t*,size_t);
/* 链接 libcore 时它引用的展开 personality；panic=abort 用不到 */
void rust_eh_personality(void) {}
int main(void){
  printf("%llu %llu %llu\n", (unsigned long long)fib(10), (unsigned long long)fib(90), (unsigned long long)fib(200));
  for (uint32_t n = 0; n < 4; n++) printf("rot %llu\n", (unsigned long long)rotate(n, 1, 2, 3));
  printf("many %llx %llx\n", (unsigned long long)many(1), (unsigned long long)many(0xdeadbeef));
  printf("poly %.6f %.6f\n", poly(0.5, 10), poly(-1.25, 7));
  printf("fmix %.6f %.6f\n", fmix(2.0f, 1.5, 3.0f, 4.0), fmix(1.0f, 2.0, 3.0f, 0.5));
  printf("ack %llu %llu\n", (unsigned long long)ack(2, 3), (unsigned long long)ack(3, 3));
  int32_t a[] = {5, -3, 9, 0, 12, 7, -8, 3, 3, 1};
  int64_t h = sort(a, 10);
  printf("sort %lld:", (long long)h); for (int i = 0; i < 10; i++) printf(" %d", a[i]); printf("\n");
  return 0;
}
