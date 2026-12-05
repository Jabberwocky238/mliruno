; `lshr` / `ashr` of a three-way compare by its width less one; the intrinsics called without
; their types in their names, declared as of those
declare void @use(i8 %val)

define i8 @lshr_ucmp(i32 %x, i32 %y) {
  %1 = call i8 @llvm.ucmp(i32 %x, i32 %y)
  %2 = lshr i8 %1, 7
  ret i8 %2
}

define <4 x i8> @ashr_scmp(<4 x i32> %x, <4 x i32> %y) {
  %1 = call <4 x i8> @llvm.scmp(<4 x i32> %x, <4 x i32> %y)
  %2 = ashr <4 x i8> %1, splat (i8 7)
  ret <4 x i8> %2
}

define i8 @two_uses(i32 %x, i32 %y) {
  %1 = call i8 @llvm.scmp(i32 %x, i32 %y)
  call void @use(i8 %1)
  %2 = lshr i8 %1, 7
  ret i8 %2
}

define i8 @not_the_sign(i32 %x, i32 %y) {
  %1 = call i8 @llvm.scmp(i32 %x, i32 %y)
  %2 = lshr i8 %1, 6
  %3 = call i32 @llvm.umin(i32 %x, i32 %y)
  ret i8 %2
}
