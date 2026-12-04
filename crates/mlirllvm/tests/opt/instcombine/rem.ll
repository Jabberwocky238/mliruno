target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "arm64-apple-macosx14.0.0"

@ops = global [3 x ptr] zeroinitializer, align 8

define i64 @square(i32 %x) {
  %m = mul nsw i32 %x, %x
  %r = srem i32 %m, 97
  %e = sext i32 %r to i64
  ret i64 %e
}

define ptr @index(i32 %i) {
  %a = and i32 %i, 1023
  %r = srem i32 %a, 3
  %e = sext i32 %r to i64
  %g = getelementptr inbounds [8 x i8], ptr @ops, i64 %e
  %p = load ptr, ptr %g, align 8
  ret ptr %p
}

define i32 @negative(i32 %x) {
  %r = srem i32 %x, -7
  ret i32 %r
}

define i32 @divide(i32 %x, i32 %y) {
  %a = lshr i32 %x, 1
  %b = and i32 %y, 255
  %d = sdiv i32 %a, %b
  %e = sdiv exact i32 %a, %b
  %s = add i32 %d, %e
  ret i32 %s
}

define i32 @remainders(i32 %x, i32 %y) {
  %a = and i32 %x, 255
  %u = urem i32 %a, %y
  %h = and i32 %u, -256
  %v = urem i32 %x, 16
  %k = and i32 %v, 48
  %w = srem i32 %a, 8
  %l = and i32 %w, -8
  %s = add i32 %h, %k
  %t = add i32 %s, %l
  ret i32 %t
}

define void @lists(ptr %p, ptr %q, ...) {
  %a = alloca ptr, align 8
  call void @llvm.va_start.p0(ptr %a)
  call void @llvm.va_end.p0(ptr %a)
  call void @llvm.va_start.p0(ptr %p)
  call void @llvm.va_end.p0(ptr %q)
  call void @llvm.va_end.p0(ptr %p)
  %b = alloca ptr, align 8
  call void @llvm.va_copy.p0(ptr %b, ptr %p)
  call void @llvm.va_end.p0(ptr %b)
  call void @llvm.va_copy.p0(ptr %p, ptr %b)
  call void @llvm.va_end.p0(ptr %b)
  ret void
}

declare void @llvm.va_start.p0(ptr)

declare void @llvm.va_end.p0(ptr)

declare void @llvm.va_copy.p0(ptr, ptr)
