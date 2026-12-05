
define i1 @lshr(i32 %x) {
  %1 = and i32 %x, 4
  %t = icmp ne i32 %1, 0
  ret i1 %t
}

define i1 @sign(i32 %x) {
  %t = icmp slt i32 %x, 0
  ret i1 %t
}

define i1 @shl_shr(i32 %x) {
  %t = icmp eq i32 %x, 3
  ret i1 %t
}

define i1 @or_lshr(i32 %x) {
  %1 = and i32 %x, 9
  %t = icmp ne i32 %1, 0
  ret i1 %t
}

define i1 @odd_shl(i32 %x) {
  %t = icmp eq i32 %x, 0
  ret i1 %t
}

define i1 @xor(i32 %x, i32 %y) {
  %t = icmp ne i32 %x, %y
  ret i1 %t
}

define i1 @usub(i32 %x) {
  %t = icmp eq i32 %x, 0
  ret i1 %t
}

define i1 @demanded(i32 %x) {
  %c = icmp slt i32 %x, 0
  ret i1 %c
}

define i1 @and_lshr(i32 %x) {
  %1 = and i32 %x, 4
  %c = icmp ne i32 %1, 0
  ret i1 %c
}

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare i32 @llvm.usub.sat.i32(i32, i32) #0

attributes #0 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
