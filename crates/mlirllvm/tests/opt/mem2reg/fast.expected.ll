
define i32 @single_store(i32 %a, i1 %c) {
entry:
  br i1 %c, label %t, label %f

t:                                                ; preds = %entry
  ret i32 %a

f:                                                ; preds = %entry
  %s = mul i32 %a, 2
  ret i32 %s
}

define i32 @single_block(i32 %a) {
entry:
  %s = add i32 %a, 3
  %t = add i32 %s, undef
  ret i32 %t
}

define void @dead_only(i32 %a) {
entry:
  ret void
}

define i32 @escapes(ptr %p) {
entry:
  %x = alloca i32, align 4
  store ptr %x, ptr %p, align 8
  %v = load i32, ptr %x, align 4
  ret i32 %v
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #0

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #0

define i32 @lifetime(i32 %a) {
entry:
  ret i32 %a
}

attributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
