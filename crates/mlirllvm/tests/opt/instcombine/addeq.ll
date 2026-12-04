declare void @use(i32)

define i1 @one_use(i32 %x) {
  %1 = add nsw i32 %x, -1
  %2 = icmp eq i32 %1, 0
  ret i1 %2
}

define i1 @not_equal(i8 %x) {
  %1 = add i8 %x, 100
  %2 = icmp ne i8 %1, -50
  ret i1 %2
}

define i1 @two_uses(i32 %x) {
  %1 = add i32 %x, 7
  call void @use(i32 %1)
  %2 = icmp eq i32 %1, 3
  ret i1 %2
}
