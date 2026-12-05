; An alloca copied from a constant global and passed byval (a copy, neither written nor
; captured): the global; passed to a call that only reads memory but may capture it: kept.

%struct.s = type { i32, i32, i32, i32 }

@c = private unnamed_addr constant %struct.s { i32 1, i32 2, i32 3, i32 4 }, align 4

declare i32 @take(ptr byval(%struct.s) align 4)
declare void @look(ptr readonly)

define i32 @byval() {
  %a = alloca %struct.s, align 4
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %a, ptr align 4 @c, i64 16, i1 false)
  %r = call i32 @take(ptr byval(%struct.s) align 4 %a)
  ret i32 %r
}

define void @unused() {
  %a = alloca %struct.s, align 4
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %a, ptr align 4 @c, i64 16, i1 false)
  call void @look(ptr %a)
  ret void
}

declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg)
