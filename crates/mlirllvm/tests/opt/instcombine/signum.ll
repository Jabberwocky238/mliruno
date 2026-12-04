declare void @use(i8)

define i32 @ne(i32 %x) {
  %a = ashr i32 %x, 31
  %c = icmp ne i32 %x, 0
  %z = zext i1 %c to i32
  %r = or i32 %a, %z
  ret i32 %r
}

define i8 @sgt_swapped(i8 %x) {
  %c = icmp sgt i8 %x, 0
  %z = zext i1 %c to i8
  %a = ashr i8 %x, 7
  %r = or i8 %z, %a
  ret i8 %r
}

define i8 @both_used(i8 %x) {
  %a = ashr i8 %x, 7
  call void @use(i8 %a)
  %c = icmp ne i8 %x, 0
  %z = zext i1 %c to i8
  call void @use(i8 %z)
  %r = or i8 %a, %z
  ret i8 %r
}

define i8 @other_value(i8 %x, i8 %y) {
  %a = ashr i8 %x, 7
  %c = icmp ne i8 %y, 0
  %z = zext i1 %c to i8
  %r = or i8 %a, %z
  ret i8 %r
}
