define i32 @used_after(i32 %n) {
entry:
  br label %head

head:
  %i = phi i32 [ 0, %entry ], [ %i1, %head ]
  %i1 = add i32 %i, 1
  %c = icmp slt i32 %i1, %n
  br i1 %c, label %head, label %exit

exit:
  %r = mul i32 %i1, %i
  ret i32 %r
}

define i32 @numbered(i32 %0) {
  br label %2

2:
  %3 = phi i32 [ 0, %1 ], [ %4, %2 ]
  %4 = add i32 %3, 1
  %5 = icmp slt i32 %4, %0
  br i1 %5, label %2, label %6

6:
  ret i32 %4
}

define i32 @two_blocks(i32 %n, i1 %p) {
entry:
  br label %head

head:
  %i = phi i32 [ 0, %entry ], [ %i1, %latch ]
  %a = add i32 %i, 2
  br i1 %p, label %side, label %latch

side:
  %b = add i32 %a, 1
  br label %latch

latch:
  %v = phi i32 [ %b, %side ], [ %a, %head ]
  %i1 = add i32 %i, 1
  %c = icmp slt i32 %i1, %n
  br i1 %c, label %head, label %exit

exit:
  %r = add i32 %v, %a
  ret i32 %r
}

; Loops side by side: LCSSA takes them in LoopInfo's order (the later header first), so the
; names `.lcssa` take their numbers that way.
define i32 @siblings(i32 %n, ptr %p) {
entry:
  br label %first

first:
  %0 = phi i32 [ 0, %entry ], [ %1, %first ]
  %1 = add i32 %0, 1
  %2 = icmp slt i32 %1, %n
  br i1 %2, label %first, label %mid

mid:
  br label %second

second:
  %3 = phi i32 [ 0, %mid ], [ %4, %second ]
  %4 = add i32 %3, 2
  store i32 %4, ptr %p, align 4
  %5 = icmp slt i32 %4, %n
  br i1 %5, label %second, label %done

done:
  %6 = add i32 %1, %4
  ret i32 %6
}

; Two exits joined before the use: a phi of the exits' phis where they meet (SSAUpdater).
define i32 @exits_joined(i32 %n, i1 %c) {
entry:
  br label %head

head:
  %i = phi i32 [ 0, %entry ], [ %i.next, %latch ]
  %i.next = add i32 %i, 1
  br i1 %c, label %a, label %body

body:
  %d = icmp eq i32 %i.next, 7
  br i1 %d, label %b, label %latch

latch:
  %e = icmp slt i32 %i.next, %n
  br i1 %e, label %head, label %b

a:
  br label %join

b:
  br label %join

join:
  %u = mul i32 %i.next, 3
  ret i32 %u
}

declare i32 @g(i32)
declare i32 @__gxx_personality_v0(...)

; An invoke's value is there on its normal edge only: not in its unwind exit.
define i32 @invoked(i32 %n) personality ptr @__gxx_personality_v0 {
entry:
  br label %head

head:
  %i = phi i32 [ 0, %entry ], [ %v, %cont ]
  %v = invoke i32 @g(i32 %i)
          to label %cont unwind label %lpad

cont:
  %e = icmp slt i32 %v, %n
  br i1 %e, label %head, label %out

out:
  ret i32 %v

lpad:
  %lp = landingpad { ptr, i32 }
          cleanup
  ret i32 %i
}
