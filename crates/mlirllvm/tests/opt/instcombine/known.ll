declare void @f(i64)

define void @loop(i32 %n) {
entry:
  br label %cond

cond:
  %i = phi i32 [ 0, %entry ], [ %inc, %body ]
  %cmp = icmp slt i32 %i, 1000
  br i1 %cmp, label %body, label %end

body:
  %x = xor i32 %i, 5
  %idx = sext i32 %x to i64
  call void @f(i64 %idx)
  %inc = add nsw i32 %i, 7
  br label %cond

end:
  ret void
}

define i32 @disjoint(i32 %x) {
entry:
  %a = shl i32 %x, 4
  %b = add i32 %a, 3
  ret i32 %b
}

define i64 @nneg(i32 %x) {
entry:
  %a = lshr i32 %x, 1
  call void @f(i64 0)
  %c = sext i32 %a to i64
  call void @f(i64 %c)
  ret i64 %c
}

define i32 @nuw(i8 %x, i8 %y) {
entry:
  %a = zext i8 %x to i32
  %b = zext i8 %y to i32
  %s = add i32 %a, %b
  %t = sub i32 %s, %b
  ret i32 %s
}

define i1 @known_cmp(i32 %x) {
entry:
  %a = and i32 %x, 15
  %c = icmp ult i32 %a, 16
  ret i1 %c
}

define i1 @samesign(i32 %x, i32 %y) {
entry:
  %a = lshr i32 %x, 1
  %b = lshr i32 %y, 2
  %c = icmp sgt i32 %a, %b
  ret i1 %c
}

define void @even(i32 %x) {
entry:
  %r = srem i32 %x, 2
  %c = icmp eq i32 %r, 0
  br i1 %c, label %a, label %b

a:
  call void @f(i64 1)
  ret void

b:
  call void @f(i64 2)
  ret void
}

define void @numbered(i32 %0) {
  %2 = icmp ne i32 %0, 1
  br i1 %2, label %3, label %4

3:
  call void @f(i64 1)
  ret void

4:
  ret void
}
