; a vector mul by powers of two a shl (nsw of a splat only); a call of an intrinsic on constant
; vectors folded lane by lane
define <2 x i17> @a(<2 x i17> %x) {
  %y = mul <2 x i17> %x, splat (i17 1024)
  ret <2 x i17> %y
}
define <2 x i17> @b(<2 x i17> %x) {
  %y = mul nsw nuw <2 x i17> %x, <i17 1024, i17 256>
  ret <2 x i17> %y
}
define <2 x i8> @c(<2 x i8> %x) {
  %y = mul nsw <2 x i8> %x, <i8 -128, i8 2>
  ret <2 x i8> %y
}
define <2 x i8> @d(<2 x i8> %x) {
  %y = mul <2 x i8> %x, <i8 3, i8 2>
  ret <2 x i8> %y
}
declare <4 x float> @llvm.ceil.v4f32(<4 x float>)
declare <4 x float> @llvm.fma.v4f32(<4 x float>, <4 x float>, <4 x float>)
declare <2 x i8> @llvm.cttz.v2i8(<2 x i8>, i1)
define <4 x float> @ceil() {
  %x = call <4 x float> @llvm.ceil.v4f32(<4 x float> <float 1.0, float 1.25, float -1.25, float -1.0>)
  ret <4 x float> %x
}
define <4 x float> @fma() {
  %x = call <4 x float> @llvm.fma.v4f32(<4 x float> <float 1.0, float 2.0, float 3.0, float 4.0>, <4 x float> splat (float 2.0), <4 x float> splat (float 10.0))
  ret <4 x float> %x
}
define <2 x i8> @cttz() {
  %x = call <2 x i8> @llvm.cttz.v2i8(<2 x i8> <i8 8, i8 0>, i1 false)
  ret <2 x i8> %x
}
