
define i32 @maybe_unset(i1 %c, i32 %a) {
entry:
  br i1 %c, label %set, label %join

set:                                              ; preds = %entry
  br label %join

join:                                             ; preds = %set, %entry
  %x.0 = phi i32 [ %a, %set ], [ undef, %entry ]
  ret i32 %x.0
}

define i32 @maybe_unset_noundef(i1 %c, i32 noundef %a) {
entry:
  br i1 %c, label %set, label %join

set:                                              ; preds = %entry
  br label %join

join:                                             ; preds = %set, %entry
  ret i32 %a
}

define i32 @unreachable_pred(i32 %a, i1 %c) {
entry:
  br i1 %c, label %l, label %r

l:                                                ; preds = %entry
  br label %join

r:                                                ; preds = %entry
  br label %join

dead:                                             ; No predecessors!
  store i32 9, ptr poison, align 4
  br label %join

join:                                             ; preds = %dead, %r, %l
  %x.0 = phi i32 [ 5, %l ], [ %a, %r ], [ poison, %dead ]
  ret i32 %x.0
}

define float @floats(i1 %c, float %a, float %b) {
entry:
  br i1 %c, label %l, label %r

l:                                                ; preds = %entry
  br label %join

r:                                                ; preds = %entry
  br label %join

join:                                             ; preds = %r, %l
  %x.0 = phi float [ %a, %l ], [ %b, %r ]
  ret float %x.0
}
