
define i32 @counter(i32 %n) {
  %a = alloca i32, align 4
  store volatile i32 0, ptr %a, align 4
  %a.0.x = load volatile i32, ptr %a, align 4
  %y = add i32 %a.0.x, 1
  store volatile i32 %y, ptr %a, align 4
  %a.0.w = load volatile i32, ptr %a, align 4
  %a.0.v = load i32, ptr %a, align 4
  %r = add i32 %n, %a.0.w
  %s = add i32 %r, %a.0.v
  ret i32 %s
}

define i64 @pair() {
  %p.sroa.0 = alloca i32, align 8
  store volatile i32 1, ptr %p.sroa.0, align 8
  %p.sroa.0.0.p.sroa.0.0.a = load volatile i32, ptr %p.sroa.0, align 8
  %c = add i32 %p.sroa.0.0.p.sroa.0.0.a, 2
  %d = zext i32 %c to i64
  ret i64 %d
}
