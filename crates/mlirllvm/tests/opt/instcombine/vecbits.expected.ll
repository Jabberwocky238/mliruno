target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128"

define i8 @byte_of_vector() {
  ret i8 -50
}

define i64 @words(i64 %x) {
  %1 = add i64 %x, 8589934593
  ret i64 %1
}

define i32 @halves(i32 %x) {
  %1 = xor i32 %x, 458759
  ret i32 %1
}
