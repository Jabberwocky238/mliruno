
declare void @u(i32)

define i1 @pow2(i32 %y) {
  %a = and i32 %y, 4
  %c = icmp ne i32 %a, 0
  ret i1 %c
}

define i1 @offset(i32 %y) {
  %s = add i32 %y, 1
  call void @u(i32 %s)
  %c = trunc i32 %y to i1
  ret i1 %c
}

define i1 @shift(i32 %x) {
  %s = lshr i32 %x, 3
  call void @u(i32 %s)
  %1 = and i32 %x, 48
  %c = icmp eq i32 %1, 16
  ret i1 %c
}

define i1 @shift_lost(i32 %x) {
  %s = shl i32 %x, 4
  call void @u(i32 %s)
  ret i1 false
}

define i1 @shift_var(i32 %x, i32 %y) {
  %1 = shl nuw i32 1, %y
  %2 = and i32 %x, %1
  %c = icmp eq i32 %2, 0
  ret i1 %c
}

define void @chain(i32 %x, i1 %c) {
  %1 = add nsw i32 %x, -4
  br i1 %c, label %a, label %b

a:                                                ; preds = %0
  %2 = lshr exact i32 %1, 2
  %3 = add nuw nsw i32 %2, 1
  %4 = and i32 %3, 2147483646
  call void @u(i32 %4)
  br label %b

b:                                                ; preds = %a, %0
  %5 = and i32 %1, 4
  %.not = icmp eq i32 %5, 0
  br i1 %.not, label %e, label %d

d:                                                ; preds = %b
  call void @u(i32 1)
  ret void

e:                                                ; preds = %b
  ret void
}
