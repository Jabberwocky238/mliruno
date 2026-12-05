
define i32 @f(i1 %c, i1 %d, i32 %a, i32 %b) {
entry:
  br i1 %c, label %left, label %right

left:                                             ; preds = %entry
  %x = add i32 %a, %b
  br label %join

right:                                            ; preds = %entry
  br i1 %d, label %right.join_crit_edge, label %exit

right.join_crit_edge:                             ; preds = %right
  %.pre = add i32 %a, %b
  br label %join

join:                                             ; preds = %right.join_crit_edge, %left
  %y.pre-phi = phi i32 [ %.pre, %right.join_crit_edge ], [ %x, %left ]
  ret i32 %y.pre-phi

exit:                                             ; preds = %right
  ret i32 0
}
