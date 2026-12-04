
define i32 @same(i1 %c, i32 %x) {
entry:
  br i1 %c, label %a, label %b

a:                                                ; preds = %entry
  br label %j

b:                                                ; preds = %entry
  br label %j

j:                                                ; preds = %b, %a
  %q = phi i32 [ %x, %a ], [ undef, %b ]
  %r = add i32 %x, %q
  ret i32 %r
}

define i32 @loop(i32 %x, i32 %n) {
entry:
  br label %l

l:                                                ; preds = %l, %entry
  %i = phi i32 [ 0, %entry ], [ %i1, %l ]
  %i1 = add i32 %i, 1
  %done = icmp eq i32 %i1, %n
  br i1 %done, label %exit, label %l

exit:                                             ; preds = %l
  ret i32 %x
}

define i32 @unreachable(i32 %x) {
entry:
  ret i32 %x

dead:                                             ; No predecessors!
  %a = add i32 %x, 0
  %b = add i32 %a, 1
  ret i32 %b
}
