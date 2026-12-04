
@g = global [16 x i8] zeroinitializer

define i8 @narrow_and_const(i32 %x) {
  %1 = trunc i32 %x to i8
  %t = and i8 %1, 44
  ret i8 %t
}

define i16 @narrow_add_zext(i16 %x, i32 %y) {
  %1 = trunc i32 %y to i16
  %t = add i16 %x, %1
  ret i16 %t
}

define i8 @narrow_lshr(i64 %x) {
  %s1 = lshr exact i64 %x, 4
  %t = trunc i64 %s1 to i8
  ret i8 %t
}

define i8 @trunc_flags(i8 %x) {
  %1 = lshr i8 %x, 1
  ret i8 %1
}

define i32 @neg_bit(i32 %x) {
  %a = and i32 %x, 1
  %1 = icmp eq i32 %a, 0
  %r = select i1 %1, i32 0, i32 -306674912
  ret i32 %r
}

define i1 @sub_const_eq(i32 %x) {
  %c = icmp eq i32 %x, 7
  ret i1 %c
}

define i1 @sub_zero_ne(i32 %x, i32 %y) {
  %c = icmp ne i32 %x, %y
  ret i1 %c
}

define void @memset_sized(ptr %p, i64 %n) {
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 1 dereferenceable(16) %p, i8 0, i64 16, i1 false)
  %nz = or i64 %n, 1
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 1 dereferenceable(1) %p, ptr noundef nonnull align 1 dereferenceable(1) @g, i64 %nz, i1 false)
  ret void
}

define void @memset_empty(ptr %p) {
  ret void
}

define void @memset_store(ptr align 4 %p) {
  store i32 16843009, ptr %p, align 4
  ret void
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr writeonly captures(none), i8, i64, i1 immarg) #0

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg) #1

attributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: write) }
attributes #1 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
