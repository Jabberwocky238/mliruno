
define i64 @mk(i32 %0) {
  %2 = alloca { i32, i32 }, align 4
  store i32 %0, ptr %2, align 4
  %3 = getelementptr inbounds nuw { i32, i32 }, ptr %2, i32 0, i32 1
  %4 = shl nsw i32 %0, 1
  store i32 %4, ptr %3, align 4
  %5 = load i64, ptr %2, align 4
  ret i64 %5
}

define float @unpack(i64 %v) {
  %p = alloca { float, float }, align 4
  store i64 %v, ptr %p, align 4
  %a = load float, ptr %p, align 4
  %q = getelementptr inbounds nuw { float, float }, ptr %p, i32 0, i32 1
  %b = load float, ptr %q, align 4
  %s = fadd float %a, %b
  ret float %s
}

define i32 @conv(float %x) {
  %p = alloca float, align 4
  store float %x, ptr %p, align 4
  %i = load i32, ptr %p, align 4
  ret i32 %i
}
