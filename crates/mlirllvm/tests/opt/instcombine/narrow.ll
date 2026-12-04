; narrowBinOp, the flags of a truncation, `(-(X & 1)) & Y`, `(C - Y) == C2`, the size of a
; memory intrinsic annotating its pointers.

define i8 @narrow_and_const(i32 %x) {
  %a = and i32 %x, 300
  %t = trunc i32 %a to i8
  ret i8 %t
}

define i16 @narrow_add_zext(i16 %x, i32 %y) {
  %z = zext i16 %x to i32
  %a = add i32 %z, %y
  %t = trunc i32 %a to i16
  ret i16 %t
}

define i8 @narrow_lshr(i64 %x) {
  %t0 = trunc i64 %x to i32
  %s = lshr exact i32 %t0, 4
  %t = trunc i32 %s to i8
  ret i8 %t
}

define i8 @trunc_flags(i8 %x) {
  %z = zext i8 %x to i32
  %a = lshr i32 %z, 1
  %t = trunc i32 %a to i8
  ret i8 %t
}

define i32 @neg_bit(i32 %x) {
  %a = and i32 %x, 1
  %n = sub i32 0, %a
  %r = and i32 %n, -306674912
  ret i32 %r
}

define i1 @sub_const_eq(i32 %x) {
  %s = sub i32 10, %x
  %c = icmp eq i32 %s, 3
  ret i1 %c
}

define i1 @sub_zero_ne(i32 %x, i32 %y) {
  %s = sub i32 %x, %y
  %c = icmp ne i32 %s, 0
  ret i1 %c
}

define void @memset_sized(ptr %p, i64 %n) {
  call void @llvm.memset.p0.i64(ptr %p, i8 0, i64 16, i1 false)
  %nz = or i64 %n, 1
  call void @llvm.memcpy.p0.p0.i64(ptr %p, ptr @g, i64 %nz, i1 false)
  ret void
}

define void @memset_empty(ptr %p) {
  call void @llvm.memset.p0.i64(ptr %p, i8 0, i64 0, i1 false)
  ret void
}

define void @memset_store(ptr align 4 %p) {
  call void @llvm.memset.p0.i64(ptr %p, i8 1, i64 4, i1 false)
  ret void
}

@g = global [16 x i8] zeroinitializer

declare void @llvm.memset.p0.i64(ptr writeonly captures(none), i8, i64, i1 immarg)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg)
