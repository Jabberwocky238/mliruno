
define range(i32 0, 1169) i32 @masked(i32 %x) {
entry:
  %a = and i32 %x, 255
  %b = add nuw nsw i32 %a, 1
  %c = zext nneg i32 %a to i64
  %d = trunc nuw i32 %a to i8
  %e = zext nneg i32 %a to i64
  %f = lshr i32 %a, 2
  %g = udiv i32 %a, 3
  %s = add i64 %c, %e
  %t = trunc nuw nsw i64 %s to i32
  %u = add i32 %t, %f
  %v = add i32 %u, %g
  %w = add nuw nsw i32 %v, %a
  %z = zext i8 %d to i32
  %r = add nuw nsw i32 %w, %z
  ret i32 %r
}

define range(i8 6, 19) i8 @small(i1 %p) {
entry:
  br i1 %p, label %a, label %b

a:                                                ; preds = %entry
  br label %join

b:                                                ; preds = %entry
  br label %join

join:                                             ; preds = %b, %a
  %v = phi i8 [ 3, %a ], [ 9, %b ]
  %w = mul nuw nsw i8 %v, 2
  ret i8 %w
}

define range(i32 1, 102) i32 @minmax(i32 %x) {
entry:
  %a = call i32 @llvm.umin.i32(i32 %x, i32 100)
  %d = add nuw nsw i32 %a, 1
  ret i32 %d
}

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare i32 @llvm.umin.i32(i32, i32) #0

attributes #0 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
