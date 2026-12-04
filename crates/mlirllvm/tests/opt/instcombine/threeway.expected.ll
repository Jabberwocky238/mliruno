
define i32 @f(i32 %x) {
  %1 = call i32 @llvm.scmp.i32.i32(i32 %x, i32 0)
  ret i32 %1
}

define i32 @a(i32 %x) {
  %1 = call i32 @llvm.scmp.i32.i32(i32 %x, i32 0)
  ret i32 %1
}

define i32 @b(i32 %x) {
  %1 = call i32 @llvm.scmp.i32.i32(i32 %x, i32 0)
  ret i32 %1
}

define i8 @ucmp(i32 %x, i32 %y) {
  %r = call i8 @llvm.ucmp.i8.i32(i32 %x, i32 %y)
  ret i8 %r
}

define i32 @scmp_swapped(i32 %x, i32 %y) {
  %r = call i32 @llvm.scmp.i32.i32(i32 %y, i32 %x)
  ret i32 %r
}

define i32 @zero(i1 %b) {
  ret i32 0
}

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare range(i32 -1, 2) i32 @llvm.scmp.i32.i32(i32, i32) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare range(i8 -1, 2) i8 @llvm.ucmp.i8.i32(i32, i32) #0

attributes #0 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
