
declare void @use(ptr)

define i32 @pair(i32 %a, i32 %b, i1 %c) {
entry:
  %p = alloca { i32, i32 }, align 4
  %f1 = getelementptr inbounds { i32, i32 }, ptr %p, i32 0, i32 1
  store i32 %a, ptr %p, align 4
  store i32 %b, ptr %f1, align 4
  br i1 %c, label %t, label %j

t:
  store i32 7, ptr %f1, align 4
  br label %j

j:
  %x = load i32, ptr %p, align 4
  %y = load i32, ptr %f1, align 4
  %s = add i32 %x, %y
  ret i32 %s
}

define i32 @array(i32 %a) {
entry:
  %v = alloca [4 x i32], align 16
  %e2 = getelementptr inbounds [4 x i32], ptr %v, i64 0, i64 2
  %e3 = getelementptr inbounds i32, ptr %e2, i64 1
  store i32 %a, ptr %v, align 16
  store i32 3, ptr %e2, align 8
  store i32 4, ptr %e3, align 4
  %x = load i32, ptr %e2, align 8
  %y = load i32, ptr %v, align 16
  %z = load i32, ptr %e3, align 4
  %s = add i32 %x, %y
  %r = mul i32 %s, %z
  ret i32 %r
}

define i32 @scalars(i32 %a, i1 %c) {
entry:
  %x = alloca i32, align 4
  %y = alloca i32, align 4
  %unused = alloca i64, align 8
  store i32 %a, ptr %x, align 4
  store i32 0, ptr %y, align 4
  br i1 %c, label %t, label %j

t:
  store i32 1, ptr %x, align 4
  store i32 %a, ptr %y, align 4
  br label %j

j:
  %l = load i32, ptr %x, align 4
  %m = load i32, ptr %y, align 4
  %s = sub i32 %l, %m
  ret i32 %s
}

define float @named(i32 %n, float %f, ptr %q) {
entry:
  %s = alloca { i32, float, ptr }, align 8
  %i = alloca i32, align 4
  %fp = getelementptr inbounds { i32, float, ptr }, ptr %s, i32 0, i32 1
  %pp = getelementptr inbounds { i32, float, ptr }, ptr %s, i32 0, i32 2
  store i32 0, ptr %i, align 4
  store float %f, ptr %fp, align 4
  store ptr %q, ptr %pp, align 8
  br label %loop

loop:
  %iv = load i32, ptr %i, align 4
  %acc = load float, ptr %fp, align 4
  %acc2 = fadd float %acc, 1.0
  store float %acc2, ptr %fp, align 4
  %iv2 = add i32 %iv, 1
  store i32 %iv2, ptr %i, align 4
  %done = icmp sge i32 %iv2, %n
  br i1 %done, label %exit, label %loop

exit:
  %r = load float, ptr %fp, align 4
  %ptr = load ptr, ptr %pp, align 8
  store float %r, ptr %ptr, align 4
  ret float %r
}

define i32 @escaped(i32 %a) {
entry:
  %x = alloca { i32, i32 }, align 4
  %y = alloca i32, align 4
  store i32 %a, ptr %x, align 4
  store i32 %a, ptr %y, align 4
  call void @use(ptr %x)
  %l = load i32, ptr %x, align 4
  %m = load i32, ptr %y, align 4
  %s = add i32 %l, %m
  ret i32 %s
}

define i32 @unnamed(i32 %a) {
entry:
  %0 = alloca { i32, i32 }, align 4
  %1 = getelementptr inbounds { i32, i32 }, ptr %0, i32 0, i32 1
  store i32 %a, ptr %1, align 4
  %2 = load i32, ptr %1, align 4
  %3 = load i32, ptr %0, align 4
  %4 = add i32 %2, %3
  ret i32 %4
}
