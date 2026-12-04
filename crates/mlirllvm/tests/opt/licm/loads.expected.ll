
%pair = type { i32, ptr }

define i32 @field(i32 %n, ptr %q) {
entry:
  %s = alloca %pair, align 8
  call void @init(ptr %s)
  %f0 = getelementptr inbounds %pair, ptr %s, i32 0, i32 0
  %f1 = getelementptr inbounds %pair, ptr %s, i32 0, i32 1
  %p = load ptr, ptr %f1, align 8
  br label %loop

loop:                                             ; preds = %latch, %entry
  %i = phi i32 [ 0, %entry ], [ %i.next, %latch ]
  %acc = phi i32 [ 0, %entry ], [ %acc.next, %latch ]
  store i32 %i, ptr %f0, align 8
  %odd = and i32 %i, 1
  %is = icmp eq i32 %odd, 1
  br i1 %is, label %then, label %latch

then:                                             ; preds = %loop
  %v = load i32, ptr %p, align 4
  br label %latch

latch:                                            ; preds = %then, %loop
  %x = phi i32 [ %v, %then ], [ 0, %loop ]
  %acc.next = add i32 %acc, %x
  %i.next = add nsw i32 %i, 1
  %done = icmp eq i32 %i.next, %n
  br i1 %done, label %exit, label %loop

exit:                                             ; preds = %latch
  %acc.next.lcssa = phi i32 [ %acc.next, %latch ]
  ret i32 %acc.next.lcssa
}

declare void @init(ptr)
