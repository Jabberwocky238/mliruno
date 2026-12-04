target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128-Fn32"

%struct.Q = type { i64, [2 x i32] }

@__const.f.arr = private unnamed_addr constant [3 x i32] [i32 1, i32 2, i32 3], align 4
@q = global %struct.Q zeroinitializer

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg) #0

define i32 @copy(i32 %a, i32 %b) {
entry:
  %s = sub i32 %b, %a
  ret i32 %s
}

define i32 @init(i64 %i) {
entry:
  %arr.sroa.0.0.copyload = load i32, ptr @__const.f.arr, align 4
  %arr.sroa.1.0.copyload = load i32, ptr getelementptr inbounds (i8, ptr @__const.f.arr, i64 4), align 4
  %arr.sroa.2.0.copyload = load i32, ptr getelementptr inbounds (i8, ptr @__const.f.arr, i64 8), align 4
  %s = add i32 %arr.sroa.1.0.copyload, %arr.sroa.2.0.copyload
  ret i32 %s
}

define i32 @out(ptr %p, i32 %a) {
entry:
  %x.sroa.0.0.copyload = load i32, ptr %p, align 4
  %x.sroa.3.0.p.sroa_idx = getelementptr inbounds i8, ptr %p, i64 4
  %x.sroa.3.0.copyload = load i32, ptr %x.sroa.3.0.p.sroa_idx, align 4
  store i32 %x.sroa.0.0.copyload, ptr %p, align 4
  %x.sroa.3.0.p.sroa_idx2 = getelementptr inbounds i8, ptr %p, i64 4
  store i32 %a, ptr %x.sroa.3.0.p.sroa_idx2, align 4
  ret i32 %x.sroa.0.0.copyload
}

define i32 @chain(ptr %src, i1 %c) {
entry:
  %s.sroa.0.0.copyload = load i64, ptr %src, align 8
  %s.sroa.2.0.src.sroa_idx = getelementptr inbounds i8, ptr %src, i64 8
  %s.sroa.2.0.copyload = load i32, ptr %s.sroa.2.0.src.sroa_idx, align 8
  %s.sroa.3.0.src.sroa_idx = getelementptr inbounds i8, ptr %src, i64 12
  %s.sroa.3.0.copyload = load i32, ptr %s.sroa.3.0.src.sroa_idx, align 4
  br i1 %c, label %t1, label %j

t1:                                               ; preds = %entry
  br label %j

j:                                                ; preds = %t1, %entry
  %s.sroa.3.0 = phi i32 [ 9, %t1 ], [ %s.sroa.3.0.copyload, %entry ]
  store i64 %s.sroa.0.0.copyload, ptr @q, align 8
  store i32 %s.sroa.2.0.copyload, ptr getelementptr inbounds (i8, ptr @q, i64 8), align 8
  store i32 %s.sroa.3.0, ptr getelementptr inbounds (i8, ptr @q, i64 12), align 4
  %h32 = trunc i64 %s.sroa.0.0.copyload to i32
  %r = add i32 %s.sroa.3.0, %h32
  %r2 = add i32 %r, %s.sroa.2.0.copyload
  ret i32 %r2
}

attributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
