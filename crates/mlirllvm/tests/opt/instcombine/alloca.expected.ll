
@arr = private unnamed_addr constant [5 x i8] c"\FF\02\FD\04\FB", align 1
@tbl = private unnamed_addr constant [4 x i32] [i32 1, i32 2, i32 3, i32 4], align 16

define i8 @basic(i64 %i) {
  %p = getelementptr inbounds i8, ptr @arr, i64 %i
  %v = load i8, ptr %p, align 1
  ret i8 %v
}

define i32 @lifetime(i64 %i) {
  %p = getelementptr inbounds [4 x i8], ptr @tbl, i64 %i
  %v = load i32, ptr %p, align 4
  ret i32 %v
}

define i32 @phi(i1 %c, i64 %i, ptr %q) {
entry:
  br i1 %c, label %t, label %j

t:                                                ; preds = %entry
  br label %j

j:                                                ; preds = %t, %entry
  %p = phi ptr [ @tbl, %entry ], [ %q, %t ]
  %g = getelementptr inbounds [4 x i8], ptr %p, i64 %i
  %v = load i32, ptr %g, align 4
  ret i32 %v
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg) #0

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memmove.p0.p0.i64(ptr writeonly captures(none), ptr readonly captures(none), i64, i1 immarg) #0

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #0

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #0

attributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
