
define <2 x i17> @a(<2 x i17> %x) {
  %y = shl <2 x i17> %x, splat (i17 10)
  ret <2 x i17> %y
}

define <2 x i17> @b(<2 x i17> %x) {
  %y = shl nuw <2 x i17> %x, <i17 10, i17 8>
  ret <2 x i17> %y
}

define <2 x i8> @c(<2 x i8> %x) {
  %y = shl <2 x i8> %x, <i8 7, i8 1>
  ret <2 x i8> %y
}

define <2 x i8> @d(<2 x i8> %x) {
  %y = mul <2 x i8> %x, <i8 3, i8 2>
  ret <2 x i8> %y
}

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare <4 x float> @llvm.ceil.v4f32(<4 x float>) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare <4 x float> @llvm.fma.v4f32(<4 x float>, <4 x float>, <4 x float>) #0

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare <2 x i8> @llvm.cttz.v2i8(<2 x i8>, i1 immarg) #1

define <4 x float> @ceil() {
  ret <4 x float> <float 1.000000e+00, float 2.000000e+00, float -1.000000e+00, float -1.000000e+00>
}

define <4 x float> @fma() {
  ret <4 x float> <float 1.200000e+01, float 1.400000e+01, float 1.600000e+01, float 1.800000e+01>
}

define <2 x i8> @cttz() {
  ret <2 x i8> <i8 3, i8 8>
}

attributes #0 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
