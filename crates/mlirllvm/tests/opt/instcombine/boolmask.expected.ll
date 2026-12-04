target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "arm64-apple-macosx14.0.0"

define i32 @zext_mask(i32 %x, i32 %a, i32 %b) {
  %c.not = icmp sgt i32 %a, %b
  %1 = and i32 %x, 1
  %r = select i1 %c.not, i32 0, i32 %1
  ret i32 %r
}

define i32 @zext_first(i32 %x, i1 %c) {
  %1 = and i32 %x, 1
  %r = select i1 %c, i32 %1, i32 0
  ret i32 %r
}

define i32 @zext_twice(i32 %x, i1 %c) {
  %z = zext i1 %c to i32
  %r = and i32 %x, %z
  %s = add nuw nsw i32 %r, %z
  ret i32 %s
}

define i64 @sext_mask(i64 %x, i1 %c) {
  %r = select i1 %c, i64 %x, i64 0
  ret i64 %r
}

define i16 @not_sext_mask(i16 %x, i1 %c) {
  %r = select i1 %c, i16 0, i16 %x
  ret i16 %r
}
