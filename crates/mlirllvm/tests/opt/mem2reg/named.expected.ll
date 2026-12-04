
define i32 @diamond(i1 %c, i32 %a, i32 %b) {
entry:
  br i1 %c, label %then, label %else

then:                                             ; preds = %entry
  br label %join

else:                                             ; preds = %entry
  br label %join

join:                                             ; preds = %else, %then
  %y.0 = phi i32 [ 0, %then ], [ 1, %else ]
  %x.0 = phi i32 [ %a, %then ], [ %b, %else ]
  %s = add i32 %x.0, %y.0
  ret i32 %s
}

define i32 @loop(i32 %n) {
entry:
  br label %cond

cond:                                             ; preds = %body, %entry
  %sum.0 = phi i32 [ 0, %entry ], [ %sv2, %body ]
  %i.0 = phi i32 [ 0, %entry ], [ %inc, %body ]
  %lt = icmp slt i32 %i.0, %n
  br i1 %lt, label %body, label %exit

body:                                             ; preds = %cond
  %sv2 = add nsw i32 %sum.0, %i.0
  %inc = add nsw i32 %i.0, 1
  br label %cond

exit:                                             ; preds = %cond
  ret i32 %sum.0
}

define i32 @clash(i1 %c) {
entry:
  br i1 %c, label %a, label %b

a:                                                ; preds = %entry
  br label %j

b:                                                ; preds = %entry
  br label %j

j:                                                ; preds = %b, %a
  %x.02 = phi i32 [ 1, %a ], [ 2, %b ]
  %x.0 = add i32 0, 0
  %x.01 = add i32 0, 0
  ret i32 %x.02
}
