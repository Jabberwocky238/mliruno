; an extract of an element another insert of one use does not write: of the vector it inserts into;
; X / X of a vector: a splat of 1
define float @other(<4 x float> %v) {
  %w = insertelement <4 x float> %v, float 1.0, i64 3
  %r = extractelement <4 x float> %w, i64 2
  ret float %r
}
define float @same(<4 x float> %v) {
  %w = insertelement <4 x float> %v, float 1.0, i64 3
  %r = extractelement <4 x float> %w, i64 3
  ret float %r
}
define <3 x i8> @divself(<3 x i8> %i) {
  %a = sdiv <3 x i8> %i, %i
  ret <3 x i8> %a
}
define i8 @divselfs(i8 %i) {
  %a = sdiv i8 %i, %i
  ret i8 %a
}
