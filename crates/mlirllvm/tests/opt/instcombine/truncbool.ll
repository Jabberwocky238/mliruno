; visitTrunc to i1: of shifts, of an or of a shift, of an xor (nuw), of usub.sat, as compares;
; and the demanded bits of a compare's operands (a sign test demands the sign bit only).

define i1 @lshr(i32 %x) {
  %s = lshr i32 %x, 2
  %t = trunc i32 %s to i1
  ret i1 %t
}

define i1 @sign(i32 %x) {
  %s = ashr i32 %x, 31
  %t = trunc i32 %s to i1
  ret i1 %t
}

define i1 @shl_shr(i32 %x) {
  %s = shl i32 4, %x
  %r = lshr i32 %s, 5
  %t = trunc i32 %r to i1
  ret i1 %t
}

define i1 @or_lshr(i32 %x) {
  %s = lshr i32 %x, 3
  %o = or i32 %s, %x
  %t = trunc i32 %o to i1
  ret i1 %t
}

define i1 @odd_shl(i32 %x) {
  %s = shl i32 3, %x
  %t = trunc i32 %s to i1
  ret i1 %t
}

define i1 @xor(i32 %x, i32 %y) {
  %s = xor i32 %x, %y
  %t = trunc nuw i32 %s to i1
  ret i1 %t
}

define i1 @usub(i32 %x) {
  %s = call i32 @llvm.usub.sat.i32(i32 1, i32 %x)
  %t = trunc i32 %s to i1
  ret i1 %t
}

define i1 @demanded(i32 %x) {
  %o = or i32 %x, 1
  %c = icmp slt i32 %o, 0
  ret i1 %c
}

define i1 @and_lshr(i32 %x) {
  %s = lshr exact i32 %x, 2
  %a = and i32 %s, 1
  %c = icmp ne i32 %a, 0
  ret i1 %c
}

declare i32 @llvm.usub.sat.i32(i32, i32)
