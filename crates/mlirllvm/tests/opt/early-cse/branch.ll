define i32 @cond(i32 %x, i32 %y) {
entry:
  %c = icmp slt i32 %x, %y
  br i1 %c, label %t, label %f

t:
  %c2 = icmp slt i32 %x, %y
  %r1 = select i1 %c2, i32 1, i32 2
  %z = zext i1 %c to i32
  %s1 = add i32 %r1, %z
  ret i32 %s1

f:
  %c3 = icmp sgt i32 %y, %x
  %r2 = select i1 %c3, i32 3, i32 4
  ret i32 %r2
}

define i32 @and(i1 %a, i1 %b) {
entry:
  %c = and i1 %a, %b
  br i1 %c, label %t, label %f

t:
  %x = select i1 %a, i32 1, i32 2
  %y = select i1 %b, i32 3, i32 4
  %s = add i32 %x, %y
  ret i32 %s

f:
  %z = select i1 %a, i32 5, i32 6
  ret i32 %z
}

define i32 @merge(i1 %c, i32 %x) {
entry:
  %k = icmp eq i32 %x, 0
  br i1 %k, label %a, label %b

a:
  br label %j

b:
  br label %j

j:
  %p = phi i1 [ %k, %a ], [ %k, %b ]
  %q = zext i1 %k to i32
  %r = zext i1 %p to i32
  %s = add i32 %q, %r
  ret i32 %s
}
