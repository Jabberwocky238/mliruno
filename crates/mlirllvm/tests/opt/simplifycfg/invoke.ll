; An invoke of a function that does not throw: a call and a jump; the landing pad unreachable
; then goes.

declare i32 @__gxx_personality_v0(...)
declare void @nothrow() #0
declare void @throws()
declare void @handle()

define void @f() personality ptr @__gxx_personality_v0 {
entry:
  invoke void @nothrow()
          to label %cont unwind label %lpad

cont:
  invoke void @throws()
          to label %done unwind label %lpad

done:
  ret void

lpad:
  %lp = landingpad { ptr, i32 }
          cleanup
  call void @handle()
  resume { ptr, i32 } %lp
}

define void @g() personality ptr @__gxx_personality_v0 {
entry:
  invoke void @nothrow()
          to label %done unwind label %lpad

done:
  ret void

lpad:
  %lp = landingpad { ptr, i32 }
          cleanup
  resume { ptr, i32 } %lp
}

attributes #0 = { nounwind }
