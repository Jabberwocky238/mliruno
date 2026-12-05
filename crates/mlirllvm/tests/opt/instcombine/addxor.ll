; The end of foldAddWithConstant: (X ^ C2) + -C2 a sign extension in the register when X's high
; bits are zero (shifts named sext); (X ^ signmask) + C; (X ^ C2) + C as a subtraction when X
; has no bits but C2's; add (zext (xor X, SMIN)), sext SMIN as a sext.

define i8 @sext_in_reg(i8 %x) {
  %1 = add i8 %x, 64
  %2 = and i8 %1, 127
  %3 = add nsw i8 %2, -64
  ret i8 %3
}

define i8 @sext_in_reg2(i8 %x) {
  %m = and i8 %x, 127
  %1 = xor i8 %m, 64
  %3 = add nsw i8 %1, -64
  ret i8 %3
}

define i32 @signmask(i32 %x, i32 %y) {
  %1 = xor i32 %y, 3
  %2 = xor i32 %1, -2147483648
  %3 = add i32 %2, 5
  ret i32 %3
}

define i8 @sub(i8 %x) {
  %m = and i8 %x, 7
  %1 = xor i8 %m, 7
  %2 = add i8 %1, 3
  ret i8 %2
}

define i32 @zext_sext(i16 %x) {
  %1 = xor i16 %x, -32768
  %2 = zext i16 %1 to i32
  %3 = add i32 %2, -32768
  ret i32 %3
}
