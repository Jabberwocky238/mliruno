; a compare of a binary operation on a constant against a constant, by the operation's range
define i1 @a(i8 %x) {
  %t = and i8 %x, 15
  %c = icmp ult i8 %t, 16
  ret i1 %c
}
define i1 @b(i8 %x) {
  %t = lshr i8 %x, 4
  %c = icmp ugt i8 %t, 15
  ret i1 %c
}
define i1 @c(i8 %x) {
  %t = srem i8 %x, 10
  %c = icmp slt i8 %t, 10
  ret i1 %c
}
define i1 @d(i8 %x) {
  %t = ashr i8 %x, 6
  %c = icmp sgt i8 %t, 1
  ret i1 %c
}
define i1 @e(i8 %x) {
  %t = or i8 %x, 16
  %c = icmp ult i8 %t, 16
  ret i1 %c
}
define i1 @f(i8 %x) {
  %t = sdiv i8 %x, -1
  %c = icmp eq i8 %t, -128
  ret i1 %c
}
