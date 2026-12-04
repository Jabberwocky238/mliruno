define i32 @ints() {
entry:
  %a = add i32 2, 3
  %b = mul i32 %a, 7
  %c = sub i32 %b, 40
  %d = sdiv i32 -7, 2
  %e = srem i32 -7, 2
  %f = udiv i32 -7, 2
  %g = shl i32 1, 31
  %h = ashr i32 %g, 4
  %i = lshr i32 %g, 4
  %j = xor i32 %h, %i
  %k = add i32 %c, %d
  %l = add i32 %k, %e
  %m = add i32 %l, %f
  %n = add i32 %m, %j
  ret i32 %n
}

define i1 @int_cmps() {
entry:
  %a = icmp slt i32 -1, 0
  %b = icmp ult i32 -1, 0
  %c = icmp sge i8 -128, 127
  %d = xor i1 %a, %b
  %e = xor i1 %d, %c
  ret i1 %e
}

define i32 @poisons() {
entry:
  %a = udiv i32 1, 0
  %b = shl i32 1, 33
  %c = sdiv i32 -2147483648, -1
  %d = add i32 %a, %b
  %e = add i32 %d, %c
  ret i32 %e
}

define i64 @int_casts() {
entry:
  %a = trunc i64 4294967297 to i32
  %b = sext i32 -2 to i64
  %c = zext i32 %a to i64
  %d = add i64 %b, %c
  ret i64 %d
}

define double @floats() {
entry:
  %a = fadd double 1.500000e+00, 2.250000e+00
  %b = fmul double %a, 2.000000e+00
  %c = fdiv double %b, 3.000000e+00
  %d = fsub double %c, 1.000000e+00
  %e = fneg double %d
  %f = sitofp i32 -3 to double
  %g = fadd double %e, %f
  ret double %g
}

define float @float32() {
entry:
  %a = fadd float 1.000000e-01, 2.000000e-01
  %b = fpext float %a to double
  %c = fptrunc double %b to float
  ret float %c
}

define i1 @fcmps() {
entry:
  %a = fcmp olt double 1.000000e+00, 2.000000e+00
  %b = fcmp uno double 1.000000e+00, 2.000000e+00
  %c = fcmp oeq float 0.000000e+00, -0.000000e+00
  %d = xor i1 %a, %b
  %e = xor i1 %d, %c
  ret i1 %e
}

define i32 @fp_to_int() {
entry:
  %a = fptosi double -3.750000e+00 to i32
  %b = fptoui double 3.000000e+09 to i32
  %c = fptosi double 3.000000e+09 to i32
  %d = add i32 %a, %b
  %e = add i32 %d, %c
  ret i32 %e
}
