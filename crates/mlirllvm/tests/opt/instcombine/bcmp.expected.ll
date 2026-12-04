target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

%struct.rec = type { i32, [16 x i8], double }

@r = private unnamed_addr constant %struct.rec { i32 1, [16 x i8] c"abc\00\00\00\00\00\00\00\00\00\00\00\00\00", double 2.000000e+00 }, align 8

; Function Attrs: nounwind
define i32 @same(ptr %p) #0 {
  %b = alloca %struct.rec, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 8 dereferenceable(32) %b, ptr noundef nonnull align 8 dereferenceable(32) @r, i64 32, i1 false)
  %x = load i32, ptr %b, align 8
  %y = add i32 %x, 1
  store i32 %y, ptr %b, align 8
  %bcmp = call i32 @bcmp(ptr noundef nonnull dereferenceable(32) @r, ptr noundef nonnull dereferenceable(32) %b, i64 32)
  %e = icmp eq i32 %bcmp, 0
  %z = zext i1 %e to i32
  call void @use(i32 %z) #0
  ret i32 %y
}

; Function Attrs: nounwind
define i32 @ordered(ptr %p, ptr %q) #0 {
  %c = call i32 @memcmp(ptr noundef nonnull dereferenceable(8) %p, ptr noundef nonnull dereferenceable(8) %q, i64 8)
  ret i32 %c
}

define i1 @thrower(ptr %p, ptr %q) {
  %c = call i32 @memcmp(ptr noundef nonnull dereferenceable(8) %p, ptr noundef nonnull dereferenceable(8) %q, i64 8)
  %e = icmp ne i32 %c, 0
  call void @use(i32 %c)
  ret i1 %e
}

; Function Attrs: nounwind willreturn memory(read)
declare i32 @memcmp(ptr, ptr, i64) #1

declare void @use(i32)

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg) #2

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: read)
declare i32 @bcmp(ptr captures(none), ptr captures(none), i64) #3

attributes #0 = { nounwind }
attributes #1 = { nounwind willreturn memory(read) }
attributes #2 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #3 = { nocallback nofree nosync nounwind willreturn memory(argmem: read) }
