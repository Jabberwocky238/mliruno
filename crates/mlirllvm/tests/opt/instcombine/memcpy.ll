@small = private unnamed_addr constant [2 x i32] [i32 1, i32 2], align 16
@tbl = private unnamed_addr constant [4 x i32] [i32 1, i32 2, i32 3, i32 4], align 16
@var = private unnamed_addr global [4 x i32] [i32 1, i32 2, i32 3, i32 4], align 16
@g = global [8 x i8] zeroinitializer, align 8

define void @small_copy(ptr %d, ptr %s) {
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %d, ptr align 2 %s, i64 4, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr %d, ptr %s, i64 8, i1 false)
  call void @llvm.memmove.p0.p0.i64(ptr align 1 %d, ptr align 1 %s, i64 2, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %d, ptr align 1 %s, i64 1, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %d, ptr align 1 %s, i64 3, i1 false)
  ret void
}

define void @aligns(ptr align 8 %d, i64 %i) {
  %a = alloca [16 x i8], align 16
  %p = getelementptr inbounds i8, ptr %a, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %p, ptr align 1 @tbl, i64 12, i1 false)
  %i4 = shl i64 %i, 3
  %q = getelementptr inbounds i8, ptr %d, i64 %i4
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %q, ptr align 1 %a, i64 16, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 @g, ptr align 1 %d, i64 16, i1 false)
  ret void
}

define void @noops(ptr %d, ptr %s) {
  %a = alloca [16 x i8], align 16
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %d, ptr align 1 %s, i64 0, i1 false)
  call void @llvm.memmove.p0.p0.i64(ptr align 1 %d, ptr align 1 %d, i64 16, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr align 16 @tbl, ptr align 1 %s, i64 16, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %d, ptr align 16 %a, i64 16, i1 false)
  ret void
}

define void @volatile_small(ptr %d, ptr %s) {
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %d, ptr align 4 %s, i64 4, i1 true)
  ret void
}

define void @memmove_constant(ptr %d) {
  call void @llvm.memmove.p0.p0.i64(ptr align 1 %d, ptr align 16 @tbl, i64 16, i1 false)
  call void @llvm.memmove.p0.p0.i64(ptr align 1 %d, ptr align 16 @var, i64 16, i1 false)
  ret void
}

define i32 @offset_dest(i64 %i) {
  %a = alloca [4 x i32], align 16
  %d = getelementptr inbounds i8, ptr %a, i64 4
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %d, ptr align 16 @small, i64 8, i1 false)
  %p = getelementptr inbounds [4 x i32], ptr %a, i64 0, i64 %i
  %v = load i32, ptr %p, align 4
  ret i32 %v
}

declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg)
declare void @llvm.memmove.p0.p0.i64(ptr writeonly captures(none), ptr readonly captures(none), i64, i1 immarg)
