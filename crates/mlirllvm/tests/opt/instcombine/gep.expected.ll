target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128-Fn32"

@v = global [2000 x i32] zeroinitializer
@s = global { i32, [4 x i64] } zeroinitializer

define i32 @const_expr() {
  %a = load i32, ptr getelementptr inbounds nuw (i8, ptr @v, i64 7996), align 4
  %b = load i32, ptr getelementptr inbounds nuw (i8, ptr @v, i64 12), align 4
  %c = load i64, ptr getelementptr inbounds nuw (i8, ptr @s, i64 24), align 8
  %t = trunc i64 %c to i32
  %r = add i32 %a, %b
  %r2 = add i32 %r, %t
  ret i32 %r2
}

define ptr @leading_zero(i32 %i) {
  %z = zext nneg i32 %i to i64
  %p = getelementptr inbounds nuw [4 x i8], ptr @v, i64 %z
  ret ptr %p
}

define ptr @narrow_index(ptr %p, i32 %i) {
  %1 = sext i32 %i to i64
  %q = getelementptr inbounds [4 x i8], ptr %p, i64 %1
  ret ptr %q
}

define ptr @wide_index(ptr %p, i128 %i) {
  %1 = trunc i128 %i to i64
  %q = getelementptr [2 x i8], ptr %p, i64 %1
  ret ptr %q
}

define ptr @const_index(ptr %p) {
  %q = getelementptr inbounds nuw i8, ptr %p, i64 64
  ret ptr %q
}

define ptr @trailing_zero(ptr %p, i64 %i) {
  %q = getelementptr inbounds [32 x i8], ptr %p, i64 %i
  ret ptr %q
}

define ptr @split(ptr %p, i64 %i, i64 %j) {
  %q.split = getelementptr inbounds [64 x i8], ptr %p, i64 %i
  %q.split1 = getelementptr inbounds [16 x i8], ptr %q.split, i64 %j
  %q = getelementptr inbounds nuw i8, ptr %q.split1, i64 6
  ret ptr %q
}

define ptr @mul_index(ptr %p, i64 %i) {
  %q.idx = mul nsw i64 %i, 12
  %q = getelementptr inbounds i8, ptr %p, i64 %q.idx
  ret ptr %q
}

define ptr @add_index(ptr %p, i64 %i, i64 %j) {
  %1 = getelementptr inbounds nuw [8 x i8], ptr %p, i64 %i
  %q = getelementptr inbounds nuw [8 x i8], ptr %1, i64 %j
  ret ptr %q
}

define ptr @sext_add(ptr %p, i32 %i) {
  %1 = sext i32 %i to i64
  %2 = getelementptr [4 x i8], ptr %p, i64 %1
  %q = getelementptr i8, ptr %2, i64 -4
  ret ptr %q
}

define ptr @nonneg(ptr %p, i32 %i) {
  %z = zext i32 %i to i64
  %q = getelementptr inbounds nuw [8 x i8], ptr %p, i64 %z
  ret ptr %q
}

define ptr @zero_size(ptr %p, i64 %i) {
  ret ptr %p
}

define ptr @struct_field(ptr %p, i64 %i) {
  %q.split = getelementptr inbounds nuw i8, ptr %p, i64 8
  %q = getelementptr inbounds [8 x i8], ptr %q.split, i64 %i
  ret ptr %q
}
