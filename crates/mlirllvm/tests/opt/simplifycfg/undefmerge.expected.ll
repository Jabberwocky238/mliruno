
define i8 @f(i32 %u, ptr %A) {
V:
  switch i32 %u, label %W [
    i32 4, label %Y
    i32 1, label %Y
    i32 2, label %Y
  ]

W:                                                ; preds = %V
  store i32 1, ptr %A, align 4
  br label %Y

Y:                                                ; preds = %V, %V, %W, %V
  %v = phi i8 [ 1, %V ], [ 1, %V ], [ 2, %W ], [ 1, %V ]
  ret i8 %v
}
