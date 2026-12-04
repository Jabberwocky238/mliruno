; Calls by their attributes: one of no memory a value; one that only reads replaced by an equal
; one with no write between; unused, of no side effect, removed; a libm call of constants
; folded, gone when unused if it cannot fail and returns.

declare i32 @strlen(ptr) #0
declare i32 @hash(i32) #1
declare void @write(ptr) #2
declare void @log_it(i32) #3
declare double @sqrt(double) #4
declare double @atan2(double, double) #4
declare float @sinf(float) #4
declare double @cos(double) #5

define i32 @reads(ptr %p, ptr %q) {
  %a = call i32 @strlen(ptr %p)
  %b = call i32 @strlen(ptr %p)
  call void @write(ptr %q)
  %c = call i32 @strlen(ptr %p)
  %s = add i32 %a, %b
  %t = add i32 %s, %c
  ret i32 %t
}

define i32 @no_memory(i32 %x) {
  %a = call i32 @hash(i32 %x)
  call void @log_it(i32 %a)
  %b = call i32 @hash(i32 %x)
  %unused = call i32 @hash(i32 %b)
  %s = add i32 %a, %b
  ret i32 %s
}

define double @libm() {
  %r = call double @sqrt(double 2.0)
  %n = call double @sqrt(double -1.0)
  %unused = call double @atan2(double 1.0, double -1.0)
  %zero = call double @atan2(double 0.0, double 0.0)
  %f = call float @sinf(float 0.5)
  %g = fpext float %f to double
  %c = call double @cos(double 1.0)
  %s = fadd double %r, %n
  %t = fadd double %s, %g
  %u = fadd double %t, %c
  ret double %u
}

attributes #0 = { nounwind willreturn memory(read) }
attributes #1 = { nounwind willreturn memory(none) }
attributes #2 = { nounwind willreturn memory(argmem: write) }
attributes #3 = { nounwind }
attributes #4 = { nounwind willreturn memory(write) }
attributes #5 = { nounwind }
