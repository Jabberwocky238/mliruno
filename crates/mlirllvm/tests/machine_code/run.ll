define i64 @poly(i64 %a, i64 %b) {
entry:
  %0 = mul i64 %a, %a
  %1 = mul i64 %b, 3
  %2 = add i64 %0, %1
  %3 = sub i64 %a, %b
  %4 = xor i64 %2, %3
  ret i64 %4
}

define i64 @sum(i64 %n) {
entry:
  br label %head
head:
  %i = phi i64 [ 0, %entry ], [ %i2, %body ]
  %acc = phi i64 [ 0, %entry ], [ %acc2, %body ]
  %more = icmp slt i64 %i, %n
  br i1 %more, label %body, label %done
body:
  %acc2 = add i64 %acc, %i
  %i2 = add i64 %i, 1
  br label %head
done:
  %r = phi i64 [ %acc, %head ]
  ret i64 %r
}

define i64 @divs(i64 %a, i64 %b) {
entry:
  %q = sdiv i64 %a, %b
  %r = srem i64 %a, %b
  %m = mul i64 %q, 1000
  %s = add i64 %m, %r
  ret i64 %s
}

define i32 @narrow(i32 %a, i32 %b) {
entry:
  %lt = icmp slt i32 %a, %b
  %z = zext i1 %lt to i32
  %s = add i32 %a, %b
  %h = ashr i32 %s, 1
  %r = add i32 %z, %h
  ret i32 %r
}

define double @fmax(double %a, double %b) {
entry:
  %gt = fcmp ogt double %a, %b
  %m = select i1 %gt, double %a, double %b
  %r = fmul double %m, 0x4000000000000000
  ret double %r
}

define i64 @unordered(double %a, double %b) {
entry:
  %u = fcmp uno double %a, %b
  %r = zext i1 %u to i64
  ret i64 %r
}

declare i64 @twice(i64)

declare double @hypot(double, double)

define double @calls(i64 %n, double %y) {
entry:
  %t = call i64 @twice(i64 %n)
  %x = sitofp i64 %t to double
  %h = call double @hypot(double %x, double %y)
  %m = fmul double %h, 0x408F400000000000
  %i = fptosi double %m to i64
  %r = sitofp i64 %i to double
  ret double %r
}

define i64 @memory(ptr %p, i64 %n) {
entry:
  br label %head
head:
  %i = phi i64 [ 0, %entry ], [ %i2, %body ]
  %acc = phi i64 [ 0, %entry ], [ %acc2, %body ]
  %more = icmp slt i64 %i, %n
  br i1 %more, label %body, label %done
body:
  %q = getelementptr i64, ptr %p, i64 %i
  %v = load i64, ptr %q
  %acc2 = add i64 %acc, %v
  %d = add i64 %v, %v
  store i64 %d, ptr %q
  %i2 = add i64 %i, 1
  br label %head
done:
  ret i64 %acc
}

define i64 @bytes(ptr %p) {
entry:
  %q = getelementptr i8, ptr %p, i64 1
  %r = getelementptr i8, ptr %p, i64 2
  %a = load i8, ptr %p
  %b = load i8, ptr %q
  %wa = zext i8 %a to i64
  %wb = zext i8 %b to i64
  %s = add i64 %wa, %wb
  %t = trunc i64 %s to i8
  store i8 %t, ptr %r
  ret i64 %s
}

