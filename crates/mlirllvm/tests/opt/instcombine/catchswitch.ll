; nothing sinks into a block that ends in a catchswitch (it has no place to put it)
declare void @throw()
declare void @use(i64)
declare i32 @__CxxFrameHandler3(...)

define void @f(ptr %p) personality ptr @__CxxFrameHandler3 {
entry:
  %v = load <2 x i64>, ptr %p, align 8
  %e = extractelement <2 x i64> %v, i32 0
  invoke void @throw() to label %unreachable unwind label %dispatch

dispatch:
  %cs = catchswitch within none [label %handler] unwind label %cleanup

handler:
  %cp = catchpad within %cs [ptr null, i32 64, ptr null]
  invoke void @throw() [ "funclet"(token %cp) ] to label %unreachable unwind label %cleanup

cleanup:
  %x = phi i64 [ %e, %dispatch ], [ 9, %handler ]
  %cl = cleanuppad within none []
  call void @use(i64 %x) [ "funclet"(token %cl) ]
  cleanupret from %cl unwind to caller

unreachable:
  unreachable
}
