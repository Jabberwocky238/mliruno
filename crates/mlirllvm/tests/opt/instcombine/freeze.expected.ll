
define i64 @rec(i64 %n) {
entry:
  br label %l

l:                                                ; preds = %l, %entry
  %v = phi i64 [ 1000, %entry ], [ %q, %l ]
  %q = udiv i64 %v, 10
  %c = icmp samesign ult i64 %v, 10
  br i1 %c, label %x, label %l

x:                                                ; preds = %l
  %d = add nuw nsw i64 %v, 1
  ret i64 %d
}

define i64 @start(i64 %s) {
entry:
  %s.fr = freeze i64 %s
  br label %l

l:                                                ; preds = %l, %entry
  %v = phi i64 [ %s.fr, %entry ], [ %q, %l ]
  %q = lshr i64 %v, 1
  %c = icmp ult i64 %v, 10
  br i1 %c, label %x, label %l

x:                                                ; preds = %l
  ret i64 %v
}
