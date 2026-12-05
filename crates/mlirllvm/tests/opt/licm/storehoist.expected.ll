
define void @only(ptr %p, i32 %v, i32 %n) {
entry:
  store i32 %v, ptr %p, align 4
  br label %loop

loop:                                             ; preds = %loop, %entry
  %i = phi i32 [ 0, %entry ], [ %next, %loop ]
  %next = add i32 %i, 1
  %c = icmp slt i32 %next, %n
  br i1 %c, label %loop, label %exit

exit:                                             ; preds = %loop
  ret void
}

define i32 @read(ptr %p, ptr %q, i32 %v, i32 %n) {
entry:
  store i32 %v, ptr %p, align 4
  %x = load i32, ptr %q, align 4
  br label %loop

loop:                                             ; preds = %loop, %entry
  %i = phi i32 [ 0, %entry ], [ %next, %loop ]
  %s = phi i32 [ 0, %entry ], [ %t, %loop ]
  %t = add i32 %s, %x
  %next = add i32 %i, 1
  %c = icmp slt i32 %next, %n
  br i1 %c, label %loop, label %exit

exit:                                             ; preds = %loop
  %t.lcssa = phi i32 [ %t, %loop ]
  ret i32 %t.lcssa
}
