target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "arm64-apple-macosx14.0.0"

@ops = global [3 x ptr] zeroinitializer, align 8

define i64 @square(i32 %x) {
  %m = mul nsw i32 %x, %x
  %r = urem i32 %m, 97
  %e = zext nneg i32 %r to i64
  ret i64 %e
}

define ptr @index(i32 %i) {
  %a = and i32 %i, 1023
  %r = urem i32 %a, 3
  %e = zext nneg i32 %r to i64
  %g = getelementptr inbounds nuw [8 x i8], ptr @ops, i64 %e
  %p = load ptr, ptr %g, align 8
  ret ptr %p
}

define i32 @negative(i32 %x) {
  %r = srem i32 %x, 7
  ret i32 %r
}

define i32 @divide(i32 %x, i32 %y) {
  %a = lshr i32 %x, 1
  %b = and i32 %y, 255
  %d = udiv i32 %a, %b
  %e = udiv exact i32 %a, %b
  %s = add nuw i32 %d, %e
  ret i32 %s
}

define i32 @remainders(i32 %x, i32 %y) {
  ret i32 0
}

define void @lists(ptr %p, ptr %q, ...) {
  call void @llvm.va_end.p0(ptr %q)
  %b = alloca ptr, align 8
  call void @llvm.va_copy.p0(ptr %p, ptr nonnull %b)
  call void @llvm.va_end.p0(ptr %b)
  ret void
}

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_start.p0(ptr) #0

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_end.p0(ptr) #0

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_copy.p0(ptr, ptr) #0

attributes #0 = { nocallback nofree nosync nounwind willreturn }