define i64 @pressure(i64 %x) {
entry:
  %v0 = mul i64 %x, 1
  %v1 = mul i64 %x, 2
  %v2 = mul i64 %x, 3
  %v3 = mul i64 %x, 4
  %v4 = mul i64 %x, 5
  %v5 = mul i64 %x, 6
  %v6 = mul i64 %x, 7
  %v7 = mul i64 %x, 8
  %v8 = mul i64 %x, 9
  %v9 = mul i64 %x, 10
  %v10 = mul i64 %x, 11
  %v11 = mul i64 %x, 12
  %v12 = mul i64 %x, 13
  %v13 = mul i64 %x, 14
  %v14 = mul i64 %x, 15
  %v15 = mul i64 %x, 16
  %v16 = mul i64 %x, 17
  %v17 = mul i64 %x, 18
  %v18 = mul i64 %x, 19
  %v19 = mul i64 %x, 20
  %s1 = xor i64 %v0, %v1
  %t1 = add i64 %s1, %v19
  %s2 = xor i64 %t1, %v2
  %t2 = add i64 %s2, %v18
  %s3 = xor i64 %t2, %v3
  %t3 = add i64 %s3, %v17
  %s4 = xor i64 %t3, %v4
  %t4 = add i64 %s4, %v16
  %s5 = xor i64 %t4, %v5
  %t5 = add i64 %s5, %v15
  %s6 = xor i64 %t5, %v6
  %t6 = add i64 %s6, %v14
  %s7 = xor i64 %t6, %v7
  %t7 = add i64 %s7, %v13
  %s8 = xor i64 %t7, %v8
  %t8 = add i64 %s8, %v12
  %s9 = xor i64 %t8, %v9
  %t9 = add i64 %s9, %v11
  %s10 = xor i64 %t9, %v10
  %t10 = add i64 %s10, %v10
  %s11 = xor i64 %t10, %v11
  %t11 = add i64 %s11, %v9
  %s12 = xor i64 %t11, %v12
  %t12 = add i64 %s12, %v8
  %s13 = xor i64 %t12, %v13
  %t13 = add i64 %s13, %v7
  %s14 = xor i64 %t13, %v14
  %t14 = add i64 %s14, %v6
  %s15 = xor i64 %t14, %v15
  %t15 = add i64 %s15, %v5
  %s16 = xor i64 %t15, %v16
  %t16 = add i64 %s16, %v4
  %s17 = xor i64 %t16, %v17
  %t17 = add i64 %s17, %v3
  %s18 = xor i64 %t17, %v18
  %t18 = add i64 %s18, %v2
  %s19 = xor i64 %t18, %v19
  %t19 = add i64 %s19, %v1
  ret i64 %t19
}

define double @across(i64 %n, double %y) {
entry:
  %a = mul i64 %n, 7
  %h = fmul double %y, %y
  %t = call i64 @twice(i64 %n)
  %u = call i64 @twice(i64 %t)
  %p = call double @hypot(double %y, double %y)
  %s = add i64 %a, %u
  %f = sitofp i64 %s to double
  %g = fadd double %f, %h
  %r = fadd double %g, %p
  ret double %r
}

define double @fsum(i64 %n, double %step) {
entry:
  br label %head
head:
  %i = phi i64 [ 0, %entry ], [ %i2, %body ]
  %acc = phi double [ 0x0000000000000000, %entry ], [ %acc2, %body ]
  %more = icmp slt i64 %i, %n
  br i1 %more, label %body, label %done
body:
  %fi = sitofp i64 %i to double
  %m = fmul double %fi, %step
  %acc2 = fadd double %acc, %m
  %i2 = add i64 %i, 1
  br label %head
done:
  ret double %acc
}

define i64 @locals(i64 %n) {
entry:
  %acc = alloca i64, i64 1
  %i = alloca i64, i64 1
  store i64 0, ptr %acc
  store i64 0, ptr %i
  br label %head
head:
  %iv = load i64, ptr %i
  %c = icmp slt i64 %iv, %n
  br i1 %c, label %body, label %done
body:
  %a = load i64, ptr %acc
  %a2 = add i64 %a, %iv
  store i64 %a2, ptr %acc
  %i2 = add i64 %iv, 1
  store i64 %i2, ptr %i
  br label %head
done:
  %r = load i64, ptr %acc
  ret i64 %r
}

define i64 @rmw(ptr %p, ptr %q, i64 %x) {
entry:
  %v = load i64, ptr %p
  %s = add i64 %v, %x
  store i64 %s, ptr %q
  %r = load i64, ptr %q
  ret i64 %r
}
