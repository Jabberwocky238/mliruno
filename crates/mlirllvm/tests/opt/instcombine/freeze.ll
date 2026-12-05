; instcombine of a freeze of a recurrence's phi: the phi, the flags making poison dropped on the
; way back to it, the start value frozen when it may be poison (`.fr`).

define i64 @rec(i64 %n) {
entry:
  br label %l

l:
  %v = phi i64 [ 1000, %entry ], [ %q, %l ]
  %f = freeze i64 %v
  %d = add nuw i64 %f, 1
  %q = udiv exact i64 %v, 10
  %c = icmp ult i64 %v, 10
  br i1 %c, label %x, label %l

x:
  ret i64 %d
}

define i64 @start(i64 %s) {
entry:
  br label %l

l:
  %v = phi i64 [ %s, %entry ], [ %q, %l ]
  %f = freeze i64 %v
  %q = lshr exact i64 %v, 1
  %c = icmp ult i64 %v, 10
  br i1 %c, label %x, label %l

x:
  ret i64 %f
}
