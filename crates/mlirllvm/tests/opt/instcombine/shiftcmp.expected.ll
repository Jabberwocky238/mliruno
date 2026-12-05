
declare void @use(i8)

define i8 @lshr_ucmp(i32 %x, i32 %y) {
  %1 = icmp ult i32 %x, %y
  %2 = zext i1 %1 to i8
  ret i8 %2
}

define <4 x i8> @ashr_scmp(<4 x i32> %x, <4 x i32> %y) {
  %1 = icmp slt <4 x i32> %x, %y
  %2 = sext <4 x i1> %1 to <4 x i8>
  ret <4 x i8> %2
}

define i8 @two_uses(i32 %x, i32 %y) {
  %1 = call i8 @llvm.scmp.i8.i32(i32 %x, i32 %y)
  call void @use(i8 %1)
  %2 = lshr i8 %1, 7
  ret i8 %2
}

define i8 @not_the_sign(i32 %x, i32 %y) {
  %1 = call i8 @llvm.scmp.i8.i32(i32 %x, i32 %y)
  %2 = lshr i8 %1, 6
  ret i8 %2
}

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare range(i8 -1, 2) i8 @llvm.scmp.i8.i32(i32, i32) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare range(i8 -1, 2) <4 x i8> @llvm.scmp.v4i8.v4i32(<4 x i32>, <4 x i32>) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare range(i8 -1, 2) i8 @llvm.ucmp.i8.i32(i32, i32) #0

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare i32 @llvm.umin.i32(i32, i32) #0

attributes #0 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
