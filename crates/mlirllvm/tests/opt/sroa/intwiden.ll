; SROA's integer widening (LLVM's rewriteIntegerLoad / rewriteIntegerStore): a double stored
; whole and read as two i32 halves, an i64 written by an i16 inside it; little and big endian.

target datalayout = "e-m:m-p:32:32-i8:8:32-i16:16:32-i64:64-n32-S64"

declare void @use(i32, i32)

define void @halves(double %d) {
  %a = alloca { double, double }, align 8
  %p = getelementptr inbounds { double, double }, ptr %a, i32 0, i32 0
  store double %d, ptr %p, align 8
  %q = getelementptr inbounds { i32, i32, i32, i32 }, ptr %a, i32 0, i32 0
  %x = load i32, ptr %q, align 8
  %r = getelementptr inbounds { i32, i32, i32, i32 }, ptr %a, i32 0, i32 1
  %y = load i32, ptr %r, align 4
  call void @use(i32 %x, i32 %y)
  ret void
}

define double @inside(double %d, i16 %h) {
  %a = alloca double, align 8
  store double %d, ptr %a, align 8
  %p = getelementptr inbounds i8, ptr %a, i32 2
  store i16 %h, ptr %p, align 2
  %v = load double, ptr %a, align 8
  ret double %v
}
