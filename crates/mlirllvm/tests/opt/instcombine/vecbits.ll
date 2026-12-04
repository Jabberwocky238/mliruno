target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128"

define i8 @byte_of_vector() {
  %1 = lshr i128 bitcast (<16 x i8> <i8 -64, i8 -63, i8 -62, i8 -61, i8 -60, i8 -59, i8 -58, i8 -57, i8 -56, i8 -55, i8 -54, i8 -53, i8 -52, i8 -51, i8 -50, i8 -49> to i128), 112
  %2 = trunc i128 %1 to i8
  ret i8 %2
}

define i64 @words(i64 %x) {
  %1 = add i64 %x, bitcast (<2 x i32> <i32 1, i32 2> to i64)
  ret i64 %1
}

define i32 @halves(i32 %x) {
  %1 = xor i32 %x, bitcast (<2 x i16> splat (i16 7) to i32)
  ret i32 %1
}
