
define float @other(<4 x float> %v) {
  %r = extractelement <4 x float> %v, i64 2
  ret float %r
}

define float @same(<4 x float> %v) {
  ret float 1.000000e+00
}

define <3 x i8> @divself(<3 x i8> %i) {
  ret <3 x i8> splat (i8 1)
}

define i8 @divselfs(i8 %i) {
  ret i8 1
}
