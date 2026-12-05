; LLVM's visitSExt: the expression extended computed in the wider type, the high bits filled
; by shifts named `sext`; `sext (trunc X)` as shifts of `X`, as a cast of `X` when it has the
; sign bits, as an `ashr` of `lshr`'s operand.

target datalayout = "e-m:e-i8:8:32-i16:16:32-i64:64-n32:64-S128"

define i64 @trunc(ptr %p) {
  %x = load i64, ptr %p, align 8
  %t = trunc i64 %x to i32
  %s = sext i32 %t to i64
  ret i64 %s
}

define i64 @add(i64 %x, i64 %y) {
  %a = trunc i64 %x to i32
  %b = trunc i64 %y to i32
  %c = add i32 %a, %b
  %s = sext i32 %c to i64
  ret i64 %s
}

define i64 @signbits(i64 %x, ptr %q) {
  %a = ashr i64 %x, 50
  %t = trunc i64 %a to i16
  store i16 %t, ptr %q, align 2
  %s = sext i16 %t to i64
  ret i64 %s
}

define i32 @lshr(i64 %y) {
  %l = lshr i64 %y, 48
  %t = trunc i64 %l to i16
  %s = sext i16 %t to i32
  ret i32 %s
}

define i64 @twouses(i64 %x, ptr %q) {
  %t = trunc i64 %x to i32
  store i32 %t, ptr %q, align 4
  %s = sext i32 %t to i64
  ret i64 %s
}
