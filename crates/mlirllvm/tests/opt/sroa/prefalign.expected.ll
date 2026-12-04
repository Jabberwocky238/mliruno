target datalayout = "e-m:e-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128"

@g = private unnamed_addr constant [56 x i8] c"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRST", align 8

define i8 @tail_bytes(ptr %out) {
  %a.sroa.0 = alloca [48 x i8], align 8
  %a.sroa.2 = alloca [7 x i8], align 4
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %a.sroa.0, ptr align 8 @g, i64 48, i1 false)
  %a.sroa.1.0.copyload = load i8, ptr getelementptr inbounds (i8, ptr @g, i64 48), align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %a.sroa.2, ptr align 1 getelementptr inbounds (i8, ptr @g, i64 49), i64 7, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %out, ptr align 4 %a.sroa.2, i64 7, i1 false)
  ret i8 %a.sroa.1.0.copyload
}

define i16 @short_at_two(ptr %out) {
  %a.sroa.2 = alloca [3 x i16], align 4
  %a.sroa.0.0.copyload = load i16, ptr @g, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %a.sroa.2, ptr align 2 getelementptr inbounds (i8, ptr @g, i64 2), i64 6, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %out, ptr align 4 %a.sroa.2, i64 6, i1 false)
  ret i16 %a.sroa.0.0.copyload
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg) #0

attributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
