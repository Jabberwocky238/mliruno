declare void @g()

define i32 @local(ptr %p, i32 %v) {
entry:
  store i32 %v, ptr %p, align 4
  %a = load i32, ptr %p, align 4
  %b = load i32, ptr %p, align 4
  %dead = load i32, ptr %p, align 4
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @loaded(ptr %p, ptr %q) {
entry:
  %a = load i32, ptr %p, align 4
  %b = load i32, ptr %q, align 4
  %c = load i32, ptr %p, align 4
  %s = add i32 %a, %b
  %r = add i32 %s, %c
  ret i32 %r
}

define i32 @clobbered(ptr %p, ptr %q, i32 %v) {
entry:
  store i32 %v, ptr %p, align 4
  store i32 1, ptr %q, align 4
  %a = load i32, ptr %p, align 4
  store i32 %a, ptr %q, align 4
  call void @g()
  %b = load i32, ptr %p, align 4
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @allocas(i32 %v, ptr %p) {
entry:
  %x = alloca i32, align 4
  %y = alloca i32, align 4
  %u = alloca i32, align 4
  %fresh = load i32, ptr %u, align 4
  store i32 %v, ptr %x, align 4
  store i32 0, ptr %y, align 4
  store i32 5, ptr %p, align 4
  %a = load i32, ptr %x, align 4
  %b = load i32, ptr %y, align 4
  %s = add i32 %a, %b
  %r = add i32 %s, %fresh
  ret i32 %r
}

define i32 @fields(ptr %p) {
entry:
  %f1 = getelementptr inbounds { i32, i32 }, ptr %p, i64 0, i32 1
  %f2 = getelementptr inbounds i8, ptr %p, i64 8
  store i32 1, ptr %p, align 4
  store i32 2, ptr %f1, align 4
  store i32 3, ptr %f2, align 4
  %a = load i32, ptr %p, align 4
  %b = load i32, ptr %f1, align 4
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @nonlocal(ptr %p, i32 %v, i1 %c) {
entry:
  store i32 %v, ptr %p, align 4
  %old = load i32, ptr %p, align 4
  br i1 %c, label %t, label %e

t:
  %x = add i32 %v, 1
  br label %j

e:
  br label %j

j:
  %ph = phi i32 [ %x, %t ], [ 0, %e ]
  %a = load i32, ptr %p, align 4
  %s = add i32 %a, %ph
  %r = add i32 %s, %old
  ret i32 %r
}

define i32 @same(ptr %p, i32 %v, i1 %c) {
entry:
  br i1 %c, label %t, label %e

t:
  store i32 %v, ptr %p, align 4
  br label %j

e:
  store i32 %v, ptr %p, align 4
  br label %j

j:
  %a = load i32, ptr %p, align 4
  ret i32 %a
}

define i32 @volatile(ptr %p, i32 %v) {
entry:
  store i32 %v, ptr %p, align 4
  %a = load volatile i32, ptr %p, align 4
  %b = load i32, ptr %p, align 4
  %s = add i32 %a, %b
  ret i32 %s
}
