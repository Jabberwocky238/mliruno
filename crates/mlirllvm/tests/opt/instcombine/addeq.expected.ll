
declare void @use(i32)

define i1 @one_use(i32 %x) {
  %1 = icmp eq i32 %x, 1
  ret i1 %1
}

define i1 @not_equal(i8 %x) {
  %1 = icmp ne i8 %x, 106
  ret i1 %1
}

define i1 @two_uses(i32 %x) {
  %1 = add i32 %x, 7
  call void @use(i32 %1)
  %2 = icmp eq i32 %1, 3
  ret i1 %2
}
