define ptr @shr_whole(ptr %p, i64 %x) {
  %i = ashr exact i64 %x, 2
  %g = getelementptr inbounds i32, ptr %p, i64 %i
  ret ptr %g
}

define ptr @shr_more(ptr %p, i64 %x) {
  %i = lshr exact i64 %x, 5
  %g = getelementptr inbounds nuw i64, ptr %p, i64 %i
  ret ptr %g
}

define ptr @sdiv_whole(ptr %p, i64 %x) {
  %i = sdiv exact i64 %x, 12
  %g = getelementptr [3 x i32], ptr %p, i64 %i
  ret ptr %g
}

define ptr @udiv_more(ptr %p, i64 %x) {
  %i = udiv exact i64 %x, 24
  %g = getelementptr i64, ptr %p, i64 %i
  ret ptr %g
}

define ptr @not_exact(ptr %p, i64 %x) {
  %i = ashr i64 %x, 2
  %g = getelementptr i32, ptr %p, i64 %i
  ret ptr %g
}

define i64 @neg_pow2_mul(i64 %a, i64 %b) {
  %m = mul nsw i64 %a, -4294967296
  %r = add nsw i64 %m, %b
  ret i64 %r
}

define i32 @neg_pow2_mul_commuted(i32 %a, i32 %b) {
  %m = mul i32 %a, -8
  %r = add i32 %b, %m
  ret i32 %r
}

define i32 @neg_pow2_mul_two_uses(i32 %a, i32 %b, ptr %q) {
  %m = mul i32 %a, -8
  store i32 %m, ptr %q, align 4
  %r = add i32 %b, %m
  ret i32 %r
}

define ptr @alloca_index(ptr %p, i64 %x) {
  %m = mul nsw i64 %x, -4294967296
  %a = add nsw i64 %m, 425201762304
  %i = ashr exact i64 %a, 32
  %g = getelementptr inbounds [100 x i32], ptr %p, i64 0, i64 %i
  ret ptr %g
}
