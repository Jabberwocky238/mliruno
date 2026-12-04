
define i32 @cond(i32 %x, i32 %y) {
entry:
  %c = icmp slt i32 %x, %y
  br i1 %c, label %t, label %f

t:                                                ; preds = %entry
  ret i32 2

f:                                                ; preds = %entry
  ret i32 4
}

define i32 @and(i1 %a, i1 %b) {
entry:
  %c = and i1 %a, %b
  br i1 %c, label %t, label %f

t:                                                ; preds = %entry
  %x = select i1 %a, i32 1, i32 2
  %y = select i1 %b, i32 3, i32 4
  %s = add i32 %x, %y
  ret i32 %s

f:                                                ; preds = %entry
  %z = select i1 %a, i32 5, i32 6
  ret i32 %z
}

define i32 @merge(i1 %c, i32 %x) {
entry:
  %k = icmp eq i32 %x, 0
  br i1 %k, label %a, label %b

a:                                                ; preds = %entry
  br label %j

b:                                                ; preds = %entry
  br label %j

j:                                                ; preds = %b, %a
  %p = phi i1 [ true, %a ], [ false, %b ]
  %q = zext i1 %k to i32
  %r = zext i1 %p to i32
  %s = add i32 %q, %r
  ret i32 %s
}
