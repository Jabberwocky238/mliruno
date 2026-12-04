target datalayout = "e-m:e-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128"

define i32 @trunc_then_zext(i64 %x) {
  %t = trunc i64 %x to i8
  %z = zext i8 %t to i32
  ret i32 %z
}

define i32 @and_of_truncs(i64 %x, i64 %y) {
  %a = trunc i64 %x to i16
  %b = trunc i64 %y to i16
  %c = and i16 %a, %b
  %z = zext i16 %c to i32
  ret i32 %z
}

define i32 @lshr_of_trunc(i64 %x) {
  %a = trunc i64 %x to i16
  %s = lshr i16 %a, 3
  %z = zext i16 %s to i32
  ret i32 %z
}

define i32 @shl_of_trunc(i64 %x) {
  %a = trunc i64 %x to i16
  %s = shl i16 %a, 4
  %o = or i16 %s, 7
  %z = zext i16 %o to i32
  ret i32 %z
}

define i32 @two_uses(i64 %x, ptr %p) {
  %t = trunc i64 %x to i8
  %u = add i8 %t, 1
  store i8 %u, ptr %p, align 1
  %z = zext i8 %u to i32
  ret i32 %z
}

define i64 @select_of_exts(i1 %c, i8 %a, i8 %b) {
  %x = zext i8 %a to i16
  %y = sext i8 %b to i16
  %s = select i1 %c, i16 %x, i16 %y
  %z = zext i16 %s to i64
  ret i64 %z
}
