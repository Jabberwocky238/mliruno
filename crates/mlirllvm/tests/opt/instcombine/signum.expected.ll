
declare void @use(i8)

define i32 @ne(i32 %x) {
  %r = call i32 @llvm.scmp.i32.i32(i32 %x, i32 0)
  ret i32 %r
}

define i8 @sgt_swapped(i8 %x) {
  %r = call i8 @llvm.scmp.i8.i8(i8 %x, i8 0)
  ret i8 %r
}

define i8 @both_used(i8 %x) {
  %a = ashr i8 %x, 7
  call void @use(i8 %a)
  %c = icmp ne i8 %x, 0
  %z = zext i1 %c to i8
  call void @use(i8 %z)
  %r = or i8 %a, %z
  ret i8 %r
}

define i8 @other_value(i8 %x, i8 %y) {
  %a = ashr i8 %x, 7
  %c = icmp ne i8 %y, 0
  %z = zext i1 %c to i8
  %r = or i8 %a, %z
  ret i8 %r
}

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare range(i32 -1, 2) i32 @llvm.scmp.i32.i32(i32, i32) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare range(i8 -1, 2) i8 @llvm.scmp.i8.i8(i8, i8) #0

attributes #0 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
