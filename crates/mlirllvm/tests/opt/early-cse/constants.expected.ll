target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128"

%struct.big = type { [6 x i64], i8 }

@c = private unnamed_addr constant %struct.big { [6 x i64] [i64 1, i64 2, i64 3, i64 4, i64 5, i64 6], i8 65 }, align 8
@g = global i64 3, align 8
@tv = thread_local global i32 5, align 4

define [2 x i64] @loads() {
  %e = load i64, ptr @g, align 8
  %v = load volatile i64, ptr @c, align 8
  %s = add i64 %e, %v
  ret [2 x i64] [i64 1, i64 6]
}

define i64 @masks(i64 %x, i32 %y) {
  %a = shl i64 %x, 32
  %c = lshr i64 %x, 8
  %e = and i64 %c, 255
  %f = or i64 %a, %c
  ret i64 %f
}

define i32 @tls() {
  %p = call align 4 ptr @llvm.threadlocal.address.p0(ptr align 4 @tv)
  %a = load i32, ptr %p, align 4
  store i32 7, ptr %p, align 4
  %s = add i32 %a, 7
  ret i32 %s
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare nonnull ptr @llvm.threadlocal.address.p0(ptr nonnull) #0

attributes #0 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
