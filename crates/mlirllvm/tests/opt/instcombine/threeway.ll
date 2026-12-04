define i32 @f(i32 %x) {
  %7 = icmp sgt i32 %x, 0
  %8 = zext i1 %7 to i32
  %9 = icmp slt i32 %x, 0
  %10 = zext i1 %9 to i32
  %11 = sub nsw i32 %8, %10
  ret i32 %11
}
define i32 @a(i32 %x) {
  %1 = icmp sgt i32 %x, 0
  %2 = zext i1 %1 to i32
  %s = ashr i32 %x, 31
  %3 = add nsw i32 %s, %2
  ret i32 %3
}
define i32 @b(i32 %x) {
  %1 = icmp sgt i32 %x, 0
  %2 = zext i1 %1 to i32
  %s = lshr i32 %x, 31
  %3 = sub nsw i32 %2, %s
  ret i32 %3
}
define i8 @ucmp(i32 %x, i32 %y) {
  %lt = icmp ult i32 %x, %y
  %gt = icmp ugt i32 %x, %y
  %s = sext i1 %lt to i8
  %z = zext i1 %gt to i8
  %r = add i8 %z, %s
  ret i8 %r
}
define i32 @scmp_swapped(i32 %x, i32 %y) {
  %gt = icmp sgt i32 %x, %y
  %lt = icmp sgt i32 %y, %x
  %s = sext i1 %gt to i32
  %z = zext i1 %lt to i32
  %r = add i32 %s, %z
  ret i32 %r
}
define i32 @zero(i1 %b) {
  %s = sext i1 %b to i32
  %z = zext i1 %b to i32
  %r = add i32 %s, %z
  ret i32 %r
}
