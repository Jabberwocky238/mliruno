; A value promoted in a loop stored in an exit that is a landing pad after its landingpad (the
; block's first insertion point).

declare void @boo()
declare i32 @__gxx_personality_v0(...)

define void @f() personality ptr @__gxx_personality_v0 {
entry:
  %a = alloca i32, align 4
  store i32 0, ptr %a, align 4
  br label %for.cond

for.cond:
  %i = phi i32 [ 0, %entry ], [ %inc, %for.inc ]
  %cmp = icmp slt i32 %i, 1024
  br i1 %cmp, label %for.body, label %for.end

for.body:
  %0 = load i32, ptr %a, align 4
  %add = add nsw i32 %0, 1
  store i32 %add, ptr %a, align 4
  invoke void @boo()
          to label %for.inc unwind label %lpad

for.inc:
  %inc = add nsw i32 %i, 1
  br label %for.cond

lpad:
  %lp = landingpad { ptr, i32 }
          cleanup
  resume { ptr, i32 } %lp

for.end:
  ret void
}
