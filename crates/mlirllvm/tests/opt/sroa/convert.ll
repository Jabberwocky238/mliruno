; SROA's conversions (LLVM's canConvertValue / convertValue): integers to pointers and back
; through integers as wide as pointers, a vector to a scalar of as many bits.

target datalayout = "e-p:64:64:64-i1:8:8-i8:8:8-i16:16:16-i32:32:32-i64:32:64-f32:32:32-f64:64:64-v64:64:64-v128:128:128-a0:0:64-n8:16:32:64"

define <2 x ptr> @ints_to_ptrs(<16 x i8> %x) {
  %a = alloca <16 x i8>, align 16
  store <16 x i8> %x, ptr %a, align 16
  %v = load <2 x ptr>, ptr %a, align 16
  ret <2 x ptr> %v
}

define <4 x i32> @ptrs_to_ints(<2 x ptr> %x) {
  %a = alloca <2 x ptr>, align 16
  store <2 x ptr> %x, ptr %a, align 16
  %v = load <4 x i32>, ptr %a, align 16
  ret <4 x i32> %v
}

define double @vector_to_scalar(<2 x i32> %x) {
  %a = alloca <2 x i32>, align 8
  store <2 x i32> %x, ptr %a, align 8
  %v = load double, ptr %a, align 8
  ret double %v
}
