; a call of llvm.experimental.deoptimize stays right before its return: not hoisted, its block's
; return not merged
declare void @llvm.experimental.deoptimize.isVoid(...)
declare i32 @llvm.experimental.deoptimize.i32(...)

define void @hoist(i1 %c) {
entry:
  br i1 %c, label %a, label %b

a:
  call void (...) @llvm.experimental.deoptimize.isVoid(i32 13) [ "deopt"() ]
  ret void

b:
  call void (...) @llvm.experimental.deoptimize.isVoid(i32 13) [ "deopt"() ]
  ret void
}

define i32 @merge(i1 %c, i32 %x) {
entry:
  br i1 %c, label %a, label %b

a:
  %r = call i32 (...) @llvm.experimental.deoptimize.i32(i32 %x) [ "deopt"(i32 1) ]
  ret i32 %r

b:
  ret i32 %x
}
