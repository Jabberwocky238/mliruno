
define double @fdiv_pow2(i32 %x, double %y) {
  %d = sitofp i32 %x to double
  %e = fmul nnan double %d, 5.000000e-01
  %f = fdiv double %y, 3.000000e+00
  %g = fmul double %y, 2.000000e+00
  %h = fadd double %e, %f
  %k = fadd double %h, %g
  ret double %k
}

define double @fmul_nnan(i32 %x, i32 %y, double %z) {
  %a = sitofp i32 %x to double
  %b = sitofp i32 %y to double
  %c = fmul nnan double %a, %b
  %d = fmul nnan double %a, 1.000000e+300
  %e = fmul double %z, %a
  %g = fmul nnan double %a, -3.000000e+00
  %h = fadd double %c, %d
  %k = fadd double %h, %e
  %l = fadd double %k, %g
  ret double %l
}

define float @fmul_inf(i128 %x) {
  %a = uitofp i128 %x to float
  %b = fmul float %a, 0.000000e+00
  %c = sitofp i128 %x to float
  %d = fmul nnan float %c, 2.000000e+00
  %e = fadd float %b, %d
  ret float %e
}

define double @sitofp_nonneg(i32 %a, i32 %b) {
  %x = and i32 %a, 2147483647
  %d = uitofp nneg i32 %x to double
  %e = sitofp i32 %b to double
  %f = fadd double %d, %e
  ret double %f
}

define i32 @mul_flags(i16 %a, i16 %b, i32 %c) {
  %x = zext i16 %a to i32
  %y = zext i16 %b to i32
  %m = mul nuw i32 %x, %y
  %z = and i32 %c, 2147483647
  %n = mul nuw nsw i32 %z, %z
  %s = sext i16 %a to i32
  %t = sext i16 %b to i32
  %o = mul nsw i32 %s, %t
  %p = mul i32 %c, %c
  %r1 = xor i32 %m, %n
  %r2 = xor i32 %r1, %o
  %r3 = xor i32 %r2, %p
  ret i32 %r3
}

define i32 @minus_one(i32 %a, i32 %b) {
  %1 = xor i32 %b, -1
  %t = add i32 %a, %1
  ret i32 %t
}

define i32 @minus_one_used(i32 %a, i32 %b) {
  %s = add i32 %a, -1
  %t = sub i32 %s, %b
  %u = mul i32 %s, %t
  ret i32 %u
}
