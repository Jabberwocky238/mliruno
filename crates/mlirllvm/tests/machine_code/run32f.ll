define double @fmax(double %a, double %b) {
entry:
  %gt = fcmp ogt double %a, %b
  %m = select i1 %gt, double %a, double %b
  %r = fmul double %m, 0x4000000000000000
  ret double %r
}

define i32 @preds(double %a, double %b) {
entry:
  %c0 = fcmp uno double %a, %b
  %c1 = fcmp oeq double %a, %b
  %c2 = fcmp une double %a, %b
  %c3 = fcmp olt double %a, %b
  %c4 = fcmp uge double %a, %b
  %c5 = fcmp ole double %a, %b
  %c6 = fcmp ugt double %a, %b
  %c7 = fcmp one double %a, %b
  %c8 = fcmp ord double %a, %b
  %z0 = zext i1 %c0 to i32
  %z1 = zext i1 %c1 to i32
  %z2 = zext i1 %c2 to i32
  %z3 = zext i1 %c3 to i32
  %z4 = zext i1 %c4 to i32
  %z5 = zext i1 %c5 to i32
  %z6 = zext i1 %c6 to i32
  %z7 = zext i1 %c7 to i32
  %z8 = zext i1 %c8 to i32
  %b1 = shl i32 %z1, 1
  %b2 = shl i32 %z2, 2
  %b3 = shl i32 %z3, 3
  %b4 = shl i32 %z4, 4
  %b5 = shl i32 %z5, 5
  %b6 = shl i32 %z6, 6
  %b7 = shl i32 %z7, 7
  %b8 = shl i32 %z8, 8
  %o1 = or i32 %z0, %b1
  %o2 = or i32 %o1, %b2
  %o3 = or i32 %o2, %b3
  %o4 = or i32 %o3, %b4
  %o5 = or i32 %o4, %b5
  %o6 = or i32 %o5, %b6
  %o7 = or i32 %o6, %b7
  %o8 = or i32 %o7, %b8
  ret i32 %o8
}

declare i32 @twice(i32)

declare double @hypot(double, double)

define double @calls(i32 %n, double %y) {
entry:
  %t = call i32 @twice(i32 %n)
  %x = sitofp i32 %t to double
  %h = call double @hypot(double %x, double %y)
  %m = fmul double %h, 0x408F400000000000
  %i = fptosi double %m to i32
  %r = sitofp i32 %i to double
  ret double %r
}

define double @fsum(i32 %n, double %step) {
entry:
  br label %head
head:
  %i = phi i32 [ 0, %entry ], [ %i2, %body ]
  %acc = phi double [ 0x0000000000000000, %entry ], [ %acc2, %body ]
  %more = icmp slt i32 %i, %n
  br i1 %more, label %body, label %done
body:
  %fi = sitofp i32 %i to double
  %m = fmul double %fi, %step
  %acc2 = fadd double %acc, %m
  %i2 = add i32 %i, 1
  br label %head
done:
  ret double %acc
}

define double @single(float %x, i8 %b, ptr %p) {
entry:
  store float %x, ptr %p
  %y = load float, ptr %p
  %m = fmul float %y, 0x3FE0000000000000
  %f = sitofp i8 %b to float
  %s = fadd float %m, %f
  %n = fneg float %s
  %d = fpext float %n to double
  ret double %d
}

define float @narrowing(double %a, double %b) {
entry:
  %d = fsub double %a, %b
  %s = fptrunc double %d to float
  %i = bitcast float %s to i32
  %t = bitcast i32 %i to float
  ret float %t
}
