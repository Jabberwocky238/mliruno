
define double @stored_through_bitcast() {
  ret double 2.000000e+00
}

define i32 @loaded_through_bitcast(i32 %x, i32 %y) {
  ret i32 %y
}
