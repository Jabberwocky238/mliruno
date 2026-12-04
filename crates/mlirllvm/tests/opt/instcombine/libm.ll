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

declare double @log(double)
declare double @log10(double)
declare float @log2f(float)
declare double @pow(double, double)
declare void @use(double)
declare void @usef(float)

attributes #0 = { memory(none) }
