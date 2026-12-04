define i32 @same(i32 %x, i32 %y) {
entry:
  %a = add nsw i32 %x, %y
  %b = add i32 %y, %x
  %c = mul i32 %a, %b
  %d = icmp slt i32 %x, %y
  %e = icmp sgt i32 %y, %x
  %f = select i1 %d, i32 %x, i32 %y
  %g = select i1 %e, i32 %x, i32 %y
  %h = add i32 %f, %g
  %i = zext i32 %h to i64
  %j = zext i32 %h to i64
  %k = add i64 %i, %j
  %t = trunc i64 %k to i32
  %r = add i32 %c, %t
  ret i32 %r
}

define i32 @dominated(i1 %c, i32 %x, i32 %y) {
entry:
  %a = sub i32 %x, %y
  br i1 %c, label %l, label %r

l:
  %b = sub i32 %x, %y
  %l1 = mul i32 %b, 3
  br label %j

r:
  %m = mul i32 %x, %y
  br label %j

j:
  %p = phi i32 [ %l1, %l ], [ %m, %r ]
  %n = mul i32 %x, %y
  %s = add i32 %p, %n
  %t = add i32 %s, %a
  ret i32 %t
}

define i32 @minmax(i32 %x, i32 %y) {
entry:
  %c1 = icmp sgt i32 %x, %y
  %m1 = select i1 %c1, i32 %x, i32 %y
  %c2 = icmp slt i32 %y, %x
  %m2 = select i1 %c2, i32 %x, i32 %y
  %c3 = icmp sle i32 %x, %y
  %m3 = select i1 %c3, i32 %y, i32 %x
  %s = add i32 %m1, %m2
  %t = add i32 %s, %m3
  ret i32 %t
}

define ptr @geps(ptr %p, i64 %n) {
entry:
  %a = getelementptr inbounds { i32, i32 }, ptr %p, i64 0, i32 1
  %b = getelementptr i8, ptr %p, i64 4
  %c = getelementptr i32, ptr %p, i64 %n
  %d = getelementptr i32, ptr %p, i64 %n
  %e = getelementptr i8, ptr %b, i64 1
  %f = getelementptr i8, ptr %a, i64 1
  %g = icmp eq ptr %c, %d
  %h = icmp eq ptr %e, %f
  %r = select i1 %g, ptr %e, ptr %f
  %s = select i1 %h, ptr %r, ptr null
  ret ptr %s
}

define i32 @dead(i32 %x) {
entry:
  %a = add i32 %x, 1
  %b = add i32 %x, 0
  %u = alloca i32, align 4
  ret i32 %b
}
