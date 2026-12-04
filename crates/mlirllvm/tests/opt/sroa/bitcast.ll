; A bitcast of a pointer into an alloca is the same pointer: what is only stored goes, what is
; loaded is promoted.

define double @stored_through_bitcast() {
  %a = alloca [4 x double], align 16
  %b = bitcast ptr %a to ptr
  store <2 x double> <double 0.0, double 1.0>, ptr %b, align 16
  %g = getelementptr inbounds [4 x double], ptr %a, i64 0, i64 3
  %c = bitcast ptr %g to ptr
  store double 2.0, ptr %c, align 8
  %v = load double, ptr %g, align 8
  ret double %v
}

define i32 @loaded_through_bitcast(i32 %x, i32 %y) {
  %a = alloca { i32, i32 }, align 4
  store i32 %x, ptr %a, align 4
  %g = getelementptr inbounds { i32, i32 }, ptr %a, i64 0, i32 1
  store i32 %y, ptr %g, align 4
  %b = bitcast ptr %g to ptr
  %v = load i32, ptr %b, align 4
  ret i32 %v
}
