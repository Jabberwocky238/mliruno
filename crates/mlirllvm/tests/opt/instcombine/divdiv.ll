; (X / C1) / C2 as X / (C1*C2) where the product does not overflow; a division known 0 (isDivZero)
define i8 @s(i8 %a) {
  %t = sdiv i8 %a, -3
  %u = sdiv i8 %t, -3
  ret i8 %u
}
define i8 @sover(i8 %a) {
  %t = sdiv i8 %a, 16
  %u = sdiv i8 %t, 16
  ret i8 %u
}
define i32 @u(i32 %a) {
  %t = udiv i32 %a, 3
  %u = udiv i32 %t, 5
  ret i32 %u
}
define i8 @uover(i8 %a) {
  %t = udiv i8 %a, 20
  %u = udiv i8 %t, 20
  ret i8 %u
}
define i8 @rem(i8 %a) {
  %t = and i8 %a, 7
  %u = urem i8 %t, 8
  ret i8 %u
}
define i8 @sremdiv(i8 %a, i8 %b) {
  %t = srem i8 %a, %b
  %u = sdiv i8 %t, %b
  ret i8 %u
}
