#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
void rust_eh_personality(void) {}
size_t test_calls(uint64_t x, int64_t *out);
size_t peer_calls(uint64_t x, int64_t *out);
int64_t test_variadic(uint64_t x);
#define TYPE(name, type)                                                                             \
  int64_t test_##name(type x);                                                                       \
  type test_ret_##name(uint64_t x);                                                                  \
  int64_t test_stack_##name(uint64_t a0, uint64_t a1, uint64_t a2, uint64_t a3, uint64_t a4, uint64_t a5, uint64_t a6, uint64_t a7, type x, type y); \
  int64_t c_##name(type x) { return (int64_t)x; }                                                    \
  type c_ret_##name(uint64_t x) { return LOW_##name(x); }                                            \
  int64_t c_stack_##name(uint64_t a0, uint64_t a1, uint64_t a2, uint64_t a3, uint64_t a4, uint64_t a5, uint64_t a6, uint64_t a7, type x, type y) { \
    return (int64_t)(a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7) + (int64_t)x * 3 + (int64_t)y;           \
  }                                                                                                  \
  static void call_##name(uint64_t x) {                                                              \
    printf(" %lld %lld %lld", (long long)test_##name(LOW_##name(x)),                                  \
           (long long)test_stack_##name(1, 2, 3, 4, 5, 6, 7, 8, LOW_##name(x), LOW_##name(x >> 16)),  \
           (long long)test_ret_##name(x));                                                           \
  }
#define LOW_bool(x) (((x) & 1) != 0)
#define LOW_u8(x) ((uint8_t)(x))
#define LOW_i8(x) ((int8_t)(x))
#define LOW_u16(x) ((uint16_t)(x))
#define LOW_i16(x) ((int16_t)(x))
#define LOW_u32(x) ((uint32_t)(x))
#define LOW_i32(x) ((int32_t)(x))
TYPE(bool, _Bool)
TYPE(u8, uint8_t)
TYPE(i8, int8_t)
TYPE(u16, uint16_t)
TYPE(i16, int16_t)
TYPE(u32, uint32_t)
TYPE(i32, int32_t)

int64_t c_variadic(uint8_t n, ...) {
  va_list ap;
  va_start(ap, n);
  int64_t r = n;
  r = r * 31 + va_arg(ap, int32_t);
  r = r * 31 + va_arg(ap, int64_t);
  r = r * 31 + (int64_t)(va_arg(ap, double) * 10);
  r = r * 31 + va_arg(ap, int32_t);
  va_end(ap);
  return r;
}

int main(void) {
  static const uint64_t xs[] = {0, 0x123456789abcdef0u, 0xffffffffffffff80u, 0xffffff00u, 0xffffffff0000ffffu, 0x8000800080008001u, ~(uint64_t)0};
  for (size_t i = 0; i < sizeof xs / sizeof *xs; i++) {
    int64_t out[128];
    size_t n = test_calls(xs[i], out);
    printf("test_calls");
    for (size_t k = 0; k < n; k++) printf(" %lld", (long long)out[k]);
    n = peer_calls(xs[i], out);
    printf("\npeer_calls");
    for (size_t k = 0; k < n; k++) printf(" %lld", (long long)out[k]);
    printf("\nc_calls");
    call_bool(xs[i]);
    call_u8(xs[i]);
    call_i8(xs[i]);
    call_u16(xs[i]);
    call_i16(xs[i]);
    call_u32(xs[i]);
    call_i32(xs[i]);
    printf("\nvariadic %lld\n", (long long)test_variadic(xs[i]));
  }
  return 0;
}
