define i32 @maybe_unset(i1 %c, i32 %a) {
entry:
  %x = alloca i32, align 4
  br i1 %c, label %set, label %join

set:
  store i32 %a, ptr %x, align 4
  br label %join

join:
  %v = load i32, ptr %x, align 4
  ret i32 %v
}

define i32 @maybe_unset_noundef(i1 %c, i32 noundef %a) {
entry:
  %x = alloca i32, align 4
  br i1 %c, label %set, label %join

set:
  store i32 %a, ptr %x, align 4
  br label %join

join:
  %v = load i32, ptr %x, align 4
  ret i32 %v
}

define i32 @unreachable_pred(i32 %a, i1 %c) {
entry:
  %x = alloca i32, align 4
  store i32 %a, ptr %x, align 4
  br i1 %c, label %l, label %r

l:
  store i32 5, ptr %x, align 4
  br label %join

r:
  br label %join

dead:
  store i32 9, ptr %x, align 4
  br label %join

join:
  %v = load i32, ptr %x, align 4
  ret i32 %v
}

define float @floats(i1 %c, float %a, float %b) {
entry:
  %x = alloca float, align 4
  %p = alloca ptr, align 8
  br i1 %c, label %l, label %r

l:
  store float %a, ptr %x, align 4
  store ptr null, ptr %p, align 8
  br label %join

r:
  store float %b, ptr %x, align 4
  br label %join

join:
  %v = load float, ptr %x, align 4
  %q = load ptr, ptr %p, align 8
  ret float %v
}
