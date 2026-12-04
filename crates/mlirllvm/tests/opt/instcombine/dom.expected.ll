
define i32 @even_half(i32 %x) {
entry:
  %a = and i32 %x, 1
  %c = icmp eq i32 %a, 0
  br i1 %c, label %even, label %odd

even:                                             ; preds = %entry
  %h = ashr exact i32 %x, 1
  ret i32 %h

odd:                                              ; preds = %entry
  %m = mul i32 %x, 3
  ret i32 %m
}

define i32 @nonneg_div(i32 %x) {
entry:
  %c = icmp sgt i32 %x, -1
  br i1 %c, label %pos, label %neg

pos:                                              ; preds = %entry
  %d = udiv i32 %x, 5
  ret i32 %d

neg:                                              ; preds = %entry
  ret i32 0
}

define i32 @range_mask(i32 %x) {
entry:
  %c = icmp ult i32 %x, 16
  br i1 %c, label %small, label %big

small:                                            ; preds = %entry
  ret i32 %x

big:                                              ; preds = %entry
  ret i32 -1
}

define i32 @eq_const(i32 %x) {
entry:
  %c.not = icmp eq i32 %x, 12
  br i1 %c.not, label %twelve, label %other

twelve:                                           ; preds = %entry
  ret i32 13

other:                                            ; preds = %entry
  ret i32 0
}

define i32 @divs(i32 %x) {
  %1 = icmp eq i32 %x, -2147483648
  %b = zext i1 %1 to i32
  %c = ashr exact i32 %x, 3
  %d.neg = ashr exact i32 %x, 2
  %s = sub i32 %b, %x
  %t = sub nsw i32 %c, %d.neg
  %u = add i32 %s, %t
  ret i32 %u
}
