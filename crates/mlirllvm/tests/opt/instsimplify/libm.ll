define void @fold(ptr %p) {
  %1 = call double @llvm.sin.f64(double 1.000000e+00)
  store volatile double %1, ptr %p, align 8
  %2 = call double @llvm.cos.f64(double 1.000000e+00)
  store volatile double %2, ptr %p, align 8
  %3 = call double @llvm.exp.f64(double 1.000000e+00)
  store volatile double %3, ptr %p, align 8
  %4 = call double @llvm.log.f64(double 1.000000e+01)
  store volatile double %4, ptr %p, align 8
  %5 = call double @llvm.pow.f64(double 2.000000e+00, double 5.000000e-01)
  store volatile double %5, ptr %p, align 8
  %6 = call float @llvm.sin.f32(float 5.000000e-01)
  store volatile float %6, ptr %p, align 4
  %7 = call double @llvm.log2.f64(double 3.000000e+00)
  store volatile double %7, ptr %p, align 8
  %8 = call double @llvm.log10.f64(double 7.000000e+00)
  store volatile double %8, ptr %p, align 8
  %9 = call double @llvm.exp2.f64(double 1.500000e+00)
  store volatile double %9, ptr %p, align 8
  %10 = call double @llvm.exp10.f64(double 2.500000e+00)
  store volatile double %10, ptr %p, align 8
  %11 = call double @llvm.sinh.f64(double 2.000000e+00)
  store volatile double %11, ptr %p, align 8
  %12 = call double @llvm.cosh.f64(double 2.000000e+00)
  store volatile double %12, ptr %p, align 8
  %13 = call double @llvm.atan.f64(double -0.000000e+00)
  store volatile double %13, ptr %p, align 8
  %14 = call double @llvm.atan.f64(double 3.000000e+00)
  store volatile double %14, ptr %p, align 8
  %15 = call float @llvm.sqrt.f32(float 2.000000e+00)
  store volatile float %15, ptr %p, align 4
  %16 = call double @llvm.log.f64(double 0.000000e+00)
  store volatile double %16, ptr %p, align 8
  %17 = call double @llvm.log.f64(double 1.000000e+00)
  store volatile double %17, ptr %p, align 8
  %18 = call float @llvm.exp.f32(float 2.000000e+00)
  store volatile float %18, ptr %p, align 4
  ret void
}

define void @kept(ptr %p) {
  %1 = call double @llvm.log.f64(double -1.000000e+00)
  store volatile double %1, ptr %p, align 8
  %2 = call double @llvm.exp.f64(double 1.000000e+03)
  store volatile double %2, ptr %p, align 8
  %3 = call double @llvm.exp.f64(double -1.000000e+03)
  store volatile double %3, ptr %p, align 8
  %4 = call double @llvm.atan2.f64(double 1.000000e+00, double -1.000000e+00)
  store volatile double %4, ptr %p, align 8
  %5 = call double @llvm.sqrt.f64(double -4.000000e+00)
  store volatile double %5, ptr %p, align 8
  %6 = call double @llvm.sin.f64(double +inf)
  store volatile double %6, ptr %p, align 8
  %7 = call double @llvm.pow.f64(double 2.000000e+00, double -1.060000e+03)
  store volatile double %7, ptr %p, align 8
  ret void
}

declare double @llvm.sin.f64(double)
declare double @llvm.cos.f64(double)
declare double @llvm.exp.f64(double)
declare double @llvm.log.f64(double)
declare double @llvm.pow.f64(double, double)
declare float @llvm.sin.f32(float)
declare double @llvm.log2.f64(double)
declare double @llvm.log10.f64(double)
declare double @llvm.exp2.f64(double)
declare double @llvm.exp10.f64(double)
declare double @llvm.sinh.f64(double)
declare double @llvm.cosh.f64(double)
declare double @llvm.atan.f64(double)
declare float @llvm.sqrt.f32(float)
declare float @llvm.exp.f32(float)
declare double @llvm.atan2.f64(double, double)
declare double @llvm.sqrt.f64(double)
