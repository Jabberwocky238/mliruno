define i32 @forward(ptr %p, ptr %q, i32 %v) {
entry:
  store i32 %v, ptr %p, align 4
  %a = load i32, ptr %p, align 4
  %b = load i32, ptr %q, align 4
  %c = load i32, ptr %q, align 4
  store i32 1, ptr %q, align 4
  %d = load i32, ptr %p, align 4
  %s = add i32 %a, %b
  %t = add i32 %s, %c
  %u = add i32 %t, %d
  ret i32 %u
}

define void @stores(ptr %p, ptr %q) {
entry:
  store i32 1, ptr %p, align 4
  store i32 2, ptr %p, align 4
  %a = load i32, ptr %q, align 4
  store i32 %a, ptr %q, align 4
  store i32 3, ptr %q, align 4
  %b = load i32, ptr %p, align 4
  store i32 4, ptr %p, align 4
  store i32 %b, ptr %q, align 4
  ret void
}

declare void @g()

define i32 @calls(ptr %p) {
entry:
  %a = load i32, ptr %p, align 4
  call void @g()
  %b = load i32, ptr %p, align 4
  %c = load volatile i32, ptr %p, align 4
  %d = load i32, ptr %p, align 4
  %s = add i32 %a, %b
  %t = add i32 %s, %c
  %u = add i32 %t, %d
  ret i32 %u
}

define i32 @blocks(ptr %p, i1 %c) {
entry:
  %a = load i32, ptr %p, align 4
  br i1 %c, label %l, label %r

l:
  %b = load i32, ptr %p, align 4
  br label %j

r:
  store i32 0, ptr %p, align 4
  br label %j

j:
  %m = phi i32 [ %b, %l ], [ 0, %r ]
  %d = load i32, ptr %p, align 4
  %s = add i32 %a, %m
  %t = add i32 %s, %d
  ret i32 %t
}
