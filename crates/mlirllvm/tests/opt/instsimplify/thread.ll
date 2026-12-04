; A binary operation on a select or a phi: on each arm or incoming value, one value.

define i32 @select_unchanged(i1 %c, i32 %x) {
  %a = and i32 %x, 1
  %s = select i1 %c, i32 0, i32 %a
  %r = and i32 %s, 1
  ret i32 %r
}

define i32 @select_same(i1 %c, i32 %x) {
  %s = select i1 %c, i32 %x, i32 0
  %r = mul i32 %s, 0
  ret i32 %r
}

define i32 @select_one_side(i1 %c, i32 %x, i32 %z) {
  %a = or i32 %x, %z
  %s = select i1 %c, i32 %x, i32 %a
  %r = or i32 %s, %z
  ret i32 %r
}

define i32 @phi_common(i1 %c, i32 %x) {
entry:
  br i1 %c, label %a, label %b

a:
  br label %j

b:
  br label %j

j:
  %p = phi i32 [ 0, %a ], [ 0, %b ]
  %q = phi i32 [ %x, %a ], [ 0, %b ]
  %r = and i32 %q, %p
  ret i32 %r
}

define i32 @phi_shift(i1 %c) {
entry:
  br i1 %c, label %a, label %b

a:
  br label %j

b:
  br label %j

j:
  %p = phi i32 [ 32, %a ], [ 40, %b ]
  %r = lshr i32 7, %p
  ret i32 %r
}
