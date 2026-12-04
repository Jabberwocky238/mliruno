define i32 @two_latches(i32 %n, i32 %a, i32 %b) {
entry:
  br label %head

head:
  %i = phi i32 [ 0, %entry ], [ %i1, %even ], [ %i2, %odd ]
  %s = phi i32 [ 0, %entry ], [ %a, %even ], [ %a, %odd ]
  %m = mul i32 %a, %b
  %t = and i32 %i, 1
  %e = icmp eq i32 %t, 0
  br i1 %e, label %even, label %odd

even:
  %i1 = add i32 %i, %m
  %c1 = icmp slt i32 %i1, %n
  br i1 %c1, label %head, label %exit

odd:
  %i2 = add i32 %i, 3
  %c2 = icmp slt i32 %i2, %n
  br i1 %c2, label %head, label %exit

exit:
  %r = phi i32 [ %i1, %even ], [ %i2, %odd ]
  %r2 = add i32 %r, %s
  ret i32 %r2
}

define i32 @nested(i32 %n, ptr %p) {
entry:
  br label %head

head:
  %i = phi i32 [ 0, %entry ], [ %i, %inner ], [ %i1, %outer ]
  %v = call i32 @get(ptr %p)
  %c = icmp sgt i32 %v, 0
  br i1 %c, label %inner, label %outer

inner:
  call void @put(ptr %p, i32 %i)
  br label %head

outer:
  %i1 = add i32 %i, 1
  %d = icmp slt i32 %i1, %n
  br i1 %d, label %head, label %exit

exit:
  ret i32 %i1
}

declare i32 @get(ptr)

declare void @put(ptr, i32)
