
define i8 @sext_in_reg(i8 %x) {
  %sext = shl i8 %x, 1
  %1 = ashr exact i8 %sext, 1
  ret i8 %1
}

define i8 @sext_in_reg2(i8 %x) {
  %sext = shl i8 %x, 1
  %1 = ashr exact i8 %sext, 1
  ret i8 %1
}

define i32 @signmask(i32 %x, i32 %y) {
  %1 = xor i32 %y, -2147483645
  %2 = add i32 %1, 5
  ret i32 %2
}

define i8 @sub(i8 %x) {
  %m = and i8 %x, 7
  %1 = sub nuw nsw i8 10, %m
  ret i8 %1
}

define i32 @zext_sext(i16 %x) {
  %1 = sext i16 %x to i32
  ret i32 %1
}
