
%struct.body = type { double, double, double, double, double, double, double }

@bs = global [3 x %struct.body] zeroinitializer, align 8

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.fmuladd.f64(double, double, double) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.sqrt.f64(double) #0

declare void @g()

define double @fields(i32 %i, i32 %j, double %x) {
  %a = sext i32 %i to i64
  %p = getelementptr inbounds [3 x %struct.body], ptr @bs, i64 0, i64 %a
  %pf = getelementptr inbounds nuw %struct.body, ptr %p, i32 0, i32 4
  %b = sext i32 %j to i64
  %q = getelementptr inbounds [3 x %struct.body], ptr @bs, i64 0, i64 %b
  %qf = getelementptr inbounds nuw %struct.body, ptr %q, i32 0, i32 6
  %1 = load double, ptr %qf, align 8
  store double %x, ptr %pf, align 8
  %s = call double @llvm.sqrt.f64(double %x)
  %2 = call double @llvm.fmuladd.f64(double %1, double %1, double %s)
  ret double %2
}

define double @same_field(i32 %i, i32 %j, double %x) {
  %a = sext i32 %i to i64
  %p = getelementptr inbounds [3 x %struct.body], ptr @bs, i64 0, i64 %a
  %b = sext i32 %j to i64
  %q = getelementptr inbounds [3 x %struct.body], ptr @bs, i64 0, i64 %b
  %1 = load double, ptr %q, align 8
  store double %x, ptr %p, align 8
  %2 = load double, ptr %q, align 8
  %3 = fadd double %1, %2
  ret double %3
}

define i32 @next(ptr %a, i32 %i, i32 %x) {
  %k = add nsw i32 %i, 1
  %e = sext i32 %i to i64
  %f = sext i32 %k to i64
  %p = getelementptr inbounds i32, ptr %a, i64 %e
  %q = getelementptr inbounds i32, ptr %a, i64 %f
  %1 = load i32, ptr %p, align 4
  store i32 %x, ptr %q, align 4
  %2 = add i32 %1, %1
  ret i32 %2
}

define i32 @call(ptr %a) {
  %1 = load i32, ptr %a, align 4
  call void @g()
  %2 = load i32, ptr %a, align 4
  %3 = add i32 %1, %2
  ret i32 %3
}

define i32 @loop(ptr %a, i32 %n, i1 %c) {
entry:
  br label %head

head:                                             ; preds = %latch, %entry
  %i = phi i32 [ 0, %entry ], [ %i1, %latch ]
  %e = sext i32 %i to i64
  %p = getelementptr inbounds i32, ptr %a, i64 %e
  %v = load i32, ptr %p, align 4
  %t = icmp slt i32 %v, %n
  br i1 %t, label %latch, label %inner

latch:                                            ; preds = %head
  %i1 = add nsw i32 %i, 1
  br label %head

inner:                                            ; preds = %inner, %head
  %w = phi i32 [ 0, %head ], [ %w1, %inner ]
  %w1 = add i32 %w, 1
  br i1 %c, label %inner, label %exit

exit:                                             ; preds = %inner
  store i32 %n, ptr %p, align 4
  ret i32 %v
}

attributes #0 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
