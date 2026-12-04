; promoteLoopAccessesToScalars: a global counter, a sum read and written, a conditional store
; (only the load promoted), a local, two exits, a nested loop, a call that may write (nothing
; promoted), a call that only reads (the loads).

@count = global i32 0, align 4
@sum = global i64 0, align 8
@flag = global i32 0, align 4
@buf = global [4 x i32] zeroinitializer, align 4

declare void @opaque()
declare i32 @peek(i32) #0

define void @counter(i32 %n) {
entry:
  br label %loop

loop:
  %i = phi i32 [ 0, %entry ], [ %i.next, %loop ]
  %c = load i32, ptr @count, align 4
  %c.next = add nsw i32 %c, 1
  store i32 %c.next, ptr @count, align 4
  %i.next = add nsw i32 %i, 1
  %done = icmp eq i32 %i.next, %n
  br i1 %done, label %exit, label %loop

exit:
  ret void
}

define i64 @sum_of(ptr %a, i64 %n) {
entry:
  br label %loop

loop:
  %i = phi i64 [ 0, %entry ], [ %i.next, %loop ]
  %p = getelementptr inbounds i32, ptr %a, i64 %i
  %x = load i32, ptr %p, align 4
  %x64 = sext i32 %x to i64
  %s = load i64, ptr @sum, align 8
  %s.next = add i64 %s, %x64
  store i64 %s.next, ptr @sum, align 8
  %i.next = add i64 %i, 1
  %done = icmp eq i64 %i.next, %n
  br i1 %done, label %exit, label %loop

exit:
  %r = load i64, ptr @sum, align 8
  ret i64 %r
}

define void @conditional(i32 %n) {
entry:
  br label %loop

loop:
  %i = phi i32 [ 0, %entry ], [ %i.next, %latch ]
  %f = load i32, ptr @flag, align 4
  %odd = and i32 %i, 1
  %is = icmp eq i32 %odd, 1
  br i1 %is, label %set, label %latch

set:
  %f.next = add i32 %f, %i
  store i32 %f.next, ptr @flag, align 4
  br label %latch

latch:
  %i.next = add nsw i32 %i, 1
  %done = icmp eq i32 %i.next, %n
  br i1 %done, label %exit, label %loop

exit:
  ret void
}

define i32 @local(i32 %n) {
entry:
  %acc = alloca i32, align 4
  store i32 0, ptr %acc, align 4
  br label %loop

loop:
  %i = phi i32 [ 0, %entry ], [ %i.next, %latch ]
  %odd = and i32 %i, 1
  %is = icmp eq i32 %odd, 1
  br i1 %is, label %add, label %latch

add:
  %v = load i32, ptr %acc, align 4
  %v.next = add i32 %v, %i
  store i32 %v.next, ptr %acc, align 4
  br label %latch

latch:
  %i.next = add nsw i32 %i, 1
  %done = icmp eq i32 %i.next, %n
  br i1 %done, label %exit, label %loop

exit:
  %r = load i32, ptr %acc, align 4
  ret i32 %r
}

define i32 @two_exits(i32 %n, i32 %m) {
entry:
  br label %loop

loop:
  %i = phi i32 [ 0, %entry ], [ %i.next, %latch ]
  %slot = getelementptr inbounds [4 x i32], ptr @buf, i64 0, i64 2
  store i32 %i, ptr %slot, align 4
  %stop = icmp eq i32 %i, %m
  br i1 %stop, label %early, label %latch

latch:
  %i.next = add nsw i32 %i, 1
  %done = icmp eq i32 %i.next, %n
  br i1 %done, label %exit, label %loop

early:
  ret i32 1

exit:
  ret i32 0
}

define void @nested(i32 %n) {
entry:
  br label %outer

outer:
  %i = phi i32 [ 0, %entry ], [ %i.next, %outer.latch ]
  br label %inner

inner:
  %j = phi i32 [ 0, %outer ], [ %j.next, %inner ]
  %c = load i32, ptr @count, align 4
  %c.next = add i32 %c, %j
  store i32 %c.next, ptr @count, align 4
  %j.next = add nsw i32 %j, 1
  %jdone = icmp eq i32 %j.next, %n
  br i1 %jdone, label %outer.latch, label %inner

outer.latch:
  %i.next = add nsw i32 %i, 1
  %idone = icmp eq i32 %i.next, %n
  br i1 %idone, label %exit, label %outer

exit:
  ret void
}

define void @clobbered(i32 %n) {
entry:
  br label %loop

loop:
  %i = phi i32 [ 0, %entry ], [ %i.next, %loop ]
  %c = load i32, ptr @count, align 4
  %c.next = add i32 %c, 1
  store i32 %c.next, ptr @count, align 4
  call void @opaque()
  %i.next = add nsw i32 %i, 1
  %done = icmp eq i32 %i.next, %n
  br i1 %done, label %exit, label %loop

exit:
  ret void
}

define i32 @read_by_call(i32 %n) {
entry:
  br label %loop

loop:
  %i = phi i32 [ 0, %entry ], [ %i.next, %loop ]
  %acc = phi i32 [ 0, %entry ], [ %acc.next, %loop ]
  %c = load i32, ptr @count, align 4
  %r = call i32 @peek(i32 %c)
  %acc.next = add i32 %acc, %r
  %i.next = add nsw i32 %i, 1
  %done = icmp eq i32 %i.next, %n
  br i1 %done, label %exit, label %loop

exit:
  ret i32 %acc.next
}

attributes #0 = { nounwind willreturn memory(read) }
