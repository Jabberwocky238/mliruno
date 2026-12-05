
declare void @llvm.experimental.deoptimize.isVoid(...)

declare i32 @llvm.experimental.deoptimize.i32(...)

define void @hoist(i1 %c) {
entry:
  br i1 %c, label %a, label %b

a:                                                ; preds = %entry
  call void (...) @llvm.experimental.deoptimize.isVoid(i32 13) [ "deopt"() ]
  ret void

b:                                                ; preds = %entry
  call void (...) @llvm.experimental.deoptimize.isVoid(i32 13) [ "deopt"() ]
  ret void
}

define i32 @merge(i1 %c, i32 %x) {
entry:
  br i1 %c, label %a, label %b

a:                                                ; preds = %entry
  %r = call i32 (...) @llvm.experimental.deoptimize.i32(i32 %x) [ "deopt"(i32 1) ]
  ret i32 %r

b:                                                ; preds = %entry
  ret i32 %x
}
