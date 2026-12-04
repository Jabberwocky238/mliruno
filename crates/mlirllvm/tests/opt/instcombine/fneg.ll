define double @into_mul(double %x, double %y, double %z) {
  %a = fmul double %x, %y
  %b = fneg double %a
  %c = call double @llvm.fmuladd.f64(double %b, double %z, double %x)
  ret double %c
}

define double @into_div(double %x, double %y) {
  %a = fdiv double %x, %y
  %b = fneg nnan double %a
  ret double %b
}

define double @constants(double %x) {
  %a = fmul ninf double %x, 3.0
  %b = fneg ninf double %a
  %c = fdiv double %x, 4.0
  %d = fneg double %c
  %e = fdiv double 2.0, %x
  %f = fneg double %e
  %g = fadd double %b, %d
  %h = fadd double %g, %f
  ret double %h
}

define double @nsz(double %x, double %y) {
  %a = fsub double %x, %y
  %b = fneg nsz double %a
  %c = fadd double %x, 5.0
  %d = fneg nsz double %c
  %e = fmul double %b, %d
  ret double %e
}

define double @two_uses(double %x, double %y) {
  %a = fmul double %x, %y
  %b = fneg double %a
  %c = fadd double %a, %b
  ret double %c
}

define double @commute(double %x, double %y) {
  %a = call double @llvm.fmuladd.f64(double 1.0e-3, double %x, double %y)
  %b = call double @llvm.maxnum.f64(double 2.0, double %a)
  %c = call i32 @llvm.smax.i32(i32 7, i32 7)
  ret double %b
}

declare double @llvm.fmuladd.f64(double, double, double)
declare double @llvm.maxnum.f64(double, double)
declare i32 @llvm.smax.i32(i32, i32)
