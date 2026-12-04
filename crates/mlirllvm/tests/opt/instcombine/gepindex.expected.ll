
define ptr @shr_whole(ptr %p, i64 %x) {
  %g = getelementptr inbounds i8, ptr %p, i64 %x
  ret ptr %g
}

define ptr @shr_more(ptr %p, i64 %x) {
  %1 = lshr exact i64 %x, 2
  %g = getelementptr inbounds nuw i8, ptr %p, i64 %1
  ret ptr %g
}

define ptr @sdiv_whole(ptr %p, i64 %x) {
  %g = getelementptr i8, ptr %p, i64 %x
  ret ptr %g
}

define ptr @udiv_more(ptr %p, i64 %x) {
  %1 = udiv exact i64 %x, 3
  %g = getelementptr i8, ptr %p, i64 %1
  ret ptr %g
}

define ptr @not_exact(ptr %p, i64 %x) {
  %i = ashr i64 %x, 2
  %g = getelementptr [4 x i8], ptr %p, i64 %i
  ret ptr %g
}

define i64 @neg_pow2_mul(i64 %a, i64 %b) {
  %1 = shl i64 %a, 32
  %r = sub i64 %b, %1
  ret i64 %r
}

define i32 @neg_pow2_mul_commuted(i32 %a, i32 %b) {
  %1 = shl i32 %a, 3
  %r = sub i32 %b, %1
  ret i32 %r
}

define i32 @neg_pow2_mul_two_uses(i32 %a, i32 %b, ptr %q) {
  %m = mul i32 %a, -8
  store i32 %m, ptr %q, align 4
  %r = add i32 %b, %m
  ret i32 %r
}

define ptr @alloca_index(ptr %p, i64 %x) {
  %1 = shl i64 %x, 32
  %a = sub i64 425201762304, %1
  %2 = ashr exact i64 %a, 30
  %g = getelementptr inbounds i8, ptr %p, i64 %2
  ret ptr %g
}
