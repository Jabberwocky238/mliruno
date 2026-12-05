target datalayout = "e-m:e-i8:8:32-i16:16:32-i64:64-n32:64-S128"

define i64 @trunc(ptr %p) {
  %x = load i64, ptr %p, align 8
  %sext = shl i64 %x, 32
  %s = ashr exact i64 %sext, 32
  ret i64 %s
}

define i64 @add(i64 %x, i64 %y) {
  %c = add i64 %x, %y
  %sext = shl i64 %c, 32
  %s = ashr exact i64 %sext, 32
  ret i64 %s
}

define i64 @signbits(i64 %x, ptr %q) {
  %a = ashr i64 %x, 50
  %t = trunc nsw i64 %a to i16
  store i16 %t, ptr %q, align 2
  ret i64 %a
}

define i32 @lshr(i64 %y) {
  %1 = ashr i64 %y, 48
  %s = trunc nsw i64 %1 to i32
  ret i32 %s
}

define i64 @twouses(i64 %x, ptr %q) {
  %t = trunc i64 %x to i32
  store i32 %t, ptr %q, align 4
  %sext = shl i64 %x, 32
  %s = ashr exact i64 %sext, 32
  ret i64 %s
}
