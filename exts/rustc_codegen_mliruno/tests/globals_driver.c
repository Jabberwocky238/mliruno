#include <stdio.h>
/* core 的 panic 路径引用它（-Cpanic=abort 下不会调用） */
void rust_eh_personality(void) {}
#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>
uint16_t table_at(size_t); uint32_t bump(void); size_t greeting_len(void); uint8_t greeting_byte(size_t);
int32_t apply(size_t, int32_t); uint32_t dyn_area(bool, uint32_t);
int main(void) {
    uint32_t b1 = bump();
    uint32_t b2 = bump();
    printf("%u %u %u %u ", table_at(0), table_at(3), b1, b2);
    printf("%zu %c%c %d %d %u %u\n", greeting_len(), greeting_byte(0), greeting_byte(7), apply(0, 21), apply(1, 9),
           dyn_area(1, 5), dyn_area(0, 5));
    return 0;
}
