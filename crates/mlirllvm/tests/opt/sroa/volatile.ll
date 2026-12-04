define i32 @counter(i32 %n) {
  %a = alloca i32, align 4
  %b = alloca i32, align 4
  store volatile i32 0, ptr %a, align 4
  store i32 %n, ptr %b, align 4
  %x = load volatile i32, ptr %a, align 4
  %y = add i32 %x, 1
  store volatile i32 %y, ptr %a, align 4
  %z = load i32, ptr %b, align 4
  %w = load volatile i32, ptr %a, align 4
  %v = load i32, ptr %a, align 4
  %r = add i32 %z, %w
  %s = add i32 %r, %v
  ret i32 %s
}

define i64 @pair() {
  %p = alloca { i32, i32 }, align 8
  %q = getelementptr inbounds i8, ptr %p, i64 4
  store volatile i32 1, ptr %p, align 8
  store i32 2, ptr %q, align 4
  %a = load volatile i32, ptr %p, align 8
  %b = load i32, ptr %q, align 4
  %c = add i32 %a, %b
  %d = zext i32 %c to i64
  ret i64 %d
}
