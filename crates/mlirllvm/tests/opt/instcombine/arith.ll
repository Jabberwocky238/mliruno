define i32 @sub_const(i32 %x) {
entry:
  %sub = sub nsw i32 %x, 3
  ret i32 %sub
}

define i32 @sub_min(i32 %x) {
entry:
  %sub = sub nsw i32 %x, -2147483648
  ret i32 %sub
}

define i32 @reassoc(i32 %x) {
entry:
  %a = add nsw i32 %x, 5
  %b = add nsw i32 %a, 7
  ret i32 %b
}

define i32 @swap(i32 %x, i32 %y) {
entry:
  %a = add i32 3, %x
  %m = mul i32 %a, %y
  ret i32 %m
}

define i32 @mul_pow2(i32 %x) {
entry:
  %m = mul nsw i32 %x, 8
  ret i32 %m
}

define i32 @mul_neg1(i32 %x) {
entry:
  %m = mul nsw i32 %x, -1
  ret i32 %m
}

define i32 @udiv_pow2(i32 %x) {
entry:
  %d = udiv i32 %x, 16
  ret i32 %d
}

define i32 @urem_pow2(i32 %x) {
entry:
  %r = urem i32 %x, 8
  ret i32 %r
}

define i32 @and_chain(i32 %x) {
entry:
  %a = and i32 %x, 255
  %b = and i32 %a, 15
  ret i32 %b
}

define i32 @neg_sub(i32 %x, i32 %y) {
entry:
  %n = sub nsw i32 0, %y
  %s = sub nsw i32 %x, %n
  ret i32 %s
}
