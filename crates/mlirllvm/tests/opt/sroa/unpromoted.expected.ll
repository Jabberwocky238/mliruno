
%struct.big = type { [6 x i64], i8 }

@c = private constant %struct.big { [6 x i64] [i64 1, i64 2, i64 3, i64 4, i64 5, i64 6], i8 7 }, align 8

declare void @grow(ptr sret(%struct.big) align 8, ptr)

define i64 @copies() {
  %.sroa.4 = alloca [4 x i64], align 8
  %.sroa.5 = alloca [4 x i8], align 8
  %1 = alloca %struct.big, align 8
  %2 = alloca %struct.big, align 8
  %.sroa.0.0.copyload = load i64, ptr @c, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %.sroa.4, ptr align 8 getelementptr inbounds (i8, ptr @c, i64 8), i64 32, i1 false)
  %.sroa.44.0.copyload = load i64, ptr getelementptr inbounds (i8, ptr @c, i64 40), align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %.sroa.5, ptr align 8 getelementptr inbounds (i8, ptr @c, i64 48), i64 4, i1 false)
  store i64 %.sroa.0.0.copyload, ptr %2, align 8
  %.sroa.4.0..sroa_idx = getelementptr inbounds i8, ptr %2, i64 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %.sroa.4.0..sroa_idx, ptr align 8 %.sroa.4, i64 32, i1 false)
  %.sroa.44.0..sroa_idx = getelementptr inbounds i8, ptr %2, i64 40
  store i64 %.sroa.44.0.copyload, ptr %.sroa.44.0..sroa_idx, align 8
  %.sroa.5.0..sroa_idx = getelementptr inbounds i8, ptr %2, i64 48
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %.sroa.5.0..sroa_idx, ptr align 8 %.sroa.5, i64 4, i1 false)
  call void @grow(ptr align 8 %1, ptr %2)
  %.sroa.0.0.copyload2 = load i64, ptr %1, align 8
  %.sroa.4.0..sroa_idx3 = getelementptr inbounds i8, ptr %1, i64 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %.sroa.4, ptr align 8 %.sroa.4.0..sroa_idx3, i64 32, i1 false)
  %.sroa.44.0..sroa_idx6 = getelementptr inbounds i8, ptr %1, i64 40
  %.sroa.44.0.copyload7 = load i64, ptr %.sroa.44.0..sroa_idx6, align 8
  %.sroa.5.0..sroa_idx8 = getelementptr inbounds i8, ptr %1, i64 48
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %.sroa.5, ptr align 8 %.sroa.5.0..sroa_idx8, i64 4, i1 false)
  %d = add i64 %.sroa.44.0.copyload7, %.sroa.0.0.copyload2
  ret i64 %d
}

define i32 @padding(i64 %v) {
  %a.sroa.0.0.extract.trunc = trunc i64 %v to i8
  %a.sroa.2.0.extract.shift = lshr i64 %v, 8
  %a.sroa.2.0.extract.trunc = trunc i64 %a.sroa.2.0.extract.shift to i24
  %a.sroa.21.0.extract.shift = lshr i64 %v, 32
  %a.sroa.21.0.extract.trunc = trunc i64 %a.sroa.21.0.extract.shift to i32
  %s = sext i8 %a.sroa.0.0.extract.trunc to i32
  %r = add i32 %s, %a.sroa.21.0.extract.trunc
  ret i32 %r
}

define i64 @sub_struct(ptr %p, ptr %q) {
  %a.sroa.0 = alloca [8 x i8], align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %a.sroa.0, ptr align 8 %p, i64 8, i1 false)
  %a.sroa.2.0.p.sroa_idx = getelementptr inbounds i8, ptr %p, i64 8
  %a.sroa.2.0.copyload = load i64, ptr %a.sroa.2.0.p.sroa_idx, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %q, ptr align 8 %a.sroa.0, i64 8, i1 false)
  %a.sroa.2.0.q.sroa_idx = getelementptr inbounds i8, ptr %q, i64 8
  store i64 %a.sroa.2.0.copyload, ptr %a.sroa.2.0.q.sroa_idx, align 8
  ret i64 %a.sroa.2.0.copyload
}

define void @lifetime(ptr %p, ptr %q) {
  %a.sroa.0 = alloca [9 x i32], align 4
  call void @llvm.lifetime.start.p0(ptr %a.sroa.0)
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %a.sroa.0, ptr align 4 %p, i64 36, i1 false)
  %a.sroa.4.0.p.sroa_idx = getelementptr inbounds i8, ptr %p, i64 36
  %a.sroa.4.0.copyload = load i32, ptr %a.sroa.4.0.p.sroa_idx, align 4
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %q, ptr align 4 %a.sroa.0, i64 36, i1 false)
  %a.sroa.4.0.q.sroa_idx = getelementptr inbounds i8, ptr %q, i64 36
  store i32 7, ptr %a.sroa.4.0.q.sroa_idx, align 4
  call void @llvm.lifetime.end.p0(ptr %a.sroa.0)
  ret void
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg) #0

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #0

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #0

attributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
