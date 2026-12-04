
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

define i32 @siblings(i32 %n, ptr %p) {
entry:
  br label %first

first:                                            ; preds = %first, %entry
  %0 = phi i32 [ 0, %entry ], [ %1, %first ]
  %1 = add i32 %0, 1
  %2 = icmp slt i32 %1, %n
  br i1 %2, label %first, label %mid

mid:                                              ; preds = %first
  %.lcssa1 = phi i32 [ %1, %first ]
  br label %second

second:                                           ; preds = %second, %mid
  %3 = phi i32 [ 0, %mid ], [ %4, %second ]
  %4 = add i32 %3, 2
  %5 = icmp slt i32 %4, %n
  br i1 %5, label %second, label %done

done:                                             ; preds = %second
  %.lcssa2 = phi i32 [ %4, %second ]
  %.lcssa = phi i32 [ %4, %second ]
  store i32 %.lcssa2, ptr %p, align 4
  %6 = add i32 %.lcssa1, %.lcssa
  ret i32 %6
}

define i32 @exits_joined(i32 %n, i1 %c) {
entry:
  br label %head

head:                                             ; preds = %latch, %entry
  %i = phi i32 [ 0, %entry ], [ %i.next, %latch ]
  %i.next = add i32 %i, 1
  br i1 %c, label %a, label %body

body:                                             ; preds = %head
  %d = icmp eq i32 %i.next, 7
  br i1 %d, label %b, label %latch

latch:                                            ; preds = %body
  %e = icmp slt i32 %i.next, %n
  br i1 %e, label %head, label %b

a:                                                ; preds = %head
  %i.next.lcssa = phi i32 [ %i.next, %head ]
  br label %join

b:                                                ; preds = %latch, %body
  %i.next.lcssa1 = phi i32 [ %i.next, %latch ], [ %i.next, %body ]
  br label %join

join:                                             ; preds = %b, %a
  %i.next2 = phi i32 [ %i.next.lcssa1, %b ], [ %i.next.lcssa, %a ]
  %u = mul i32 %i.next2, 3
  ret i32 %u
}

declare i32 @g(i32)

declare i32 @__gxx_personality_v0(...)

define i32 @invoked(i32 %n) personality ptr @__gxx_personality_v0 {
entry:
  br label %head

head:                                             ; preds = %cont, %entry
  %i = phi i32 [ 0, %entry ], [ %v, %cont ]
  %v = invoke i32 @g(i32 %i)
          to label %cont unwind label %lpad

cont:                                             ; preds = %head
  %e = icmp slt i32 %v, %n
  br i1 %e, label %head, label %out

out:                                              ; preds = %cont
  %v.lcssa = phi i32 [ %v, %cont ]
  ret i32 %v.lcssa

lpad:                                             ; preds = %head
  %i.lcssa = phi i32 [ %i, %head ]
  %lp = landingpad { ptr, i32 }
          cleanup
  ret i32 %i.lcssa
}
