; Folds of instcombine's visits: an fdiv by a power of two, fmul's nnan, sitofp of what is not
; negative, mul's nsw / nuw, (X + -1) - Y.

define double @fdiv_pow2(i32 %x, double %y) {
  %d = sitofp i32 %x to double
  %e = fdiv double %d, 2.0
  %f = fdiv double %y, 3.0
  %g = fdiv double %y, 0.5
  %h = fadd double %e, %f
  %k = fadd double %h, %g
  ret double %k
}

define double @fmul_nnan(i32 %x, i32 %y, double %z) {
  %a = sitofp i32 %x to double
  %b = sitofp i32 %y to double
  %c = fmul double %a, %b
  %d = fmul double %a, 1.0e300
  %e = fmul double %a, %z
  %f = fneg double %a
  %g = fmul double %f, 3.0
  %h = fadd double %c, %d
  %k = fadd double %h, %e
  %l = fadd double %k, %g
  ret double %l
}

define float @fmul_inf(i128 %x) {
  %a = uitofp i128 %x to float
  %b = fmul float %a, 0.0
  %c = sitofp i128 %x to float
  %d = fmul float %c, 2.0
  %e = fadd float %b, %d
  ret float %e
}

define double @sitofp_nonneg(i32 %a, i32 %b) {
  %x = and i32 %a, 2147483647
  %d = sitofp i32 %x to double
  %e = sitofp i32 %b to double
  %f = fadd double %d, %e
  ret double %f
}

define i32 @mul_flags(i16 %a, i16 %b, i32 %c) {
  %x = zext i16 %a to i32
  %y = zext i16 %b to i32
  %m = mul i32 %x, %y
  %z = and i32 %c, 2147483647
  %n = mul nsw i32 %z, %z
  %s = sext i16 %a to i32
  %t = sext i16 %b to i32
  %o = mul i32 %s, %t
  %p = mul i32 %c, %c
  %r1 = xor i32 %m, %n
  %r2 = xor i32 %r1, %o
  %r3 = xor i32 %r2, %p
  ret i32 %r3
}

define i32 @minus_one(i32 %a, i32 %b) {
  %s = add nsw i32 %a, -1
  %t = sub nsw i32 %s, %b
  ret i32 %t
}

define i32 @minus_one_used(i32 %a, i32 %b) {
  %s = add i32 %a, -1
  %t = sub i32 %s, %b
  %u = mul i32 %s, %t
  ret i32 %u
}
