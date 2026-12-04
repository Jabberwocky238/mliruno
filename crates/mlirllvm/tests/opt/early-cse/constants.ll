target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128"

%struct.big = type { [6 x i64], i8 }

@c = private unnamed_addr constant %struct.big { [6 x i64] [i64 1, i64 2, i64 3, i64 4, i64 5, i64 6], i8 65 }, align 8
@g = global i64 3, align 8
@tv = thread_local global i32 5, align 4

define [2 x i64] @loads() {
  %a = load i64, ptr @c, align 8
  %b = load i64, ptr getelementptr inbounds (i8, ptr @c, i64 40), align 8
  %d = load i8, ptr getelementptr inbounds (i8, ptr @c, i64 48), align 8
  %e = load i64, ptr @g, align 8
  %v = load volatile i64, ptr @c, align 8
  %s = add i64 %e, %v
  %t = zext i8 %d to i64
  %u = add i64 %s, %t
  %x = insertvalue [2 x i64] poison, i64 %a, 0
  %y = insertvalue [2 x i64] %x, i64 %b, 1
  ret [2 x i64] %y
}

define i64 @masks(i64 %x, i32 %y) {
  %a = shl i64 %x, 32
  %b = and i64 %a, -4294967296
  %c = lshr i64 %x, 8
  %d = and i64 %c, 72057594037927935
  %e = and i64 %c, 255
  %f = or i64 %b, %d
  %g = or i64 %f, %e
  ret i64 %g
}

define i32 @tls() {
  %p = call align 4 ptr @llvm.threadlocal.address.p0(ptr align 4 @tv)
  %a = load i32, ptr %p, align 4
  %q = call align 4 ptr @llvm.threadlocal.address.p0(ptr align 4 @tv)
  store i32 7, ptr %q, align 4
  %r = call align 4 ptr @llvm.threadlocal.address.p0(ptr align 4 @tv)
  %b = load i32, ptr %r, align 4
  %s = add i32 %a, %b
  ret i32 %s
}

declare nonnull ptr @llvm.threadlocal.address.p0(ptr nonnull)
