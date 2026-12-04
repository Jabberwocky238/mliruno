
@count = global i32 0, align 4
@sum = global i64 0, align 8
@flag = global i32 0, align 4
@buf = global [4 x i32] zeroinitializer, align 4

declare void @opaque()

; Function Attrs: nounwind willreturn memory(read)
declare i32 @peek(i32) #0

define void @counter(i32 %n) {
entry:
  %count.promoted = load i32, ptr @count, align 4
  br label %loop

loop:                                             ; preds = %loop, %entry
  %c.next1 = phi i32 [ %count.promoted, %entry ], [ %c.next, %loop ]
  %i = phi i32 [ 0, %entry ], [ %i.next, %loop ]
  %c.next = add nsw i32 %c.next1, 1
  %i.next = add nsw i32 %i, 1
  %done = icmp eq i32 %i.next, %n
  br i1 %done, label %exit, label %loop

exit:                                             ; preds = %loop
  %c.next.lcssa = phi i32 [ %c.next, %loop ]
  store i32 %c.next.lcssa, ptr @count, align 4
  ret void
}

define i64 @sum_of(ptr %a, i64 %n) {
entry:
  %sum.promoted = load i64, ptr @sum, align 8
  br label %loop

loop:                                             ; preds = %loop, %entry
  %s.next1 = phi i64 [ %sum.promoted, %entry ], [ %s.next, %loop ]
  %i = phi i64 [ 0, %entry ], [ %i.next, %loop ]
  %p = getelementptr inbounds i32, ptr %a, i64 %i
  %x = load i32, ptr %p, align 4
  %x64 = sext i32 %x to i64
  %s.next = add i64 %s.next1, %x64
  store i64 %s.next, ptr @sum, align 8
  %i.next = add i64 %i, 1
  %done = icmp eq i64 %i.next, %n
  br i1 %done, label %exit, label %loop

exit:                                             ; preds = %loop
  %r = load i64, ptr @sum, align 8
  ret i64 %r
}

define void @conditional(i32 %n) {
entry:
  %flag.promoted = load i32, ptr @flag, align 4
  br label %loop

loop:                                             ; preds = %latch, %entry
  %f.next2 = phi i32 [ %flag.promoted, %entry ], [ %f.next1, %latch ]
  %i = phi i32 [ 0, %entry ], [ %i.next, %latch ]
  %odd = and i32 %i, 1
  %is = icmp eq i32 %odd, 1
  br i1 %is, label %set, label %latch

set:                                              ; preds = %loop
  %f.next = add i32 %f.next2, %i
  store i32 %f.next, ptr @flag, align 4
  br label %latch

latch:                                            ; preds = %set, %loop
  %f.next1 = phi i32 [ %f.next, %set ], [ %f.next2, %loop ]
  %i.next = add nsw i32 %i, 1
  %done = icmp eq i32 %i.next, %n
  br i1 %done, label %exit, label %loop

exit:                                             ; preds = %latch
  ret void
}

define i32 @local(i32 %n) {
entry:
  %acc = alloca i32, align 4
  store i32 0, ptr %acc, align 4
  %acc.promoted = load i32, ptr %acc, align 4
  br label %loop

loop:                                             ; preds = %latch, %entry
  %v.next2 = phi i32 [ %acc.promoted, %entry ], [ %v.next1, %latch ]
  %i = phi i32 [ 0, %entry ], [ %i.next, %latch ]
  %odd = and i32 %i, 1
  %is = icmp eq i32 %odd, 1
  br i1 %is, label %add, label %latch

add:                                              ; preds = %loop
  %v.next = add i32 %v.next2, %i
  br label %latch

latch:                                            ; preds = %add, %loop
  %v.next1 = phi i32 [ %v.next, %add ], [ %v.next2, %loop ]
  %i.next = add nsw i32 %i, 1
  %done = icmp eq i32 %i.next, %n
  br i1 %done, label %exit, label %loop

exit:                                             ; preds = %latch
  %v.next1.lcssa = phi i32 [ %v.next1, %latch ]
  store i32 %v.next1.lcssa, ptr %acc, align 4
  %r = load i32, ptr %acc, align 4
  ret i32 %r
}

