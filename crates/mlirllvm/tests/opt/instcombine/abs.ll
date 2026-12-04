define i32 @negate(i32 %x) {
  %n = xor i32 %x, -1
  %a = add i32 %n, 1
  ret i32 %a
}
define i32 @abs(i32 %x) {
  %c = icmp slt i32 %x, 0
  %n = sub i32 0, %x
  %s = select i1 %c, i32 %n, i32 %x
  ret i32 %s
}
define i32 @nabs(i32 %x) {
  %c = icmp sgt i32 %x, -1
  %n = sub nsw i32 0, %x
  %s = select i1 %c, i32 %n, i32 %x
  ret i32 %s
}
define i32 @abs_used(i32 %x) {
  %c = icmp slt i32 %x, 0
  %n = xor i32 %x, -1
  %a = add i32 %n, 1
  %s = select i1 %c, i32 %a, i32 %x
  %z = zext i1 %c to i32
  %r = add i32 %s, %z
  ret i32 %r
}
define i32 @not_plus(i32 %x) {
  %n = xor i32 %x, -1
  %a = add nsw i32 %n, 5
  ret i32 %a
}
define i32 @sub_plus(i32 %x) {
  %n = sub i32 10, %x
  %a = add i32 %n, 5
  ret i32 %a
}
define i32 @abs_nsw(i32 %x) {
  %c = icmp slt i32 %x, 1
  %n = sub nsw i32 0, %x
  %s = select i1 %c, i32 %n, i32 %x
  %t = and i32 %s, -2147483648
  ret i32 %t
}
