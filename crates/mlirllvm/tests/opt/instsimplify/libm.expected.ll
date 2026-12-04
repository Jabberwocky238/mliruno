
define void @fold(ptr %p) {
  store volatile double f0x3FEAED548F090CEE, ptr %p, align 8
  store volatile double f0x3FE14A280FB5068C, ptr %p, align 8
  store volatile double f0x4005BF0A8B145769, ptr %p, align 8
  store volatile double f0x40026BB1BBB55516, ptr %p, align 8
  store volatile double f0x3FF6A09E667F3BCD, ptr %p, align 8
  store volatile float f0x3EF57744, ptr %p, align 4
  store volatile double f0x3FF95C01A39FBD68, ptr %p, align 8
  store volatile double f0x3FEB0B0B0B78CC3F, ptr %p, align 8
  store volatile double f0x4006A09E667F3BCD, ptr %p, align 8
  store volatile double f0x4073C3A4EDFA9759, ptr %p, align 8
  store volatile double f0x400D03CF63B6E19F, ptr %p, align 8
  store volatile double f0x400E18FA0DF2D9BC, ptr %p, align 8
  store volatile double -0.000000e+00, ptr %p, align 8
  store volatile double f0x3FF3FC176B7A8560, ptr %p, align 8
  store volatile float f0x3FB504F3, ptr %p, align 4
  store volatile double -inf, ptr %p, align 8
  store volatile double 0.000000e+00, ptr %p, align 8
  store volatile float f0x40EC7326, ptr %p, align 4
  ret void
}

define void @kept(ptr %p) {
  store volatile double +qnan, ptr %p, align 8
  %1 = call double @llvm.exp.f64(double 1.000000e+03)
  store volatile double %1, ptr %p, align 8
  %2 = call double @llvm.exp.f64(double -1.000000e+03)
  store volatile double %2, ptr %p, align 8
  %3 = call double @llvm.atan2.f64(double 1.000000e+00, double -1.000000e+00)
  store volatile double %3, ptr %p, align 8
  %4 = call double @llvm.sqrt.f64(double -4.000000e+00)
  store volatile double %4, ptr %p, align 8
  %5 = call double @llvm.sin.f64(double +inf)
  store volatile double %5, ptr %p, align 8
  store volatile double 8.094770e-320, ptr %p, align 8
  ret void
}

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.sin.f64(double) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.cos.f64(double) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.exp.f64(double) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.log.f64(double) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.pow.f64(double, double) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare float @llvm.sin.f32(float) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.log2.f64(double) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.log10.f64(double) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.exp2.f64(double) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.exp10.f64(double) #0

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.sinh.f64(double) #1

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.cosh.f64(double) #1

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.atan.f64(double) #1

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare float @llvm.sqrt.f32(float) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare float @llvm.exp.f32(float) #0

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.atan2.f64(double, double) #1

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.sqrt.f64(double) #0

attributes #0 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
