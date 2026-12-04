
define i32 @arith() {
  ret i32 24
}

define <16 x i8> @casts() {
  ret <16 x i8> <i8 1, i8 0, i8 0, i8 0, i8 0, i8 1, i8 0, i8 0, i8 0, i8 0, i8 1, i8 0, i8 -1, i8 -1, i8 -1, i8 -1>
}

define <4 x float> @elements(float %x, <4 x float> %v) {
  %b = insertelement <4 x float> <float 1.500000e+00, float poison, float poison, float poison>, float %x, i32 1
  %e = fadd float 1.500000e+00, %x
  %g = extractelement <4 x float> %v, i32 3
  %j = insertelement <4 x float> %v, float %e, i32 0
  ret <4 x float> %j
}
