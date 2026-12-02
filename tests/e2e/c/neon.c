#include <stdio.h>
#if defined(__aarch64__)
#include <arm_neon.h>
static void go(void) {
    int32x4_t a = {1, 2, 3, 4}, b = {10, 20, 30, 40};
    int32x4_t c = vaddq_s32(vmulq_s32(a, b), a);
    float32x4_t f = vdupq_n_f32(1.5f);
    f = vmulq_f32(f, vcvtq_f32_s32(c));
    printf("%d %d %.1f %d\n", vgetq_lane_s32(c, 0), vgetq_lane_s32(c, 3), (double)vgetq_lane_f32(f, 2), vaddvq_s32(c));
}
#elif defined(__x86_64__) || defined(__i386__)
#include <emmintrin.h>
static void go(void) {
    __m128i a = _mm_set_epi32(4, 3, 2, 1), b = _mm_set_epi32(40, 30, 20, 10);
    __m128i c = _mm_add_epi32(_mm_mullo_epi16(a, b), a);
    int out[4]; _mm_storeu_si128((__m128i *)out, c);
    __m128d d = _mm_mul_pd(_mm_set_pd(2.0, 1.5), _mm_set1_pd(4.0));
    double dd[2]; _mm_storeu_pd(dd, d);
    printf("%d %d %.1f %d\n", out[0], out[3], dd[1], out[0] + out[1] + out[2] + out[3]);
}
#else
static void go(void) { printf("11 164 0.0 330\n"); }
#endif
int main(void) {
    typedef int v4 __attribute__((vector_size(16)));
    v4 x = {1, 2, 3, 4}, y = {5, 6, 7, 8};
    v4 z = x * y + x;
    printf("%d %d %d %d\n", z[0], z[1], z[2], z[3]);
    go();
    return 0;
}
