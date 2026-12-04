define i32 @arith() {
  %a = mul <4 x i32> <i32 1, i32 2, i32 3, i32 4>, <i32 5, i32 6, i32 7, i32 8>
  %b = add <4 x i32> %a, <i32 1, i32 2, i32 3, i32 4>
  %c = sub <4 x i32> %b, %b
  %d = extractelement <4 x i32> %b, i32 2
  %e = extractelement <4 x i32> %c, i64 1
  %f = extractelement <4 x i32> %b, i32 7
  %g = add i32 %d, %e
  ret i32 %g
}

define <16 x i8> @casts() {
  %a = sitofp <4 x i32> <i32 1, i32 -2, i32 3, i32 4> to <4 x float>
  %b = fmul <4 x float> %a, <float 1.5, float 1.5, float 1.5, float 1.5>
  %c = fneg <4 x float> %b
  %d = bitcast <4 x i32> <i32 1, i32 256, i32 65536, i32 -1> to <16 x i8>
  %e = bitcast <16 x i8> %d to <2 x i64>
  %f = icmp slt <4 x i32> <i32 1, i32 -2, i32 3, i32 4>, zeroinitializer
  %g = fcmp olt <4 x float> %c, zeroinitializer
  %h = zext <4 x i1> %f to <4 x i32>
  ret <16 x i8> %d
}

define <4 x float> @elements(float %x, <4 x float> %v) {
  %a = insertelement <4 x float> poison, float 1.5, i32 0
  %b = insertelement <4 x float> %a, float %x, i32 1
  %c = extractelement <4 x float> %b, i32 0
  %d = extractelement <4 x float> %b, i32 1
  %e = fadd float %c, %d
  %f = insertelement <4 x float> %v, float poison, i32 2
  %g = extractelement <4 x float> %v, i32 3
  %h = insertelement <4 x float> %f, float %g, i32 3
  %i = insertelement <4 x float> %h, float %e, i32 9
  %j = insertelement <4 x float> %h, float %e, i32 0
  ret <4 x float> %j
}
