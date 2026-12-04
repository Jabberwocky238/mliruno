
define i32 @ints(i1 %c) {
  br i1 %c, label %a, label %b

a:                                                ; preds = %0
  br label %b

b:                                                ; preds = %a, %0
  %.06 = phi i32 [ 1, %a ], [ 0, %0 ]
  %.05 = phi i32 [ 1, %a ], [ 0, %0 ]
  %.0 = phi i32 [ 1, %a ], [ 0, %0 ]
  %s = add i32 %.06, %.05
  %t = add i32 %s, %.0
  ret i32 %t
}

define double @floats(i1 %c, double %d, ptr %q) {
  br i1 %c, label %a, label %b

a:                                                ; preds = %0
  br label %b

b:                                                ; preds = %a, %0
  %.04 = phi double [ 1.000000e+00, %a ], [ 0.000000e+00, %0 ]
  %.03 = phi double [ 2.000000e+00, %a ], [ %d, %0 ]
  %.0 = phi ptr [ %q, %a ], [ null, %0 ]
  %1 = fadd double %.04, %.03
  %2 = fadd double %1, %.03
  ret double %2
}

define i32 @named(i32 %n) {
  br label %head

head:                                             ; preds = %body, %0
  %i.0 = phi i32 [ 0, %0 ], [ %3, %body ]
  %sum.0 = phi i32 [ 0, %0 ], [ %2, %body ]
  %1 = icmp slt i32 %i.0, %n
  br i1 %1, label %body, label %exit

body:                                             ; preds = %head
  %2 = add i32 %sum.0, %i.0
  %3 = add i32 %i.0, 1
  br label %head

exit:                                             ; preds = %head
  ret i32 %sum.0
}
