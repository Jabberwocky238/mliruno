
declare void @boo()

declare i32 @__gxx_personality_v0(...)

define void @f() personality ptr @__gxx_personality_v0 {
entry:
  %a = alloca i32, align 4
  store i32 0, ptr %a, align 4
  %a.promoted = load i32, ptr %a, align 4
  br label %for.cond

for.cond:                                         ; preds = %for.inc, %entry
  %add1 = phi i32 [ %a.promoted, %entry ], [ %add, %for.inc ]
  %i = phi i32 [ 0, %entry ], [ %inc, %for.inc ]
  %cmp = icmp slt i32 %i, 1024
  br i1 %cmp, label %for.body, label %for.end

for.body:                                         ; preds = %for.cond
  %add = add nsw i32 %add1, 1
  invoke void @boo()
          to label %for.inc unwind label %lpad

for.inc:                                          ; preds = %for.body
  %inc = add nsw i32 %i, 1
  br label %for.cond

lpad:                                             ; preds = %for.body
  %add.lcssa = phi i32 [ %add, %for.body ]
  %lp = landingpad { ptr, i32 }
          cleanup
  store i32 %add.lcssa, ptr %a, align 4
  resume { ptr, i32 } %lp

for.end:                                          ; preds = %for.cond
  %add1.lcssa = phi i32 [ %add1, %for.cond ]
  store i32 %add1.lcssa, ptr %a, align 4
  ret void
}
