
define i64 @zext_eq(i64 %v) {
  %z = and i64 %v, 4294967295
  ret i64 %z
}

define i64 @zext_lt(i32 %v) {
  %t.mask = and i32 %v, 255
  %z = zext nneg i32 %t.mask to i64
  ret i64 %z
}

define i16 @zext_gt(i64 %v) {
  %1 = trunc i64 %v to i16
  %z = and i16 %1, 255
  ret i16 %z
}

define i1 @mul(i1 %a, i1 %b) {
  %r = and i1 %a, %b
  ret i1 %r
}

define <2 x i1> @vmul(<2 x i1> %a, <2 x i1> %b) {
  %r = and <2 x i1> %a, %b
  ret <2 x i1> %r
}

define i1 @eq(i1 %a, i1 %b) {
  %1 = xor i1 %a, %b
  %r = xor i1 %1, true
  ret i1 %r
}

define i1 @ne(i1 %a, i1 %b) {
  %r = xor i1 %a, %b
  ret i1 %r
}

define i1 @netrue(i1 %a) {
  %r = xor i1 %a, true
  ret i1 %r
}

define i1 @ult(i1 %a, i1 %b) {
  %1 = xor i1 %a, true
  %r = and i1 %b, %1
  ret i1 %r
}

define i1 @sgt(i1 %a, i1 %b) {
  %1 = xor i1 %a, true
  %r = and i1 %b, %1
  ret i1 %r
}

define i1 @ule(i1 %a, i1 %b) {
  %1 = xor i1 %a, true
  %r = or i1 %b, %1
  ret i1 %r
}

define i1 @sge(i1 %a, i1 %b) {
  %1 = xor i1 %a, true
  %r = or i1 %b, %1
  ret i1 %r
}

define <2 x i1> @veq(<2 x i1> %a, <2 x i1> %b) {
  %1 = xor <2 x i1> %a, %b
  %r = xor <2 x i1> %1, splat (i1 true)
  ret <2 x i1> %r
}

define i64 @reuse(i64 %x) {
  %s = call i64 @llvm.smin.i64(i64 %x, i64 348731)
  ret i64 %s
}

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.smin.i64(i64, i64) #0

attributes #0 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
