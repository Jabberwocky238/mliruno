target datalayout = "e-m:e-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128"

@g = private unnamed_addr constant [56 x i8] c"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRST", align 8

define i8 @tail_bytes(ptr %out) {
  %a = alloca [56 x i8], align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %a, ptr align 8 @g, i64 56, i1 false)
  %t = getelementptr inbounds i8, ptr %a, i64 49
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %out, ptr align 1 %t, i64 7, i1 false)
  %b = getelementptr inbounds i8, ptr %a, i64 48
  %v = load i8, ptr %b, align 8
  ret i8 %v
}

define i16 @short_at_two(ptr %out) {
  %a = alloca [4 x i16], align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %a, ptr align 8 @g, i64 8, i1 false)
  %h = getelementptr inbounds i8, ptr %a, i64 2
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %out, ptr align 2 %h, i64 6, i1 false)
  %v = load i16, ptr %a, align 8
  ret i16 %v
}
