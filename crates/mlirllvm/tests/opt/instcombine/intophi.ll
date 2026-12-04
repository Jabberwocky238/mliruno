; foldOpIntoPhi: a binary operation with a constant on a phi, into each incoming value.

declare void @use(i32)

define i32 @consts(i1 %c) {
entry:
  br i1 %c, label %a, label %b

a:
  br label %j

b:
  br label %j

j:
  %p = phi i32 [ 3, %a ], [ 12, %b ]
  %r = add i32 %p, 5
  ret i32 %r
}

define i32 @one_moved(i1 %c, i32 %x) {
entry:
  br i1 %c, label %a, label %b

a:
  br label %j

b:
  br label %j

j:
  %p = phi i32 [ 3, %a ], [ %x, %b ]
  %r = xor i32 %p, 5
  ret i32 %r
}

define i32 @two_unsimplified(i1 %c, i32 %x, i32 %y) {
entry:
  br i1 %c, label %a, label %b

a:
  br label %j

b:
  br label %j

j:
  %p = phi i32 [ %y, %a ], [ %x, %b ]
  %r = or i32 %p, 5
  ret i32 %r
}

define i32 @identical_users(i1 %c) {
entry:
  br i1 %c, label %a, label %b

a:
  br label %j

b:
  br label %j

j:
  %p = phi i32 [ 3, %a ], [ 12, %b ]
  %r = and i32 %p, 6
  %s = and i32 %p, 6
  call void @use(i32 %s)
  ret i32 %r
}

define i32 @loop_flag(ptr %p, i32 %n) {
entry:
  br label %l

l:
  %i = phi i32 [ 0, %entry ], [ %i1, %l ]
  %f = phi i32 [ -1, %entry ], [ %g, %l ]
  %v = load i32, ptr %p, align 4
  %c = icmp sle i32 %v, %n
  %z = zext i1 %c to i32
  %g = and i32 %f, %z
  %i1 = add i32 %i, 1
  %e = icmp eq i32 %i1, 100
  br i1 %e, label %x, label %l

x:
  ret i32 %g
}

define void @select_phi_known(ptr %p, i32 %n) {
entry:
  br label %l

l:
  %a = phi i32 [ 1, %entry ], [ %sa, %l ]
  %v = load i32, ptr %p, align 4
  %c = icmp sgt i32 %v, %n
  %sa = select i1 %c, i32 0, i32 %a
  %e = icmp eq i32 %v, 0
  br i1 %e, label %x, label %l

x:
  %m = and i32 %sa, 2
  store i32 %m, ptr %p, align 4
  ret void
}
