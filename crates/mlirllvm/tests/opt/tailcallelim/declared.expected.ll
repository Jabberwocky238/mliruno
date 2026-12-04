
@.str = private constant [4 x i8] c"%d\0A\00"

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr writeonly captures(none), i8, i64, i1 immarg) #0

declare void @fill(ptr captures(none))

declare void @keep(ptr)

declare i32 @printf(ptr, ...)

define i32 @declared() {
  %a = alloca [6 x double], align 8
  call void @llvm.memset.p0.i64(ptr align 8 %a, i8 0, i64 48, i1 false)
  call void @fill(ptr %a)
  %v = load double, ptr %a, align 8
  %i = fptosi double %v to i32
  %r = tail call i32 (ptr, ...) @printf(ptr @.str, i32 %i)
  ret i32 %r
}

define i32 @escaping() {
  %a = alloca [6 x double], align 8
  call void @keep(ptr %a)
  %r = call i32 (ptr, ...) @printf(ptr @.str, i32 0)
  ret i32 %r
}

attributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: write) }
