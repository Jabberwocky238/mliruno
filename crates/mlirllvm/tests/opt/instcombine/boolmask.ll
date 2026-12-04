target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "arm64-apple-macosx14.0.0"

define i32 @zext_mask(i32 %x, i32 %a, i32 %b) {
  %c = icmp sle i32 %a, %b
  %z = zext i1 %c to i32
  %r = and i32 %x, %z
  ret i32 %r
}

define i32 @zext_first(i32 %x, i1 %c) {
  %z = zext i1 %c to i32
  %r = and i32 %z, %x
  ret i32 %r
}

define i32 @zext_twice(i32 %x, i1 %c) {
  %z = zext i1 %c to i32
  %r = and i32 %z, %x
  %s = add i32 %r, %z
  ret i32 %s
}

define i64 @sext_mask(i64 %x, i1 %c) {
  %e = sext i1 %c to i64
  %r = and i64 %x, %e
  ret i64 %r
}

define i16 @not_sext_mask(i16 %x, i1 %c) {
  %e = sext i1 %c to i16
  %n = xor i16 %e, -1
  %r = and i16 %n, %x
  ret i16 %r
}
