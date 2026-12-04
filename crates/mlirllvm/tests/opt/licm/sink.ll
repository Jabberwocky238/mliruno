target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "arm64-apple-macosx14.0.0"

%struct.t = type { i32, i32, i32 }

; used only after the loop: computed in the exit, a chain of them too
define i32 @after(ptr %p, i32 %n) {
entry:
  br label %loop

loop:
  %i = phi i32 [ 0, %entry ], [ %next, %loop ]
  %a = add i32 %i, 7
  %m = mul i32 %a, %n
  %dead = xor i32 %i, 3
  %next = add nsw i32 %i, 1
  %c = icmp slt i32 %next, %n
  br i1 %c, label %loop, label %exit

exit:
  %r = phi i32 [ %m, %loop ]
  ret i32 %r
}

; an address the loop's load folds: copied out, kept
define ptr @folded(ptr %p, i64 %n) {
entry:
  br label %loop

loop:
  %i = phi i64 [ 0, %entry ], [ %next, %loop ]
  %g = getelementptr inbounds i32, ptr %p, i64 %i
  %v = load i32, ptr %g, align 4
  %next = add nsw i64 %i, 1
  %c = icmp sgt i32 %v, 0
  br i1 %c, label %loop, label %exit

exit:
  ret ptr %g
}

; an address no access folds: stays
define ptr @unfolded(ptr %p, i64 %n) {
entry:
  br label %loop

loop:
  %i = phi i64 [ 0, %entry ], [ %next, %loop ]
  %g = getelementptr inbounds %struct.t, ptr %p, i64 %i
  %v = load i32, ptr %g, align 4
  %next = add nsw i64 %i, 1
  %c = icmp sgt i32 %v, 0
  br i1 %c, label %loop, label %exit

exit:
  ret ptr %g
}

; loops side by side, then the one around them; a load of a loop that writes nothing
define i64 @nest(ptr %p, i64 %n) {
entry:
  br label %outer

outer:
  %j = phi i64 [ 0, %entry ], [ %jn, %latch ]
  br label %first

first:
  %i = phi i64 [ 0, %outer ], [ %in, %first ]
  %g = getelementptr inbounds i64, ptr %p, i64 %i
  %l = load i64, ptr %g, align 8
  %in = add nsw i64 %i, 1
  %c = icmp slt i64 %in, %n
  br i1 %c, label %first, label %mid

mid:
  %lv = phi i64 [ %l, %first ]
  br label %second

second:
  %k = phi i64 [ 0, %mid ], [ %kn, %second ]
  %h = getelementptr inbounds i64, ptr %p, i64 %k
  %s = shl i64 %k, 2
  %kn = add nsw i64 %k, 1
  %d = icmp slt i64 %kn, %n
  br i1 %d, label %second, label %latch

latch:
  %hv = phi ptr [ %h, %second ]
  %sv = phi i64 [ %s, %second ]
  store i64 %lv, ptr %hv, align 8
  %jn = add nsw i64 %j, %sv
  %e = icmp slt i64 %jn, %n
  br i1 %e, label %outer, label %exit

exit:
  %r = phi i64 [ %jn, %latch ]
  ret i64 %r
}
