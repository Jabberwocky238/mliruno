; The Negator: X - Y as -Y + X where -Y costs nothing more.

declare void @use(i32)

define i32 @mul_const(i32 %x, i32 %y) {
  %m = mul i32 %y, 10
  %r = sub i32 %x, %m
  ret i32 %r
}

define i32 @sub_swap(i32 %x, i32 %a, i32 %b) {
  %s = sub i32 %a, %b
  %r = sub i32 %x, %s
  ret i32 %r
}

define i32 @inc(i32 %x, i32 %a) {
  %s = add i32 %a, 1
  %r = sub i32 %x, %s
  ret i32 %r
}

define i32 @not(i32 %x, i32 %a) {
  %s = xor i32 %a, -1
  %r = sub i32 %x, %s
  ret i32 %r
}

define i32 @zext_bool(i32 %x, i1 %c) {
  %s = zext i1 %c to i32
  %r = sub i32 %x, %s
  ret i32 %r
}

define i32 @select_consts(i32 %x, i1 %c) {
  %s = select i1 %c, i32 5, i32 -7
  %r = sub i32 %x, %s
  ret i32 %r
}

define i32 @select_hands(i32 %x, i1 %c, i32 %a, i32 %b) {
  %n = sub i32 %a, %b
  %m = mul i32 %b, 3
  %s = select i1 %c, i32 %n, i32 %m
  %r = sub i32 %x, %s
  ret i32 %r
}

define i32 @shl_of_sub(i32 %x, i32 %a, i32 %b) {
  %n = sub i32 %a, %b
  %s = shl i32 %n, 2
  %r = sub i32 %x, %s
  ret i32 %r
}

define i32 @neg_shl(i32 %a) {
  %s = shl i32 %a, 3
  %r = sub i32 0, %s
  ret i32 %r
}

define i32 @neg_add(i32 %a, i32 %b) {
  %n = sub i32 %a, %b
  %s = add i32 %n, %b
  %r = sub i32 0, %s
  ret i32 %r
}

define i32 @neg_add_one_side(i32 %a, i32 %b, i32 %c) {
  %n = sub i32 %a, %b
  %s = add i32 %n, %c
  %r = sub nsw i32 0, %s
  ret i32 %r
}

define i32 @neg_xor_const(i32 %a) {
  %s = xor i32 %a, 12
  %r = sub i32 0, %s
  ret i32 %r
}

define i32 @sdiv_const(i32 %x, i32 %a) {
  %s = sdiv exact i32 %a, 3
  %r = sub i32 %x, %s
  ret i32 %r
}

define i8 @trunc_of(i8 %x, i32 %a, i32 %b) {
  %n = sub i32 %a, %b
  %t = trunc i32 %n to i8
  %r = sub i8 %x, %t
  ret i8 %r
}

define i32 @two_uses(i32 %x, i32 %y) {
  %m = mul i32 %y, 10
  call void @use(i32 %m)
  %r = sub i32 %x, %m
  ret i32 %r
}

define i32 @not_negatible(i32 %x, i32 %a, i32 %b) {
  %n = sub i32 %a, %b
  %m = mul i32 %n, %b
  %s = udiv i32 %m, 3
  %r = sub i32 %x, %s
  ret i32 %r
}

define i32 @phi_of(i1 %c, i32 %x, i32 %a, i32 %b) {
entry:
  br i1 %c, label %l, label %r

l:
  %n = sub i32 %a, %b
  br label %j

r:
  br label %j

j:
  %p = phi i32 [ %n, %l ], [ 9, %r ]
  %s = sub i32 %x, %p
  ret i32 %s
}

define i32 @reassoc(i32 %x, i32 %y, i32 %z, i32 %w) {
  %s = sub i32 %x, %y
  %a = add i32 %z, %s
  %r = sub i32 %a, %w
  ret i32 %r
}

define i32 @reassoc_nuw(i32 %x, i32 %y, i32 %w) {
  %s = sub nuw nsw i32 %x, %y
  %r = sub nuw nsw i32 %s, %w
  ret i32 %r
}
