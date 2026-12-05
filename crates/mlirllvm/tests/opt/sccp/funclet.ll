; funclets: a catchswitch's handlers and unwind reachable, catchret and cleanupret to theirs
declare void @f()
declare i32 @__CxxFrameHandler3(...)

define void @g() personality ptr @__CxxFrameHandler3 {
entry:
  invoke void @f() to label %done unwind label %dispatch

dispatch:
  %cs = catchswitch within none [label %handler] unwind label %cleanup

handler:
  %cp = catchpad within %cs [ptr null, i32 64, ptr null]
  call void @f() [ "funclet"(token %cp) ]
  catchret from %cp to label %done

cleanup:
  %cl = cleanuppad within none []
  call void @f() [ "funclet"(token %cl) ]
  cleanupret from %cl unwind to caller

done:
  ret void
}
