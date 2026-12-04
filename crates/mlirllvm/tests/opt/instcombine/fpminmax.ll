define i64 @to_unsigned(double %x) {
  %c = fcmp oge double %x, 0.000000e+00
  %u = fptoui double %x to i64
  %s = select i1 %c, i64 %u, i64 0
  ret i64 %s
}

define i32 @to_signed_min(float %x) {
  %c = fcmp ult float %x, 1.000000e+02
  %u = fptosi float %x to i32
  %s = select i1 %c, i32 %u, i32 100
  ret i32 %s
}

define i32 @swapped(double %x) {
  %c = fcmp ogt double %x, 1.000000e+01
  %u = fptosi double %x to i32
  %r = select i1 %c, i32 10, i32 %u
  ret i32 %r
}

define i32 @lossy(double %x) {
  %c = fcmp ogt double %x, 1.500000e+00
  %u = fptosi double %x to i32
  %s = select i1 %c, i32 %u, i32 1
  ret i32 %s
}

define double @widened(float %x, float %y) {
  %c = fcmp olt float %x, %y
  %a = fpext float %x to double
  %b = fpext float %y to double
  %s = select i1 %c, double %a, double %b
  ret double %s
}

define double @both_nan(double %x, double %y, i64 %n) {
  %c = fcmp olt double %x, %y
  %s = select i1 %c, double %x, double %y
  %f = sitofp i64 %n to double
  %d = fcmp nsz ule double %f, %y
  %t = select i1 %d, double %f, double %y
  %r = fadd double %s, %t
  ret double %r
}

define float @zeros(float %x) {
  %c = fcmp nsz olt float %x, -0.000000e+00
  %s = select i1 %c, float %x, float 0.000000e+00
  ret float %s
}

define i64 @no_nsz(double %x) {
  %c = fcmp oge double %x, 0.000000e+00
  %e = fptrunc double %x to float
  %f = fpext float %e to double
  %s = select i1 %c, double %f, double 0.000000e+00
  %u = fptoui double %s to i64
  ret i64 %u
}

define i64 @equality(double %x) {
  %c = fcmp oeq double %x, 0.000000e+00
  %u = fptoui double %x to i64
  %s = select i1 %c, i64 %u, i64 0
  ret i64 %s
}

define i32 @negative_zero(double %x) {
  %c = fcmp olt double %x, -0.000000e+00
  %z = zext i1 %c to i32
  ret i32 %z
}

define float @kept(float %x) {
  %c = fcmp ogt float %x, -0.000000e+00
  %s = select nsz i1 %c, float %x, float 0.000000e+00
  ret float %s
}

define float @constant_left(float %x) {
  %c = fcmp ogt float 1.000000e+00, %x
  %z = select i1 %c, float %x, float 2.000000e+00
  ret float %z
}
