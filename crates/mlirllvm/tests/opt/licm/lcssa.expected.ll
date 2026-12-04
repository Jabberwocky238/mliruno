
define i32 @used_after(i32 %n) {
entry:
  br label %head

head:                                             ; preds = %head, %entry
  %i = phi i32 [ 0, %entry ], [ %i1, %head ]
  %i1 = add i32 %i, 1
  %c = icmp slt i32 %i1, %n
  br i1 %c, label %head, label %exit

exit:                                             ; preds = %head
  %i.lcssa = phi i32 [ %i, %head ]
  %i1.lcssa = phi i32 [ %i1, %head ]
  %r = mul i32 %i1.lcssa, %i.lcssa
  ret i32 %r
}

define i32 @numbered(i32 %0) {
  br label %2

2:                                                ; preds = %2, %1
  %3 = phi i32 [ 0, %1 ], [ %4, %2 ]
  %4 = add i32 %3, 1
  %5 = icmp slt i32 %4, %0
  br i1 %5, label %2, label %6

6:                                                ; preds = %2
  %.lcssa = phi i32 [ %4, %2 ]
  ret i32 %.lcssa
}

define i32 @two_blocks(i32 %n, i1 %p) {
entry:
  br label %head

head:                                             ; preds = %latch, %entry
  %i = phi i32 [ 0, %entry ], [ %i1, %latch ]
  %a = add i32 %i, 2
  br i1 %p, label %side, label %latch

side:                                             ; preds = %head
  %b = add i32 %a, 1
  br label %latch

latch:                                            ; preds = %side, %head
  %v = phi i32 [ %b, %side ], [ %a, %head ]
  %i1 = add i32 %i, 1
  %c = icmp slt i32 %i1, %n
  br i1 %c, label %head, label %exit

exit:                                             ; preds = %latch
  %v.lcssa = phi i32 [ %v, %latch ]
  %a.lcssa = phi i32 [ %a, %latch ]
  %r = add i32 %v.lcssa, %a.lcssa
  ret i32 %r
}
