
%struct.s = type { i32, i32, i32, i32 }

@c = private unnamed_addr constant %struct.s { i32 1, i32 2, i32 3, i32 4 }, align 4

declare i32 @take(ptr byval(%struct.s) align 4)

declare void @look(ptr readonly)

define i32 @byval() {
  %r = call i32 @take(ptr nonnull byval(%struct.s) align 4 @c)
  ret i32 %r
}

define void @unused() {
  %a = alloca %struct.s, align 4
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 4 dereferenceable(16) %a, ptr noundef nonnull align 4 dereferenceable(16) @c, i64 16, i1 false)
  call void @look(ptr nonnull %a)
  ret void
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg) #0

attributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
