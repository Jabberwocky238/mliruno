define i32 @count(i32 %n) {
entry:
  br label %head

head:
  %i = phi i32 [ 0, %entry ], [ %next, %body ]
  %c = icmp slt i32 %i, 100
  br i1 %c, label %body, label %exit

body:
  %next = add i32 %i, 1
  %idx = sext i32 %i to i64
  br label %head

exit:
  ret i32 %i
}

define i32 @bounded(i1 %p, i32 %x) {
entry:
  br label %head

head:
  %v = phi i32 [ 0, %entry ], [ %w, %latch ]
  %c = icmp ult i32 %v, 4
  br i1 %c, label %latch, label %exit

latch:
  %w = add i32 %v, 1
  br label %head

exit:
  %r = add i32 %v, %x
  ret i32 %r
}

define i32 @nested(i32 %x) {
entry:
  %c1 = icmp sgt i32 %x, 0
  br i1 %c1, label %pos, label %exit

pos:
  %c2 = icmp slt i32 %x, 50
  br i1 %c2, label %mid, label %exit

mid:
  %a = mul i32 %x, 2
  %b = sub i32 %a, 1
  %d = srem i32 %b, 7
  %e = shl i32 %x, 3
  %f = add i32 %d, %e
  ret i32 %f

exit:
  ret i32 -1
}

define i32 @both(i32 %x, i32 %y) {
entry:
  %c1 = icmp ult i32 %x, 16
  %c2 = icmp ult i32 %y, 16
  %c = and i1 %c1, %c2
  br i1 %c, label %t, label %f

t:
  %m = mul i32 %x, %y
  %s = add i32 %x, %y
  %r = add i32 %m, %s
  ret i32 %r

f:
  ret i32 0
}

define i32 @either(i32 %x) {
entry:
  %c1 = icmp ugt i32 %x, 100
  %c2 = icmp eq i32 %x, 0
  %c = select i1 %c1, i1 true, i1 %c2
  br i1 %c, label %t, label %f

t:
  ret i32 0

f:
  %a = add i32 %x, -1
  %b = icmp ult i32 %a, 100
  %r = zext i1 %b to i32
  ret i32 %r
}
