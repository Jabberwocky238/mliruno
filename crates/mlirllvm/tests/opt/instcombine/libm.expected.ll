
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

; Function Attrs: nounwind
define void @absolute(i32 %x, i64 %y) #0 {
  call void @usei(i32 17) #0
  %b = call i32 @llvm.abs.i32(i32 %x, i1 true)
  call void @usei(i32 %b) #0
  %c = call i64 @llvm.abs.i64(i64 %y, i1 true)
  call void @usel(i64 %c) #0
  %d = call i32 @callee(i32 %x)
  call void @usei(i32 %d) #0
  ret void
}

; Function Attrs: nounwind
define internal i32 @callee(i32 %x) #0 {
  ret i32 %x
}

define void @roots(float %x, double %y) {
  %sqrtf = call float @sqrtf(float noundef 2.000000e+00)
  %sqrtf1 = call float @sqrtf(float %x)
  call void @usef(float %sqrtf1)
  %c = call double @sqrt(double %y)
  %u = fptrunc double %c to float
  call void @usef(float %u)
  %d = call double @sqrt(double 1.000000e-01)
  ret void
}

declare double @log(double)

declare double @log10(double)

declare float @log2f(float)

declare double @pow(double, double)

declare void @use(double)

declare void @usef(float)

declare void @usei(i32)

declare void @usel(i64)

declare i32 @abs(i32)

declare i64 @labs(i64)

declare double @sqrt(double)

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.log.f64(double) #1

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.log10.f64(double) #1

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare float @llvm.log2.f32(float) #1

declare double @exp2(double)

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare double @llvm.exp2.f64(double) #1

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i32 @llvm.abs.i32(i32, i1 immarg) #2

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.abs.i64(i64, i1 immarg) #2

declare float @sqrtf(float)

attributes #0 = { nounwind }
attributes #1 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
