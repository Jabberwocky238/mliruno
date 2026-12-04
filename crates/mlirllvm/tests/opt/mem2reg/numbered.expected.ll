
define i32 @f(i32 noundef %0, i1 %1) {
  br i1 %1, label %3, label %4

3:                                                ; preds = %2
  br label %5

4:                                                ; preds = %2
  br label %5

5:                                                ; preds = %4, %3
  %.0 = phi i32 [ %0, %3 ], [ 7, %4 ]
  ret i32 %.0
}
