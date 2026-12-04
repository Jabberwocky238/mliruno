
@small = private unnamed_addr constant [2 x i32] [i32 1, i32 2], align 16
@tbl = private unnamed_addr constant [4 x i32] [i32 1, i32 2, i32 3, i32 4], align 16
@var = private unnamed_addr global [4 x i32] [i32 1, i32 2, i32 3, i32 4], align 16
@g = global [8 x i8] zeroinitializer, align 8

define void @small_copy(ptr %d, ptr %s) {
  %1 = load i32, ptr %s, align 2
  store i32 %1, ptr %d, align 4
  %2 = load i64, ptr %s, align 1
  store i64 %2, ptr %d, align 1
  %3 = load i16, ptr %s, align 1
  store i16 %3, ptr %d, align 1
  %4 = load i8, ptr %s, align 1
  store i8 %4, ptr %d, align 1
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 1 dereferenceable(3) %d, ptr noundef nonnull align 1 dereferenceable(3) %s, i64 3, i1 false)
  ret void
}

define void @aligns(ptr align 8 %d, i64 %i) {
  %a = alloca [16 x i8], align 16
  %p = getelementptr inbounds nuw i8, ptr %a, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 4 dereferenceable(12) %p, ptr noundef nonnull align 16 dereferenceable(12) @tbl, i64 12, i1 false)
  %i4 = shl i64 %i, 3
  %q = getelementptr inbounds i8, ptr %d, i64 %i4
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %q, ptr noundef nonnull align 16 dereferenceable(16) %a, i64 16, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) @g, ptr noundef nonnull align 8 dereferenceable(16) %d, i64 16, i1 false)
  ret void
}

define void @noops(ptr %d, ptr %s) {
  ret void
}

define void @volatile_small(ptr %d, ptr %s) {
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %d, ptr align 4 %s, i64 4, i1 true)
  ret void
}

define void @memmove_constant(ptr %d) {
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 1 dereferenceable(16) %d, ptr noundef nonnull align 16 dereferenceable(16) @tbl, i64 16, i1 false)
  call void @llvm.memmove.p0.p0.i64(ptr noundef nonnull align 1 dereferenceable(16) %d, ptr noundef nonnull align 16 dereferenceable(16) @var, i64 16, i1 false)
  ret void
}

define i32 @offset_dest(i64 %i) {
  %a = alloca [4 x i32], align 16
  %d = getelementptr inbounds nuw i8, ptr %a, i64 4
  store i64 8589934593, ptr %d, align 4
  %p = getelementptr inbounds [4 x i8], ptr %a, i64 %i
  %v = load i32, ptr %p, align 4
  ret i32 %v
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg) #0

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memmove.p0.p0.i64(ptr writeonly captures(none), ptr readonly captures(none), i64, i1 immarg) #0

attributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
