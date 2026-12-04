
define i32 @xor_then_and(i32 %x) {
  %o = and i32 %x, 15
  %r = xor i32 %o, 15
  ret i32 %r
}

define i32 @or_then_and(i32 %x) {
  %o = and i32 %x, 12
  %r = or disjoint i32 %o, 3
  ret i32 %r
}

define i32 @or_then_and_two_uses(i32 %x, ptr %p) {
  %o = or i32 %x, 3
  store i32 %o, ptr %p, align 4
  %r = and i32 %o, 15
  ret i32 %r
}

define i32 @and_zext_const(i8 %x) {
  %1 = and i8 %x, 12
  %r = zext nneg i8 %1 to i32
  ret i32 %r
}

define i32 @or_sext_const(i8 %x) {
  %z = zext i8 %x to i32
  %r = or i32 %z, -2
  ret i32 %r
}

define i32 @xor_zext_nneg_const(i8 %x) {
  %1 = xor i8 %x, -3
  %r = sext i8 %1 to i32
  ret i32 %r
}

define i32 @or_of_zexts(i8 %x, i8 %y) {
  %r1 = or i8 %x, %y
  %r = zext i8 %r1 to i32
  ret i32 %r
}

define i16 @xor_of_truncs(i64 %x, i64 %y) {
  %r1 = xor i64 %x, %y
  %r = trunc i64 %r1 to i16
  ret i16 %r
}

define i64 @and_of_sexts(i16 %x, i16 %y, ptr %p) {
  %a = sext i16 %x to i64
  store i64 %a, ptr %p, align 8
  %r1 = and i16 %x, %y
  %r = sext i16 %r1 to i64
  ret i64 %r
}

define i32 @or_of_bitcasts(float %x, float %y) {
  %a = bitcast float %x to i32
  %b = bitcast float %y to i32
  %r = or i32 %a, %b
  ret i32 %r
}