define i32 @two_exits(i32 %n, i32 %m) {
entry:
  %slot = getelementptr inbounds [4 x i32], ptr @buf, i64 0, i64 2
  br label %loop

loop:                                             ; preds = %latch, %entry
  %i = phi i32 [ 0, %entry ], [ %i.next, %latch ]
  %stop = icmp eq i32 %i, %m
  br i1 %stop, label %early, label %latch

latch:                                            ; preds = %loop
  %i.next = add nsw i32 %i, 1
  %done = icmp eq i32 %i.next, %n
  br i1 %done, label %exit, label %loop

early:                                            ; preds = %loop
  %i.lcssa = phi i32 [ %i, %loop ]
  store i32 %i.lcssa, ptr %slot, align 4
  ret i32 1

exit:                                             ; preds = %latch
  %i.lcssa1 = phi i32 [ %i, %latch ]
  store i32 %i.lcssa1, ptr %slot, align 4
  ret i32 0
}

define void @nested(i32 %n) {
entry:
  %count.promoted2 = load i32, ptr @count, align 4
  br label %outer

outer:                                            ; preds = %outer.latch, %entry
  %c.next.lcssa3 = phi i32 [ %count.promoted2, %entry ], [ %c.next.lcssa, %outer.latch ]
  %i = phi i32 [ 0, %entry ], [ %i.next, %outer.latch ]
  br label %inner

inner:                                            ; preds = %inner, %outer
  %c.next1 = phi i32 [ %c.next.lcssa3, %outer ], [ %c.next, %inner ]
  %j = phi i32 [ 0, %outer ], [ %j.next, %inner ]
  %c.next = add i32 %c.next1, %j
  %j.next = add nsw i32 %j, 1
  %jdone = icmp eq i32 %j.next, %n
  br i1 %jdone, label %outer.latch, label %inner

outer.latch:                                      ; preds = %inner
  %c.next.lcssa = phi i32 [ %c.next, %inner ]
  %i.next = add nsw i32 %i, 1
  %idone = icmp eq i32 %i.next, %n
  br i1 %idone, label %exit, label %outer

exit:                                             ; preds = %outer.latch
  %c.next.lcssa.lcssa = phi i32 [ %c.next.lcssa, %outer.latch ]
  store i32 %c.next.lcssa.lcssa, ptr @count, align 4
  ret void
}

define void @clobbered(i32 %n) {
entry:
  br label %loop

loop:                                             ; preds = %loop, %entry
  %i = phi i32 [ 0, %entry ], [ %i.next, %loop ]
  %c = load i32, ptr @count, align 4
  %c.next = add i32 %c, 1
  store i32 %c.next, ptr @count, align 4
  call void @opaque()
  %i.next = add nsw i32 %i, 1
  %done = icmp eq i32 %i.next, %n
  br i1 %done, label %exit, label %loop

exit:                                             ; preds = %loop
  ret void
}

define i32 @read_by_call(i32 %n) {
entry:
  %c = load i32, ptr @count, align 4
  %r = call i32 @peek(i32 %c)
  br label %loop

loop:                                             ; preds = %loop, %entry
  %i = phi i32 [ 0, %entry ], [ %i.next, %loop ]
  %acc = phi i32 [ 0, %entry ], [ %acc.next, %loop ]
  %acc.next = add i32 %acc, %r
  %i.next = add nsw i32 %i, 1
  %done = icmp eq i32 %i.next, %n
  br i1 %done, label %exit, label %loop

exit:                                             ; preds = %loop
  %acc.next.lcssa = phi i32 [ %acc.next, %loop ]
  ret i32 %acc.next.lcssa
}

attributes #0 = { nounwind willreturn memory(read) }
