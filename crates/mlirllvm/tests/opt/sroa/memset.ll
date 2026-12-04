target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128-Fn32"

%struct.P = type { i32, float, [2 x i32], ptr }

@g = global %struct.P zeroinitializer

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr writeonly captures(none), i8, i64, i1 immarg) #0

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #1

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #1

define i32 @life(i32 %a) {
entry:
  %p = alloca { i32, i32 }, align 4
  call void @llvm.lifetime.start.p0(ptr %p)
  %f1 = getelementptr inbounds { i32, i32 }, ptr %p, i32 0, i32 1
  store i32 %a, ptr %f1, align 4
  %x = load i32, ptr %f1, align 4
  %y = load i32, ptr %p, align 4
  call void @llvm.lifetime.end.p0(ptr %p)
  %s = add i32 %x, %y
  ret i32 %s
}

define float @zero(i32 %a, i1 %c) {
entry:
  %p = alloca { i32, float, [2 x i32] }, align 4
  call void @llvm.memset.p0.i64(ptr align 4 %p, i8 0, i64 16, i1 false)
  %f1 = getelementptr inbounds { i32, float, [2 x i32] }, ptr %p, i32 0, i32 1
  %f2 = getelementptr inbounds { i32, float, [2 x i32] }, ptr %p, i32 0, i32 2, i32 1
  br i1 %c, label %t, label %j

t:
  store i32 %a, ptr %p, align 4
  br label %j

j:
  %x = load i32, ptr %p, align 4
  %y = load float, ptr %f1, align 4
  %z = load i32, ptr %f2, align 4
  %xf = sitofp i32 %x to float
  %zf = sitofp i32 %z to float
  %s = fadd float %xf, %y
  %r = fadd float %s, %zf
  ret float %r
}

define i32 @ones() {
entry:
  %p = alloca [2 x i32], align 4
  call void @llvm.memset.p0.i64(ptr align 4 %p, i8 1, i64 8, i1 false)
  %e = getelementptr inbounds [2 x i32], ptr %p, i64 0, i64 1
  %x = load i32, ptr %e, align 4
  ret i32 %x
}

define double @floats(i1 %c) {
entry:
  %p = alloca { float, double, ptr }, align 8
  call void @llvm.memset.p0.i64(ptr align 8 %p, i8 0, i64 24, i1 false)
  %f1 = getelementptr inbounds { float, double, ptr }, ptr %p, i32 0, i32 1
  %f2 = getelementptr inbounds { float, double, ptr }, ptr %p, i32 0, i32 2
  %x = load float, ptr %p, align 8
  %y = load double, ptr %f1, align 8
  %z = load ptr, ptr %f2, align 8
  %xe = fpext float %x to double
  %s = fadd double %xe, %y
  store double %s, ptr %z, align 8
  ret double %s
}

define i32 @named(i32 %n) {
entry:
  %s = alloca %struct.P, align 8
  %i = alloca i32, align 4
  call void @llvm.lifetime.start.p0(ptr %s)
  call void @llvm.memset.p0.i64(ptr align 8 %s, i8 0, i64 24, i1 false)
  store i32 0, ptr %i, align 4
  %arr = getelementptr inbounds %struct.P, ptr %s, i32 0, i32 2
  %e1 = getelementptr inbounds [2 x i32], ptr %arr, i64 0, i64 1
  br label %loop

loop:
  %iv = load i32, ptr %i, align 4
  %old = load i32, ptr %e1, align 4
  %new = add i32 %old, %iv
  store i32 %new, ptr %e1, align 4
  %iv2 = add i32 %iv, 1
  store i32 %iv2, ptr %i, align 4
  %done = icmp sge i32 %iv2, %n
  br i1 %done, label %exit, label %loop

exit:
  %head = load i32, ptr %s, align 8
  %r = load i32, ptr %e1, align 4
  %sum = add i32 %head, %r
  call void @llvm.lifetime.end.p0(ptr %s)
  ret i32 %sum
}

define i64 @partial(i64 %a) {
entry:
  %p = alloca [4 x i64], align 8
  %e2 = getelementptr inbounds [4 x i64], ptr %p, i64 0, i64 2
  store i64 %a, ptr %e2, align 8
  call void @llvm.memset.p0.i64(ptr align 8 %p, i8 255, i64 16, i1 false)
  %e1 = getelementptr inbounds [4 x i64], ptr %p, i64 0, i64 1
  %x = load i64, ptr %e1, align 8
  %y = load i64, ptr %e2, align 8
  %s = add i64 %x, %y
  ret i64 %s
}

attributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: write) }
attributes #1 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
