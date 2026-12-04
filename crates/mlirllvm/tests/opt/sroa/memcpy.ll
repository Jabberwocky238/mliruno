target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128-Fn32"
@__const.f.arr = private unnamed_addr constant [3 x i32] [i32 1, i32 2, i32 3], align 4
%struct.Q = type { i64, [2 x i32] }

@q = global %struct.Q zeroinitializer

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg) #0

define i32 @copy(i32 %a, i32 %b) {
entry:
  %x = alloca { i32, i32 }, align 4
  %y = alloca { i32, i32 }, align 4
  %x1 = getelementptr inbounds { i32, i32 }, ptr %x, i32 0, i32 1
  store i32 %a, ptr %x, align 4
  store i32 %b, ptr %x1, align 4
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %y, ptr align 4 %x, i64 8, i1 false)
  %y1 = getelementptr inbounds { i32, i32 }, ptr %y, i32 0, i32 1
  %l = load i32, ptr %y1, align 4
  %m = load i32, ptr %y, align 4
  %s = sub i32 %l, %m
  ret i32 %s
}

define i32 @init(i64 %i) {
entry:
  %arr = alloca [3 x i32], align 4
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %arr, ptr align 4 @__const.f.arr, i64 12, i1 false)
  %e1 = getelementptr inbounds [3 x i32], ptr %arr, i64 0, i64 1
  %e2 = getelementptr inbounds [3 x i32], ptr %arr, i64 0, i64 2
  %x = load i32, ptr %e1, align 4
  %y = load i32, ptr %e2, align 4
  %s = add i32 %x, %y
  ret i32 %s
}

define i32 @out(ptr %p, i32 %a) {
entry:
  %x = alloca { i32, i32 }, align 4
  %x1 = getelementptr inbounds { i32, i32 }, ptr %x, i32 0, i32 1
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %x, ptr align 4 %p, i64 8, i1 false)
  store i32 %a, ptr %x1, align 4
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %p, ptr align 4 %x, i64 8, i1 false)
  %l = load i32, ptr %x, align 4
  ret i32 %l
}

define i32 @chain(ptr %src, i1 %c) {
entry:
  %s = alloca %struct.Q, align 8
  %t = alloca %struct.Q, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %s, ptr align 8 %src, i64 16, i1 false)
  %arr = getelementptr inbounds %struct.Q, ptr %s, i32 0, i32 1
  %e1 = getelementptr inbounds [2 x i32], ptr %arr, i64 0, i64 1
  br i1 %c, label %t1, label %j

t1:
  store i32 9, ptr %e1, align 4
  br label %j

j:
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %t, ptr align 8 %s, i64 16, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 @q, ptr align 8 %t, i64 16, i1 false)
  %tarr = getelementptr inbounds %struct.Q, ptr %t, i32 0, i32 1
  %t1p = getelementptr inbounds [2 x i32], ptr %tarr, i64 0, i64 1
  %v = load i32, ptr %t1p, align 4
  %w = load i32, ptr %tarr, align 4
  %h = load i64, ptr %t, align 8
  %h32 = trunc i64 %h to i32
  %r = add i32 %v, %h32
  %r2 = add i32 %r, %w
  ret i32 %r2
}

attributes #0 = { nocallback nofree nounwind willreturn memory(argmem: readwrite) }
