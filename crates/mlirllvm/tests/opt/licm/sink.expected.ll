target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "arm64-apple-macosx14.0.0"

%struct.t = type { i32, i32, i32 }

define i32 @after(ptr %p, i32 %n) {
entry:
  br label %loop

loop:                                             ; preds = %loop, %entry
  %i = phi i32 [ 0, %entry ], [ %next, %loop ]
  %next = add nsw i32 %i, 1
  %c = icmp slt i32 %next, %n
  br i1 %c, label %loop, label %exit

exit:                                             ; preds = %loop
  %i.lcssa = phi i32 [ %i, %loop ]
  %a.le = add i32 %i.lcssa, 7
  %m.le = mul i32 %a.le, %n
  ret i32 %m.le
}

define ptr @folded(ptr %p, i64 %n) {
entry:
  br label %loop

loop:                                             ; preds = %loop, %entry
  %i = phi i64 [ 0, %entry ], [ %next, %loop ]
  %g = getelementptr inbounds i32, ptr %p, i64 %i
  %v = load i32, ptr %g, align 4
  %next = add nsw i64 %i, 1
  %c = icmp sgt i32 %v, 0
  br i1 %c, label %loop, label %exit

exit:                                             ; preds = %loop
  %i.lcssa = phi i64 [ %i, %loop ]
  %g.le = getelementptr inbounds i32, ptr %p, i64 %i.lcssa
  ret ptr %g.le
}

define ptr @unfolded(ptr %p, i64 %n) {
entry:
  br label %loop

loop:                                             ; preds = %loop, %entry
  %i = phi i64 [ 0, %entry ], [ %next, %loop ]
  %g = getelementptr inbounds %struct.t, ptr %p, i64 %i
  %v = load i32, ptr %g, align 4
  %next = add nsw i64 %i, 1
  %c = icmp sgt i32 %v, 0
  br i1 %c, label %loop, label %exit

exit:                                             ; preds = %loop
  %g.lcssa = phi ptr [ %g, %loop ]
  ret ptr %g.lcssa
}

define i64 @nest(ptr %p, i64 %n) {
entry:
  br label %outer

outer:                                            ; preds = %latch, %entry
  %j = phi i64 [ 0, %entry ], [ %jn, %latch ]
  br label %first

first:                                            ; preds = %first, %outer
  %i = phi i64 [ 0, %outer ], [ %in, %first ]
  %in = add nsw i64 %i, 1
  %c = icmp slt i64 %in, %n
  br i1 %c, label %first, label %mid

mid:                                              ; preds = %first
  %i.lcssa = phi i64 [ %i, %first ]
  %g.le = getelementptr inbounds i64, ptr %p, i64 %i.lcssa
  %l.le = load i64, ptr %g.le, align 8
  br label %second

second:                                           ; preds = %second, %mid
  %k = phi i64 [ 0, %mid ], [ %kn, %second ]
  %kn = add nsw i64 %k, 1
  %d = icmp slt i64 %kn, %n
  br i1 %d, label %second, label %latch

latch:                                            ; preds = %second
  %k.lcssa1 = phi i64 [ %k, %second ]
  %k.lcssa = phi i64 [ %k, %second ]
  %h.le = getelementptr inbounds i64, ptr %p, i64 %k.lcssa1
  %s.le = shl i64 %k.lcssa, 2
  store i64 %l.le, ptr %h.le, align 8
  %jn = add nsw i64 %j, %s.le
  %e = icmp slt i64 %jn, %n
  br i1 %e, label %outer, label %exit

exit:                                             ; preds = %latch
  %r = phi i64 [ %jn, %latch ]
  ret i64 %r
}
