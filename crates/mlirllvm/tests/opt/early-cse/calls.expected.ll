
; Function Attrs: nounwind willreturn memory(read)
declare i32 @strlen(ptr) #0

; Function Attrs: nounwind willreturn memory(none)
declare i32 @hash(i32) #1

; Function Attrs: nounwind willreturn memory(argmem: write)
declare void @write(ptr) #2

; Function Attrs: nounwind
declare void @log_it(i32) #3

; Function Attrs: nounwind willreturn memory(write)
declare double @sqrt(double) #4

; Function Attrs: nounwind willreturn memory(write)
declare double @atan2(double, double) #4

; Function Attrs: nounwind willreturn memory(write)
declare float @sinf(float) #4

; Function Attrs: nounwind
declare double @cos(double) #3

define i32 @reads(ptr %p, ptr %q) {
  %a = call i32 @strlen(ptr %p)
  call void @write(ptr %q)
  %c = call i32 @strlen(ptr %p)
  %s = add i32 %a, %a
  %t = add i32 %s, %c
  ret i32 %t
}

define i32 @no_memory(i32 %x) {
  %a = call i32 @hash(i32 %x)
  call void @log_it(i32 %a)
  %s = add i32 %a, %a
  ret i32 %s
}

define double @libm() {
  %n = call double @sqrt(double -1.000000e+00)
  %zero = call double @atan2(double 0.000000e+00, double 0.000000e+00)
  %c = call double @cos(double 1.000000e+00)
  %s = fadd double f0x3FF6A09E667F3BCD, %n
  %t = fadd double %s, f0x3FDEAEE880000000
  %u = fadd double %t, f0x3FE14A280FB5068C
  ret double %u
}

attributes #0 = { nounwind willreturn memory(read) }
attributes #1 = { nounwind willreturn memory(none) }
attributes #2 = { nounwind willreturn memory(argmem: write) }
attributes #3 = { nounwind }
attributes #4 = { nounwind willreturn memory(write) }
