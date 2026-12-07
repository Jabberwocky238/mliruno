#include <stdio.h>
#include <stdint.h>
void rust_eh_personality(void) {}
int64_t ints12(int64_t,int64_t,int64_t,int64_t,int64_t,int64_t,int64_t,int64_t,int32_t,uint8_t,int16_t,int64_t);
double floats11(double,double,double,double,double,double,double,double,double,float,double);
double mixed(double,int64_t,double,int64_t,double,int64_t,double,int64_t,double,int64_t,double,int64_t,double,int64_t,double,double,float);
uint64_t rust_calls(uint64_t); int64_t calls_c(int64_t);
int64_t c_many(int64_t a, int32_t b, double c, int64_t d, float e, int64_t f, int64_t g, int64_t h, int64_t i, int16_t j, double k, int64_t l, int8_t m) {
  return a + 2*b + (int64_t)(c*10) + 3*d + (int64_t)(e*100) + 5*f + 7*g + 11*h + 13*i + 17*j + (int64_t)(k*10) + 19*l + 23*m;
}
int main(void){
  printf("ints12 %lld %lld\n", (long long)ints12(1,2,3,4,5,6,7,8,-9,250,-300,12), (long long)ints12(-1,-2,-3,-4,-5,-6,-7,-8,9,1,2,-12));
  printf("floats11 %.4f\n", floats11(1,2,3,4,5,6,7,8,9,10.5f,11));
  printf("mixed %.4f\n", mixed(1.5,1,2.5,2,3.5,3,4.5,4,5.5,5,6.5,6,7.5,7,8.5,9.5,10.25f));
  printf("rust_calls %llx\n", (unsigned long long)rust_calls(0x123456789));
  printf("calls_c %lld %lld\n", (long long)calls_c(1), (long long)calls_c(-100));
  return 0;
}
