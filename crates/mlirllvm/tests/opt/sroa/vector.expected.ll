
define <4 x i32> @whole(<4 x i32> %a, <4 x i32> %b) {
  %1 = add <4 x i32> %a, %b
  ret <4 x i32> %1
}

define <4 x i32> @recast(<4 x i32> %a) {
  %1 = bitcast <4 x i32> %a to <16 x i8>
  %2 = bitcast <16 x i8> %1 to <4 x i32>
  ret <4 x i32> %2
}

define i32 @element(<4 x i32> %a) {
  %x.4.vec.extract = extractelement <4 x i32> %a, i64 1
  ret i32 %x.4.vec.extract
}

define <4 x float> @insert(<4 x float> %a, float %b) {
  %x.8.vec.insert = insertelement <4 x float> %a, float %b, i64 2
  %x.12.vec.extract = extractelement <4 x float> %x.8.vec.insert, i64 3
  %d = fadd float %x.12.vec.extract, 1.000000e+00
  %x.0.vec.insert = insertelement <4 x float> %x.8.vec.insert, float %d, i64 0
  ret <4 x float> %x.0.vec.insert
}
