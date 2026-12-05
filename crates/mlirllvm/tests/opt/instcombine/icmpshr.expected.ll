
define i1 @a(i8 %x) {
  %c = icmp slt i8 %x, 0
  ret i1 %c
}

define i1 @b(i8 %x) {
  %c = icmp ugt i8 %x, 7
  ret i1 %c
}

define i1 @c(i8 %x) {
  %c = icmp ult i8 %x, 8
  ret i1 %c
}

define i1 @d(i8 %x) {
  %s.mask = and i8 %x, -8
  %c = icmp eq i8 %s.mask, 40
  ret i1 %c
}

define i1 @e(i8 %x) {
  %c = icmp ugt i8 %x, 7
  ret i1 %c
}

define i1 @and_a(i8 %x) {
  %c = icmp ugt i8 %x, 7
  ret i1 %c
}

define i1 @and_b(i8 %x) {
  %c = icmp slt i8 %x, 0
  ret i1 %c
}

define i1 @and_c(i8 %x) {
  %c = icmp slt i8 %x, 0
  ret i1 %c
}

define i1 @and_one(i32 %x) {
  %c = trunc i32 %x to i1
  ret i1 %c
}

define i1 @ashr_ult(i32 %x) {
  %c = icmp ult i32 %x, 16000
  ret i1 %c
}

define i1 @ashr_sgt(i32 %x) {
  %c = icmp sgt i32 %x, 175
  ret i1 %c
}

define i1 @lshr_ugt(i32 %x) {
  %c = icmp ugt i32 %x, 175
  ret i1 %c
}

define i1 @exact_eq(i32 %x) {
  %c = icmp eq i32 %x, 48
  ret i1 %c
}

define i64 @shl_lshr(i64 %x) {
  %s = and i64 %x, -2
  ret i64 %s
}

define i32 @umax_kept(i32 %x) {
  %m = call i32 @llvm.umax.i32(i32 %x, i32 2147483647)
  ret i32 %m
}

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare i32 @llvm.umax.i32(i32, i32) #0

attributes #0 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
