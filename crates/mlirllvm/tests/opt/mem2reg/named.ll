define i32 @diamond(i1 %c, i32 %a, i32 %b) {
entry:
  %x = alloca i32, align 4
  %y = alloca i32, align 4
  store i32 0, ptr %y, align 4
  br i1 %c, label %then, label %else

then:
  store i32 %a, ptr %x, align 4
  br label %join

else:
  store i32 %b, ptr %x, align 4
  store i32 1, ptr %y, align 4
  br label %join

join:
  %v = load i32, ptr %x, align 4
  %w = load i32, ptr %y, align 4
  %s = add i32 %v, %w
  ret i32 %s
}

define i32 @loop(i32 %n) {
entry:
  %i = alloca i32, align 4
  %sum = alloca i32, align 4
  store i32 0, ptr %i, align 4
  store i32 0, ptr %sum, align 4
  br label %cond

cond:
  %iv = load i32, ptr %i, align 4
  %lt = icmp slt i32 %iv, %n
  br i1 %lt, label %body, label %exit

body:
  %sv = load i32, ptr %sum, align 4
  %iv2 = load i32, ptr %i, align 4
  %sv2 = add nsw i32 %sv, %iv2
  store i32 %sv2, ptr %sum, align 4
  %inc = add nsw i32 %iv2, 1
  store i32 %inc, ptr %i, align 4
  br label %cond

exit:
  %r = load i32, ptr %sum, align 4
  ret i32 %r
}

define i32 @clash(i1 %c) {
entry:
  %x = alloca i32, align 4
  br i1 %c, label %a, label %b

a:
  store i32 1, ptr %x, align 4
  br label %j

b:
  store i32 2, ptr %x, align 4
  br label %j

j:
  %x.0 = add i32 0, 0
  %x.01 = add i32 0, 0
  %v = load i32, ptr %x, align 4
  ret i32 %v
}
