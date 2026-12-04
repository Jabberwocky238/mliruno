define i32 @even_half(i32 %x) {
entry:
  %a = and i32 %x, 1
  %c = icmp eq i32 %a, 0
  br i1 %c, label %even, label %odd

even:
  %h = sdiv i32 %x, 2
  ret i32 %h

odd:
  %m = mul i32 %x, 3
  ret i32 %m
}

define i32 @nonneg_div(i32 %x) {
entry:
  %c = icmp sgt i32 %x, -1
  br i1 %c, label %pos, label %neg

pos:
  %d = sdiv i32 %x, 5
  ret i32 %d

neg:
  ret i32 0
}

define i32 @range_mask(i32 %x) {
entry:
  %c = icmp ult i32 %x, 16
  br i1 %c, label %small, label %big

small:
  %m = and i32 %x, 15
  ret i32 %m

big:
  ret i32 -1
}

define i32 @eq_const(i32 %x) {
entry:
  %c = icmp ne i32 %x, 12
  br i1 %c, label %other, label %twelve

twelve:
  %r = add i32 %x, 1
  ret i32 %r

other:
  ret i32 0
}

define i32 @divs(i32 %x) {
  %a = sdiv i32 %x, -1
  %b = sdiv i32 %x, -2147483648
  %c = sdiv exact i32 %x, 8
  %d = sdiv exact i32 %x, -4
  %s = add i32 %a, %b
  %t = add i32 %c, %d
  %u = add i32 %s, %t
  ret i32 %u
}
