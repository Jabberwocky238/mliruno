
define i32 @sub_const(i32 %x) {
entry:
  %sub = add nsw i32 %x, -3
  ret i32 %sub
}

define i32 @sub_min(i32 %x) {
entry:
  %sub = xor i32 %x, -2147483648
  ret i32 %sub
}

define i32 @reassoc(i32 %x) {
entry:
  %b = add nsw i32 %x, 12
  ret i32 %b
}

define i32 @swap(i32 %x, i32 %y) {
entry:
  %a = add i32 %x, 3
  %m = mul i32 %a, %y
  ret i32 %m
}

define i32 @mul_pow2(i32 %x) {
entry:
  %m = shl nsw i32 %x, 3
  ret i32 %m
}

define i32 @mul_neg1(i32 %x) {
entry:
  %m = sub nsw i32 0, %x
  ret i32 %m
}

define i32 @udiv_pow2(i32 %x) {
entry:
  %d1 = lshr i32 %x, 4
  ret i32 %d1
}

define i32 @urem_pow2(i32 %x) {
entry:
  %r = and i32 %x, 7
  ret i32 %r
}

define i32 @and_chain(i32 %x) {
entry:
  %b = and i32 %x, 15
  ret i32 %b
}

define i32 @neg_sub(i32 %x, i32 %y) {
entry:
  %s = add nsw i32 %x, %y
  ret i32 %s
}
