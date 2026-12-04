
define i32 @negate(i32 %x) {
  %a = sub i32 0, %x
  ret i32 %a
}

define i32 @abs(i32 %x) {
  %s = call i32 @llvm.abs.i32(i32 %x, i1 false)
  ret i32 %s
}

define i32 @nabs(i32 %x) {
  %1 = call i32 @llvm.abs.i32(i32 %x, i1 false)
  %s = sub i32 0, %1
  ret i32 %s
}

define i32 @abs_used(i32 %x) {
  %s = call i32 @llvm.abs.i32(i32 %x, i1 false)
  %x.lobit = lshr i32 %x, 31
  %r = add nuw i32 %s, %x.lobit
  ret i32 %r
}

define i32 @not_plus(i32 %x) {
  %a = sub nsw i32 4, %x
  ret i32 %a
}

define i32 @sub_plus(i32 %x) {
  %a = sub i32 15, %x
  ret i32 %a
}

define i32 @abs_nsw(i32 %x) {
  ret i32 0
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i32 @llvm.abs.i32(i32, i1 immarg) #0

attributes #0 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
