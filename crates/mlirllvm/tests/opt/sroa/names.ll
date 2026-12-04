; The names LLVM gives what it rewrites, and the collisions they make: the phis of later
; allocas take the counter they leave.

define i32 @ints(i1 %c) {
  %1 = alloca i32, align 4
  %2 = alloca i32, align 4
  %3 = alloca i32, align 4
  store i32 0, ptr %1, align 4
  store i32 0, ptr %2, align 4
  store i32 0, ptr %3, align 4
  br i1 %c, label %a, label %b

a:
  store i32 1, ptr %1, align 4
  store i32 1, ptr %2, align 4
  store i32 1, ptr %3, align 4
  %l = load i32, ptr %1, align 4
  %m = load i32, ptr %2, align 4
  br label %b

b:
  %x = load i32, ptr %1, align 4
  %y = load i32, ptr %2, align 4
  %z = load i32, ptr %3, align 4
  %s = add i32 %x, %y
  %t = add i32 %s, %z
  ret i32 %t
}

define double @floats(i1 %c, double %d, ptr %q) {
  %1 = alloca double, align 8
  %2 = alloca double, align 8
  %3 = alloca ptr, align 8
  store double 0.0, ptr %1, align 8
  store double %d, ptr %2, align 8
  store ptr null, ptr %3, align 8
  br i1 %c, label %a, label %b

a:
  store double 1.0, ptr %1, align 8
  store double 2.0, ptr %2, align 8
  store ptr %q, ptr %3, align 8
  br label %b

b:
  %4 = load double, ptr %1, align 8
  %5 = load double, ptr %2, align 8
  %6 = load double, ptr %2, align 8
  %p = load ptr, ptr %3, align 8
  %7 = fadd double %4, %5
  %8 = fadd double %7, %6
  ret double %8
}

define i32 @named(i32 %n) {
  %i = alloca i32, align 4
  %sum = alloca i32, align 4
  store i32 0, ptr %i, align 4
  store i32 0, ptr %sum, align 4
  br label %head

head:
  %1 = load i32, ptr %i, align 4
  %2 = icmp slt i32 %1, %n
  br i1 %2, label %body, label %exit

body:
  %3 = load i32, ptr %sum, align 4
  %4 = load i32, ptr %i, align 4
  %5 = add i32 %3, %4
  store i32 %5, ptr %sum, align 4
  %6 = load i32, ptr %i, align 4
  %7 = add i32 %6, 1
  store i32 %7, ptr %i, align 4
  br label %head

exit:
  %8 = load i32, ptr %sum, align 4
  ret i32 %8
}
