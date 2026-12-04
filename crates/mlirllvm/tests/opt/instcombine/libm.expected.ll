
define void @logs(double %x, float %y) {
  %b = call double @log(double -1.000000e+00)
  call void @use(double %b)
  %c = call nnan ninf double @llvm.log10.f64(double %x)
  call void @use(double %c)
  %e = call double @log(double %x)
  call void @use(double %e)
  ret void
}

define void @pows(double %x, i32 %n) {
  call void @use(double 1.000000e+00)
  %mul = fmul double %x, 3.000000e+00
  %exp2 = call double @exp2(double %mul)
  call void @use(double %exp2)
  %mul1 = fmul fast double %x, -2.000000e+00
  %exp22 = call fast double @exp2(double %mul1)
  call void @use(double %exp22)
  %reciprocal = fdiv double 1.000000e+00, %x
  call void @use(double %reciprocal)
  call void @use(double 1.000000e+00)
  call void @use(double %x)
  %g = call double @pow(double %x, double 2.000000e+00)
  call void @use(double %g)
  %square = fmul double %x, %x
  call void @use(double %square)
  %i = call double @pow(double 3.000000e+00, double %x)
  call void @use(double %i)
  %exp24 = call double @llvm.exp2.f64(double %x)
  call void @use(double %exp24)
  ret void
}

define void @identities(double %x) {
  call void @use(double %x)
  call void @use(double %x)
  call void @use(double %x)
  %d = fadd double %x, 0.000000e+00
  call void @use(double %d)
  call void @use(double %x)
  call void @use(double %x)
  %g = fadd double %x, 0.000000e+00
  call void @use(double %g)
  ret void
}

declare double @log(double)

declare double @log10(double)

declare float @log2f(float)

declare double @pow(double, double)

declare void @use(double)

declare void @usef(float)

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.log.f64(double) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.log10.f64(double) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare float @llvm.log2.f32(float) #0

declare double @exp2(double)

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.exp2.f64(double) #0

attributes #0 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
