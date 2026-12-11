#include <stdio.h>
/* core 的 panic 路径引用它（-Cpanic=abort 下不会调用） */
void rust_eh_personality(void) {}
#include <stdint.h>
#include <stdbool.h>
int32_t add(int32_t,int32_t); int32_t checked(int32_t,int32_t); uint64_t max(uint64_t,uint64_t);
uint32_t sum_to(uint32_t); uint8_t use_pick(bool); int64_t deref(int64_t*);
struct P { uint32_t a; bool b; }; struct P pair(uint32_t);
bool pair_flag(uint32_t);
int main(void){ printf("flag %d %d\n", pair_flag(0x60000000u), pair_flag(5));
  int64_t v=3; struct P p=pair(0x60000000u); struct P q=pair(5);
  printf("%d %d %llu %u %u %u %lld %u %u\n", add(2147483647,1), checked(20,22), (unsigned long long)max(3,9),
    sum_to(10), use_pick(1), use_pick(0), (long long)deref(&v), p.a, q.a);
  return 0;
}
