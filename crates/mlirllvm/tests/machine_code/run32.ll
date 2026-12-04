define i32 @poly(i32 %a, i32 %b) {
entry:
  %0 = mul i32 %a, %a
  %1 = mul i32 %b, 3
  %2 = add i32 %0, %1
  %3 = sub i32 %a, %b
  %4 = xor i32 %2, %3
  ret i32 %4
}

define i32 @sum(i32 %n) {
entry:
  br label %head
head:
  %i = phi i32 [ 0, %entry ], [ %i2, %body ]
  %acc = phi i32 [ 0, %entry ], [ %acc2, %body ]
  %more = icmp slt i32 %i, %n
  br i1 %more, label %body, label %done
body:
  %acc2 = add i32 %acc, %i
  %i2 = add i32 %i, 1
  br label %head
done:
  %r = phi i32 [ %acc, %head ]
  ret i32 %r
}

define i32 @fib(i32 %n) {
entry:
  br label %head
head:
  %a = phi i32 [ 0, %entry ], [ %b, %body ]
  %b = phi i32 [ 1, %entry ], [ %s, %body ]
  %i = phi i32 [ 0, %entry ], [ %i2, %body ]
  %more = icmp ult i32 %i, %n
  br i1 %more, label %body, label %done
body:
  %s = add i32 %a, %b
  %i2 = add i32 %i, 1
  br label %head
done:
  ret i32 %a
}

define i32 @swap(i32 %n, i32 %x, i32 %y) {
entry:
  br label %head
head:
  %a = phi i32 [ %x, %entry ], [ %b, %body ]
  %b = phi i32 [ %y, %entry ], [ %a, %body ]
  %i = phi i32 [ 0, %entry ], [ %i2, %body ]
  %more = icmp slt i32 %i, %n
  br i1 %more, label %body, label %done
body:
  %i2 = add i32 %i, 1
  br label %head
done:
  %r = sub i32 %a, %b
  ret i32 %r
}

define i32 @divs(i32 %a, i32 %b) {
entry:
  %q = sdiv i32 %a, %b
  %r = srem i32 %a, %b
  %m = mul i32 %q, 1000
  %s = add i32 %m, %r
  ret i32 %s
}

define i32 @divu(i32 %a, i32 %b) {
entry:
  %q = udiv i32 %a, %b
  %r = urem i32 %a, %b
  %h = shl i32 %q, 16
  %s = or i32 %h, %r
  ret i32 %s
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

define i32 @bytediv(i8 %a, i8 %b) {
entry:
  %q = sdiv i8 %a, %b
  %w = sext i8 %q to i32
  %h = ashr i8 %a, 1
  %z = zext i8 %h to i32
  %d = sub i32 %w, %z
  %le = icmp ule i8 %a, %b
  %e = add i32 %d, 100000
  %r = select i1 %le, i32 %e, i32 %d
  ret i32 %r
}

declare i32 @twice(i32)

define i32 @calls(i32 %n) {
entry:
  %t = call i32 @twice(i32 %n)
  %u = add i32 %t, 1
  %v = call i32 @twice(i32 %u)
  %r = add i32 %v, %n
  ret i32 %r
}

define i32 @memory(ptr %p, i32 %n) {
entry:
  br label %head
head:
  %i = phi i32 [ 0, %entry ], [ %i2, %body ]
  %acc = phi i32 [ 0, %entry ], [ %acc2, %body ]
  %more = icmp slt i32 %i, %n
  br i1 %more, label %body, label %done
body:
  %q = getelementptr i32, ptr %p, i32 %i
  %v = load i32, ptr %q
  %acc2 = add i32 %acc, %v
  %d = add i32 %v, %v
  store i32 %d, ptr %q
  %i2 = add i32 %i, 1
  br label %head
done:
  ret i32 %acc
}

define i32 @bytes(ptr %p) {
entry:
  %q = getelementptr i8, ptr %p, i64 1
  %r = getelementptr i8, ptr %p, i64 2
  %a = load i8, ptr %p
  %b = load i8, ptr %q
  %wa = zext i8 %a to i32
  %wb = zext i8 %b to i32
  %s = add i32 %wa, %wb
  %t = trunc i32 %s to i8
  store i8 %t, ptr %r
  %hp = getelementptr i16, ptr %p, i64 2
  %h = load i16, ptr %hp
  %wh = sext i16 %h to i32
  %u = add i32 %s, %wh
  ret i32 %u
}

define i32 @locals(i32 %n) {
entry:
  %acc = alloca i32, i32 1
  %i = alloca i32, i32 1
  store i32 0, ptr %acc
  store i32 0, ptr %i
  br label %head
head:
  %iv = load i32, ptr %i
  %c = icmp slt i32 %iv, %n
  br i1 %c, label %body, label %done
body:
  %a = load i32, ptr %acc
  %a2 = add i32 %a, %iv
  store i32 %a2, ptr %acc
  %i2 = add i32 %iv, 1
  store i32 %i2, ptr %i
  br label %head
done:
  %r = load i32, ptr %acc
  ret i32 %r
}

define i32 @consts(i32 %a) {
entry:
  %x = xor i32 %a, 305419896
  %y = add i32 %x, -2049
  %c1 = icmp sge i32 %a, -2049
  %c2 = icmp ugt i32 %a, 305419896
  %c3 = icmp ne i32 %a, 305419896
  %c4 = icmp eq i32 %a, %a
  %c5 = icmp sle i32 %a, 305419896
  %c6 = icmp uge i32 %a, -2049
  %z1 = zext i1 %c1 to i32
  %z2 = zext i1 %c2 to i32
  %z3 = zext i1 %c3 to i32
  %z4 = zext i1 %c4 to i32
  %z5 = zext i1 %c5 to i32
  %z6 = zext i1 %c6 to i32
  %b2 = shl i32 %z2, 1
  %b3 = shl i32 %z3, 2
  %b4 = shl i32 %z4, 3
  %b5 = shl i32 %z5, 4
  %b6 = shl i32 %z6, 5
  %o1 = or i32 %z1, %b2
  %o2 = or i32 %o1, %b3
  %o3 = or i32 %o2, %b4
  %o4 = or i32 %o3, %b5
  %o5 = or i32 %o4, %b6
  %hi = shl i32 %y, 8
  %r = xor i32 %hi, %o5
  ret i32 %r
}
