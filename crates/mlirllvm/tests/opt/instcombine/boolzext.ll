; zext (trunc A) as a mask of A; compares of booleans as their logic; an i1 mul an and; a select
; whose compare's constant of the other strictness is a value selected, swapped (then a min)
define i64 @zext_eq(i64 %v) {
  %t = trunc i64 %v to i32
  %z = zext i32 %t to i64
  ret i64 %z
}
define i64 @zext_lt(i32 %v) {
  %t = trunc i32 %v to i8
  %z = zext i8 %t to i64
  ret i64 %z
}
define i16 @zext_gt(i64 %v) {
  %t = trunc i64 %v to i8
  %z = zext i8 %t to i16
  ret i16 %z
}
define i1 @mul(i1 %a, i1 %b) {
  %r = mul nuw i1 %a, %b
  ret i1 %r
}
define <2 x i1> @vmul(<2 x i1> %a, <2 x i1> %b) {
  %r = mul <2 x i1> %a, %b
  ret <2 x i1> %r
}
define i1 @eq(i1 %a, i1 %b) {
  %r = icmp eq i1 %a, %b
  ret i1 %r
}
define i1 @ne(i1 %a, i1 %b) {
  %r = icmp ne i1 %a, %b
  ret i1 %r
}
define i1 @netrue(i1 %a) {
  %r = icmp ne i1 %a, true
  ret i1 %r
}
define i1 @ult(i1 %a, i1 %b) {
  %r = icmp ult i1 %a, %b
  ret i1 %r
}
define i1 @sgt(i1 %a, i1 %b) {
  %r = icmp sgt i1 %a, %b
  ret i1 %r
}
define i1 @ule(i1 %a, i1 %b) {
  %r = icmp ule i1 %a, %b
  ret i1 %r
}
define i1 @sge(i1 %a, i1 %b) {
  %r = icmp sge i1 %a, %b
  ret i1 %r
}
define <2 x i1> @veq(<2 x i1> %a, <2 x i1> %b) {
  %r = icmp eq <2 x i1> %a, %b
  ret <2 x i1> %r
}
define i64 @reuse(i64 %x) {
  %c = icmp slt i64 %x, 348732
  %s = select i1 %c, i64 %x, i64 348731
  ret i64 %s
}
