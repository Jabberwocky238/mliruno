
define double @into_mul(double %x, double %y, double %z) {
  %1 = fneg double %y
  %b = fmul double %x, %1
  %c = call double @llvm.fmuladd.f64(double %b, double %z, double %x)
  ret double %c
}

define double @into_div(double %x, double %y) {
  %1 = fneg nnan double %x
  %b = fdiv nnan double %1, %y
  ret double %b
}

define double @constants(double %x) {
  %b = fmul ninf double %x, -3.000000e+00
  %d = fmul double %x, -2.500000e-01
  %f = fdiv double -2.000000e+00, %x
  %g = fadd double %b, %d
  %h = fadd double %g, %f
  ret double %h
}

define double @nsz(double %x, double %y) {
  %b = fsub nsz double %y, %x
  %d = fsub nsz double -5.000000e+00, %x
  %e = fmul double %b, %d
  ret double %e
}

define double @two_uses(double %x, double %y) {
  %a = fmul double %x, %y
  %c = fsub double %a, %a
  ret double %c
}

define double @commute(double %x, double %y) {
  %a = call double @llvm.fmuladd.f64(double %x, double 1.000000e-03, double %y)
  %b = call double @llvm.maxnum.f64(double %a, double 2.000000e+00)
  ret double %b
}

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.fmuladd.f64(double, double, double) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.maxnum.f64(double, double) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare i32 @llvm.smax.i32(i32, i32) #0

attributes #0 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
