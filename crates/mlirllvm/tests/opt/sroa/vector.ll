define <4 x i32> @whole(<4 x i32> %a, <4 x i32> %b) {
  %x = alloca <4 x i32>, align 16
  %y = alloca <4 x i32>, align 16
  store <4 x i32> %a, ptr %x, align 16
  store <4 x i32> %b, ptr %y, align 16
  %1 = load <4 x i32>, ptr %x, align 16
  %2 = load <4 x i32>, ptr %y, align 16
  %3 = add <4 x i32> %1, %2
  store <4 x i32> %3, ptr %x, align 16
  %4 = load <4 x i32>, ptr %x, align 16
  ret <4 x i32> %4
}

define <4 x i32> @recast(<4 x i32> %a) {
  %x = alloca <4 x i32>, align 16
  store <4 x i32> %a, ptr %x, align 16
  %1 = load <16 x i8>, ptr %x, align 16
  %2 = bitcast <16 x i8> %1 to <4 x i32>
  ret <4 x i32> %2
}

define i32 @element(<4 x i32> %a) {
  %x = alloca <4 x i32>, align 16
  store <4 x i32> %a, ptr %x, align 16
  %g = getelementptr inbounds i8, ptr %x, i64 4
  %1 = load i32, ptr %g, align 4
  ret i32 %1
}

define <4 x float> @insert(<4 x float> %a, float %b) {
  %x = alloca <4 x float>, align 16
  store <4 x float> %a, ptr %x, align 16
  %g = getelementptr inbounds float, ptr %x, i64 2
  store float %b, ptr %g, align 8
  %h = getelementptr inbounds float, ptr %x, i64 3
  %c = load float, ptr %h, align 4
  %d = fadd float %c, 1.0
  store float %d, ptr %x, align 16
  %1 = load <4 x float>, ptr %x, align 16
  ret <4 x float> %1
}
