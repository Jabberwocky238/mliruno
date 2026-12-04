define i32 @same(i1 %c, i32 %x) {
entry:
  br i1 %c, label %a, label %b

a:
  br label %j

b:
  br label %j

j:
  %p = phi i32 [ %x, %a ], [ %x, %b ]
  %q = phi i32 [ %x, %a ], [ undef, %b ]
  %r = add i32 %p, %q
  ret i32 %r
}

define i32 @loop(i32 %x, i32 %n) {
entry:
  br label %l

l:
  %p = phi i32 [ %x, %entry ], [ %p, %l ]
  %i = phi i32 [ 0, %entry ], [ %i1, %l ]
  %i1 = add i32 %i, 1
  %done = icmp eq i32 %i1, %n
  br i1 %done, label %exit, label %l

exit:
  %z = add i32 %p, 0
  ret i32 %z
}

define i32 @unreachable(i32 %x) {
entry:
  ret i32 %x

dead:
  %a = add i32 %x, 0
  %b = add i32 %a, 1
  ret i32 %b
}
