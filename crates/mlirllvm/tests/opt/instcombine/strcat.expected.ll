
@.t = private constant [6 x i8] c"hello\00"
@.s = private constant [8 x i8] c"abcdefg\00"
@.e = private constant [1 x i8] zeroinitializer

define i64 @cat() {
  %p = alloca [100 x i8], align 1
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 1 dereferenceable(6) %p, ptr noundef nonnull align 1 dereferenceable(6) @.t, i64 6, i1 false)
  %strlen = call i64 @strlen(ptr noundef nonnull dereferenceable(1) %p)
  %endptr = getelementptr inbounds i8, ptr %p, i64 %strlen
  store i64 29104508263162465, ptr %endptr, align 1
  %l = call i64 @strlen(ptr noundef nonnull dereferenceable(1) %p) #2
  ret i64 %l
}

define ptr @empty(ptr %p) {
  ret ptr %p
}

define ptr @unknown(ptr %p, ptr %q) {
  %r = call ptr @strcat(ptr noundef nonnull dereferenceable(1) %p, ptr noundef nonnull dereferenceable(1) %q)
  ret ptr %r
}

declare ptr @strcpy(ptr, ptr)

declare ptr @strcat(ptr, ptr)

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: read)
declare i64 @strlen(ptr captures(none)) #0

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg) #1

attributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: read) "frame-pointer"="non-leaf" }
attributes #1 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { nounwind }
