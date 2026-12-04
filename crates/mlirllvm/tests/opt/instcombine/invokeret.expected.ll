
declare nonnull ptr @get()

declare void @use(ptr)

declare i32 @__gxx_personality_v0(...)

define void @invoke_result_nonnull() personality ptr @__gxx_personality_v0 {
entry:
  %p = invoke nonnull ptr @get()
          to label %ok unwind label %lp

ok:                                               ; preds = %entry
  call void @use(ptr nonnull %p)
  ret void

lp:                                               ; preds = %entry
  %l = landingpad { ptr, i32 }
          cleanup
  resume { ptr, i32 } %l
}

define void @invoke_result_maybe_null() personality ptr @__gxx_personality_v0 {
entry:
  %p = invoke ptr @get()
          to label %ok unwind label %lp

ok:                                               ; preds = %entry
  call void @use(ptr nonnull %p)
  ret void

lp:                                               ; preds = %entry
  %l = landingpad { ptr, i32 }
          cleanup
  resume { ptr, i32 } %l
}
