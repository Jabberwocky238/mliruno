; SimplifyDemandedBits: operands simpler where only some bits of the result are used.

declare void @use(i32)

define i8 @trunc_shrinks_mul(i32 %x, i32 %y) {
  %m = mul nsw i32 %y, -10
  %a = add nsw i32 %m, %x
  %t = trunc nuw nsw i32 %a to i8
  ret i8 %t
}

define i32 @and_shrinks_or(i32 %x) {
  %o = or i32 %x, 65280
  %a = and i32 %o, 255
  ret i32 %a
}

define i32 @and_known_zero(i32 %x) {
  %s = shl i32 %x, 8
  %a = and i32 %s, 255
  ret i32 %a
}

define i32 @and_of_masked(i32 %x) {
  %m = and i32 %x, 15
  %a = and i32 %m, 255
  ret i32 %a
}

define i32 @xor_as_or(i32 %x, i32 %y) {
  %a = and i32 %x, 15
  %b = and i32 %y, 240
  %r = xor i32 %a, %b
  ret i32 %r
}

define i32 @sext_as_zext(i8 %x) {
  %s = sext i8 %x to i32
  %a = and i32 %s, 255
  ret i32 %a
}

define i32 @ashr_as_lshr(i32 %x) {
  %s = ashr i32 %x, 4
  %a = and i32 %s, 255
  ret i32 %a
}

define i8 @trunc_of_lshr(i32 %x) {
  %s = lshr i32 %x, 3
  %t = trunc i32 %s to i8
  %a = and i8 %t, 15
  ret i8 %a
}

define i32 @add_low_unused(i32 %x, i32 %y) {
  %b = shl i32 %y, 8
  %s = add i32 %x, %b
  %a = and i32 %s, 255
  ret i32 %a
}

define i32 @sub_flags(i32 %x, i32 %y) {
  %s = sub nuw nsw i32 %x, %y
  %a = and i32 %s, 255
  ret i32 %a
}

define i32 @shl_operand(i32 %x) {
  %o = or i32 %x, -16777216
  %s = shl i32 %o, 8
  ret i32 %s
}

define i32 @lshr_operand(i32 %x) {
  %o = or i32 %x, 15
  %s = lshr i32 %o, 4
  ret i32 %s
}

define i32 @multi_use(i32 %x, i32 %y) {
  %m = and i32 %y, -256
  %o = or i32 %x, %m
  call void @use(i32 %o)
  %a = and i32 %o, 255
  ret i32 %a
}

define i32 @select_consts(i1 %c) {
  %s = select i1 %c, i32 4351, i32 511
  %a = and i32 %s, 255
  ret i32 %a
}
