define void @logs(double %x, float %y) {
  %a = call double @log(double 1.000000e+01)
  %b = call double @log(double -1.000000e+00)
  call void @use(double %b)
  %c = call nnan ninf double @log10(double %x)
  call void @use(double %c)
  %d = call float @log2f(float 4.000000e+00)
  %e = call double @log(double %x)
  call void @use(double %e)
  ret void
}

define void @pows(double %x, i32 %n) {
  %a = call double @pow(double 1.000000e+00, double %x)
  call void @use(double %a)
  %b = call double @pow(double 8.000000e+00, double %x)
  call void @use(double %b)
  %c = call fast double @pow(double 2.500000e-01, double %x)
  call void @use(double %c)
  %d = call double @pow(double %x, double -1.000000e+00)
  call void @use(double %d)
  %e = call double @pow(double %x, double 0.000000e+00)
  call void @use(double %e)
  %f = call double @pow(double %x, double 1.000000e+00)
  call void @use(double %f)
  %g = call double @pow(double %x, double 2.000000e+00)
  call void @use(double %g)
  %h = call double @pow(double %x, double 2.000000e+00) #0
  call void @use(double %h)
  %i = call double @pow(double 3.000000e+00, double %x)
  call void @use(double %i)
  %j = call double @pow(double 2.000000e+00, double %x) #0
  call void @use(double %j)
  ret void
}

define void @identities(double %x) {
  %a = fmul double %x, 1.000000e+00
  call void @use(double %a)
  %b = fdiv double %x, 1.000000e+00
  call void @use(double %b)
  %c = fadd double %x, -0.000000e+00
  call void @use(double %c)
  %d = fadd double %x, 0.000000e+00
  call void @use(double %d)
  %e = fadd nsz double %x, 0.000000e+00
  call void @use(double %e)
  %f = fsub double %x, 0.000000e+00
  call void @use(double %f)
  %g = fsub double %x, -0.000000e+00
  call void @use(double %g)
  ret void
}

define void @absolute(i32 %x, i64 %y) #1 {
  %a = call i32 @abs(i32 -17)
  call void @usei(i32 %a)
  %b = call i32 @abs(i32 %x)
  call void @usei(i32 %b)
  %c = call i64 @labs(i64 %y)
  call void @usel(i64 %c)
  %d = call i32 @callee(i32 %x)
  call void @usei(i32 %d)
  ret void
}

define internal i32 @callee(i32 %x) #1 {
  ret i32 %x
}

define void @roots(float %x, double %y) {
  %a = call double @sqrt(double noundef 2.000000e+00)
  %e = fpext float %x to double
  %b = call double @sqrt(double %e)
  %t = fptrunc double %b to float
  call void @usef(float %t)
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

attributes #0 = { memory(none) }
attributes #1 = { nounwind }
