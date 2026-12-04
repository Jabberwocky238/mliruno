%struct.big = type { [6 x i64], i8 }
@c = private constant %struct.big { [6 x i64] [i64 1, i64 2, i64 3, i64 4, i64 5, i64 6], i8 7 }, align 8
declare void @grow(ptr sret(%struct.big) align 8, ptr)
define i64 @copies() {
  %1 = alloca %struct.big, align 8
  %2 = alloca %struct.big, align 8
  %3 = alloca %struct.big, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %1, ptr align 8 @c, i64 56, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %3, ptr align 8 %1, i64 56, i1 false)
  call void @grow(ptr align 8 %2, ptr %3)
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %1, ptr align 8 %2, i64 56, i1 false)
  %a = getelementptr inbounds [6 x i64], ptr %1, i64 0, i64 5
  %b = load i64, ptr %a, align 8
  %c = load i64, ptr %1, align 8
  %d = add i64 %b, %c
  ret i64 %d
}

%struct.m = type { i8, i32 }

define i32 @padding(i64 %v) {
  %a = alloca %struct.m, align 4
  store i64 %v, ptr %a, align 4
  %x = load i8, ptr %a, align 4
  %g = getelementptr inbounds nuw %struct.m, ptr %a, i32 0, i32 1
  %y = load i32, ptr %g, align 4
  %s = sext i8 %x to i32
  %r = add i32 %s, %y
  ret i32 %r
}

%struct.pad = type { i16, [3 x i8], i64 }

define i64 @sub_struct(ptr %p, ptr %q) {
  %a = alloca %struct.pad, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %a, ptr align 8 %p, i64 16, i1 false)
  %g = getelementptr inbounds nuw %struct.pad, ptr %a, i32 0, i32 2
  %v = load i64, ptr %g, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %q, ptr align 8 %a, i64 16, i1 false)
  ret i64 %v
}

define void @lifetime(ptr %p, ptr %q) {
  %a = alloca [10 x i32], align 4
  call void @llvm.lifetime.start.p0(ptr %a)
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %a, ptr align 4 %p, i64 40, i1 false)
  %g = getelementptr inbounds i8, ptr %a, i64 36
  store i32 7, ptr %g, align 4
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %q, ptr align 4 %a, i64 40, i1 false)
  call void @llvm.lifetime.end.p0(ptr %a)
  ret void
}

declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg)

declare void @llvm.lifetime.start.p0(ptr captures(none))

declare void @llvm.lifetime.end.p0(ptr captures(none))
