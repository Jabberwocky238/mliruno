; a store the loop's only access to memory, of invariant operands, run every time round: before
; the loop; one with a load in the loop: not
define void @only(ptr %p, i32 %v, i32 %n) {
entry:
  br label %loop

loop:
  %i = phi i32 [ 0, %entry ], [ %next, %loop ]
  store i32 %v, ptr %p, align 4
  %next = add i32 %i, 1
  %c = icmp slt i32 %next, %n
  br i1 %c, label %loop, label %exit

exit:
  ret void
}

define i32 @read(ptr %p, ptr %q, i32 %v, i32 %n) {
entry:
  br label %loop

loop:
  %i = phi i32 [ 0, %entry ], [ %next, %loop ]
  %s = phi i32 [ 0, %entry ], [ %t, %loop ]
  store i32 %v, ptr %p, align 4
  %x = load i32, ptr %q, align 4
  %t = add i32 %s, %x
  %next = add i32 %i, 1
  %c = icmp slt i32 %next, %n
  br i1 %c, label %loop, label %exit

exit:
  ret i32 %t
}
