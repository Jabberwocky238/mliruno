
define i8 @s(i8 %a) {
  %u = sdiv i8 %a, 9
  ret i8 %u
}

define i8 @sover(i8 %a) {
  ret i8 0
}

define i32 @u(i32 %a) {
  %u = udiv i32 %a, 15
  ret i32 %u
}

define i8 @uover(i8 %a) {
  ret i8 0
}

define i8 @rem(i8 %a) {
  %t = and i8 %a, 7
  ret i8 %t
}

define i8 @sremdiv(i8 %a, i8 %b) {
  ret i8 0
}
