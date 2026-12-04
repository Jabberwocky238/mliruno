
define i32 @two_latches(i32 %n, i32 %a, i32 %b) {
entry:
  %m = mul i32 %a, %b
  br label %head

head:                                             ; preds = %head.backedge, %entry
  %i = phi i32 [ 0, %entry ], [ %i.be, %head.backedge ]
  %s = phi i32 [ 0, %entry ], [ %a, %head.backedge ]
  %t = and i32 %i, 1
  %e = icmp eq i32 %t, 0
  br i1 %e, label %even, label %odd

even:                                             ; preds = %head
  %i1 = add i32 %i, %m
  %c1 = icmp slt i32 %i1, %n
  br i1 %c1, label %head.backedge, label %exit

head.backedge:                                    ; preds = %even, %odd
  %i.be = phi i32 [ %i1, %even ], [ %i2, %odd ]
  br label %head

odd:                                              ; preds = %head
  %i2 = add i32 %i, 3
  %c2 = icmp slt i32 %i2, %n
  br i1 %c2, label %head.backedge, label %exit

exit:                                             ; preds = %odd, %even
  %s.lcssa = phi i32 [ %s, %odd ], [ %s, %even ]
  %r = phi i32 [ %i1, %even ], [ %i2, %odd ]
  %r2 = add i32 %r, %s.lcssa
  ret i32 %r2
}

define i32 @nested(i32 %n, ptr %p) {
entry:
  br label %head.outer

head.outer:                                       ; preds = %outer, %entry
  %i.ph = phi i32 [ %i1, %outer ], [ 0, %entry ]
  br label %head

head:                                             ; preds = %head.outer, %inner
  %v = call i32 @get(ptr %p)
  %c = icmp sgt i32 %v, 0
  br i1 %c, label %inner, label %outer

inner:                                            ; preds = %head
  call void @put(ptr %p, i32 %i.ph)
  br label %head

outer:                                            ; preds = %head
  %i1 = add i32 %i.ph, 1
  %d = icmp slt i32 %i1, %n
  br i1 %d, label %head.outer, label %exit

exit:                                             ; preds = %outer
  %i1.lcssa = phi i32 [ %i1, %outer ]
  ret i32 %i1.lcssa
}

declare i32 @get(ptr)

declare void @put(ptr, i32)
