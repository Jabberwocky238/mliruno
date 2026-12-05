
declare i32 @__gxx_personality_v0(...)

; Function Attrs: nounwind
declare void @nothrow() #0

declare void @throws()

declare void @handle()

define void @f() personality ptr @__gxx_personality_v0 {
entry:
  call void @nothrow()
  invoke void @throws()
          to label %done unwind label %lpad

done:                                             ; preds = %entry
  ret void

lpad:                                             ; preds = %entry
  %lp = landingpad { ptr, i32 }
          cleanup
  call void @handle()
  resume { ptr, i32 } %lp
}

define void @g() personality ptr @__gxx_personality_v0 {
entry:
  call void @nothrow()
  ret void
}

attributes #0 = { nounwind }
