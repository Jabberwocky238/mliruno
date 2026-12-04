define i32 @xor_then_and(i32 %x) {
  %o = xor i32 %x, 255
  %r = and i32 %o, 15
  ret i32 %r
}

define i32 @or_then_and(i32 %x) {
  %o = or i32 %x, 3
  %r = and i32 %o, 15
  ret i32 %r
}

define i32 @or_then_and_two_uses(i32 %x, ptr %p) {
  %o = or i32 %x, 3
  store i32 %o, ptr %p, align 4
  %r = and i32 %o, 15
  ret i32 %r
}

define i32 @and_zext_const(i8 %x) {
  %z = zext i8 %x to i32
  %r = and i32 %z, 12
  ret i32 %r
}

define i32 @or_sext_const(i8 %x) {
  %z = sext i8 %x to i32
  %r = or i32 %z, -2
  ret i32 %r
}

define i32 @xor_zext_nneg_const(i8 %x) {
  %z = zext nneg i8 %x to i32
  %r = xor i32 %z, -3
  ret i32 %r
}

define i32 @or_of_zexts(i8 %x, i8 %y) {
  %a = zext i8 %x to i32
  %b = zext i8 %y to i32
  %r = or i32 %a, %b
  ret i32 %r
}

define i16 @xor_of_truncs(i64 %x, i64 %y) {
  %a = trunc i64 %x to i16
  %b = trunc i64 %y to i16
  %r = xor i16 %a, %b
  ret i16 %r
}

define i64 @and_of_sexts(i16 %x, i16 %y, ptr %p) {
  %a = sext i16 %x to i64
  %b = sext i16 %y to i64
  store i64 %a, ptr %p, align 8
  %r = and i64 %a, %b
  ret i64 %r
}

define i32 @or_of_bitcasts(float %x, float %y) {
  %a = bitcast float %x to i32
  %b = bitcast float %y to i32
  %r = or i32 %a, %b
  ret i32 %r
}
