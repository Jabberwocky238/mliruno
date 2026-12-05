target datalayout = "e-p:64:64:64-i1:8:8-i8:8:8-i16:16:16-i32:32:32-i64:32:64-f32:32:32-f64:64:64-v64:64:64-v128:128:128-a0:0:64-n8:16:32:64"

define <2 x ptr> @ints_to_ptrs(<16 x i8> %x) {
  %1 = bitcast <16 x i8> %x to <2 x i64>
  %2 = inttoptr <2 x i64> %1 to <2 x ptr>
  ret <2 x ptr> %2
}

define <4 x i32> @ptrs_to_ints(<2 x ptr> %x) {
  %1 = ptrtoint <2 x ptr> %x to <2 x i64>
  %2 = bitcast <2 x i64> %1 to <4 x i32>
  ret <4 x i32> %2
}

define double @vector_to_scalar(<2 x i32> %x) {
  %1 = bitcast <2 x i32> %x to double
  ret double %1
}
