target datalayout = "e-m:e-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128"

define i32 @trunc_then_zext(i64 %x) {
  %t = trunc i64 %x to i32
  %z = and i32 %t, 255
  ret i32 %z
}

define i32 @and_of_truncs(i64 %x, i64 %y) {
  %c1 = and i64 %x, %y
  %c = trunc i64 %c1 to i32
  %z = and i32 %c, 65535
  ret i32 %z
}

define i32 @lshr_of_trunc(i64 %x) {
  %a = trunc i64 %x to i32
  %s = lshr i32 %a, 3
  %z = and i32 %s, 8191
  ret i32 %z
}

define i32 @shl_of_trunc(i64 %x) {
  %a = trunc i64 %x to i32
  %s = shl i32 %a, 4
  %o = and i32 %s, 65520
  %z = or disjoint i32 %o, 7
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
  %x = zext i8 %a to i64
  %y = sext i8 %b to i64
  %s = select i1 %c, i64 %x, i64 %y
  %z = and i64 %s, 65535
  ret i64 %z
}
