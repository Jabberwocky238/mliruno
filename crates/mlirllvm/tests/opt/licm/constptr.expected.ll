
%struct.body = type { double, double, double, double, double, double, double }

@bs = internal global [3 x %struct.body] zeroinitializer

define void @promote_constant_gep(i32 %n, double %x) {
entry:
  br label %outer

outer:                                            ; preds = %latch, %entry
  %i = phi i32 [ 0, %entry ], [ %i.next, %latch ]
  %v = phi double [ %x, %entry ], [ %w, %latch ]
  br label %inner

inner:                                            ; preds = %inner, %outer
  %j = phi i64 [ 1, %outer ], [ %j.next, %inner ]
  %p = getelementptr inbounds nuw [3 x %struct.body], ptr @bs, i64 0, i64 %j
  %q = getelementptr inbounds nuw i8, ptr %p, i64 40
  %l = load double, ptr %q, align 8
  %a = fadd double %l, %v
  store double %a, ptr %q, align 8
  %j.next = add nuw nsw i64 %j, 1
  %c = icmp eq i64 %j.next, 3
  br i1 %c, label %latch, label %inner

latch:                                            ; preds = %inner
  %w = fmul double %v, 2.000000e+00
  %i.next = add i32 %i, 1
  %d = icmp eq i32 %i.next, %n
  br i1 %d, label %exit, label %outer

exit:                                             ; preds = %latch
  %v.lcssa = phi double [ %v, %latch ]
  store double %v.lcssa, ptr getelementptr inbounds nuw (i8, ptr @bs, i64 40), align 8
  ret void
}

define void @index_may_be_zero(i32 %n, double %x, i64 %k) {
entry:
  br label %outer

outer:                                            ; preds = %latch, %entry
  %i = phi i32 [ 0, %entry ], [ %i.next, %latch ]
  %v = phi double [ %x, %entry ], [ %w, %latch ]
  store double %v, ptr getelementptr inbounds nuw (i8, ptr @bs, i64 40), align 8
  br label %inner

inner:                                            ; preds = %inner, %outer
  %j = phi i64 [ %k, %outer ], [ %j.next, %inner ]
  %p = getelementptr inbounds nuw [3 x %struct.body], ptr @bs, i64 0, i64 %j
  %q = getelementptr inbounds nuw i8, ptr %p, i64 40
  %l = load double, ptr %q, align 8
  %a = fadd double %l, %v
  store double %a, ptr %q, align 8
  %j.next = add nuw nsw i64 %j, 1
  %c = icmp eq i64 %j.next, 3
  br i1 %c, label %latch, label %inner

latch:                                            ; preds = %inner
  %w = fmul double %v, 2.000000e+00
  %i.next = add i32 %i, 1
  %d = icmp eq i32 %i.next, %n
  br i1 %d, label %exit, label %outer

exit:                                             ; preds = %latch
  ret void
}
