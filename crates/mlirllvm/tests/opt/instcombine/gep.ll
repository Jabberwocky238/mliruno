target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128-Fn32"

@v = global [2000 x i32] zeroinitializer
@s = global { i32, [4 x i64] } zeroinitializer

define i32 @const_expr() {
  %a = load i32, ptr getelementptr inbounds ([2000 x i32], ptr @v, i64 0, i64 1999), align 4
  %b = load i32, ptr getelementptr ([2000 x i32], ptr @v, i64 0, i64 3), align 4
  %c = load i64, ptr getelementptr inbounds ({ i32, [4 x i64] }, ptr @s, i64 0, i32 1, i64 2), align 8
  %t = trunc i64 %c to i32
  %r = add i32 %a, %b
  %r2 = add i32 %r, %t
  ret i32 %r2
}

define ptr @leading_zero(i32 %i) {
  %z = zext nneg i32 %i to i64
  %p = getelementptr inbounds [2000 x i32], ptr @v, i64 0, i64 %z
  ret ptr %p
}

define ptr @narrow_index(ptr %p, i32 %i) {
  %q = getelementptr inbounds i32, ptr %p, i32 %i
  ret ptr %q
}

define ptr @wide_index(ptr %p, i128 %i) {
  %q = getelementptr i16, ptr %p, i128 %i
  ret ptr %q
}

define ptr @const_index(ptr %p) {
  %q = getelementptr inbounds { i32, [4 x i64] }, ptr %p, i64 1, i32 1, i64 2
  ret ptr %q
}

define ptr @trailing_zero(ptr %p, i64 %i) {
  %q = getelementptr inbounds [4 x i64], ptr %p, i64 %i, i64 0
  ret ptr %q
}

define ptr @split(ptr %p, i64 %i, i64 %j) {
  %q = getelementptr inbounds [4 x [8 x i16]], ptr %p, i64 %i, i64 %j, i64 3
  ret ptr %q
}

define ptr @mul_index(ptr %p, i64 %i) {
  %m = mul nsw i64 %i, 3
  %q = getelementptr inbounds i32, ptr %p, i64 %m
  ret ptr %q
}

define ptr @add_index(ptr %p, i64 %i, i64 %j) {
  %a = add nuw i64 %i, %j
  %q = getelementptr inbounds nuw i64, ptr %p, i64 %a
  ret ptr %q
}

define ptr @sext_add(ptr %p, i32 %i) {
  %a = add nsw i32 %i, -1
  %s = sext i32 %a to i64
  %q = getelementptr inbounds i32, ptr %p, i64 %s
  ret ptr %q
}

define ptr @nonneg(ptr %p, i32 %i) {
  %z = zext i32 %i to i64
  %q = getelementptr inbounds double, ptr %p, i64 %z
  ret ptr %q
}

define ptr @zero_size(ptr %p, i64 %i) {
  %q = getelementptr {}, ptr %p, i64 %i
  ret ptr %q
}

define ptr @struct_field(ptr %p, i64 %i) {
  %q = getelementptr inbounds { i32, [4 x i64] }, ptr %p, i64 0, i32 1, i64 %i
  ret ptr %q
}
