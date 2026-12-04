
declare void @use(i32)

define i32 @mul_const(i32 %x, i32 %y) {
  %m.neg = mul i32 %y, -10
  %r = add i32 %m.neg, %x
  ret i32 %r
}

define i32 @sub_swap(i32 %x, i32 %a, i32 %b) {
  %s.neg = sub i32 %b, %a
  %r = add i32 %s.neg, %x
  ret i32 %r
}

define i32 @inc(i32 %x, i32 %a) {
  %s.neg = xor i32 %a, -1
  %r = add i32 %x, %s.neg
  ret i32 %r
}

define i32 @not(i32 %x, i32 %a) {
  %s.neg = add i32 %a, 1
  %r = add i32 %s.neg, %x
  ret i32 %r
}

define i32 @zext_bool(i32 %x, i1 %c) {
  %s.neg = sext i1 %c to i32
  %r = add i32 %x, %s.neg
  ret i32 %r
}

define i32 @select_consts(i32 %x, i1 %c) {
  %s.neg = select i1 %c, i32 -5, i32 7
  %r = add i32 %s.neg, %x
  ret i32 %r
}

define i32 @select_hands(i32 %x, i1 %c, i32 %a, i32 %b) {
  %n.neg = sub i32 %b, %a
  %m.neg = mul i32 %b, -3
  %s.neg = select i1 %c, i32 %n.neg, i32 %m.neg
  %r = add i32 %s.neg, %x
  ret i32 %r
}

define i32 @shl_of_sub(i32 %x, i32 %a, i32 %b) {
  %n.neg = sub i32 %b, %a
  %s.neg = shl i32 %n.neg, 2
  %r = add i32 %s.neg, %x
  ret i32 %r
}

define i32 @neg_shl(i32 %a) {
  %s.neg = mul i32 %a, -8
  ret i32 %s.neg
}

define i32 @neg_add(i32 %a, i32 %b) {
  %r = sub i32 0, %a
  ret i32 %r
}

define i32 @neg_add_one_side(i32 %a, i32 %b, i32 %c) {
  %1 = add i32 %a, %c
  %s.neg = sub i32 %b, %1
  ret i32 %s.neg
}

define i32 @neg_xor_const(i32 %a) {
  %1 = xor i32 %a, -13
  %s.neg = add i32 %1, 1
  ret i32 %s.neg
}

define i32 @sdiv_const(i32 %x, i32 %a) {
  %s.neg = sdiv exact i32 %a, -3
  %r = add i32 %s.neg, %x
  ret i32 %r
}

define i8 @trunc_of(i8 %x, i32 %a, i32 %b) {
  %n.neg = sub i32 %b, %a
  %t.neg = trunc i32 %n.neg to i8
  %r = add i8 %x, %t.neg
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

l:                                                ; preds = %entry
  %n.neg = sub i32 %b, %a
  br label %j

r:                                                ; preds = %entry
  br label %j

j:                                                ; preds = %r, %l
  %p.neg = phi i32 [ %n.neg, %l ], [ -9, %r ]
  %s = add i32 %p.neg, %x
  ret i32 %s
}

define i32 @reassoc(i32 %x, i32 %y, i32 %z, i32 %w) {
  %1 = add i32 %x, %z
  %2 = add i32 %y, %w
  %r = sub i32 %1, %2
  ret i32 %r
}

define i32 @reassoc_nuw(i32 %x, i32 %y, i32 %w) {
  %1 = add nuw nsw i32 %y, %w
  %r = sub nuw nsw i32 %x, %1
  ret i32 %r
}
