
define i32 @invariant(i32 %n, i32 %a, i32 %b) {
entry:
  %m = mul i32 %a, %b
  %t = add i32 %m, 7
  br label %head

head:                                             ; preds = %head, %entry
  %i = phi i32 [ 0, %entry ], [ %i1, %head ]
  %s = phi i32 [ 0, %entry ], [ %s1, %head ]
  %s1 = add i32 %s, %t
  %i1 = add nsw i32 %i, 1
  %c = icmp slt i32 %i1, %n
  br i1 %c, label %head, label %exit

exit:                                             ; preds = %head
  %s1.lcssa = phi i32 [ %s1, %head ]
  ret i32 %s1.lcssa
}

define i32 @guarded(i32 %n, i32 %a, i32 %b, i1 %p) {
entry:
  %e = udiv i32 %a, 3
  br label %head

head:                                             ; preds = %latch, %entry
  %i = phi i32 [ 0, %entry ], [ %i1, %latch ]
  %s = phi i32 [ 0, %entry ], [ %s2, %latch ]
  br i1 %p, label %then, label %latch

then:                                             ; preds = %head
  %d = sdiv i32 %a, %b
  %f = add i32 %d, %e
  br label %latch

latch:                                            ; preds = %then, %head
  %s1 = phi i32 [ %f, %then ], [ 0, %head ]
  %s2 = add i32 %s, %s1
  %i1 = add i32 %i, 1
  %c = icmp slt i32 %i1, %n
  br i1 %c, label %head, label %exit

exit:                                             ; preds = %latch
  %s2.lcssa = phi i32 [ %s2, %latch ]
  ret i32 %s2.lcssa
}

define i32 @loads(ptr %p, i32 %n) {
entry:
  %v = load i32, ptr %p, align 4
  br label %head

head:                                             ; preds = %head, %entry
  %i = phi i32 [ 0, %entry ], [ %i1, %head ]
  %s = phi i32 [ 0, %entry ], [ %s1, %head ]
  %s1 = add i32 %s, %v
  %i1 = add i32 %i, 1
  %c = icmp slt i32 %i1, %n
  br i1 %c, label %head, label %exit

exit:                                             ; preds = %head
  %s1.lcssa = phi i32 [ %s1, %head ]
  ret i32 %s1.lcssa
}

define void @stores(ptr %p, ptr %q, i32 %n) {
entry:
  br label %head

head:                                             ; preds = %head, %entry
  %i = phi i32 [ 0, %entry ], [ %i1, %head ]
  %v = load i32, ptr %p, align 4
  %g = getelementptr i32, ptr %q, i32 %i
  store i32 %v, ptr %g, align 4
  %i1 = add i32 %i, 1
  %c = icmp slt i32 %i1, %n
  br i1 %c, label %head, label %exit

exit:                                             ; preds = %head
  ret void
}

define i32 @nest(i32 %n, i32 %a) {
entry:
  %z = mul i32 %a, %a
  br label %outer

outer:                                            ; preds = %olatch, %entry
  %i = phi i32 [ 0, %entry ], [ %i1, %olatch ]
  %s = phi i32 [ 0, %entry ], [ %s2, %olatch ]
  %x = mul i32 %i, 3
  %y = add i32 %x, %a
  %w = sub i32 %z, %y
  br label %inner

inner:                                            ; preds = %inner, %outer
  %j = phi i32 [ 0, %outer ], [ %j1, %inner ]
  %t = phi i32 [ %s, %outer ], [ %t1, %inner ]
  %t1 = add i32 %t, %w
  %j1 = add i32 %j, 1
  %cj = icmp slt i32 %j1, %n
  br i1 %cj, label %inner, label %olatch

olatch:                                           ; preds = %inner
  %s2 = phi i32 [ %t1, %inner ]
  %i1 = add i32 %i, 1
  %ci = icmp slt i32 %i1, %n
  br i1 %ci, label %outer, label %exit

exit:                                             ; preds = %olatch
  %s2.lcssa = phi i32 [ %s2, %olatch ]
  ret i32 %s2.lcssa
}
