
declare void @throw()

declare void @use(i64)

declare i32 @__CxxFrameHandler3(...)

define void @f(ptr %p) personality ptr @__CxxFrameHandler3 {
entry:
  %v = load <2 x i64>, ptr %p, align 8
  %e = extractelement <2 x i64> %v, i64 0
  invoke void @throw()
          to label %unreachable unwind label %dispatch

dispatch:                                         ; preds = %entry
  %cs = catchswitch within none [label %handler] unwind label %cleanup

handler:                                          ; preds = %dispatch
  %cp = catchpad within %cs [ptr null, i32 64, ptr null]
  invoke void @throw() [ "funclet"(token %cp) ]
          to label %unreachable unwind label %cleanup

cleanup:                                          ; preds = %handler, %dispatch
  %x = phi i64 [ %e, %dispatch ], [ 9, %handler ]
  %cl = cleanuppad within none []
  call void @use(i64 %x) [ "funclet"(token %cl) ]
  cleanupret from %cl unwind to caller

unreachable:                                      ; preds = %handler, %entry
  unreachable
}
