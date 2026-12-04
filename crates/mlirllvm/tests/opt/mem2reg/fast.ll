define i32 @single_store(i32 %a, i1 %c) {
entry:
  %x = alloca i32, align 4
  store i32 %a, ptr %x, align 4
  br i1 %c, label %t, label %f

t:
  %v = load i32, ptr %x, align 4
  ret i32 %v

f:
  %w = load i32, ptr %x, align 4
  %s = mul i32 %w, 2
  ret i32 %s
}

define i32 @single_block(i32 %a) {
entry:
  %x = alloca i32, align 4
  %before = load i32, ptr %x, align 4
  store i32 %a, ptr %x, align 4
  %v = load i32, ptr %x, align 4
  store i32 3, ptr %x, align 4
  %w = load i32, ptr %x, align 4
  %s = add i32 %v, %w
  %t = add i32 %s, %before
  ret i32 %t
}

define void @dead_only(i32 %a) {
entry:
  %x = alloca i32, align 4
  store i32 %a, ptr %x, align 4
  ret void
}

define i32 @escapes(ptr %p) {
entry:
  %x = alloca i32, align 4
  store ptr %x, ptr %p, align 8
  %v = load i32, ptr %x, align 4
  ret i32 %v
}

declare void @llvm.lifetime.start.p0(ptr captures(none))
declare void @llvm.lifetime.end.p0(ptr captures(none))

define i32 @lifetime(i32 %a) {
entry:
  %x = alloca i32, align 4
  call void @llvm.lifetime.start.p0(ptr %x)
  store i32 %a, ptr %x, align 4
  %v = load i32, ptr %x, align 4
  call void @llvm.lifetime.end.p0(ptr %x)
  ret i32 %v
}
