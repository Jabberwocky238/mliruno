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
  %s = add i32 %a, undef
  ret i32 %s
}

define float @zero(i32 %a, i1 %c) {
entry:
  br i1 %c, label %t, label %j

t:                                                ; preds = %entry
  br label %j

j:                                                ; preds = %t, %entry
  %p.sroa.0.0 = phi i32 [ %a, %t ], [ 0, %entry ]
  %xf = sitofp i32 %p.sroa.0.0 to float
  %zf = sitofp i32 0 to float
  %s = fadd float %xf, 0.000000e+00
  %r = fadd float %s, %zf
  ret float %r
}

define i32 @ones() {
entry:
  ret i32 16843009
}

define double @floats(i1 %c) {
entry:
  %xe = fpext float 0.000000e+00 to double
  %s = fadd double %xe, 0.000000e+00
  store double %s, ptr null, align 8
  ret double %s
}

define i32 @named(i32 %n) {
entry:
  br label %loop

loop:                                             ; preds = %loop, %entry
  %s.sroa.41.0 = phi i32 [ 0, %entry ], [ %new, %loop ]
  %i.0 = phi i32 [ 0, %entry ], [ %iv2, %loop ]
  %new = add i32 %s.sroa.41.0, %i.0
  %iv2 = add i32 %i.0, 1
  %done = icmp sge i32 %iv2, %n
  br i1 %done, label %exit, label %loop

exit:                                             ; preds = %loop
  %sum = add i32 0, %new
  ret i32 %sum
}

define i64 @partial(i64 %a) {
entry:
  %s = add i64 -1, %a
  ret i64 %s
}

attributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: write) }
attributes #1 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
