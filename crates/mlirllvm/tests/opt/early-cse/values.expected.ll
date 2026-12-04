
define i32 @same(i32 %x, i32 %y) {
entry:
  %a = add i32 %x, %y
  %c = mul i32 %a, %a
  %d = icmp slt i32 %x, %y
  %f = select i1 %d, i32 %x, i32 %y
  %h = add i32 %f, %f
  %i = zext i32 %h to i64
  %k = add i64 %i, %i
  %t = trunc i64 %k to i32
  %r = add i32 %c, %t
  ret i32 %r
}

define i32 @dominated(i1 %c, i32 %x, i32 %y) {
entry:
  %a = sub i32 %x, %y
  br i1 %c, label %l, label %r

l:                                                ; preds = %entry
  %l1 = mul i32 %a, 3
  br label %j

r:                                                ; preds = %entry
  %m = mul i32 %x, %y
  br label %j

j:                                                ; preds = %r, %l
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
  %c3 = icmp sle i32 %x, %y
  %s = add i32 %m1, %m1
  %t = add i32 %s, %m1
  ret i32 %t
}

define ptr @geps(ptr %p, i64 %n) {
entry:
  %a = getelementptr { i32, i32 }, ptr %p, i64 0, i32 1
  %c = getelementptr i32, ptr %p, i64 %n
  %e = getelementptr i8, ptr %a, i64 1
  ret ptr %e
}

define i32 @dead(i32 %x) {
entry:
  ret i32 %x
}
