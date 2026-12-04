define i32 @chain(i32 %x) {
entry:
  %a = add i32 %x, 1
  br label %b1

b1:
  %b = mul i32 %a, 2
  br label %b2

b2:
  %c = sub i32 %b, 3
  ret i32 %c
}

define i32 @unreachable(i32 %x) {
entry:
  br label %exit

dead:
  %d = add i32 %x, 1
  br label %dead2

dead2:
  br label %exit

exit:
  %p = phi i32 [ %x, %entry ], [ %d, %dead2 ]
  ret i32 %p
}

define void @self_loop() {
entry:
  ret void

l:
  br label %l
}

define i32 @forward(i1 %c, i32 %x, i32 %y) {
entry:
  br i1 %c, label %a, label %b

a:
  %s = add i32 %x, %y
  call void @g(i32 %s)
  br label %e1

e1:
  br label %join

b:
  call void @g(i32 %y)
  br label %join

join:
  %p = phi i32 [ %s, %e1 ], [ %y, %b ]
  ret i32 %p
}

declare void @g(i32)

define i32 @numbered(i32 %0) {
  br label %2

2:
  %3 = add i32 %0, 1
  br label %4

4:
  ret i32 %3
}

define i32 @dup_phis(i1 %c, i32 %x, i32 %y) {
entry:
  br i1 %c, label %a, label %j

a:
  call void @g(i32 %x)
  br label %j

j:
  %p = phi i32 [ %x, %a ], [ %y, %entry ]
  %q = phi i32 [ %x, %a ], [ %y, %entry ]
  %r = add i32 %p, %q
  ret i32 %r
}
